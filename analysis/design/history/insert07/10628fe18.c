// Generated c pseudocode; not original source.
// Address: 0x10628fe18; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag18insert_on_timeline(char (*a0)[16],char (*a1)[16],char (*a2)[16],char (*a3)[16],char (*a4)[16]) // return-dupe x3
{
  unsigned long *v1; // x3
  char (*v2)[16]; // x12 | x13 | x15
  char (*v3)[16]; // stack - 0x190 | stack - 0x240 | x10 | x12 | x22 | x24
  char v4; // w10
  unsigned char *v5; // tmp
  unsigned long *v6; // stack - 0x640 | stack - 0x660 | x10 | x12 | x4 | x8
  unsigned long *******v7; // stack - 0x2c0 | x9
  char v8 [16]; // q0 | stack - 0x28c | stack - 0x290 | stack - 0x470 | x19 | x22 | x9
  char v9 [16]; // q0 | stack - 0x28c | stack - 0x290 | stack - 0x430 | x9
  char v10 [16]; // q0 | q1 | stack - 0x272 | stack - 0x274 | stack - 0x278 | stack - 0x460 | x8
  char v11 [16]; // q1 | stack - 0x272 | stack - 0x274 | stack - 0x278 | stack - 0x420 | x9
  char v12 [16]; // q1 | stack - 0x180 | stack - 0x272 | stack - 0x274 | stack - 0x278
  char v13 [16]; // q0 | stack - 0x1a7 | stack - 0x1a8
  char v14 [16]; // q0 | stack - 0x181 | stack - 0x183 | stack - 0x187 | stack - 0x188 | stack - 0x18c | stack - 0x190 | stack - 0x408
  char v15 [16]; // q0 | stack - 0x181 | stack - 0x183 | stack - 0x187 | stack - 0x188 | stack - 0x18c | stack - 0x190 | stack - 0x360 | x15 | x8
  char v16 [16]; // q0 | q1 | stack - 0x180 | stack - 0x181 | stack - 0x183 | stack - 0x187 | stack - 0x188 | stack - 0x2f0
  char v17 [16]; // q0 | stack - 0x181 | stack - 0x183 | stack - 0x187 | stack - 0x188 | stack - 0x18c | stack - 0x190
  char v18 [16]; // q0 | stack - 0x181 | stack - 0x183 | stack - 0x187 | stack - 0x188 | stack - 0x18c | stack - 0x190
  undefined6 v19; // tmp
  char v20 [16]; // q1 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x179 | stack - 0x17b | stack - 0x17f | stack - 0x180 | stack - 0x3f8
  char v21 [16]; // q1 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x2e0
  char v22 [16]; // q1 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x179 | stack - 0x17b | stack - 0x17f | stack - 0x180
  char v23 [16]; // q0 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x179 | stack - 0x17b | stack - 0x17f | stack - 0x180
  char v24 [16]; // q0 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x280
  undefined7 v25; // tmp
  char v26 [16]; // q1 | stack - 0x173 | stack - 0x177 | stack - 0x178 | stack - 0x179 | stack - 0x17b | stack - 0x17f | stack - 0x180
  char v27 [16]; // q0 | q1 | ram 0x109948800 | stack - 0x180 | stack - 0x190 | stack - 0x290 | stack - 0x2e8 | stack - 0x568 | stack - 0x640
  char v28 [16]; // q0 | stack - 0x158 | stack - 0x180 | stack - 0x190 | stack - 0x2f0 | stack - 0x570
  undefined9 v29; // tmp
  char v30 [16]; // q0 | q1 | ram 0x109948810 | stack - 0x179 | stack - 0x17b | stack - 0x17f | stack - 0x180 | stack - 0x1b8 | stack - 0x280 | stack - 0x650
  unsigned int v31; // stack - 0x28c
  unsigned int v32; // stack - 0x278
  unsigned short v33; // stack - 0x274
  unsigned short v34; // stack - 0x272
  unsigned int v35; // stack - 0x190
  undefined4 v36; // stack - 0x18c
  unsigned int v37; // stack - 0x187
  undefined2 v38; // stack - 0x183
  char v39 [17]; // stack - 0x71
  unsigned int v40; // stack - 0x187 | stack - 0x190 | stack - 0x290 | w19 | w8
  char v41 [16]; // d0 | q0 | q1 | ram 0x109948800 | stack - 0x178 | stack - 0x180 | stack - 0x190 | stack - 0x290 | stack - 0x578 | stack - 0x580 | stack - 0x608 | stack - 0x640 | x0 | x19 | x21 | x24 | x27 | x8
  char v42 [16]; // q0 | q1 | ram 0x109948810 | stack - 0x180 | stack - 0x190 | stack - 0x280 | stack - 0x570 | stack - 0x650 | x10 | x22 | x26 | x9
  unsigned int v43 [2]; // stack - 0x18c | stack - 0x190 | stack - 0x28c | stack - 0x290 | w8 | w9
  long v44; // stack - 0x448 | x8
  char (*v45)[16]; // d0 | stack - 0x580 | stack - 0x610 | x20 | x8
  char (*v46)[16]; // d2 | stack - 0x3c0 | stack - 0x640 | x11 | x21 | x23 | x24 | x8 | x9
  unsigned long *******v47; // d0 | stack - 0x290 | stack - 0x2f0 | x8 | x9
  char (*v48)[16]; // d0 | d1 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x188 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x288 | stack - 0x2d0 | x10 | x19 | x25 | x26 | x8 | x9
  unsigned char v49; // stack - 0x180 | stack - 0x188 | w10 | w12
  char v50 [16]; // q0 | stack - 0x190 | stack - 0x630
  char (*v51)[16]; // d0 | stack - 0x1c0 | x0 | x10 | x25 | x27 | x8 | x9
  undefined7 v52; // stack - 0x1df
  char (*v53)[16]; // d2 | stack - 0x380 | stack - 0x640 | x8
  char (*v54)[16]; // d2 | stack - 0x3a0 | stack - 0x640 | x8 | x9
  char (*v55)[16]; // d0 | d2 | stack - 0x3e0 | stack - 0x640 | x9
  char (*v56)[16]; // d2 | stack - 0x330 | stack - 0x640 | x20
  unsigned int v57; // stack - 0x17f | stack - 0x187 | stack - 0x190
  unsigned long *******v58; // d1 | stack - 0x160 | stack - 0x2c0 | x9
  unsigned long v59; // stack - 0x310 | x9
  long v60; // stack - 0x470 | stack - 0x5f0 | x19
  char v61 [240]; // stack - 0x560
  char v62 [16]; // q1 | stack - 0x170 | stack - 0x270 | x8
  char (*v63)[16]; // stack - 0x598 | x8
  char v64 [16]; // q0 | q1 | ram 0x109948800 | stack - 0x290 | stack - 0x580 | stack - 0x5c0 | stack - 0x640 | x9
  bool v65; // tmpzr | w27 | zr
  int v66; // w0 | w8
  long v67; // stack - 0x2e0 | stack - 0x438 | stack - 0x470 | stack - 0x5f0 | x0 | x1 | x10 | x11 | x12 | x13 | x14 | x19 | x21 | x22 | x26 | x28 | x8 | x9
  char (*v68)[16]; // q2 | stack - 0x1a0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x288 | stack - 0x290 | stack - 0x328 | stack - 0x3a8 | stack - 0x3c0 | stack - 0x5e8 | stack - 0x608 | stack - 0x638 | stack - 0x650 | stack - 0x658 | x0 | x11 | x12 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x28 | x5 | x8 | x9
  unsigned long v69; // q1 | stack - 0x188 | x0 | x12 | x13 | x15 | x2
  char (*v70)[16]; // q0 | stack - 0x178 | stack - 0x188 | stack - 0x190 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x228 | stack - 0x248 | stack - 0x280 | stack - 0x288 | stack - 0x578 | stack - 0x588 | stack - 0x5e8 | stack - 0x608 | x0 | x1 | x10 | x13 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x8 | x9
  void *v71; // stack - 0x190 | x0 | x24 | x26
  unsigned int v72; // stack - 0x187 | stack - 0x190 | stack - 0x290 | w8 | w9
  char *v73; // stack - 0x190 | stack - 0x690 | x13 | x8 | x9
  unsigned long v74; // q0 | stack - 0x183 | stack - 0x2e8 | stack - 0x670 | x0 | x2 | x21 | x8
  char (**v75)[16]; // stack - 0x688 | x10 | x8
  unsigned long *v76; // x8
  unsigned long *******v77; // stack - 0x2f0 | x22 | x8 | x9
  long v78; // x10 | x8
  char (*v79)[16]; // d3 | q0 | stack - 0x170 | stack - 0x178 | stack - 0x188 | stack - 0x190 | stack - 0x280 | stack - 0x3a8 | stack - 0x578 | stack - 0x600 | stack - 0x608 | stack - 0x650 | stack - 0x678 | x0 | x10 | x11 | x14 | x19 | x20 | x21 | x24 | x25 | x27 | x28 | x8 | x9
  char v80; // stack - 0x190 | stack - 0x308 | w10 | w12 | w15 | w19 | w8 | w9
  char v81; // w10 | w8 | w9
  unsigned long *v82; // stack - 0x680 | x0 | x24 | x25 | x8 | x9
  unsigned long v83; // x10
  unsigned long *v84; // stack - 0x640 | stack - 0x670 | x10 | x11 | x12 | x13 | x22 | x3 | x8 | x9
  unsigned long v85; // stack - 0x181 | stack - 0x2f8 | x10 | x8
  unsigned char v86; // b0 | d0 | h0 | s0 | stack - 0x179 | stack - 0x181 | stack - 0x188 | stack - 0x1a8 | stack - 0x1e0 | stack - 0x2f8 | w11 | w19 | w21 | w8
  unsigned long v87; // x12 | x13 | x15 | x16 | x2
  unsigned char v88; // b0 | b1 | d0 | h0 | s0 | stack - 0x181 | w10 | w13
  unsigned long *v89; // stack - 0x278 | stack - 0x440 | stack - 0x590 | stack - 0x658 | x0 | x11 | x12 | x13 | x20 | x22 | x24 | x25 | x28 | x8 | x9
  unsigned long v90; // x14
  char (*v91)[16]; // stack - 0x170 | stack - 0x18 | stack - 0x190 | stack - 0x288 | stack - 0x580 | stack - 0x698 | x10 | x19 | x25 | x26 | x3 | x9
  unsigned long v92; // d0 | q0 | q1 | stack - 0x178 | stack - 0x180 | stack - 0x188 | stack - 0x1e0 | stack - 0x260 | stack - 0x278 | x0 | x10 | x11 | x12 | x13 | x14 | x15 | x16 | x17 | x19 | x2 | x22 | x24 | x25 | x8 | x9
  undefined8 v93; // stack - 0x2c8 | x19
  char (*v94)[16]; // stack - 0x188 | stack - 0x20 | stack - 0x270 | stack - 0x330 | stack - 0x668 | x0 | x20 | x22 | x9
  char (*v95)[16]; // q0 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x188 | stack - 0x190 | stack - 0x1a0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x20 | stack - 0x238 | stack - 0x258 | stack - 0x270 | stack - 0x288 | stack - 0x318 | stack - 0x330 | stack - 0x340 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x3e8 | stack - 0x578 | stack - 0x608 | stack - 0x610 | stack - 0x640 | stack - 0x668 | stack - 0x6a0 | x0 | x1 | x10 | x11 | x13 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  char *v96; // x20
  long v97; // stack - 0x438 | x1 | x11 | x12 | x14 | x20 | x21 | x22 | x23 | x24 | x27 | x9
  char (*v98)[16]; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x2a0 | stack - 0x318 | stack - 0x38 | stack - 0x640 | x0 | x1 | x10 | x12 | x23 | x8
  char (*v99)[16]; // stack - 0x1b8 | stack - 0x280 | stack - 0x678 | x0 | x23 | x25 | x26 | x8 | x9
  unsigned long v100; // d0 | d1 | q0 | stack - 0x178 | stack - 0x190 | stack - 0x260 | x10 | x11 | x12 | x13 | x15 | x2 | x20 | x24 | x9
  char (*v101)[16]; // stack - 0x1c0 | stack - 0x238 | stack - 0x258 | stack - 0x280 | stack - 0x288 | stack - 0x48 | x0 | x11 | x24 | x25 | x26 | x9
  unsigned long v102; // d1 | q1 | stack - 0x190 | x10 | x12 | x13 | x14 | x15 | x16 | x17 | x2 | x21 | x25 | x8
  char (*v103)[16]; // q1 | stack - 0x168 | stack - 0x170 | stack - 0x1c8 | stack - 0x228 | stack - 0x240 | stack - 0x258 | x10 | x19 | x20 | x21 | x24 | x26 | x9
  char (*v104)[16]; // q1 | stack - 0x168 | stack - 0x170 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x240 | stack - 0x248 | x10 | x20 | x26 | x28 | x8 | x9
  long *v105; // x27 | x8
  unsigned char v106; // b1 | h1
  unsigned char v107; // h1 | s1
  unsigned char v108; // s1
  unsigned char v109; // d1 | s1
  unsigned char v110; // d1
  unsigned char v111; // d1
  unsigned char v112; // d1
  unsigned char v113; // d1
  char (*v114)[16]; // stack - 0x6a0 | x24 | x8
  char (*v115)[16]; // stack - 0x698 | x19 | x3 | x8
  char (*v116)[16]; // q3 | stack - 0x648
  char (*v117)[16]; // d2 | stack - 0x640
  char v118 [16]; // q1 | stack - 0x180 | stack - 0x620
  char (*v119)[16]; // q0 | stack - 0x178 | stack - 0x190 | stack - 0x578 | stack - 0x608 | x21 | x22 | x24 | x27 | x8
  char (*v120)[16]; // stack - 0x600 | x19 | x23
  char (*v121)[16]; // stack - 0x288 | stack - 0x5e8 | x0 | x22
  char v122 [16]; // q0 | stack - 0x460 | stack - 0x5d0 | stack - 0x5e0
  char v123 [16]; // q0 | stack - 0x460 | stack - 0x5d0
  char v124 [16]; // q0 | q1 | ram 0x109948810 | stack - 0x280 | stack - 0x570 | stack - 0x5b0 | stack - 0x650
  unsigned long *v125; // stack - 0x590 | x0 | x25 | x9
  char (*v126)[16]; // stack - 0x588 | x26
  unsigned long *v127; // stack - 0x440 | x21 | x28 | x8
  long v128; // stack - 0x438 | x19 | x20 | x8 | x9
  unsigned long v129; // stack - 0x410
  char (*v130)[16]; // stack - 0x170 | stack - 0x3e8 | x10 | x19 | x8 | x9
  char (*v131)[16]; // q0 | q2 | stack - 0x288 | stack - 0x3d8 | stack - 0x638 | x9
  char (*v132)[16]; // d1 | d3 | stack - 0x280 | stack - 0x3d0 | stack - 0x650
  char (*v133)[16]; // q1 | q3 | stack - 0x3c8 | stack - 0x648
  char (*v134)[16]; // q2 | stack - 0x288 | stack - 0x3b8 | stack - 0x638 | x0 | x10 | x19 | x20 | x24
  char (*v135)[16]; // d3 | stack - 0x280 | stack - 0x3b0 | stack - 0x650 | x22
  char (*v136)[16]; // q3 | stack - 0x3a8 | stack - 0x648 | x10 | x20 | x21 | x9
  char (*v137)[16]; // q2 | stack - 0x288 | stack - 0x398 | stack - 0x638 | x9
  char (*v138)[16]; // d3 | stack - 0x280 | stack - 0x390 | stack - 0x650
  char (*v139)[16]; // q3 | stack - 0x388 | stack - 0x648 | x8
  char (*v140)[16]; // q2 | stack - 0x288 | stack - 0x378 | stack - 0x638 | x8
  char (*v141)[16]; // d3 | stack - 0x280 | stack - 0x370 | stack - 0x650
  char (*v142)[16]; // q3 | stack - 0x368 | stack - 0x648
  unsigned long v143; // d1 | stack - 0x350
  unsigned long v144; // q1 | stack - 0x348
  char (*v145)[16]; // stack - 0x340 | stack - 0x3e8 | x13 | x8
  char (*v146)[16]; // q2 | stack - 0x288 | stack - 0x328 | stack - 0x638 | stack - 0x658 | x11 | x21 | x8
  char (*v147)[16]; // d3 | stack - 0x280 | stack - 0x320 | stack - 0x650
  char (*v148)[16]; // q3 | stack - 0x318 | stack - 0x648 | x23
  char v149; // stack - 0x308 | w8
  undefined7 v150; // stack - 0x307
  unsigned char v151; // stack - 0x180 | stack - 0x300
  undefined7 v152; // stack - 0x2ff
  unsigned char v153; // stack - 0x181 | stack - 0x2f8
  undefined7 v154; // stack - 0x2f7
  undefined5 v155; // stack - 0x2e8
  undefined3 v156; // stack - 0x2e3
  undefined5 v157; // stack - 0x2e0
  undefined3 v158; // stack - 0x2db
  long v159; // stack - 0x2d8 | x8
  char (*v160)[16]; // d0 | stack - 0x170 | stack - 0x270 | stack - 0x2d0 | x8
  char v161 [8]; // q0 | q2 | stack - 0x2c8 | x19
  char v162 [16]; // d0 | q1 | q3 | stack - 0x158 | stack - 0x2b8 | x10
  char (*v163)[16]; // d2 | q0 | stack - 0x2a8
  char (*v164)[16]; // d1 | q2 | stack - 0x2a0 | x8
  char (*v165)[16]; // q1 | stack - 0x298 | x8
  char (*v166)[16]; // q0 | q2 | stack - 0x188 | stack - 0x288 | stack - 0x638 | x0 | x10 | x21 | x22 | x24 | x25 | x8
  char (*v167)[16]; // d0 | d1 | d3 | stack - 0x180 | stack - 0x280 | stack - 0x650 | x0 | x1 | x25 | x26 | x8
  unsigned int v168; // stack - 0x278
  unsigned short v169; // stack - 0x274
  unsigned short v170; // stack - 0x272
  unsigned long v171; // d0 | stack - 0x160 | stack - 0x260 | x10 | x8
  char (*v172)[16]; // stack - 0x258 | x21 | x25
  unsigned long v173; // d1 | stack - 0x150 | stack - 0x250 | x11 | x8
  char (*v174)[16]; // q1 | stack - 0x148 | stack - 0x248 | x20 | x23
  char (*v175)[16]; // d0 | stack - 0x140 | stack - 0x240 | x10 | x8
  char (*v176)[16]; // q0 | stack - 0x138 | stack - 0x238 | x21 | x25
  char (*v177)[16]; // d1 | stack - 0x130 | stack - 0x230 | x8
  char (*v178)[16]; // q1 | stack - 0x128 | stack - 0x228 | x20 | x23
  unsigned long v179; // d0 | stack - 0x120 | stack - 0x220
  unsigned long v180; // q0 | stack - 0x118 | stack - 0x218
  unsigned long v181; // d1 | stack - 0x110 | stack - 0x210
  unsigned long v182; // q1 | stack - 0x108 | stack - 0x208
  unsigned long v183; // d0 | stack - 0x100 | stack - 0x200
  unsigned long v184; // q0 | stack - 0x1f8 | stack - 0xf8
  unsigned long v185; // d1 | stack - 0x1f0 | stack - 0xf0
  unsigned long v186; // q1 | stack - 0x1e8 | stack - 0xe8
  unsigned char v187; // stack - 0x180 | stack - 0x1e0 | w10 | w19
  unsigned char v188; // stack - 0x178 | stack - 0x1d8
  unsigned int v189; // stack - 0x177 | stack - 0x1d7
  unsigned int v190; // stack - 0x178 | stack - 0x1d0 | stack - 0x1d3
  unsigned int v191; // stack - 0x177 | stack - 0x1cf | w1
  undefined3 v192; // stack - 0x173 | stack - 0x1cb
  char (*v193)[16]; // q1 | stack - 0x168 | stack - 0x170 | stack - 0x1c8 | x26
  char (*v194)[16]; // q0 | stack - 0x1b8 | x10 | x11 | x12 | x21 | x23 | x24
  char (*v195)[16]; // stack - 0x1b0 | x19 | x20 | x22 | x23 | x8
  unsigned char v196; // stack - 0x178 | stack - 0x181 | stack - 0x1a8 | stack - 0x2f8 | w8
  undefined7 v197; // stack - 0x1a7 | stack - 0x2f7
  char (*v198)[16]; // stack - 0x170 | stack - 0x1a0 | stack - 0x2a0 | x10 | x11 | x19 | x23 | x8 | x9
  unsigned int v199; // stack - 0x18c | stack - 0x28c | w9
  undefined2 v200; // stack - 0x17b | stack - 0x183
  unsigned char v201; // stack - 0x179 | stack - 0x181 | stack - 0x2f8
  unsigned char v202; // stack - 0x178 | stack - 0x180 | stack - 0x300
  unsigned int v203; // stack - 0x177 | stack - 0x17f
  undefined2 v204; // stack - 0x17b
  unsigned char v205; // stack - 0x179 | stack - 0x181
  unsigned char v206; // stack - 0x178 | stack - 0x181 | stack - 0x1a8 | stack - 0x1d0 | stack - 0x2f8
  unsigned int v207; // stack - 0x177 | stack - 0x1cf | w1
  undefined3 v208; // stack - 0x173 | stack - 0x1cb | stack - 0x1d3
  char (*v209)[16]; // q0 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x1c8 | x26 | x8
  char v210 [16]; // d0 | d1 | q0 | q1 | q2 | stack - 0x158 | stack - 0x160 | stack - 0x260 | stack - 0x2b8
  unsigned long v211; // d0 | d1 | stack - 0x150 | stack - 0x250 | stack - 0x2b0 | x11
  char (*v212)[16]; // q0 | q1 | stack - 0x148 | stack - 0x2a8
  char (*v213)[16]; // d0 | d1 | stack - 0x140 | stack - 0x2a0
  char (*v214)[16]; // q0 | q1 | stack - 0x138 | stack - 0x298
  char (*v215)[16]; // d1 | stack - 0x130
  char (*v216)[16]; // q1 | stack - 0x128
  unsigned long v217; // d0 | stack - 0x120
  unsigned long v218; // q0 | stack - 0x118
  unsigned long v219; // d1 | stack - 0x110
  unsigned long v220; // q1 | stack - 0x108
  unsigned long v221; // d0 | stack - 0x100
  unsigned long v222; // q0 | stack - 0xf8
  unsigned long v223; // d1 | stack - 0xf0
  unsigned long v224; // q1 | stack - 0xe8
  unsigned long v225; // stack - 0x88 | x0 | x21
  
  if (!*(unsigned long *)a1[9]) goto label_1062926ec;
  v67 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(unsigned long *)a1[9] + 0x10,a3);
  v91 = a4;
  if ((v67) && (*(long *)(v67 + 0x30) == -1)) {
label_10628ff00:
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag15insert_globally(&v40,a1,a2,v91);
    v92 = CONCAT44(v199,v40);
    v100 = CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
    if (v92 == 0xffffffffffffffff) {
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      ((unsigned long *)*a0)[1] = v100;
      return;
    }
    v102 = CONCAT17(v205,CONCAT25(v204,CONCAT41(v203,v202)));
    v69 = __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag39apply_covered_pending_timeline_versions(a1);
    if (v69) {
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      ((unsigned long *)*a0)[1] = v69;
      if (v102) {
        v89 = (unsigned long *)(v100 + 0x40);
        do {
          if (2 <= *v89)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
          v89 = &v89[9];
          v102 -= 1;
        } while (v102);
      }
      if (!v92)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v92 * 0x48,8); // tail-call
      return;
    }
    *(unsigned long *)*a0 = v92;
    ((unsigned long *)*a0)[1] = v100;
    *(unsigned long *)a0[1] = v102;
    return;
  }
  *(unsigned __int128 *)v50 = *a3;
  *(unsigned __int128 *)v118 = a3[1];
  v101 = ((char (**)[16])*a4)[1];
  v95 = *(char (**)[16])a4[1];
  v68 = (char (*)[16])__RINvNtCs3D23YHuNlAj_7deltadb7history30validate_history_delta_batchesINtNtNtCs8Mbv00yxnRz_4core5slice4iter4IterNtB2_17HistoryDeltaBatchEEB4_(v101,&v101[(long)v95 * 6]);
  if (v68) {
    v95 = (char (*)[16])0xffffffffffffffff;
    v92 = *(unsigned long *)a4[1];
label_10628fea8:
    if (v92) {
      v100 = 0;
      v102 = ((unsigned long *)a4)[1];
      do {
        v105 = (long *)(v102 + v100 * 0x60);
        if (2 <= (unsigned long)v105[0xb])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105[7],v105[0xb] << 5,8);
        v67 = v105[2];
        if (v67) {
          v97 = v105[1];
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v97);
            v97 += 0x110;
            v67 -= 1;
          } while (v67);
        }
        if (*v105)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105[1],*v105 * 0x110,8);
        v100 += 1;
      } while (v100 != v92);
    }
    if (*(unsigned long *)a4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)a4)[1],*(unsigned long *)a4 * 0x60,8);
    *(char (**)[16])a0 = v95;
    ((char (**)[16])a0)[1] = v68;
    *(char (**)[16])*(char (*)[16])((long)a0 + 0x10) = a2;
    return;
  }
  v73 = v39;
  v94 = a1;
  v98 = a2;
  v114 = a0;
  v115 = a4;
  if ((char (*)[16])0x2 <= v95) goto label_106292758;
label_10628fec0:
  while( true ) {
    v199 = SUB84((unsigned long)v73 >> 0x20,0);
    v40 = (unsigned int)v73;
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchE8dedup_byNCINvB2_12dedup_by_keyNCNvMsD_BH_NtBH_13StoredHistory13update_remotes_0NtBH_12DeltaBatchIdE0EBJ_(v91,v39);
    v92 = ((unsigned long *)*v91)[1];
    v91 = *(char (**)[16])v91[1];
    if (v91) {
      a0 = (char (*)[16])((long)v91 * 0x48);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v95 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,8);
      a1 = v94;
      if (v95) goto label_10628ff78;
label_10628fef4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a0);
      goto label_10628ff00;
    }
    v95 = (char (*)[16])0x8;
label_10628ff78:
    a0 = &v41;
    *(unsigned long *)&v27[8] = 0;
    *(unsigned long *)v27 = *(unsigned long *)&v42[8];
    *(unsigned __int128 *)v42 = *(unsigned __int128 *)v27 << 0x40;
    v205 = (unsigned long)v95 >> 0x38;
    v204 = (unsigned short)((unsigned long)v95 >> 0x28);
    v203 = (unsigned long)v95 >> 8;
    v202 = (unsigned char)v95;
    v199 = SUB84((unsigned long)v42 >> 0x20,0);
    v40 = SUB84(v42,0);
    v201 = 0;
    v200 = 0;
    v57 = 0;
    v49 = 0;
    *(char (**)[16])v41 = v91;
    *(char (**)[16])&v41[8] = v95;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5slice4iter4IterNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENvMs0_NtB1p_3dagNtB2l_18HistoryDeltaHeader10from_deltaENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB38_8for_each4callB2v_NCINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB4o_3VecB2v_E14extend_trustedBN_E0E0EB1r_(v92,v92 + (long)v91 * 0x60,&v40);
    memcpy(&v28,&v42,0x10);
    v95 = *(unsigned long *)&v41[8];
    memcpy(&v30,&dat_109948810,0x10);
    memcpy(&v27,&dat_109948800,0x10);
    v68 = (char (*)[16])*(unsigned long *)v42;
    v120 = (char (*)[16])*(unsigned long *)v42;
    v45 = *(unsigned long *)v41;
    v119 = *(unsigned long *)&v41[8];
    v91 = ((char (**)[16])*v115)[1];
    a1 = *(char (**)[16])v115[1];
    memcpy(&v41,&dat_109948800,0x10);
    memcpy(&v42,&dat_109948810,0x10);
    if (v68) { // branch-flip
      v67 = (long)v68 * 0x48;
      v79 = (char (*)[16])((long)v95 + v67);
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v41,v68,v61,1);
      v70 = v95;
      v99 = v68;
      do {
        v92 = ((unsigned long *)*v70)[1];
        v199 = SUB84(*(unsigned long *)*v70 >> 0x20,0);
        v40 = *(unsigned long *)*v70;
        v201 = v92 >> 0x38;
        v200 = SUB82(v92 >> 0x28,0);
        v57 = v92 >> 8;
        v49 = v92;
        *(unsigned __int128 *)v16 = v70[1];
        v208 = SUB163(*(unsigned __int128 *)v16,0xd);
        v207 = SUB164(*(unsigned __int128 *)v16,9);
        v206 = SUB161(*(unsigned __int128 *)v16,8);
        v205 = SUB161(*(unsigned __int128 *)v16,7);
        v204 = SUB162(*(unsigned __int128 *)v16,5);
        v203 = SUB164(*(unsigned __int128 *)v16,1);
        v202 = SUB161(*(unsigned __int128 *)v16,0);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v41,&v40);
        v70 = (char (*)[16])((long)v70[4] + 8);
        v99 = (char (*)[16])((long)v99[-1] + 0xf);
      } while (v99);
      memcpy(&v64,&v41,0x10);
      memcpy(&v124,&v42,0x10);
      a0 = (char (*)[16])((long)v68 << 5);
      if (0x11 <= v68) { // branch-flip
        v209 = (char (*)[16])((long)*(char (*)[16])&((undefined8)v68)[-1] + 8);
        v199 = SUB84(v95,4);
        v40 = SUB84(v95,0);
        v201 = (unsigned long)v79 >> 0x38;
        v200 = SUB82((unsigned long)v79 >> 0x28,0);
        v57 = (unsigned long)v79 >> 8;
        v49 = (unsigned char)v79;
        v205 = 0;
        v204 = 0;
        v203 = 0;
        v202 = 8;
        v208 = SUB83(v95,5);
        v207 = SUB84(v95,1);
        v206 = (unsigned char)v95;
        v48 = v79;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB29_5chain5ChainINtNtB29_4take4TakeINtNtNtB2d_5slice4iter4IterNtNtBW_3dag18HistoryDeltaHeaderEEINtNtB29_4skip4SkipB3w_EENCINvMsj_B3Z_NtB3Z_10HistoryDag20insert_headers_innerNCNvB4Y_18insert_on_timelines_0Es0_0EE9from_iterBY_(&v63,&v40);
        v89 = v125;
        v70 = v126;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v89 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,8);
        if (!v89) goto label_10628fef4;
        v70 = v95;
        v82 = v89;
        v79 = v68;
        do {
          v92 = ((unsigned long *)*v70)[1];
          v100 = *(unsigned long *)v70[1];
          v102 = ((unsigned long *)v70[1])[1];
          v84 = &v82[4];
          *v82 = *(unsigned long *)*v70;
          v82[1] = v92;
          v82[2] = v100;
          v82[3] = v102;
          v70 = (char (*)[16])((long)v70[4] + 8);
          v79 = (char (*)[16])((long)v79[-1] + 0xf);
          v82 = v84;
        } while (v79);
        v63 = v68;
        v125 = v89;
        v126 = v68;
        v70 = v68;
      }
      v79 = v95;
      do {
        v201 = SUB161(*(unsigned __int128 *)v50,0xf);
        v200 = SUB162(*(unsigned __int128 *)v50,0xd);
        v57 = SUB164(*(unsigned __int128 *)v50,9);
        v49 = SUB161(*(unsigned __int128 *)v50,8);
        v199 = SUB164(*(unsigned __int128 *)v50,4);
        v40 = SUB164(*(unsigned __int128 *)v50,0);
        v208 = SUB163(*(unsigned __int128 *)v118,0xd);
        v207 = SUB164(*(unsigned __int128 *)v118,9);
        v206 = SUB161(*(unsigned __int128 *)v118,8);
        v205 = SUB161(*(unsigned __int128 *)v118,7);
        v204 = SUB162(*(unsigned __int128 *)v118,5);
        v203 = SUB164(*(unsigned __int128 *)v118,1);
        v202 = SUB161(*(unsigned __int128 *)v118,0);
        __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20missing_parent_error(v41,v94,&v40,v79,v64,v68,v89,v70);
        if (*(unsigned long *)v41 != (char (*)[16])0x2) {
          v74 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtCs3D23YHuNlAj_7deltadb9replicate18MissingDeltasErrorEBP_();
          memcpy(&v40,v41,0x108);
          v225 = v74;
          v43[1] = 0xffffffff;
          v43[0] = 0xffffffff;
          v70 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtNtCs3D23YHuNlAj_7deltadb7history3dag25HistoryMissingParentErrorBw_EEB1h_(&v40,v43);
          v67 = 0;
          goto label_1062929ac;
        }
        v79 = (char (*)[16])((long)v79[4] + 8);
        v67 -= 0x48;
      } while (v67);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v70 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,8);
      if (!v70) goto label_10628fef4;
      v79 = v70;
      do {
        *(unsigned __int128 *)v16 = v95[1];
        v99 = &v79[2];
        *v79 = *v95;
        v79[1] = *(unsigned __int128 *)v16;
        v95 = (char (*)[16])((long)v95[4] + 8);
        v68 = (char (*)[16])((long)v68[-1] + 0xf);
        v79 = v99;
      } while (v68);
    }
    else {
      memcpy(&v64,&dat_109948800,0x10);
      memcpy(&v124,&dat_109948810,0x10);
      v70 = (char (*)[16])0x8;
      v63 = v68;
      v125 = (unsigned long *)0x8;
      v126 = v68;
    }
    v199 = SUB164(*(unsigned __int128 *)v28,4);
    v40 = SUB164(*(unsigned __int128 *)v28,0);
    v201 = (unsigned long)v70 >> 0x38;
    v200 = SUB82((unsigned long)v70 >> 0x28,0);
    v57 = (unsigned long)v70 >> 8;
    v49 = (unsigned char)v70;
    v205 = SUB161(*(unsigned __int128 *)v28,7);
    v204 = SUB162(*(unsigned __int128 *)v28,5);
    v203 = SUB164(*(unsigned __int128 *)v28,1);
    v202 = SUB161(*(unsigned __int128 *)v28,0);
    v101 = (char (*)[16])v43;
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag10new_deltas(v43,v94,&v40);
    v70 = v167;
    v95 = v166;
    v67 = CONCAT44(v43[1],v43[0]);
    v166 = SUB168(*(unsigned __int128 *)v27,8);
    v68 = v166;
    v43[1] = SUB164(*(unsigned __int128 *)v27,4);
    v31 = v43[1];
    v43[0] = SUB164(*(unsigned __int128 *)v27,0);
    v72 = v43[0];
    v170 = SUB162(*(unsigned __int128 *)v30,0xe);
    v34 = v170;
    v169 = SUB162(*(unsigned __int128 *)v30,0xc);
    v33 = v169;
    v168 = SUB164(*(unsigned __int128 *)v30,8);
    v32 = v168;
    v167 = SUB168(*(unsigned __int128 *)v30,0);
    v79 = v167;
    if (v70) {
      v97 = (long)v70 << 5;
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v43,v70,v62,1);
      v101 = v95;
      do {
        v92 = ((unsigned long *)*v101)[1];
        v199 = SUB84(*(unsigned long *)*v101 >> 0x20,0);
        v40 = *(unsigned long *)*v101;
        v201 = v92 >> 0x38;
        v200 = SUB82(v92 >> 0x28,0);
        v57 = v92 >> 8;
        v49 = v92;
        *(unsigned __int128 *)v28 = v101[1];
        v208 = SUB163(*(unsigned __int128 *)v28,0xd);
        v207 = SUB164(*(unsigned __int128 *)v28,9);
        v206 = SUB161(*(unsigned __int128 *)v28,8);
        v205 = SUB161(*(unsigned __int128 *)v28,7);
        v204 = SUB162(*(unsigned __int128 *)v28,5);
        v203 = SUB164(*(unsigned __int128 *)v28,1);
        v202 = SUB161(*(unsigned __int128 *)v28,0);
        v101 = &v101[2];
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v43,&v40);
        v97 -= 0x20;
        a0 = v95;
      } while (v97);
    }
    if (v67)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v67 << 5,8);
    *(unsigned int *)&v8[4] = v43[1];
    *(unsigned int *)v8 = v43[0];
    *(unsigned long *)&v8[8] = (unsigned long)v166;
    *(unsigned int *)&v10[8] = v168;
    *(unsigned long *)v10 = (unsigned long)v167;
    *(unsigned short *)&v10[0xc] = v169;
    *(unsigned short *)&v10[0xe] = v170;
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7history3dag18HistoryDeltaHeaderENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(&v44,&v45);
    __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7history3dag18HistoryDeltaHeaderE6retainNCINvMsj_BH_NtBH_10HistoryDag20insert_headers_innerNCNvB1Q_18insert_on_timelines_0Es2_0EBL_(&v45,v8);
    v98 = a2;
    if (((unsigned char *)v94[0xd])[0xc] & 1) {
      *(unsigned __int128 *)v28 = *(char (*)[16])((long)v94[0xd] + 0xd);
      v156 = SUB163(*(unsigned __int128 *)v28,0xd);
      v155 = SUB165(*(unsigned __int128 *)v28,8);
      v47 = SUB168(*(unsigned __int128 *)v28,0);
      a1 = &v91[(long)a1 * 6];
      v199 = SUB84((unsigned long)v91 >> 0x20,0);
      v36 = v199;
      v40 = (unsigned int)v91;
      v35 = v40;
      v201 = (unsigned long)a1 >> 0x38;
      v88 = v201;
      v200 = SUB82((unsigned long)a1 >> 0x28,0);
      v38 = v200;
      v57 = (unsigned long)a1 >> 8;
      v37 = v57;
      v49 = (unsigned char)a1;
      v86 = v49;
      v205 = (unsigned long)v8 >> 0x38;
      v204 = SUB82((unsigned long)v8 >> 0x28,0);
      v203 = (unsigned long)v8 >> 8;
      v202 = (unsigned char)v8;
      v208 = 0;
      v207 = 0;
      v206 = 0;
      *(unsigned long *)&v28[8] = 0;
      *(unsigned long *)v28 = *(unsigned long *)&v210[8];
      *(unsigned __int128 *)v210 = *(unsigned __int128 *)v28 << 0x40;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB21_6filter6FilterINtNtNtB25_5slice4iter4IterNtNtBY_7history17HistoryDeltaBatchENCINvMsj_NtB3I_3dagNtB4o_10HistoryDag20insert_headers_innerNCNvB4k_18insert_on_timelines_0Es3_0EINtNtB21_3map3MapINtNtNtB25_3ops5range5RangejENCNCB4h_s4_00ENCB4h_s4_0EE9from_iterBY_(&v46,&v40);
      a0 = v134;
      (**(void **)(*(long *)(*(unsigned long *)*a2 + 0x38) + 0x288))(v43,*(unsigned long *)(*(unsigned long *)*a2 + 0x30),&v47,v134,v135);
      v70 = v167;
      v95 = v166;
      if (v43[0] == 0xffffffff) {
        v67 = CONCAT26(v170,CONCAT24(v169,v168));
        v43[0] = v72;
        v43[1] = v31;
        v166 = v68;
        v167 = v79;
        v168 = v32;
        v169 = v33;
        v170 = v34;
        if (v67) {
          v97 = v67 << 5;
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v43,v67,v62,1);
          v99 = v70;
          do {
            v92 = ((unsigned long *)*v99)[1];
            v199 = SUB84(*(unsigned long *)*v99 >> 0x20,0);
            v40 = *(unsigned long *)*v99;
            v201 = v92 >> 0x38;
            v200 = SUB82(v92 >> 0x28,0);
            v57 = v92 >> 8;
            v49 = v92;
            *(unsigned __int128 *)v28 = v99[1];
            v208 = SUB163(*(unsigned __int128 *)v28,0xd);
            v207 = SUB164(*(unsigned __int128 *)v28,9);
            v206 = SUB161(*(unsigned __int128 *)v28,8);
            v205 = SUB161(*(unsigned __int128 *)v28,7);
            v204 = SUB162(*(unsigned __int128 *)v28,5);
            v203 = SUB164(*(unsigned __int128 *)v28,1);
            v202 = SUB161(*(unsigned __int128 *)v28,0);
            v99 = &v99[2];
            __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v43,&v40);
            v97 -= 0x20;
            v101 = v70;
          } while (v97);
        }
        if (v95)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v95 << 5,8);
        *(unsigned int *)&v9[4] = v43[1];
        *(unsigned int *)v9 = v43[0];
        *(unsigned long *)&v9[8] = (unsigned long)v166;
        *(unsigned int *)&v11[8] = v168;
        *(unsigned long *)v11 = (unsigned long)v167;
        *(unsigned short *)&v11[0xc] = v169;
        *(unsigned short *)&v11[0xe] = v170;
        if (v46)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,(long)v46 << 5,8);
        if (!*(unsigned long *)&v10[8] && !*(unsigned long *)&v11[8]) {
label_1062901e8:
          if (!*(unsigned long *)v94[9]) {
label_1062926ec:
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
label_106292704:
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("timeline existence was checked abovetimeline entry was retained while rebuilding its ancestors",0x24,0x109948820);
            a1 = v94;
label_10629271c:
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109948838);
label_106292728:
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("timeline entry was retained while rebuilding its ancestors",0x3a,0x109948868);
            goto label_106292740;
          }
          v67 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(unsigned long *)v94[9] + 0x10,v50);
          v116 = SUB168(*(unsigned __int128 *)v30,8);
          v117 = SUB168(*(unsigned __int128 *)v27,0);
          if ((!v67) || (*(long *)(v67 + 0x30) == -1)) {
            v145 = NULL;
            v129 = 0;
            v55 = v117;
            v131 = v68;
            v132 = v79;
            v133 = v116;
label_1062904b8:
            *(unsigned int *)&v15[4] = v199;
            *(unsigned int *)v15 = v40;
            v15[8] = v49;
            *(unsigned int *)&v15[9] = v57;
            *(unsigned short *)&v15[0xd] = v200;
            v15[0xf] = v201;
            v143 = CONCAT17(v205,CONCAT25(v204,CONCAT41(v203,v202)));
            v144 = CONCAT35(v208,CONCAT41(v207,v206));
            v46 = v117;
            v134 = v68;
            v135 = v79;
            v136 = v116;
            v54 = v117;
            v137 = v68;
            v138 = v79;
            v139 = v116;
            v53 = v117;
            v140 = v68;
            v141 = v79;
            v142 = v116;
            v56 = v117;
            v146 = v68;
            v147 = v79;
            v148 = v116;
            if (v128) {
              v82 = &v127[v128 * 9];
              v89 = v127;
              do {
                v95 = (char (*)[16])*(unsigned long *)&v15[8];
                if (v145 <= (char (*)[16])0x1)
                  v95 = v145;
                if (v95) { // branch-flip
                  v84 = (unsigned long *)v89[4];
                  v70 = (char (*)[16])v89[8];
                  v68 = (char (*)[16])v89[5];
                  v79 = v68;
                  v6 = v84;
                  if (v70 <= (char (*)[16])0x1) {
                    v79 = v70;
                    v6 = &v89[4];
                  }
                  v73 = (char *)*(unsigned long *)v15;
                  if (v145 <= (char (*)[16])0x1)
                    v73 = v15;
                  if (v79 != v95) { // branch-flip
label_10629060c:
                    v86 = 0;
                  }
                  else {
                    v67 = 0;
                    do {
                      if ((*(long *)((long)v6 + v67) != *(long *)&v73[v67]) || (v80 = ((char *)v6)[v67 + 8], v80 != v73[v67 + 8])) goto label_10629060c;
                      if (v80) { // branch-flip
                        if (*(long *)((long)v6 + v67 + 0x11) != *(long *)&v73[v67 + 0x11] || *(long *)((long)v6 + v67 + 9) != *(long *)&v73[v67 + 9]) goto label_10629060c;
                      }
                      else if ((*(long *)((long)v6 + v67 + 9) != *(long *)&v73[v67 + 9] || *(long *)((long)v6 + v67 + 0x11) != *(long *)&v73[v67 + 0x11]) || *(int *)((long)v6 + v67 + 0x19) != *(int *)&v73[v67 + 0x19]) goto label_10629060c;
                      v67 += 0x20;
                      v95 = (char (*)[16])((long)v95[-1] + 0xf);
                    } while (v95);
                    v86 = 1;
                  }
                }
                else {
                  v70 = (char (*)[16])v89[8];
                  v86 = 1;
                  v84 = (unsigned long *)v89[4];
                  v68 = (char (*)[16])v89[5];
                }
                v51 = NULL;
                v194 = (char (*)[16])0x8;
                v195 = NULL;
                if (v70 <= (char (*)[16])0x1) {
                  v68 = v70;
                  v84 = &v89[4];
                }
                v196 = v86;
                if (v68) {
                  v6 = &v84[(long)v68 * 4];
                  if (v136) {
                    v95 = NULL;
                    v166 = (char (*)[16])v84[1];
                    v167 = (char (*)[16])v84[2];
                    v92 = v84[3];
                    v170 = (unsigned short)(v92 >> 0x30);
                    v169 = (unsigned short)(v92 >> 0x20);
                    v168 = (unsigned int)v92;
                    v43[1] = (unsigned int)(*v84 >> 0x20);
                    v43[0] = (unsigned int)*v84;
                    v201 = (unsigned long)v166 >> 0x38;
                    v200 = SUB82((unsigned long)v166 >> 0x28,0);
                    v57 = (unsigned long)v166 >> 8;
                    v49 = (unsigned char)v166;
                    v205 = (unsigned long)v167 >> 0x38;
                    v204 = SUB82((unsigned long)v167 >> 0x28,0);
                    v203 = (unsigned long)v167 >> 8;
                    v202 = (unsigned char)v167;
                    v208 = (undefined3)(v92 >> 0x28);
                    v207 = v92 >> 8;
                    v206 = v92;
                    v40 = v43[0];
                    v199 = v43[1];
                    while( true ) {
                      v92 = CONCAT44(v199,v40);
                      v100 = (unsigned long)v49 ^ (v92 * 0x517cc1b727220a95 >> 0x3b | v92 * 0x2f9836e4e44152a0);
                      if (v49 != 1) { // branch-flip
                        v100 = (v100 * 0x517cc1b727220a95 >> 0x3b | v100 * 0x2f9836e4e44152a0) ^ 0x14;
                        v100 = CONCAT17(v202,CONCAT16(v201,CONCAT24(v200,v57))) ^ (v100 * 0x517cc1b727220a95 >> 0x3b | v100 * 0x2f9836e4e44152a0);
                        v102 = CONCAT17(v206,CONCAT16(v205,CONCAT24(v204,v203))) ^ (v100 * 0x517cc1b727220a95 >> 0x3b | v100 * 0x2f9836e4e44152a0);
                        v100 = v207;
                      }
                      else {
                        v102 = CONCAT17(v202,CONCAT16(v201,CONCAT24(v200,v57))) ^ (v100 * 0x517cc1b727220a95 >> 0x3b | v100 * 0x2f9836e4e44152a0);
                        v100 = CONCAT17(v206,CONCAT16(v205,CONCAT24(v204,v203)));
                      }
                      v100 = (v100 ^ (v102 * 0x517cc1b727220a95 >> 0x3b | v102 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                      v88 = v100 >> 0x39;
                      if (v49 & 1) { // branch-flip
                        v67 = 0;
                        v100 &= (unsigned long)v134;
                        v5 = &((unsigned char *)*v46)[v100];
                        v106 = *v5;
                        v107 = v5[1];
                        v108 = v5[2];
                        v109 = v5[3];
                        v110 = v5[4];
                        v111 = v5[5];
                        v112 = v5[6];
                        v113 = v5[7];
                        v102 = CONCAT17(-(v113 == v88),CONCAT16(-(v112 == v88),CONCAT15(-(v111 == v88),CONCAT14(-(v110 == v88),CONCAT13(-(v109 == v88),CONCAT12(-(v108 == v88),CONCAT11(-(v107 == v88),-(v106 == v88)))))))) & 0x8080808080808080;
label_106290748:
                        if (!v102) {
                          if (NEON_umaxv(CONCAT17(-(v113 == 0xff),CONCAT16(-(v112 == 0xff),CONCAT15(-(v111 == 0xff),CONCAT14(-(v110 == 0xff),CONCAT13(-(v109 == 0xff),CONCAT12(-(v108 == 0xff),CONCAT11(-(v107 == 0xff),-(v106 == 0xff)))))))),1) & 1) goto label_106290a60;
                          v67 += 8;
                          v100 = v100 + v67 & (unsigned long)v134;
                          v5 = &((unsigned char *)*v46)[v100];
                          v106 = *v5;
                          v107 = v5[1];
                          v108 = v5[2];
                          v109 = v5[3];
                          v110 = v5[4];
                          v111 = v5[5];
                          v112 = v5[6];
                          v113 = v5[7];
                          v102 = CONCAT17(-(v113 == v88),CONCAT16(-(v112 == v88),CONCAT15(-(v111 == v88),CONCAT14(-(v110 == v88),CONCAT13(-(v109 == v88),CONCAT12(-(v108 == v88),CONCAT11(-(v107 == v88),-(v106 == v88)))))))) & 0x8080808080808080;
                          goto label_106290748;
                        }
                        v69 = (v102 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v102 >> 7 & 0xff00ff00ff00ff) << 8;
                        v69 = (v69 & 0xffff0000ffff0000) >> 0x10 | (v69 & 0xffff0000ffff) << 0x10;
                        v68 = &v46[(v100 + ((unsigned long)LZCOUNT(v69 >> 0x20 | v69 << 0x20) >> 3) & (unsigned long)v134) * -4];
                        if (((v92 != *(unsigned long *)v68[-4]) || (!((char *)v68[-4])[8])) || (!(CONCAT17(v206,CONCAT16(v205,CONCAT24(v204,v203))) == *(long *)((long)v68[-3] + 1) && CONCAT17(v202,CONCAT16(v201,CONCAT24(v200,v57))) == *(long *)((long)v68[-4] + 9)))) {
                          v102 = v102 - 1 & v102;
                          goto label_106290748;
                        }
                      }
                      else {
                        v67 = 0;
                        v100 &= (unsigned long)v134;
                        v5 = &((unsigned char *)*v46)[v100];
                        v106 = *v5;
                        v107 = v5[1];
                        v108 = v5[2];
                        v109 = v5[3];
                        v110 = v5[4];
                        v111 = v5[5];
                        v112 = v5[6];
                        v113 = v5[7];
                        v102 = CONCAT17(-(v113 == v88),CONCAT16(-(v112 == v88),CONCAT15(-(v111 == v88),CONCAT14(-(v110 == v88),CONCAT13(-(v109 == v88),CONCAT12(-(v108 == v88),CONCAT11(-(v107 == v88),-(v106 == v88)))))))) & 0x8080808080808080;
label_1062907e4:
                        if (!v102) {
                          if (NEON_umaxv(CONCAT17(-(v113 == 0xff),CONCAT16(-(v112 == 0xff),CONCAT15(-(v111 == 0xff),CONCAT14(-(v110 == 0xff),CONCAT13(-(v109 == 0xff),CONCAT12(-(v108 == 0xff),CONCAT11(-(v107 == 0xff),-(v106 == 0xff)))))))),1) & 1) goto label_106290a60;
                          v67 += 8;
                          v100 = v100 + v67 & (unsigned long)v134;
                          v5 = &((unsigned char *)*v46)[v100];
                          v106 = *v5;
                          v107 = v5[1];
                          v108 = v5[2];
                          v109 = v5[3];
                          v110 = v5[4];
                          v111 = v5[5];
                          v112 = v5[6];
                          v113 = v5[7];
                          v102 = CONCAT17(-(v113 == v88),CONCAT16(-(v112 == v88),CONCAT15(-(v111 == v88),CONCAT14(-(v110 == v88),CONCAT13(-(v109 == v88),CONCAT12(-(v108 == v88),CONCAT11(-(v107 == v88),-(v106 == v88)))))))) & 0x8080808080808080;
                          goto label_1062907e4;
                        }
                        v69 = (v102 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v102 >> 7 & 0xff00ff00ff00ff) << 8;
                        v69 = (v69 & 0xffff0000ffff0000) >> 0x10 | (v69 & 0xffff0000ffff) << 0x10;
                        v68 = &v46[(v100 + ((unsigned long)LZCOUNT(v69 >> 0x20 | v69 << 0x20) >> 3) & (unsigned long)v134) * -4];
                        if (((v92 != *(unsigned long *)v68[-4]) || (((unsigned char *)v68[-4])[8] & 1)) || (!((CONCAT17(v202,CONCAT16(v201,CONCAT24(v200,v57))) == *(long *)((long)v68[-4] + 9) && CONCAT17(v206,CONCAT16(v205,CONCAT24(v204,v203))) == *(long *)((long)v68[-3] + 1)) && v207 == *(unsigned int *)((long)v68[-3] + 9)))) {
                          v102 = v102 - 1 & v102;
                          goto label_1062907e4;
                        }
                      }
                      if (*(unsigned long *)v68[-1]) {
                        v70 = ((char (**)[16])v68[-2])[1];
                        v79 = &v70[*(unsigned long *)v68[-1] * 2];
                        do {
                          while( true ) {
                            v99 = v194;
                            v52 = (undefined7)((unsigned long)*(unsigned long *)*v70 >> 8);
                            v187 = (unsigned char)*(unsigned long *)*v70;
                            v86 = v187;
                            v189 = (unsigned long)*(unsigned long *)&(*v70)[8] >> 8;
                            v188 = (unsigned char)*(unsigned long *)&(*v70)[8];
                            v191 = (unsigned long)*(unsigned long *)&(*v70)[0xd] >> 0x20;
                            v190 = (unsigned int)*(unsigned long *)&(*v70)[0xd];
                            v101 = *(char (**)[16])&v70[1][8];
                            if (v95) break;
                            v103 = NULL;
label_106290920:
                            v155 = SUB165(*v70,8);
                            v47 = SUB168(*v70,0);
                            v157 = (undefined5)((unsigned long)*(unsigned long *)&(*v70)[0xd] >> 0x18);
                            v156 = (undefined3)*(unsigned long *)&(*v70)[0xd];
                            if (v95 == v51) {
                              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v51);
                              v99 = v194;
                            }
                            v99 = &v99[(long)v103 * 2];
                            if (v103 <= v95 && (long)v95 - (long)v103)
                              memmove(&v99[2],v99,((long)v95 - (long)v103) * 0x20);
                            *(unsigned long ********)*v99 = v47;
                            ((unsigned long *)*v99)[1] = CONCAT35(v156,v155);
                            *(unsigned long *)v99[1] = CONCAT35(v158,v157);
                            ((char (**)[16])v99[1])[1] = v101;
                            v95 = (char (*)[16])((long)*v95 + 1);
                            v70 = &v70[2];
                            v195 = v95;
                            if (v70 == v79) goto label_106290a34;
                          }
                          if (v95 != (char (*)[16])0x1) { // branch-flip
                            v103 = NULL;
                            v104 = v95;
                            do {
                              v3 = (char (*)[16])((long)*v103 + ((unsigned long)v104 >> 1));
                              v81 = v99[(long)v3 * 2][0];
                              v80 = v81 - v86;
                              if (!v80) {
                                v92 = 0x10;
                                if (!v81)
                                  v92 = 0x14;
                                v66 = memcmp((void *)((long)v99[(long)v3 * 2] + 1),&v52,v92);
                                v80 = 0 < v66;
                                if (v66 <= -1)
                                  v80 = '\xff';
                              }
                              if (v80 != '\x01')
                                v103 = v3;
                              v104 = (char (*)[16])((long)v104 - ((unsigned long)v104 >> 1));
                            } while ((char (*)[16])0x2 <= v104);
                          }
                          else {
                            v103 = NULL;
                          }
                          v104 = &v99[(long)v103 * 2];
                          v80 = (*v104)[0] - v86;
                          if (!v80) {
                            v92 = 0x10;
                            if (!(*v104)[0])
                              v92 = 0x14;
                            v66 = memcmp((void *)((long)*v104 + 1),&v52,v92);
                            v80 = 0 < v66;
                            if (v66 <= -1)
                              v80 = '\xff';
                          }
                          if (v80) {
                            if (v80 == '\xff')
                              v103 = (char (*)[16])((long)*v103 + 1);
                            goto label_106290920;
                          }
                          v99 = v101;
                          if (v101 <= ((char (**)[16])v104[1])[1])
                            v99 = ((char (**)[16])v104[1])[1];
                          ((char (**)[16])v104[1])[1] = v99;
                          v70 = &v70[2];
                        } while (v70 != v79);
label_106290a34:
                        v86 = v196;
                      }
                      v86 |= ((unsigned char *)v68[-1])[8];
                      v196 = v86;
label_106290a60:
                      do {
                        v1 = &v84[4];
                        if (v1 == v6) goto label_106290aac;
                        v166 = (char (*)[16])v84[5];
                        v167 = (char (*)[16])v84[6];
                        v92 = v84[7];
                        v170 = (unsigned short)(v92 >> 0x30);
                        v169 = (unsigned short)(v92 >> 0x20);
                        v168 = (unsigned int)v92;
                        v43[1] = (unsigned int)(*v1 >> 0x20);
                        v43[0] = (unsigned int)*v1;
                        v201 = (unsigned long)v166 >> 0x38;
                        v200 = SUB82((unsigned long)v166 >> 0x28,0);
                        v57 = (unsigned long)v166 >> 8;
                        v49 = (unsigned char)v166;
                        v205 = (unsigned long)v167 >> 0x38;
                        v204 = SUB82((unsigned long)v167 >> 0x28,0);
                        v203 = (unsigned long)v167 >> 8;
                        v202 = (unsigned char)v167;
                        v208 = (undefined3)(v92 >> 0x28);
                        v207 = v92 >> 8;
                        v206 = v92;
                        v84 = v1;
                        v40 = v43[0];
                        v199 = v43[1];
                      } while (!v136);
                    }
                  }
                  v92 = (long)v68 * 0x20 - 0x20;
                  if (0x60 <= v92) {
                    v92 = (v92 >> 5) + 1;
                    v84 = &v84[(v92 & 0xffffffffffffffc) * 4];
                    v100 = v92 & 0xffffffffffffffc;
                    do {
                      v100 -= 4;
                    } while (v100);
                    if (v92 == (v92 & 0xffffffffffffffc)) goto label_106290aac;
                  }
                  do {
                    v84 = &v84[4];
                  } while (v84 != v6);
                }
label_106290aac:
                v95 = v194;
                v92 = v89[1];
                v52 = (undefined7)(v92 >> 8);
                v187 = v92;
                v189 = v89[2] >> 8;
                v188 = v89[2];
                v191 = (unsigned long)*(unsigned long *)((long)v89 + 0x15) >> 0x20;
                v190 = (unsigned int)*(unsigned long *)((long)v89 + 0x15);
                if (v139) {
                  if (v92 & 1) { // branch-flip
                    v102 = CONCAT17(v188,v52) ^ 0x2f9836e4e44152aa;
                    v100 = CONCAT44(v190,v189);
                  }
                  else {
                    v100 = CONCAT17(v188,v52) ^ 0xb7e449e1d51a748b;
                    v102 = CONCAT44(v190,v189) ^ (v100 * 0x517cc1b727220a95 >> 0x3b | v100 * 0x2f9836e4e44152a0);
                    v100 = v191;
                  }
                  v100 = (v100 ^ (v102 * 0x517cc1b727220a95 >> 0x3b | v102 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                  v86 = v100 >> 0x39;
                  if (v92 & 1) { // branch-flip
                    v67 = 0;
                    v100 &= (unsigned long)v137;
                    v5 = &((unsigned char *)*v54)[v100];
                    v88 = *v5;
                    v106 = v5[1];
                    v107 = v5[2];
                    v108 = v5[3];
                    v109 = v5[4];
                    v110 = v5[5];
                    v111 = v5[6];
                    v112 = v5[7];
                    v92 = CONCAT17(-(v112 == v86),CONCAT16(-(v111 == v86),CONCAT15(-(v110 == v86),CONCAT14(-(v109 == v86),CONCAT13(-(v108 == v86),CONCAT12(-(v107 == v86),CONCAT11(-(v106 == v86),-(v88 == v86)))))))) & 0x8080808080808080;
label_106290b68:
                    if (!v92) {
                      if (NEON_umaxv(CONCAT17(-(v112 == 0xff),CONCAT16(-(v111 == 0xff),CONCAT15(-(v110 == 0xff),CONCAT14(-(v109 == 0xff),CONCAT13(-(v108 == 0xff),CONCAT12(-(v107 == 0xff),CONCAT11(-(v106 == 0xff),-(v88 == 0xff)))))))),1) & 1) goto label_106290dc4;
                      v67 += 8;
                      v100 = v100 + v67 & (unsigned long)v137;
                      v5 = &((unsigned char *)*v54)[v100];
                      v88 = *v5;
                      v106 = v5[1];
                      v107 = v5[2];
                      v108 = v5[3];
                      v109 = v5[4];
                      v110 = v5[5];
                      v111 = v5[6];
                      v112 = v5[7];
                      v92 = CONCAT17(-(v112 == v86),CONCAT16(-(v111 == v86),CONCAT15(-(v110 == v86),CONCAT14(-(v109 == v86),CONCAT13(-(v108 == v86),CONCAT12(-(v107 == v86),CONCAT11(-(v106 == v86),-(v88 == v86)))))))) & 0x8080808080808080;
                      goto label_106290b68;
                    }
                    v102 = (v92 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v92 >> 7 & 0xff00ff00ff00ff) << 8;
                    v102 = (v102 & 0xffff0000ffff0000) >> 0x10 | (v102 & 0xffff0000ffff) << 0x10;
                    v102 = v100 + ((unsigned long)LZCOUNT(v102 >> 0x20 | v102 << 0x20) >> 3) & (unsigned long)v137;
                    if ((!v54[v102 * -2 + -2][0]) || (!(CONCAT44(v190,v189) == *(long *)((long)v54[v102 * -2 + -2] + 9) && CONCAT17(v188,v52) == *(long *)((long)v54[v102 * -2 + -2] + 1)))) {
                      v92 = v92 - 1 & v92;
                      goto label_106290b68;
                    }
                  }
                  else {
                    v67 = 0;
                    v100 &= (unsigned long)v137;
                    v5 = &((unsigned char *)*v54)[v100];
                    v88 = *v5;
                    v106 = v5[1];
                    v107 = v5[2];
                    v108 = v5[3];
                    v109 = v5[4];
                    v110 = v5[5];
                    v111 = v5[6];
                    v112 = v5[7];
                    v92 = CONCAT17(-(v112 == v86),CONCAT16(-(v111 == v86),CONCAT15(-(v110 == v86),CONCAT14(-(v109 == v86),CONCAT13(-(v108 == v86),CONCAT12(-(v107 == v86),CONCAT11(-(v106 == v86),-(v88 == v86)))))))) & 0x8080808080808080;
label_106290bf8:
                    if (!v92) {
                      if (NEON_umaxv(CONCAT17(-(v112 == 0xff),CONCAT16(-(v111 == 0xff),CONCAT15(-(v110 == 0xff),CONCAT14(-(v109 == 0xff),CONCAT13(-(v108 == 0xff),CONCAT12(-(v107 == 0xff),CONCAT11(-(v106 == 0xff),-(v88 == 0xff)))))))),1) & 1) goto label_106290dc4;
                      v67 += 8;
                      v100 = v100 + v67 & (unsigned long)v137;
                      v5 = &((unsigned char *)*v54)[v100];
                      v88 = *v5;
                      v106 = v5[1];
                      v107 = v5[2];
                      v108 = v5[3];
                      v109 = v5[4];
                      v110 = v5[5];
                      v111 = v5[6];
                      v112 = v5[7];
                      v92 = CONCAT17(-(v112 == v86),CONCAT16(-(v111 == v86),CONCAT15(-(v110 == v86),CONCAT14(-(v109 == v86),CONCAT13(-(v108 == v86),CONCAT12(-(v107 == v86),CONCAT11(-(v106 == v86),-(v88 == v86)))))))) & 0x8080808080808080;
                      goto label_106290bf8;
                    }
                    v102 = (v92 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v92 >> 7 & 0xff00ff00ff00ff) << 8;
                    v102 = (v102 & 0xffff0000ffff0000) >> 0x10 | (v102 & 0xffff0000ffff) << 0x10;
                    v102 = v100 + ((unsigned long)LZCOUNT(v102 >> 0x20 | v102 << 0x20) >> 3) & (unsigned long)v137;
                    if ((v54[v102 * -2 + -2][0] & 1) || (!((CONCAT17(v188,v52) == *(long *)((long)v54[v102 * -2 + -2] + 1) && CONCAT44(v190,v189) == *(long *)((long)v54[v102 * -2 + -2] + 9)) && v191 == *(unsigned int *)((long)v54[v102 * -2 + -1] + 1)))) {
                      v92 = v92 - 1 & v92;
                      goto label_106290bf8;
                    }
                  }
                  v92 = ((unsigned long *)v54[v102 * -2 + -1])[1];
                  v100 = v89[1];
                  v199 = SUB84(v100 >> 0x20,0);
                  v40 = v100;
                  v57 = v89[2] >> 8;
                  v49 = v89[2];
                  v74 = *(unsigned long *)((long)v89 + 0x15);
                  v203 = (unsigned long)v74 >> 0x20;
                  v202 = (unsigned long)v74 >> 0x18;
                  v201 = (unsigned long)v74 >> 0x10;
                  v200 = SUB82(v74,0);
                  if (v195) {
                    *(char *)&v40 = (char)v100;
                    v80 = v40;
                    if (v195 != (char (*)[16])0x1) { // branch-flip
                      v68 = NULL;
                      v70 = v195;
                      do {
                        v101 = (char (*)[16])((long)*v68 + ((unsigned long)v70 >> 1));
                        v4 = v95[(long)v101 * 2][0];
                        v81 = v4 - v80;
                        if (!v81) {
                          v100 = 0x10;
                          if (!v4)
                            v100 = 0x14;
                          v66 = memcmp((void *)((long)v95[(long)v101 * 2] + 1),(void *)((long)&v40 + 1),v100);
                          v81 = 0 < v66;
                          if (v66 <= -1)
                            v81 = '\xff';
                        }
                        if (v81 != '\x01')
                          v68 = v101;
                        v70 = (char (*)[16])((long)v70 - ((unsigned long)v70 >> 1));
                      } while ((char (*)[16])0x2 <= v70);
                    }
                    else {
                      v68 = NULL;
                    }
                    v95 = &v95[(long)v68 * 2];
                    v81 = (*v95)[0];
                    if (v81 != v80) { // branch-flip
                      if (v81 == v80) {
label_106290d94:
                        if (((unsigned long *)v95[1])[1] >= v92) goto label_106290dc4;
                      }
                    }
                    else {
                      v100 = 0x10;
                      if (!v81)
                        v100 = 0x14;
                      v66 = memcmp((void *)((long)*v95 + 1),(void *)((long)&v40 + 1),v100);
                      v80 = 0 < v66;
                      if (v66 <= -1)
                        v80 = '\xff';
                      if (!v80) goto label_106290d94;
                    }
                  }
                  *(unsigned __int128 *)v27 = *(char (*)[16])&v89[1];
                  v57 = SUB164(*(unsigned __int128 *)v27,9);
                  v49 = SUB161(*(unsigned __int128 *)v27,8);
                  v199 = SUB164(*(unsigned __int128 *)v27,4);
                  v40 = SUB164(*(unsigned __int128 *)v27,0);
                  v74 = *(unsigned long *)((long)v89 + 0x15);
                  v203 = (unsigned long)v74 >> 0x20;
                  v202 = (unsigned long)v74 >> 0x18;
                  v201 = (unsigned long)v74 >> 0x10;
                  v200 = SUB82(v74,0);
                  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v53,&v40);
                }
label_106290dc4:
                v95 = v195;
                a0 = v194;
                a2 = (char (*)[16])*v89;
                if (v195) { // branch-flip
                  v86 = *(unsigned char *)&v89[1];
                  if (v195 != (char (*)[16])0x1) { // branch-flip
                    v101 = NULL;
                    v68 = v195;
                    do {
                      v70 = (char (*)[16])((long)*v101 + ((unsigned long)v68 >> 1));
                      v88 = a0[(long)v70 * 2][0];
                      v72 = (unsigned int)v88 - (unsigned int)v86;
                      if (!v72) {
                        v92 = 0x10;
                        if (!v88)
                          v92 = 0x14;
                        v66 = memcmp((void *)((long)a0[(long)v70 * 2] + 1),(void *)((long)v89 + 9),v92);
                        v72 = 0 < v66;
                        if (v66 <= -1)
                          v72 = 0xffffffff;
                      }
                      if ((v72 & 0xff) != 1)
                        v101 = v70;
                      v68 = (char (*)[16])((long)v68 - ((unsigned long)v68 >> 1));
                    } while ((char (*)[16])0x2 <= v68);
                  }
                  else {
                    v101 = NULL;
                  }
                  v91 = &a0[(long)v101 * 2];
                  v72 = (unsigned int)(unsigned char)(*v91)[0] - (unsigned int)v86;
                  if (!v72) {
                    v92 = 0x10;
                    if (!(*v91)[0])
                      v92 = 0x14;
                    v66 = memcmp((void *)((long)*v91 + 1),(void *)((long)v89 + 9),v92);
                    v72 = 0 < v66;
                    if (v66 <= -1)
                      v72 = 0xffffffff;
                  }
                  if (v72 & 0xff) {
                    v91 = v101;
                    if (!((v72 ^ 0xffffffff) & 0xff))
                      v91 = (char (*)[16])((long)*v101 + 1);
                    *(unsigned __int128 *)v27 = *(char (*)[16])&v89[1];
                    v57 = SUB164(*(unsigned __int128 *)v27,9);
                    v49 = SUB161(*(unsigned __int128 *)v27,8);
                    v199 = SUB164(*(unsigned __int128 *)v27,4);
                    v40 = SUB164(*(unsigned __int128 *)v27,0);
                    v74 = *(unsigned long *)((long)v89 + 0x15);
                    v203 = (unsigned long)v74 >> 0x20;
                    v202 = (unsigned long)v74 >> 0x18;
                    v201 = (unsigned long)v74 >> 0x10;
                    v200 = SUB82(v74,0);
                    if (v95 == v51) goto label_106290e2c;
                    goto label_106290e38;
                  }
                  v68 = a2;
                  if (a2 <= ((char (**)[16])v91[1])[1])
                    v68 = ((char (**)[16])v91[1])[1];
                  ((char (**)[16])v91[1])[1] = v68;
                }
                else {
                  v91 = NULL;
                  *(unsigned __int128 *)v27 = *(char (*)[16])&v89[1];
                  v57 = SUB164(*(unsigned __int128 *)v27,9);
                  v49 = SUB161(*(unsigned __int128 *)v27,8);
                  v199 = SUB164(*(unsigned __int128 *)v27,4);
                  v40 = SUB164(*(unsigned __int128 *)v27,0);
                  v74 = *(unsigned long *)((long)v89 + 0x15);
                  v203 = (unsigned long)v74 >> 0x20;
                  v202 = (unsigned long)v74 >> 0x18;
                  v201 = (unsigned long)v74 >> 0x10;
                  v200 = SUB82(v74,0);
                  if (!v51) {
label_106290e2c:
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v51);
                    a0 = v194;
                  }
label_106290e38:
                  a0 = &a0[(long)v91 * 2];
                  if (v91 <= v95 && (long)v95 - (long)v91)
                    memmove(&a0[2],a0,((long)v95 - (long)v91) * 0x20);
                  *(unsigned long *)*a0 = CONCAT44(v199,v40);
                  ((unsigned long *)*a0)[1] = CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                  *(unsigned long *)a0[1] = CONCAT17(v205,CONCAT25(v204,CONCAT41(v203,v202)));
                  ((char (**)[16])a0[1])[1] = a2;
                  v195 = (char (*)[16])((long)*v95 + 1);
                }
                *(unsigned __int128 *)v27 = *(char (*)[16])&v89[1];
                v57 = SUB164(*(unsigned __int128 *)v27,9);
                v49 = SUB161(*(unsigned __int128 *)v27,8);
                v199 = SUB164(*(unsigned __int128 *)v27,4);
                v40 = SUB164(*(unsigned __int128 *)v27,0);
                v74 = *(unsigned long *)((long)v89 + 0x15);
                v203 = (unsigned long)v74 >> 0x20;
                v202 = (unsigned long)v74 >> 0x18;
                v201 = (unsigned long)v74 >> 0x10;
                v200 = SUB82(v74,0);
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v54,&v40,a2);
                v166 = (char (*)[16])v89[1];
                v43[1] = (unsigned int)(*v89 >> 0x20);
                v43[0] = (unsigned int)*v89;
                v167 = (char (*)[16])v89[2];
                v92 = v89[3];
                v170 = (unsigned short)(v92 >> 0x30);
                v169 = (unsigned short)(v92 >> 0x20);
                v168 = (unsigned int)v92;
                v201 = (unsigned long)v194 >> 0x38;
                v200 = SUB82((unsigned long)v194 >> 0x28,0);
                v57 = (unsigned long)v194 >> 8;
                v49 = (unsigned char)v194;
                v199 = SUB84((unsigned long)v51 >> 0x20,0);
                v40 = (unsigned int)v51;
                v208 = (undefined3)((undefined7)v197 >> 0x20);
                v207 = (unsigned int)v197;
                v206 = v196;
                v205 = (unsigned long)v195 >> 0x38;
                v204 = SUB82((unsigned long)v195 >> 0x28,0);
                v203 = (unsigned long)v195 >> 8;
                v202 = (unsigned char)v195;
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtNtBP_3dag19StagedDeltaCoverageINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v47,&v46,v43,&v40);
                if ((v47 != (unsigned long *******)0xffffffffffffffff) && (v47))
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v156,v155),(long)v47 << 5,8);
                __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(v94,*v89);
                v98 = a2;
                if (!*(unsigned long *)v94[9]) goto label_1062926ec;
                v67 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(unsigned long *)v94[9] + 0x10,v50);
                if ((!v67) || (*(long *)(v67 + 0x30) == -1)) {
                  v199 = SUB84((unsigned long)v50 >> 0x20,0);
                  v40 = (unsigned int)v50;
                  v201 = 0;
                  v200 = 0;
                  v57 = 0x1062b66;
                  v49 = 0xe8;
                  v70 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943aad5,&v40);
                  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(&v56);
                  goto label_1062923e4;
                }
                v91 = *(char (**)[16])(v67 + 0x68);
                a0 = *(char (**)[16])*(char (*)[16])(v67 + 0x60);
                if (*(char (**)[16])(v67 + 0x80) <= (char (*)[16])0x1) {
                  v91 = *(char (**)[16])(v67 + 0x80);
                  a0 = (char (*)[16])(v67 + 0x60);
                }
                v98 = (char (*)[16])((long)v91 << 5);
                if (2 <= v91) { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v68 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v98,8);
                  if (!v68) {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v98);
                    a1 = v94;
                    goto label_1062929c0;
                  }
                  memcpy(v68,a0,(unsigned long)v98);
                  v75 = (char (**)[16])&v49;
                  v101 = v68;
                  v48 = v91;
                }
                else {
                  memcpy(&v40,a0,(unsigned long)v98);
                  v75 = &v48;
                  v101 = (char (*)[16])CONCAT44(v199,v40);
                }
                *v75 = v91;
                v194 = (char (*)[16])CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                v30[8] = v202;
                *(unsigned long *)v30 = (unsigned long)v194;
                *(unsigned int *)&v30[9] = v203;
                *(unsigned short *)&v30[0xd] = v204;
                v30[0xf] = v205;
                v195 = SUB168(*(unsigned __int128 *)v30,8);
                v198 = v48;
                v197 = (undefined7)(CONCAT35(v208,CONCAT41(v207,v206)) >> 8);
                v196 = v206;
                v51 = v101;
                v91 = (char (*)[16])0x517cc1b727220a95;
                if (!(__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&v55,v89) & 1)) {
                  v95 = v194;
                  v68 = v51;
                  if (v198 <= (char (*)[16])0x1) {
                    v95 = v198;
                    v68 = (char (*)[16])&v51;
                  }
                  v166 = &v68[(long)v95 * 2];
                  v43[1] = (unsigned int)((unsigned long)v68 >> 0x20);
                  v43[0] = (unsigned int)v68;
                  v167 = (char (**)[16])&v46;
                  v170 = (unsigned short)((unsigned long)v89 >> 0x30);
                  v169 = (unsigned short)((unsigned long)v89 >> 0x20);
                  v168 = SUB84(v89,0);
                  *(unsigned long *)v62 = (unsigned long)v94;
                  v48 = NULL;
                  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1G_8adapters6filter6FilterINtNtB2I_6copied6CopiedINtNtNtB1I_5slice4iter4IterBJ_EENCINvMsj_NtBL_3dagNtB4d_10HistoryDag20insert_headers_innerNCNvB49_18insert_on_timelines_0Es9_0EEBN_(&v40,v43);
                  v160 = v48;
                  v47 = (unsigned long *******)CONCAT44(v199,v40);
                  v16[8] = v49;
                  *(unsigned long *)v16 = (unsigned long)v47;
                  *(unsigned int *)&v16[9] = v57;
                  *(unsigned short *)&v16[0xd] = v200;
                  v16[0xf] = v201;
                  v157 = CONCAT41(v203,v202);
                  v74 = CONCAT17(v205,CONCAT25(v204,v157));
                  v21[8] = v206;
                  *(unsigned long *)v21 = v74;
                  *(unsigned int *)&v21[9] = v207;
                  memcpy(&v21[0xd],&v208,3);
                  v156 = SUB163(*(unsigned __int128 *)v16,0xd);
                  v155 = CONCAT41(v57,v49);
                  v159 = SUB168(*(unsigned __int128 *)v21,8);
                  v158 = (undefined3)((unsigned long)v74 >> 0x28);
                  v95 = (char (*)[16])CONCAT35(v156,v155);
                  v77 = v47;
                  if (v48 <= (char (*)[16])0x1) {
                    v95 = v48;
                    v77 = (unsigned long *******)&v47;
                  }
                  if ((char (*)[16])0x2 <= v95) {
                    if (0x15 <= v95) // branch-flip
                      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBZ_NtNtB8_3cmp10PartialOrd2ltINtNtCshxvaOLs88l5_5alloc3vec3VecBZ_EEB13_(v77,v95,v39);
                    else {
                      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v77,v95,1,v39);
                    }
                  }
                  __RINvMsd_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_E8dedup_byNCNvB2_5dedup0EBN_(&v47);
                  v166 = (char (*)[16])CONCAT35(v156,v155);
                  v167 = (char (*)[16])CONCAT35(v158,v157);
                  v43[1] = (unsigned int)((unsigned long)v47 >> 0x20);
                  v43[0] = (unsigned int)v47;
                  v170 = (unsigned short)((unsigned long)v159 >> 0x30);
                  v169 = (unsigned short)((unsigned long)v159 >> 0x20);
                  v168 = (unsigned int)v159;
                  *(unsigned long *)v62 = (unsigned long)v160;
                  v92 = v89[1];
                  v199 = SUB84(*v89 >> 0x20,0);
                  v40 = SUB84(*v89,0);
                  v201 = v92 >> 0x38;
                  v200 = SUB82(v92 >> 0x28,0);
                  v57 = v92 >> 8;
                  v49 = v92;
                  *(unsigned __int128 *)v27 = *(char (*)[16])&v89[2];
                  v208 = SUB163(*(unsigned __int128 *)v27,0xd);
                  v207 = SUB164(*(unsigned __int128 *)v27,9);
                  v206 = SUB161(*(unsigned __int128 *)v27,8);
                  v205 = SUB161(*(unsigned __int128 *)v27,7);
                  v204 = SUB162(*(unsigned __int128 *)v27,5);
                  v203 = SUB164(*(unsigned __int128 *)v27,1);
                  v202 = SUB161(*(unsigned __int128 *)v27,0);
                  __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion7observe(v43,&v40,&v89[4]);
                  if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&v56,v50) & 1) { // branch-flip
label_106291170:
                    v65 = 0;
                  }
                  else {
                    v92 = v89[5];
                    v84 = (unsigned long *)v89[4];
                    if (v89[8] <= 1) {
                      v92 = v89[8];
                      v84 = &v89[4];
                    }
                    a0 = v194;
                    v98 = v51;
                    if (v198 <= (char (*)[16])0x1) {
                      a0 = v198;
                      v98 = (char (*)[16])&v51;
                    }
                    if (a0) { // branch-flip
                      v6 = &v84[v92 * 4];
                      do {
                        v65 = v84 == v6;
                        if (v65) break;
                        v102 = *v84;
                        v69 = v84[1];
                        v92 = v84[2];
                        v100 = v84[3];
                        v199 = SUB84(v102 >> 0x20,0);
                        v40 = SUB84(v102,0);
                        v201 = v69 >> 0x38;
                        v200 = SUB82(v69 >> 0x28,0);
                        v57 = v69 >> 8;
                        v49 = v69;
                        v86 = v49;
                        v205 = v92 >> 0x38;
                        v204 = (unsigned short)(v92 >> 0x28);
                        v203 = v92 >> 8;
                        v202 = v92;
                        v208 = (undefined3)(v100 >> 0x28);
                        v207 = (unsigned int)(v100 >> 8);
                        v206 = v100;
                        if (a0 != (char (*)[16])0x1) { // branch-flip
                          v95 = NULL;
                          v91 = (char (*)[16])(v69 & 0xff);
                          v68 = a0;
                          do {
                            v101 = (char (*)[16])((long)*v95 + ((unsigned long)v68 >> 1));
                            v70 = &v98[(long)v101 * 2];
                            v92 = *(unsigned long *)*v70;
                            v72 = v102 < v92;
                            if (v92 < v102)
                              v72 = 0xffffffff;
                            if (v92 == v102) {
                              v72 = (unsigned int)((unsigned char *)*v70)[8] - (unsigned int)v86;
                              if (!v72) {
                                v92 = 0x10;
                                if (!((unsigned char *)*v70)[8])
                                  v92 = 0x14;
                                v66 = memcmp((void *)((long)*v70 + 9),&v57,v92);
                                v72 = 0 < v66;
                                if (v66 <= -1)
                                  v72 = 0xffffffff;
                              }
                            }
                            if ((v72 & 0xff) != 1)
                              v95 = v101;
                            v68 = (char (*)[16])((long)v68 - ((unsigned long)v68 >> 1));
                          } while ((char (*)[16])0x2 <= v68);
                        }
                        else {
                          v95 = NULL;
                        }
                        v95 = &v98[(long)v95 * 2];
                        if ((*(unsigned long *)*v95 != v102) || (((unsigned char *)*v95)[8] != v49)) goto label_106291170;
                        v84 = &v84[4];
                        v92 = 0x10;
                        if (!((unsigned char *)*v95)[8])
                          v92 = 0x14;
                      } while (!memcmp((void *)((long)*v95 + 9),&v57,v92));
                    }
                    else {
                      if (v92) goto label_106291170;
                      v65 = 1;
                    }
                  }
                  v201 = SUB161(*(unsigned __int128 *)v50,0xf);
                  v200 = SUB162(*(unsigned __int128 *)v50,0xd);
                  v57 = SUB164(*(unsigned __int128 *)v50,9);
                  v49 = SUB161(*(unsigned __int128 *)v50,8);
                  v199 = SUB164(*(unsigned __int128 *)v50,4);
                  v40 = SUB164(*(unsigned __int128 *)v50,0);
                  v208 = SUB163(*(unsigned __int128 *)v118,0xd);
                  v207 = SUB164(*(unsigned __int128 *)v118,9);
                  v206 = SUB161(*(unsigned __int128 *)v118,8);
                  v205 = SUB161(*(unsigned __int128 *)v118,7);
                  v204 = SUB162(*(unsigned __int128 *)v118,5);
                  v203 = SUB164(*(unsigned __int128 *)v118,1);
                  v202 = SUB161(*(unsigned __int128 *)v118,0);
                  a2 = (char (*)[16])__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22timeline_ancestors_mut(v94,&v40);
                  if (!a2) goto label_106292704;
                  v91 = v166;
                  v101 = (char (*)[16])CONCAT44(v43[1],v43[0]);
                  if ((unsigned long)*(unsigned long *)v62 <= (char (*)[16])0x1) {
                    v91 = (char (*)[16])*(unsigned long *)v62;
                    v101 = (char (*)[16])v43;
                  }
                  a0 = (char (*)[16])((long)v91 << 5);
                  if (2 <= v91) { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v71 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,8);
                    a1 = v94;
                    if (!v71) goto label_10628fef4;
                    memcpy(v71,v101,(unsigned long)a0);
                    v48 = v91;
                    v199 = SUB84((unsigned long)v71 >> 0x20,0);
                    v40 = (unsigned int)v71;
                    v92 = *(unsigned long *)a2[5];
                  }
                  else {
                    memcpy(&v40,v101,(unsigned long)a0);
                    v92 = *(unsigned long *)a2[5];
                  }
                  if (2 <= v92)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a2[3],v92 << 5,8);
                  *(unsigned int *)&v17[4] = v199;
                  *(unsigned int *)v17 = v40;
                  v17[8] = v49;
                  *(unsigned int *)&v17[9] = v57;
                  *(unsigned short *)&v17[0xd] = v200;
                  v17[0xf] = v201;
                  *(unsigned int *)&v22[1] = v203;
                  v22[0] = v202;
                  *(unsigned short *)&v22[5] = v204;
                  v22[7] = v205;
                  v22[8] = v206;
                  *(unsigned int *)&v22[9] = v207;
                  memcpy(&v22[0xd],&v208,3);
                  a2[3] = *(unsigned __int128 *)v17;
                  a2[4] = *(unsigned __int128 *)v22;
                  *(char (**)[16])a2[5] = v48;
                  if (v65) {
                    v95 = (char (*)[16])v89[5];
                    v84 = (unsigned long *)v89[4];
                    if ((char (*)[16])v89[8] <= (char (*)[16])0x1) {
                      v95 = (char (*)[16])v89[8];
                      v84 = &v89[4];
                    }
                    v68 = v194;
                    v70 = v51;
                    if (v198 <= (char (*)[16])0x1) {
                      v68 = v198;
                      v70 = (char (*)[16])&v51;
                    }
                    if (v95 != v68) { // branch-flip
label_1062912dc:
                      a1 = v94;
                      v98 = a2;
                      if (!*(unsigned long *)a2[1]) goto label_10629271c;
                      v92 = *(unsigned long *)a2[1] - 1;
                      *(unsigned long *)a2[1] = v92;
                      v76 = (unsigned long *)(((unsigned long *)*a2)[1] + v92 * 0x28);
                      v92 = v76[4];
                      if (2 <= v92)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v76,v92 << 5,8);
                    }
                    else if (v95) {
                      v67 = 0;
                      do {
                        if ((*(long *)((long)v84 + v67) != *(long *)((long)*v70 + v67)) || (v80 = ((char *)v84)[v67 + 8], v80 != ((char *)*v70)[v67 + 8])) goto label_1062912dc;
                        if (v80) { // branch-flip
                          if (*(long *)((long)v84 + v67 + 0x11) != *(long *)((long)v70[1] + v67 + 1) || *(long *)((long)v84 + v67 + 9) != *(long *)((long)*v70 + v67 + 9)) goto label_1062912dc;
                        }
                        else if ((*(long *)((long)v84 + v67 + 9) != *(long *)((long)*v70 + v67 + 9) || *(long *)((long)v84 + v67 + 0x11) != *(long *)((long)v70[1] + v67 + 1)) || *(int *)((long)v84 + v67 + 0x19) != *(int *)((long)v70[1] + v67 + 9)) goto label_1062912dc;
                        v67 += 0x20;
                        v95 = (char (*)[16])((long)v95[-1] + 0xf);
                      } while (v95);
                    }
                    *(unsigned int *)&v12[8] = v168;
                    *(unsigned long *)v12 = (unsigned long)v167;
                    *(unsigned short *)&v12[0xc] = v169;
                    *(unsigned short *)&v12[0xe] = v170;
                    v201 = (unsigned long)v166 >> 0x38;
                    v200 = SUB82((unsigned long)v166 >> 0x28,0);
                    v57 = (unsigned long)v166 >> 8;
                    v49 = (unsigned char)v166;
                    v199 = v43[1];
                    v40 = v43[0];
                    v208 = SUB163(*(unsigned __int128 *)v12,0xd);
                    v207 = CONCAT13((char)v169,(undefined3)((unsigned int)v168 >> 8));
                    v206 = v168;
                    v205 = (unsigned long)v167 >> 0x38;
                    v204 = SUB82((unsigned long)v167 >> 0x28,0);
                    v203 = (unsigned long)v167 >> 8;
                    v202 = (unsigned char)v167;
                    v48 = (char (*)[16])*(unsigned long *)v62;
                    v92 = *(unsigned long *)a2[1];
                    if (v92 == *(unsigned long *)*a2)
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(a2);
                    v76 = (unsigned long *)(((unsigned long *)*a2)[1] + v92 * 0x28);
                    *v76 = CONCAT44(v199,v40);
                    v76[1] = CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                    *(unsigned int *)&v23[1] = v203;
                    v23[0] = v202;
                    *(unsigned short *)&v23[5] = v204;
                    v23[7] = v205;
                    v23[8] = v206;
                    *(unsigned int *)&v23[9] = v207;
                    memcpy(&v23[0xd],&v208,3);
                    *(char (*)[16])&v76[2] = *(unsigned __int128 *)v23;
                    v76[4] = (unsigned long)v48;
                    *(unsigned long *)a2[1] = v92 + 1;
                    __RNvNtNtCs3D23YHuNlAj_7deltadb7history3dag15prune_ancestors(a2);
                  }
                  else {
                    v201 = SUB161(*(unsigned __int128 *)v50,0xf);
                    v200 = SUB162(*(unsigned __int128 *)v50,0xd);
                    v57 = SUB164(*(unsigned __int128 *)v50,9);
                    v49 = SUB161(*(unsigned __int128 *)v50,8);
                    v199 = SUB164(*(unsigned __int128 *)v50,4);
                    v40 = SUB164(*(unsigned __int128 *)v50,0);
                    v208 = SUB163(*(unsigned __int128 *)v118,0xd);
                    v207 = SUB164(*(unsigned __int128 *)v118,9);
                    v206 = SUB161(*(unsigned __int128 *)v118,8);
                    v205 = SUB161(*(unsigned __int128 *)v118,7);
                    v204 = SUB162(*(unsigned __int128 *)v118,5);
                    v203 = SUB164(*(unsigned __int128 *)v118,1);
                    v202 = SUB161(*(unsigned __int128 *)v118,0);
                    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v56,&v40);
                    if (2 <= (unsigned long)*(unsigned long *)v62)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v43[1],v43[0]),*(unsigned long *)v62 << 5,8);
                  }
                }
                if ((char (*)[16])0x2 <= v198)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,(long)v198 << 5,8);
                v68 = v146;
                v89 = &v89[9];
              } while (v89 != v82);
              v99 = &v56[(long)v146 * -2 + -2];
              v79 = v99;
              if (v146)
                v79 = (char (*)[16])((long)v146 * 0x21 + 0x29);
              v74 = 0;
              if (v146)
                v74 = 8;
              a2 = v148;
              if (v148) {
                v92 = *(unsigned long *)*v56;
                v91 = (char (*)[16])((long)*v56 + 8);
                a0 = (char (*)[16])(CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080);
                a1 = v56;
label_106291618:
                while (!a0) {
                  v92 = *(unsigned long *)*v91;
                  a1 = &a1[-0x10];
                  a0 = (char (*)[16])(CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080);
                  v91 = (char (*)[16])((long)*v91 + 8);
                }
                v92 = ((unsigned long)a0 >> 7 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)a0 >> 7 & 0xff00ff00ff00ff) << 8;
                v92 = (v92 & 0xffff0000ffff0000) >> 0x10 | (v92 & 0xffff0000ffff) << 0x10;
                v92 = LZCOUNT(v92 >> 0x20 | v92 << 0x20) & 0x78;
                v95 = (char (*)[16])((long)a1 + v92 * -4 + -0x20);
                v80 = ((char *)a1)[v92 * -4 + -0x18];
                v29 = *(void *)*v95;
                *(unsigned __int128 *)v27 = *(char (*)[16])((long)a1 + v92 * -4 + -0x17);
                v85 = *(unsigned long *)((long)a1 + v92 * -4 + -8);
                v204 = SUB82((unsigned long)v85 >> 0x30,0);
                v203 = (unsigned long)v85 >> 0x10;
                v202 = (unsigned long)v85 >> 8;
                v201 = SUB161(*(unsigned __int128 *)v27,0xf);
                v86 = v201;
                v200 = SUB162(*(unsigned __int128 *)v27,0xd);
                v57 = SUB164(*(unsigned __int128 *)v27,9);
                v49 = SUB161(*(unsigned __int128 *)v27,8);
                v199 = SUB164(*(unsigned __int128 *)v27,4);
                v40 = SUB164(*(unsigned __int128 *)v27,0);
                v72 = v40;
                if (v80 == '\x02') goto label_106291d90;
                v151 = SUB161(*(unsigned __int128 *)v27,7);
                v150 = SUB167(*(unsigned __int128 *)v27,0);
                v152 = SUB167(*(unsigned __int128 *)v27,8);
                v19 = CONCAT42(v203,CONCAT11(v202,v201));
                v85 = CONCAT26(v204,v19);
                v154 = (undefined7)((unsigned long)v85 >> 8);
                v153 = v201;
                v195 = SUB168(*(unsigned __int128 *)v27,7);
                v194 = SUB168(*v95,8);
                v51 = (char (*)[16])*(void *)*v95;
                v197 = v154;
                v196 = v201;
                v168 = 0;
                v169 = 1;
                v43[1] = 0;
                v43[0] = 0;
                v166 = (char (*)[16])0x8;
                v167 = NULL;
                v201 = SUB161(*(unsigned __int128 *)v27,6);
                v200 = SUB162(*(unsigned __int128 *)v27,4);
                v49 = (unsigned char)((undefined9)v29 >> 0x40);
                v199 = SUB94((undefined9)v29 >> 0x20,0);
                v40 = (unsigned int)v29;
                v208 = (undefined3)((unsigned long)v85 >> 0x28);
                v207 = (unsigned int)((undefined6)v19 >> 8);
                v206 = v86;
                v205 = SUB161(*(unsigned __int128 *)v27,0xe);
                v204 = SUB162(*(unsigned __int128 *)v27,0xc);
                v203 = SUB164(*(unsigned __int128 *)v27,8);
                v59 = *(unsigned long *)*v95;
                v149 = v80;
                v57 = v72;
                v202 = v151;
                __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(v94,&v40,v43);
                v67 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(v94),&v51);
                v95 = v94;
                v98 = a2;
                if (!v67) goto label_1062929c0;
                v77 = *(unsigned long ********)(v67 + 0x30);
                *(unsigned long *)(v67 + 0x30) = 0xffffffffffffffff;
                if (v77 == (unsigned long *******)0xffffffffffffffff) goto label_1062929c0;
                *(unsigned __int128 *)v27 = *(char (*)[16])(v67 + 0x38);
                v163 = *(char (**)[16])(v67 + 0x78);
                v164 = *(char (**)[16])(v67 + 0x80);
                *(unsigned __int128 *)v161 = *(char (*)[16])(v67 + 0x58);
                v165 = *(char (**)[16])(v67 + 0x88);
                *(unsigned __int128 *)v162 = *(char (*)[16])(v67 + 0x68);
                v158 = SUB163(*(unsigned __int128 *)v27,0xd);
                v157 = SUB165(*(unsigned __int128 *)v27,8);
                v156 = SUB163(*(unsigned __int128 *)v27,5);
                v155 = SUB165(*(unsigned __int128 *)v27,0);
                v160 = SUB168(*(char (*)[16])(v67 + 0x48),8);
                v159 = SUB168(*(char (*)[16])(v67 + 0x48),0);
                v47 = v77;
                __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag17ancestor_versions(&v40,v94,&v59,&v58);
                v70 = (char (*)[16])CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                if (CONCAT44(v199,v40) == 2) goto label_1062922c4;
                v179 = v217;
                v180 = v218;
                v181 = v219;
                v182 = v220;
                v183 = v221;
                v184 = v222;
                v185 = v223;
                v186 = v224;
                v171 = *(unsigned long *)v210;
                v172 = (char (*)[16])*(unsigned long *)&v210[8];
                v173 = v211;
                v174 = v212;
                v175 = v213;
                v176 = v214;
                v177 = v215;
                v178 = v216;
                v167 = (char (*)[16])CONCAT17(v205,CONCAT25(v204,CONCAT41(v203,v202)));
                v24[8] = v206;
                *(unsigned long *)v24 = (unsigned long)v167;
                *(unsigned int *)&v24[9] = v207;
                memcpy(&v24[0xd],&v208,3);
                *(unsigned long *)&v62[8] = (unsigned long)v209;
                *(unsigned long *)v62 = (unsigned long)v48;
                v170 = (unsigned short)((undefined3)v208 >> 8);
                v169 = SUB162(*(unsigned __int128 *)v24,0xc);
                v168 = CONCAT31((undefined3)v207,v206);
                v43[1] = v199;
                v43[0] = v40;
                v166 = v70;
                __RNvMso_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_23HistoryAncestorVersions8try_next(&v40,v43);
                v67 = CONCAT44(v199,v40);
                v70 = (char (*)[16])CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                v95 = a2;
                if (v67 == 2) {
label_106292170:
                  if ((CONCAT44(v43[1],v43[0])) && (2 <= (unsigned long)*(unsigned long *)&v62[8]))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,*(unsigned long *)&v62[8] << 5,8);
                  v104 = v174;
                  v103 = v172;
                  a2 = v95;
                  if (v174) {
                    v92 = 0;
                    if (v171 <= v173)
                      v92 = v171;
                    v97 = v173 - v92;
                    a2 = (char (*)[16])(v171 - v97);
                    v67 = 0;
                    if (a2 <= v174)
                      v67 = (long)v174 - (long)a2;
                    v100 = v171;
                    if (v174 <= a2)
                      v100 = v97 + (long)v174;
                    v97 = v100 - v97;
                    if (v97) {
                      v89 = (unsigned long *)((long)v172 + v173 * 0x28 + v92 * -0x28 + 0x20);
                      do {
                        if (2 <= *v89)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
                        v89 = &v89[5];
                        v97 -= 1;
                      } while (v97);
                    }
                    if (a2 < v104) {
                      v103 = &v103[2];
                      do {
                        if (2 <= *(unsigned long *)*v103)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v103[-2],*(unsigned long *)*v103 << 5,8);
                        v103 = (char (*)[16])((long)v103[2] + 8);
                        v67 -= 1;
                      } while (v67);
                    }
                  }
                  if (v171)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v172,v171 * 0x28,8);
                  v103 = v178;
                  v95 = v176;
                  if (v178) {
                    v104 = NULL;
                    if (v175 <= v177)
                      v104 = v175;
                    v97 = (long)v177 - (long)v104;
                    a2 = (char (*)[16])((long)v175 - v97);
                    v67 = 0;
                    if (a2 <= v178)
                      v67 = (long)v178 - (long)a2;
                    v3 = v175;
                    if (v178 <= a2)
                      v3 = (char (*)[16])(v97 + (long)v178);
                    v97 = (long)v3 - v97;
                    if (v97) {
                      v89 = (unsigned long *)((long)v176 + (long)v177 * 0x28 + (long)v104 * -0x28 + 0x20);
                      do {
                        if (2 <= *v89)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
                        v89 = &v89[5];
                        v97 -= 1;
                      } while (v97);
                    }
                    if (a2 < v103) {
                      v95 = &v95[2];
                      do {
                        if (2 <= *(unsigned long *)*v95)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v95[-2],*(unsigned long *)*v95 << 5,8);
                        v95 = (char (*)[16])((long)v95[2] + 8);
                        v67 -= 1;
                      } while (v67);
                    }
                  }
                  if (v175)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v176,(long)v175 * 0x28,8);
label_1062922c4:
                  if ((char (*)[16])0x2 <= v164)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,(long)v164 << 5,8);
                  v67 = CONCAT35(v158,v157);
                  if (v67) {
                    v89 = (unsigned long *)(CONCAT35(v156,v155) + 0x20);
                    do {
                      if (2 <= *v89)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
                      v89 = &v89[5];
                      v67 -= 1;
                    } while (v67);
                  }
                  if (v47)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v156,v155),(long)v47 * 0x28,8);
                  if (*(unsigned long *)v161) {
                    v95 = &v160[2];
                    v93 = *(unsigned long *)v161;
                    do {
                      if (2 <= *(unsigned long *)*v95)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v95[-2],*(unsigned long *)*v95 << 5,8);
                      v95 = (char (*)[16])((long)v95[3] + 8);
                      v93 = (long)((long)v93 + -1);
                    } while (v93);
                  }
                  if (v159)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v160,v159 * 0x38,8);
                  if ((v68) && (v79))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v79,v74);
label_1062923e4:
                  if ((char (*)[16])0x2 <= v145)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v15,(long)v145 << 5,8);
                  v95 = v134;
                  if (v134) {
                    if (v136) {
                      a2 = (char (*)[16])((long)*v46 + 8);
                      v92 = *(unsigned long *)*v46;
                      v92 = CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080;
                      v68 = v46;
                      v79 = v136;
                      do {
                        while (!v92) {
                          v92 = *(unsigned long *)*a2;
                          v68 = &v68[-0x20];
                          v92 = CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080;
                          a2 = (char (*)[16])((long)*a2 + 8);
                        }
                        v100 = (v92 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v92 >> 7 & 0xff00ff00ff00ff) << 8;
                        v100 = (v100 & 0xffff0000ffff0000) >> 0x10 | (v100 & 0xffff0000ffff) << 0x10;
                        v100 = LZCOUNT(v100 >> 0x20 | v100 << 0x20) & 0x78;
                        v67 = *(long *)((long)v68 + v100 * -8 + -0x20);
                        if (v67)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)((long)v68 + v100 * -8 + -0x18),v67 << 5,8);
                        v92 = v92 - 1 & v92;
                        v79 = (char (*)[16])((long)v79[-1] + 0xf);
                      } while (v79);
                    }
                    v67 = (long)v95 * 0x41 + 0x49;
                    if (v67)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v46[(long)v95 * -4 + -4],v67,8);
                  }
                  if ((v137) && (v67 = (long)v137 * 0x21 + 0x29, v67))
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v54[(long)v137 * -2 + -2],v67,8);
                  if (v140) {
                    v92 = (long)v140 * 0x15 + 0x1cU & 0xfffffffffffffff8;
                    v67 = (long)*v140 + v92 + 9;
                    if (v67)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long)v53 - v92,v67,8);
                  }
                  if ((v131) && (v67 = (long)v131 * 0x21 + 0x29, v67)) {
                    a0 = &v55[(long)v131 * -2 + -2];
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v67,8); // crossjump-dupe
                  }
                  goto label_106292538;
                }
                a0 = (char (*)[16])((long)a0[-1] + 0xfU & (unsigned long)a0);
                a2 = (char (*)[16])((long)a2[-1] + 0xf);
                while( true ) {
                  v103 = v209;
                  v86 = v205;
                  v25 = CONCAT25(v204,CONCAT41(v203,v202));
                  v189 = v207;
                  v188 = v206;
                  v52 = (undefined7)(CONCAT17(v205,v25) >> 8);
                  v187 = v202;
                  v192 = (undefined3)((unsigned long)v48 >> 0x28);
                  v191 = (unsigned long)v48 >> 8;
                  ((unsigned char *)&v190)[3] = (unsigned char)v48;
                  v190 = CONCAT13(((unsigned char *)&v190)[3],v208);
                  v193 = v209;
                  if (v67 != 1) break;
                  v199 = SUB84((unsigned long)v70 >> 0x20,0);
                  v40 = (unsigned int)v70;
                  v48 = v209;
                  v201 = v205;
                  v200 = v204;
                  v57 = v203;
                  v49 = v202;
                  v205 = (unsigned char)((undefined3)v208 >> 0x10);
                  v204 = SUB32(v208,0);
                  v203 = v207;
                  v202 = v206;
                  v67 = CONCAT35(v158,v157);
                  v206 = ((unsigned char *)&v190)[3];
                  v207 = v191;
                  v208 = v192;
                  if (!v67) {
label_10629197c:
                    if ((char (*)[16])0x2 <= v103)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v103 << 5,8);
                    break;
                  }
                  v104 = (char (*)[16])CONCAT17(v86,v25);
                  v3 = v70;
                  if (v209 <= (char (*)[16])0x1) {
                    v104 = v209;
                    v3 = (char (*)[16])&v40;
                  }
                  v101 = &v3[(long)v104 * 2 + -2];
                  v95 = (char (*)[16])(unsigned long)(!v104 || !v101);
                  while( true ) {
                    if (!v104 || !v101)
                      v92 = 0;
                    else {
                      v92 = *(unsigned long *)*v101;
                    }
                    v78 = CONCAT35(v156,v155) + v67 * 0x28;
                    v2 = *(char (**)[16])(v78 + -0x20);
                    v97 = *(long *)(v78 + -0x28);
                    if (*(char (**)[16])(v78 + -8) <= (char (*)[16])0x1) {
                      v2 = *(char (**)[16])(v78 + -8);
                      v97 = v78 + -0x28;
                    }
                    v89 = (unsigned long *)(v97 + (long)v2 * 0x20 + -0x20);
                    if ((!v2 || !v89) || (*v89 <= v92)) break;
                    v67 -= 1;
                    v158 = (undefined3)((unsigned long)v67 >> 0x28);
                    v157 = (undefined5)v67;
                    v76 = (unsigned long *)(CONCAT35(v156,v155) + v67 * 0x28);
                    v92 = v76[4];
                    if (2 <= v92) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v76,v92 << 5,8);
                      v67 = CONCAT35(v158,v157);
                    }
                    if (!v67) goto label_10629197c;
                  }
                  if (v2 == v104) {
                    if (!v104) goto label_10629197c;
                    v67 = 0;
                    while ((*(long *)(v97 + v67) == *(long *)((long)*v3 + v67) && (v80 = *(char *)(v97 + v67 + 8), v80 == ((char *)*v3)[v67 + 8]))) {
                      if (v80) { // branch-flip
                        if (*(long *)(v97 + v67 + 0x11) != *(long *)((long)v3[1] + v67 + 1) || *(long *)(v97 + v67 + 9) != *(long *)((long)*v3 + v67 + 9)) break;
                      }
                      else {
                        v78 = v97 + v67;
                        if ((*(long *)(v78 + 9) != *(long *)((long)*v3 + v67 + 9) || *(long *)(v78 + 0x11) != *(long *)((long)v3[1] + v67 + 1)) || *(int *)(v78 + 0x19) != *(int *)((long)v3[1] + v67 + 9)) break;
                      }
                      v67 += 0x20;
                      v104 = (char (*)[16])((long)v104[-1] + 0xf);
                      if (!v104) goto label_10629197c;
                    }
                  }
                  if ((char (*)[16])0x2 <= v103)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,(long)v103 << 5,8);
                  __RNvMso_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_23HistoryAncestorVersions8try_next(&v40,v43);
                  v67 = CONCAT44(v199,v40);
                  v70 = (char (*)[16])CONCAT17(v201,CONCAT25(v200,CONCAT41(v57,v49)));
                  if (v67 == 2) goto label_106292170;
                }
                v98 = (char (*)[16])*(unsigned long *)v162;
                v7 = v58;
                if (v164 <= (char (*)[16])0x1) {
                  v98 = v164;
                  v7 = (unsigned long *******)&v58;
                }
                v95 = (char (*)[16])((long)v98 << 5);
                if (2 <= v98) { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v70 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v95,8);
                  if (!v70) goto label_1062929cc;
                  memcpy(v70,v7,(unsigned long)v95);
                  v51 = v70;
                  v77 = (unsigned long *******)CONCAT35(v158,v157);
                  v198 = v98;
                  if (v77 == v47) {
label_1062919e8:
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&v47);
                  }
                }
                else {
                  memcpy(&v51,v7,(unsigned long)v95);
                  v77 = (unsigned long *******)CONCAT35(v158,v157);
                  if (v77 == v47) goto label_1062919e8;
                }
                v105 = (long *)(CONCAT35(v156,v155) + (long)v77 * 0x28);
                *v105 = (long)v51;
                v105[1] = (long)v194;
                v13[8] = v196;
                *(unsigned long *)v13 = (unsigned long)v195;
                memcpy(&v13[9],&v197,7);
                *(char (*)[16])&v105[2] = *(unsigned __int128 *)v13;
                v105[4] = (long)v198;
                v158 = (undefined3)((long)v77 + 1UL >> 0x28);
                v157 = (undefined5)((long)v77 + 1UL);
                __RNvNtNtCs3D23YHuNlAj_7deltadb7history3dag15prune_ancestors(&v47);
                v48 = v160;
                v209 = (char (*)[16])*(unsigned long *)v161;
                *(unsigned long *)&v210[8] = *(unsigned long *)v162;
                *(unsigned long *)v210 = (unsigned long)v58;
                v211 = *(unsigned long *)&v162[8];
                v212 = v163;
                v213 = v164;
                v214 = v165;
                v201 = (unsigned char)((undefined3)v156 >> 0x10);
                v200 = SUB32(v156,0);
                v57 = (unsigned int)((undefined5)v155 >> 8);
                v49 = (unsigned char)v155;
                v199 = SUB84((unsigned long)v47 >> 0x20,0);
                v40 = (unsigned int)v47;
                v208 = (undefined3)((unsigned long)v159 >> 0x28);
                v207 = (unsigned long)v159 >> 8;
                v206 = v159;
                v205 = (unsigned char)((undefined3)v158 >> 0x10);
                v204 = SUB32(v158,0);
                v203 = (unsigned int)((undefined5)v157 >> 8);
                v202 = (unsigned char)v157;
                v67 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(v94),&v59);
                if (v67) goto label_106291a5c;
                goto label_106292728;
              }
label_106291d90:
              if ((v68) && (v79))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v79,v74);
            }
            __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag37initialize_available_timeline_origins(v94);
            v67 = *(unsigned long *)v8;
            v70 = (char (*)[16])*(unsigned long *)&v8[8];
            memcpy(&v123,&v10,0x10);
            if ((char (*)[16])0x2 <= v145)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v15,(long)v145 << 5,8);
            v95 = v134;
            if (v134) {
              if (v136) {
                v89 = &((unsigned long *)*v46)[1];
                v92 = *(unsigned long *)*v46;
                v92 = CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080;
                a2 = v46;
                v68 = v136;
                do {
                  while (!v92) {
                    v82 = &v89[1];
                    v92 = *v89;
                    a2 = &a2[-0x20];
                    v92 = CONCAT17(-(0 <= (long)v92),CONCAT16(-('\0' <= (char)(v92 >> 0x30)),CONCAT15(-('\0' <= (char)(v92 >> 0x28)),CONCAT14(-('\0' <= (char)(v92 >> 0x20)),CONCAT13(-('\0' <= (char)(v92 >> 0x18)),CONCAT12(-('\0' <= (char)(v92 >> 0x10)),CONCAT11(-('\0' <= (char)(v92 >> 8)),-('\0' <= (char)v92)))))))) & 0x8080808080808080;
                    v89 = v82;
                  }
                  v100 = (v92 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v92 >> 7 & 0xff00ff00ff00ff) << 8;
                  v100 = (v100 & 0xffff0000ffff0000) >> 0x10 | (v100 & 0xffff0000ffff) << 0x10;
                  v100 = LZCOUNT(v100 >> 0x20 | v100 << 0x20) & 0x78;
                  v97 = *(long *)((long)a2 + v100 * -8 + -0x20);
                  if (v97)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)((long)a2 + v100 * -8 + -0x18),v97 << 5,8);
                  v92 = v92 - 1 & v92;
                  v68 = (char (*)[16])((long)v68[-1] + 0xf);
                } while (v68);
              }
              v97 = (long)v95 * 0x41 + 0x49;
              if (v97)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v46[(long)v95 * -4 + -4],v97,8);
            }
            if ((v137) && (v97 = (long)v137 * 0x21 + 0x29, v97))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v54[(long)v137 * -2 + -2],v97,8);
            if (v140) {
              v92 = (long)v140 * 0x15 + 0x1cU & 0xfffffffffffffff8;
              v97 = (long)*v140 + v92 + 9;
              if (v97)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((long)v53 - v92,v97,8);
            }
            if ((v131) && (v97 = (long)v131 * 0x21 + 0x29, v97))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&v55[(long)v131 * -2 + -2],v97,8);
            if ((*(unsigned long *)&v9[8]) && (v97 = *(unsigned long *)&v9[8] * 0x21 + 0x29, v97))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9 + *(unsigned long *)&v9[8] * -0x20 + -0x20,v97,8);
            if (v128) {
              a2 = (char (*)[16])&v127[8];
              v97 = v128;
              do {
                if (2 <= *(unsigned long *)*a2)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a2[-2],*(unsigned long *)*a2 << 5,8);
                a2 = (char (*)[16])((long)a2[4] + 8);
                v97 -= 1;
              } while (v97);
            }
            if (v44)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v44 * 0x48,8);
            goto label_1062929ac;
          }
          v91 = *(char (**)[16])(v67 + 0x68);
          v98 = *(char (**)[16])*(char (*)[16])(v67 + 0x60);
          if (*(char (**)[16])(v67 + 0x80) <= (char (*)[16])0x1) {
            v91 = *(char (**)[16])(v67 + 0x80);
            v98 = (char (*)[16])(v67 + 0x60);
          }
          v95 = (char (*)[16])((long)v91 << 5);
          if (v91 <= (char (*)[16])0x1) {
            memcpy(&v40,v98,(unsigned long)v95);
            v75 = &v48;
label_1062902f0:
            *v75 = v91;
            *(unsigned int *)&v14[4] = v199;
            *(unsigned int *)v14 = v40;
            v14[8] = v49;
            *(unsigned int *)&v14[9] = v57;
            *(unsigned short *)&v14[0xd] = v200;
            v14[0xf] = v201;
            *(unsigned int *)&v20[1] = v203;
            v20[0] = v202;
            *(unsigned short *)&v20[5] = v204;
            v20[7] = v205;
            v20[8] = v206;
            *(unsigned int *)&v20[9] = v207;
            memcpy(&v20[0xd],&v208,3);
            v130 = v48;
            v129 = 1;
            if (__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16contains_version(v94,v14)) { // branch-flip
              if (v128) { // branch-flip
                v92 = *v127;
                if (v128 != 1) {
                  v102 = v128 * 0x48 - 0x48;
                  v100 = v102 / 0x48;
                  if (0x120 <= v102) { // branch-flip
                    v83 = v100 & 0x3fffffffffffffc;
                    v89 = &v127[0x12];
                    v90 = v100 & 0x3fffffffffffffc;
                    v87 = v92;
                    v69 = v92;
                    v102 = v92;
                    do {
                      if (v89[-9] <= v92)
                        v92 = v89[-9];
                      if (*v89 <= v102)
                        v102 = *v89;
                      if (v89[9] <= v69)
                        v69 = v89[9];
                      if (v89[0x12] <= v87)
                        v87 = v89[0x12];
                      v89 = &v89[0x24];
                      v90 -= 4;
                    } while (v90);
                    if (v102 <= v92)
                      v92 = v102;
                    if (v69 <= v92)
                      v92 = v69;
                    if (v87 <= v92)
                      v92 = v87;
                    if (v100 == v83) goto label_106290480;
                  }
                  else {
                    v83 = 0;
                  }
                  v67 = v100 - v83;
                  v89 = &v127[v83 * 9];
                  do {
                    v89 = &v89[9];
                    if (*v89 <= v92)
                      v92 = *v89;
                    v67 -= 1;
                  } while (v67);
                }
              }
              else {
                v92 = 0;
              }
label_106290480:
              v96 = (char *)&v40;
              __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag24ancestor_ids_at_or_after(&v40,v94,v14,v92);
            }
            else {
              v96 = s_109948800;
            }
            v55 = *(char (**)[16])v96;
            v131 = *(char (**)[16])&v96[8];
            v132 = *(char (**)[16])&v96[0x10];
            v133 = *(char (**)[16])&v96[0x18];
            v199 = SUB164(*(unsigned __int128 *)v14,4);
            v40 = SUB164(*(unsigned __int128 *)v14,0);
            v201 = SUB161(*(unsigned __int128 *)v14,0xf);
            v200 = SUB162(*(unsigned __int128 *)v14,0xd);
            v57 = SUB164(*(unsigned __int128 *)v14,9);
            v49 = SUB161(*(unsigned __int128 *)v14,8);
            v205 = SUB161(*(unsigned __int128 *)v20,7);
            v204 = SUB162(*(unsigned __int128 *)v20,5);
            v203 = SUB164(*(unsigned __int128 *)v20,1);
            v202 = SUB161(*(unsigned __int128 *)v20,0);
            v208 = SUB163(*(unsigned __int128 *)v20,0xd);
            v207 = SUB164(*(unsigned __int128 *)v20,9);
            v206 = SUB161(*(unsigned __int128 *)v20,8);
            v145 = v130;
            a2 = v98;
            goto label_1062904b8;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v71 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v95,8);
          a1 = v94;
          if (v71) {
            memcpy(v71,v98,(unsigned long)v95);
            v199 = SUB84((unsigned long)v71 >> 0x20,0);
            v40 = (unsigned int)v71;
            v75 = (char (**)[16])&v49;
            v48 = v91;
            goto label_1062902f0;
          }
          goto label_1062929cc;
        }
        v205 = (unsigned long)v8 >> 0x38;
        v204 = SUB82((unsigned long)v8 >> 0x28,0);
        v203 = (unsigned long)v8 >> 8;
        v202 = (unsigned char)v8;
        v208 = (undefined3)((unsigned long)v9 >> 0x28);
        v207 = (unsigned long)v9 >> 8;
        v206 = (unsigned char)v9;
        v40 = v35;
        v199 = v36;
        v49 = v86;
        v57 = v37;
        v200 = v38;
        v201 = v88;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2p_6filter6FilterINtNtNtB2t_5slice4iter4IterNtNtB10_7history17HistoryDeltaBatchENCINvMsj_NtB3Y_3dagNtB4F_10HistoryDag20insert_headers_innerNCNvB4B_18insert_on_timelines_0Es5_0ENvYBU_INtNtB2t_7convert4FromRB3W_E4fromEE9from_iterB10_(&v46,&v40);
        if (!(((unsigned char *)v94[0xd])[0xc] & 1)) goto label_106292740;
        v95 = v135;
        a0 = v134;
        v47 = *(unsigned long ********)((long)v94[0xd] + 0xd);
        v74 = *(unsigned long *)((long)v94[0xe] + 5);
        v156 = (undefined3)((unsigned long)v74 >> 0x28);
        v155 = (undefined5)v74;
        *(unsigned __int128 *)v28 = *(char (*)[16])((long)v94[0xd] + 0xd);
        v201 = SUB161(*(unsigned __int128 *)v28,0xf);
        v200 = SUB162(*(unsigned __int128 *)v28,0xd);
        v57 = SUB164(*(unsigned __int128 *)v28,9);
        v49 = SUB161(*(unsigned __int128 *)v28,8);
        v199 = SUB164(*(unsigned __int128 *)v28,4);
        v40 = SUB164(*(unsigned __int128 *)v28,0);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&((unsigned long *)*a2)[1],&v40);
        (**(void **)(*(long *)(*(unsigned long *)*a2 + 0x38) + 0x238))(v43,*(unsigned long *)(*(unsigned long *)*a2 + 0x30),&v47,a0,v95);
        if (v43[0] == 0xffffffff) {
          if (v166)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v167,(long)v166 << 5,8);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v46);
          if (v46)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,(long)v46 * 0xa8,8);
          goto label_1062901e8;
        }
        *(unsigned long *)&v210[8] = (unsigned long)v172;
        *(unsigned long *)v210 = v171;
        v209 = SUB168(*(unsigned __int128 *)v62,8);
        v48 = SUB168(*(unsigned __int128 *)v62,0);
        v211 = v173;
        v205 = (unsigned long)v167 >> 0x38;
        v204 = SUB82((unsigned long)v167 >> 0x28,0);
        v203 = (unsigned long)v167 >> 8;
        v202 = (unsigned char)v167;
        v201 = (unsigned long)v166 >> 0x38;
        v200 = SUB82((unsigned long)v166 >> 0x28,0);
        v57 = (unsigned long)v166 >> 8;
        v49 = (unsigned char)v166;
        v208 = (undefined3)(CONCAT26(v170,CONCAT24(v169,v168)) >> 0x28);
        v207 = (unsigned int)(CONCAT24(v169,v168) >> 8);
        v206 = v168;
        v199 = v43[1];
        v40 = v43[0];
        v70 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v40);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredHistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v46);
        if (v46) {
          v67 = (long)v46 * 0xa8;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v67,8);
        }
label_106292538:
        if ((*(unsigned long *)&v9[8]) && (v67 = *(unsigned long *)&v9[8] * 0x21 + 0x29, v67)) {
          a0 = (char (*)[16])(*(unsigned long *)v9 + *(unsigned long *)&v9[8] * -0x20 + -0x20);
label_10629255c:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0,v67,8);
        }
label_106292564:
        if (v128) {
          v89 = &v127[8];
          v67 = v128;
          do {
            if (2 <= *v89)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
            v89 = &v89[9];
            v67 -= 1;
          } while (v67);
        }
        if (v44)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v127,v44 * 0x48,8);
        if ((*(unsigned long *)&v8[8]) && (v67 = *(unsigned long *)&v8[8] * 0x21 + 0x29, v67))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8 + *(unsigned long *)&v8[8] * -0x20 + -0x20,v67,8);
        v67 = 0;
label_1062929ac:
        if (v63)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v125,(long)v63 << 5,8);
        if ((*(unsigned long *)&v64[8]) && (v97 = *(unsigned long *)&v64[8] * 0x21 + 0x29, v97))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v64 + *(unsigned long *)&v64[8] * -0x20 + -0x20,v97,8);
        v95 = v119;
        a0 = v114; // branch-flip
        a4 = v115;
        if (v67) {
          memcpy(&v122,&v123,0x10);
          v60 = v67;
          v121 = v70;
          __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchE6retainNCINvMsj_NtBH_3dagNtB1N_10HistoryDag26insert_with_memory_samplerNCNvB1J_18insert_on_timelines_0Es0_0EBJ_(v115,&v60);
          a2 = v120;
          v68 = v119;
          v95 = v45;
          if ((v70) && (v97 = (long)v70 * 0x21 + 0x29, v97))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67 + (long)v70 * -0x20 + -0x20,v97,8);
          v92 = *(unsigned long *)v115[1];
        }
        else {
          if (v120) {
            v68 = &v119[4];
            v79 = v120;
            do {
              if (2 <= *(unsigned long *)*v68)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v68[-2],*(unsigned long *)*v68 << 5,8);
              v68 = (char (*)[16])((long)v68[4] + 8);
              v79 = (char (*)[16])((long)v79[-1] + 0xf);
            } while (v79);
          }
          if (v45)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,(long)v45 * 0x48,8);
          v95 = (char (*)[16])0xffffffffffffffff;
          v92 = *(unsigned long *)v115[1];
          v68 = v70;
        }
        goto label_10628fea8;
      }
      *(unsigned long *)&v210[8] = (unsigned long)v172;
      *(unsigned long *)v210 = v171;
      v209 = SUB168(*(unsigned __int128 *)v62,8);
      v48 = SUB168(*(unsigned __int128 *)v62,0);
      v211 = v173;
      v40 = v43[0];
      v199 = v43[1];
      v205 = (unsigned long)v167 >> 0x38;
      v204 = SUB82((unsigned long)v167 >> 0x28,0);
      v203 = (unsigned long)v167 >> 8;
      v202 = (unsigned char)v167;
      v201 = (unsigned long)v166 >> 0x38;
      v200 = SUB82((unsigned long)v166 >> 0x28,0);
      v57 = (unsigned long)v166 >> 8;
      v49 = (unsigned char)v166;
      v208 = (undefined3)(CONCAT26(v170,CONCAT24(v169,v168)) >> 0x28);
      v207 = (unsigned int)(CONCAT24(v169,v168) >> 8);
      v206 = v168;
      v70 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v40);
      if (!v46) goto label_106292564;
      v67 = (long)v46 << 5;
      goto label_10629255c;
    }
label_106292740:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
    v73 = (char *)CONCAT44(v199,v40);
    v95 = a0;
label_106292758:
    a0 = v95;
    v199 = SUB84((unsigned long)v73 >> 0x20,0);
    v40 = SUB84(v73,0);
    if ((char (*)[16])0x15 <= a0) goto label_1062929d8;
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchNCINvMB8_SB1m_20sort_unstable_by_keyNtB1o_12DeltaBatchIdNCNvMsD_B1o_NtB1o_13StoredHistory13update_remote0E0EB1q_(v101,a0,1,&v40);
    v73 = (char *)CONCAT44(v199,v40);
    v94 = a1;
    a2 = v98;
  }
label_1062929c0:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109948850);
label_1062929cc:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v95);
  v73 = (char *)CONCAT44(v199,v40);
label_1062929d8:
  v199 = SUB84((unsigned long)v73 >> 0x20,0);
  v40 = SUB84(v73,0);
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchNCINvMB6_SBT_20sort_unstable_by_keyNtBV_12DeltaBatchIdNCINvMsj_NtBV_3dagNtB2L_10HistoryDag26insert_with_memory_samplerNCNvB2H_18insert_on_timelines_0E0E0EBX_(v101,a0,&v40);
  v73 = (char *)CONCAT44(v199,v40);
  v94 = a1;
  a2 = v98;
  goto label_10628fec0;
label_106291a5c:
  v95 = (char (*)[16])(v67 + 0x30);
  if (*(long *)*v95 != -1) {
    if (2 <= *(unsigned long *)(v67 + 0x80))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v67 + 0x60),*(unsigned long *)(v67 + 0x80) << 5,8);
    v97 = *(long *)(v67 + 0x40);
    if (v97) {
      v101 = (char (*)[16])(*(long *)(v67 + 0x38) + 0x20);
      do {
        if (2 <= *(unsigned long *)*v101)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v101[-2],*(unsigned long *)*v101 << 5,8);
        v101 = (char (*)[16])((long)v101[2] + 8);
        v97 -= 1;
      } while (v97);
    }
    if (*(long *)*v95)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v67 + 0x38),*(long *)*v95 * 0x28,8);
    v97 = *(long *)(v67 + 0x58);
    if (v97) {
      v101 = (char (*)[16])(*(long *)(v67 + 0x50) + 0x20);
      do {
        if (2 <= *(unsigned long *)*v101)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v101[-2],*(unsigned long *)*v101 << 5,8);
        v101 = (char (*)[16])((long)v101[3] + 8);
        v97 -= 1;
      } while (v97);
    }
    if (*(long *)(v67 + 0x48))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v67 + 0x50),*(long *)(v67 + 0x48) * 0x38,8);
  }
  *(char (**)[16])(v67 + 0x50) = v48;
  *(char (**)[16])(v67 + 0x58) = v209;
  *(unsigned long *)(v67 + 0x60) = *(unsigned long *)v210;
  *(unsigned long *)(v67 + 0x68) = *(unsigned long *)&v210[8];
  *(unsigned long *)(v67 + 0x70) = v211;
  *(char (**)[16])(v67 + 0x78) = v212;
  *(char (**)[16])(v67 + 0x80) = v213;
  *(char (**)[16])(v67 + 0x88) = v214;
  *(unsigned int *)&v18[4] = v199;
  *(unsigned int *)v18 = v40;
  v18[8] = v49;
  *(unsigned int *)&v18[9] = v57;
  *(unsigned short *)&v18[0xd] = v200;
  v18[0xf] = v201;
  *(unsigned int *)&v26[1] = v203;
  v26[0] = v202;
  *(unsigned short *)&v26[5] = v204;
  v26[7] = v205;
  v26[8] = v206;
  *(unsigned int *)&v26[9] = v207;
  memcpy(&v26[0xd],&v208,3);
  *v95 = *(unsigned __int128 *)v18;
  *(char (*)[16])(v67 + 0x40) = *(unsigned __int128 *)v26;
  if ((CONCAT44(v43[1],v43[0])) && (2 <= (unsigned long)*(unsigned long *)&v62[8]))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v166,*(unsigned long *)&v62[8] << 5,8);
  v70 = v174;
  v95 = v172;
  if (v174) {
    v92 = 0;
    if (v171 <= v173)
      v92 = v171;
    v97 = v173 - v92;
    v103 = (char (*)[16])(v171 - v97);
    v67 = 0;
    if (v103 <= v174)
      v67 = (long)v174 - (long)v103;
    v100 = v171;
    if (v174 <= v103)
      v100 = v97 + (long)v174;
    v97 = v100 - v97;
    if (v97) {
      v89 = (unsigned long *)((long)v172 + v173 * 0x28 + v92 * -0x28 + 0x20);
      do {
        if (2 <= *v89)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
        v89 = &v89[5];
        v97 -= 1;
      } while (v97);
    }
    v101 = v95;
    if (v103 < v70) {
      v70 = &v95[2];
      do {
        if (2 <= *(unsigned long *)*v70)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v70[-2],*(unsigned long *)*v70 << 5,8);
        v70 = (char (*)[16])((long)v70[2] + 8);
        v67 -= 1;
      } while (v67);
    }
  }
  if (v171)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v172,v171 * 0x28,8);
  v70 = v178;
  v95 = v176;
  if (v178) {
    v103 = NULL;
    if (v175 <= v177)
      v103 = v175;
    v97 = (long)v177 - (long)v103;
    v104 = (char (*)[16])((long)v175 - v97);
    v67 = 0;
    if (v104 <= v178)
      v67 = (long)v178 - (long)v104;
    v3 = v175;
    if (v178 <= v104)
      v3 = (char (*)[16])(v97 + (long)v178);
    v97 = (long)v3 - v97;
    if (v97) {
      v89 = (unsigned long *)((long)v176 + (long)v177 * 0x28 + (long)v103 * -0x28 + 0x20);
      do {
        if (2 <= *v89)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89[-4],*v89 << 5,8);
        v89 = &v89[5];
        v97 -= 1;
      } while (v97);
    }
    v101 = v95;
    if (v104 < v70) {
      v70 = &v95[2];
      do {
        if (2 <= *(unsigned long *)*v70)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v70[-2],*(unsigned long *)*v70 << 5,8);
        v70 = (char (*)[16])((long)v70[2] + 8);
        v67 -= 1;
      } while (v67);
    }
  }
  if (v175)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v176,(long)v175 * 0x28,8);
  if (!a2) goto label_106291d90;
  goto label_106291618;
}
