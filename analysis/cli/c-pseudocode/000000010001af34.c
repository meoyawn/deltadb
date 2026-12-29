// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x10001af34

void __RNvCs40CL2fjZNU_5delta3run(long ******a0,char (*a1)[16]) // return-dupe, ternary x2
{
  char *v1; // stack - 0x120 | x8
  bool v2; // tmp
  long *****v3; // x22
  long *******v4; // stack - 0x438 | x28
  long *******v5; // stack - 0x438 | stack - 0x440 | x0 | x27 | x9
  long *****v6; // x24
  int v7; // stack - 0x4f0 | w23 | w8 | w9
  unsigned char v8; // stack - 0x120 | stack - 0x5e0 | stack - 0x600 | w21 | w23 | w28 | w8
  bool v9; // tmp
  char v10 [16]; // q0 | ram 0x10067b548 | ram 0x10067b549 | ram 0x10067b54a | ram 0x10067b54b | ram 0x10067b54c | ram 0x10067b54d | ram 0x10067b54e | ram 0x10067b54f | ram 0x10067b550 | ram 0x10067b551 | ram 0x10067b552 | ram 0x10067b553 | ram 0x10067b554 | ram 0x10067b555 | ram 0x10067b556 | ram 0x10067b557
  char v11 [16]; // q1 | ram 0x10067b590 | ram 0x10067b591 | ram 0x10067b592 | ram 0x10067b593 | ram 0x10067b594 | ram 0x10067b595 | ram 0x10067b596 | ram 0x10067b597 | ram 0x10067b598 | ram 0x10067b599 | ram 0x10067b59a | ram 0x10067b59b | ram 0x10067b59c | ram 0x10067b59d | ram 0x10067b59e | ram 0x10067b59f
  char v12 [16]; // q0 | ram 0x10067b59c | ram 0x10067b59d | ram 0x10067b59e | ram 0x10067b59f | ram 0x10067b5a0 | ram 0x10067b5a1 | ram 0x10067b5a2 | ram 0x10067b5a3 | ram 0x10067b5a4 | ram 0x10067b5a5 | ram 0x10067b5a6 | ram 0x10067b5a7 | ram 0x10067b5a8 | ram 0x10067b5a9 | ram 0x10067b5aa | ram 0x10067b5ab
  char v13 [16]; // q0 | q1 | stack - 0x4b0
  char v14 [8]; // q0 | q1 | ram 0x100680d98 | stack - 0x111 | stack - 0x116 | stack - 0x118 | stack - 0x120 | stack - 0x1af | stack - 0x1b0 | stack - 0x2c0 | stack - 0x4f0 | w8 | x1 | x21 | x24 | x26 | x8
  char v15 [16]; // d0 | d1 | q0 | q1 | ram 0x10067e890 | ram 0x10067e8d0 | stack - 0x118 | stack - 0x1a0 | stack - 0x1af | stack - 0x1b0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2c0 | stack - 0x4d8 | stack - 0x528 | stack - 0x530 | w10 | w9 | x1 | x26 | x27 | x28 | x8 | x9
  char v16 [16]; // tmp
  char v17 [16]; // stack - 0x29f
  char v18 [16]; // stack - 0x29f
  char v19 [16]; // stack - 0x29f
  char v20 [16]; // q0 | stack - 0x118 | stack - 0x120 | stack - 0x290 | stack - 0x2a0 | x1:x0
  char v21 [16]; // tmp
  char v22 [16]; // tmp
  char v23 [16]; // stack - 0x290 | stack - 0x2a8
  char v24 [16]; // tmp
  char v25 [16]; // tmp
  char v26 [16]; // tmp
  char v27 [16]; // tmp
  char v28 [16]; // tmp
  char v29 [16]; // tmp
  char v30 [16]; // tmp
  char v31 [16]; // tmp
  bool v32; // tmp
  long *******v33; // stack - 0x120 | stack - 0x1c0 | stack - 0x2b8 | stack - 0x2c0 | x1 | x22 | x8 | x9
  unsigned long v34; // s0 | stack - 0x119 | stack - 0x11b | stack - 0x11c | stack - 0x120 | stack - 0x4cc | w8
  char v35 [8]; // q1 | stack - 0x4d0 | w8 | x1 | x10 | x22 | x25 | x8
  char v36 [7]; // q0 | stack - 0x2bc | stack - 0x43c | stack - 0x440 | stack - 0x4ec | stack - 0x4ed | stack - 0x4f0 | w0 | w23 | w24 | w8 | x20 | x22 | x8
  unsigned int v37; // stack - 0x120 | stack - 0x43c | stack - 0x440 | stack - 0x4f0 | w8
  unsigned short v38; // stack - 0x118
  char v39 [16]; // q0 | q1 | stack - 0x4c0 | x1 | x28
  undefined6 *v40; // stack - 0x26f | stack - 0x538 | stack - 0x560 | w8 | x0 | x10 | x8 | x9
  long *******v41; // q0 | q1 | stack - 0x138 | stack - 0x238 | stack - 0x98
  long *v42; // q0 | stack - 0x119 | stack - 0x198 | stack - 0x297 | stack - 0x298 | stack - 0x2b8 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x22 | x23 | x24 | x28 | x8 | x9
  unsigned long v43; // stack - 0x4f8 | x0
  long *******v44 [2]; // stack - 0x548 | x8
  char v45 [8]; // d0 | q0 | q1 | stack - 0x2a0 | stack - 0x2c0 | w11 | x8
  long ******v46; // d1 | q1 | stack - 0x110 | stack - 0x180 | stack - 0x288 | stack - 0x438 | stack - 0x608 | stack - 0xd8 | stack - 0xe0 | x1 | x10 | x21 | x22
  long *******v47; // d1 | q0 | q1 | stack - 0x170 | stack - 0x178 | stack - 0x278 | stack - 0x628 | stack - 0xc8 | stack - 0xd0 | stack - 0xd8 | x13 | x24 | x8
  long *******v48; // stack - 0x118 | stack - 0x1b8 | stack - 0x2b0 | stack - 0x2c0 | x21 | x8 | x9
  unsigned char v49; // stack - 0x1b0
  long *******v50 [3]; // stack - 0x278 | stack - 0x78 | x24 | x8
  long *******v51; // stack - 0x118 | stack - 0x120 | stack - 0x2b8 | x0 | x21 | x22 | x24 | x28 | x8
  long *******v52; // stack - 0x110 | stack - 0x4c8 | w8 | x1 | x21 | x23 | x27 | x8
  long v53; // stack - 0x80 | x26
  unsigned long *v54; // stack - 0x500 | x0 | x8
  bool v55; // cy | tmpcy | w28
  bool v56; // tmpzr | zr
  bool v57; // tmpzr | w20 | w28 | w8 | zr
  unsigned int v58; // w0 | w8 | w9
  long *****v59; // stack - 0x2b0 | x0 | x20 | x21 | x22 | x23 | x28
  long *******v60; // stack - 0x110 | stack - 0x1b8 | stack - 0x278 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x438 | stack - 0x440 | stack - 0x5e0 | stack - 0x600 | stack - 0x78 | x0 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  long *******v61; // stack - 0x100 | stack - 0x110 | stack - 0x119 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x270 | stack - 0x290 | stack - 0x298 | stack - 0x2a0 | stack - 0x2b8 | stack - 0x438 | stack - 0x440 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x5c8 | stack - 0x5e8 | x0 | x1 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  long *******v62; // stack - 0x280 | stack - 0x438 | stack - 0x440 | stack - 0x610 | x0 | x12 | x27 | x8 | x9
  unsigned long v63; // x0
  long *******v64; // stack - 0x110 | stack - 0x118 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x278 | stack - 0x2b8 | stack - 0x438 | stack - 0x4c8 | stack - 0x4d0 | stack - 0x5e0 | stack - 0x638 | stack - 0x680 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  unsigned long *v65; // stack - 0x440 | stack - 0x4f0 | stack - 0x600 | x0 | x20 | x21 | x8 | x9
  undefined8 v66; // stack - 0x118 | stack - 0x440 | stack - 0x4c0 | stack - 0x4d0 | stack - 0x4f0 | x0 | x1 | x2 | x22 | x24 | x27 | x28
  long *******v67; // stack - 0x298 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x22 | x23 | x24 | x28 | x9
  long *******v68; // stack - 0x110 | stack - 0x2b8 | stack - 0x5e0 | stack - 0x680 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x28 | x9
  unsigned char v69; // w1
  long v70; // stack - 0x118 | stack - 0x120 | stack - 0x2b8 | stack - 0x440 | stack - 0x558 | stack - 0x80 | tmp_ldxn | x0 | x1 | x10 | x20 | x21 | x26 | x27 | x8 | x9
  long *******v71; // stack - 0x110 | stack - 0x288 | stack - 0x2a8 | stack - 0x438 | stack - 0x440 | stack - 0x608 | stack - 0x620 | stack - 0x680 | x0 | x1 | x10 | x20 | x21 | x22 | x23 | x24 | x26 | x28 | x8
  long *******v72; // stack - 0x110 | stack - 0x2a0 | stack - 0x438 | stack - 0x678 | x1 | x23 | x24 | x27 | x28
  unsigned long v73; // stack - 0x120 | stack - 0x2c0 | x0 | x1 | x2 | x25 | x27
  char v74; // w8
  unsigned short v75; // stack - 0x118 | w8
  unsigned int v76; // w8
  long ******v77; // stack - 0x2b8 | x1 | x11 | x20 | x21 | x23 | x8
  long ******v78; // stack - 0x2b8 | stack - 0x600 | x1 | x11 | x20 | x21 | x28 | x8 | x9
  char (*v79)[16]; // x20 | x8
  unsigned long v80; // x22 | x8 | x9
  long v81; // x0 | x1 | x10 | x20 | x26 | x8 | x9
  unsigned char v82; // w9
  unsigned char v83; // w9
  unsigned char v84; // stack - 0x290 | stack - 0x2b0 | stack - 0x5e8 | w12 | w9
  unsigned short v85; // w9
  unsigned int v86; // w9
  char *v87; // stack - 0x2a8 | x0 | x8 | x9
  unsigned long v88; // x9
  undefined6 *v89; // stack - 0x560 | x9
  unsigned long v90; // stack - 0x2a8 | stack - 0x5e8 | x20 | x22 | x27 | x8 | x9
  long *******v91; // x10
  bool v92; // w11
  long *******v93; // x12
  long *******v94; // x12
  long *******v95; // x12
  long *******v96; // x12
  long *******v97; // x12
  long *******v98; // x12
  long *******v99; // x12
  long *******v100; // x12
  long *******v101; // stack - 0x278 | stack - 0x628 | x13
  long *******v102; // x13
  long *******v103; // x13
  long *******v104; // x13
  long *******v105; // x13
  long *******v106; // x13
  long *******v107; // x13
  long *******v108; // x13
  long *******v109; // x13
  int v110; // stack - 0x4f0 | stack - 0x5e8 | w20 | w23 | w8 | w9
  long *****v111; // x21
  long *******v112; // stack - 0x1b8 | stack - 0x1c0 | stack - 0x278 | stack - 0x2b8 | stack - 0x440 | stack - 0x620 | x0 | x1 | x20 | x21 | x22 | x23 | x24 | x8
  long *******v113; // x12 | x22 | x26
  unsigned char v114; // stack - 0x270 | stack - 0x600 | w13 | w23 | w26 | w27 | w9
  long *******v115; // stack - 0x110 | stack - 0x440 | stack - 0x620 | x0 | x1 | x10 | x20 | x21 | x22 | x23 | x9
  unsigned int v116; // stack - 0x548 | w24 | w26 | w9
  undefined8 v117; // stack - 0x2b0 | stack - 0x2c0 | stack - 0x4d0 | x1 | x21 | x22 | x24 | x25 | x26
  long *******v118; // stack - 0x110 | stack - 0x2a0 | stack - 0x438 | x24 | x28
  long *******v119; // stack - 0x110 | stack - 0x290 | stack - 0x438 | stack - 0x440 | stack - 0x5c8 | x0 | x20 | x21 | x23 | x25 | x26 | x27 | x28 | x8 | x9
  char v120 [12]; // w1:x0
  char v121 [12]; // w1:x0
  unsigned long v122; // d0 | stack - 0x4d0 | stack - 0x608 | x12 | x8
  long v123; // stack - 0x558 | x1 | x10 | x8
  unsigned int v124; // stack - 0x26f | stack - 0x538 | stack - 0x560 | w8
  undefined3 v125; // stack - 0x534
  unsigned long v126; // d0 | d1 | stack - 0x530
  unsigned long v127; // q0 | q1 | stack - 0x528
  unsigned long v128; // d0 | stack - 0x520 | x8
  unsigned long v129; // q0 | stack - 0x518
  unsigned long v130; // stack - 0x290 | stack - 0x510 | x8 | x9
  char v131 [9]; // stack - 0x4e8 | stack - 0x4e9 | x21
  long *******v132; // stack - 0x430 | stack - 0x4e0 | x8
  unsigned int v133; // stack - 0x28f | stack - 0x2af | stack - 0x4d8 | w10 | w8
  undefined3 v134; // stack - 0x4d4
  unsigned long v135; // d1 | q0 | stack - 0x188 | stack - 0x420 | stack - 0x4a0 | stack - 0xe8 | x9
  unsigned long v136; // q1 | stack - 0x498
  unsigned long v137; // d0 | stack - 0x490
  unsigned long v138; // q0 | stack - 0x488
  long *******v139; // q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x1b8 | stack - 0x2a8 | stack - 0x438 | stack - 0x440 | stack - 0x608 | x0 | x1 | x10 | x21 | x22 | x24 | x27 | x28 | x8 | x9
  long *******v140; // d1 | stack - 0x110 | stack - 0x430 | x8 | x9
  long ******v141; // d0 | q1 | stack - 0x190 | stack - 0x428 | stack - 0xf0
  unsigned long v142; // q0 | stack - 0x188 | stack - 0x420 | stack - 0xe8 | x9
  char v143 [8]; // d1 | q2 | stack - 0x28f | stack - 0x290 | stack - 0x2af | stack - 0x2b0 | stack - 0x4d4 | stack - 0x4d5 | stack - 0x4d8 | w10 | w8 | w9 | x8
  long *******v144; // d0 | d1 | q1 | stack - 0x178 | stack - 0x180 | stack - 0x280 | stack - 0x610 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x12 | x8
  long *******v145; // d0 | d1 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x270 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x25 | x9
  long *******v146; // q0 | q1 | stack - 0x168 | stack - 0x268 | stack - 0xb8 | stack - 0xc8
  long *******v147; // d0 | stack - 0x160 | stack - 0x260 | stack - 0xb0 | stack - 0xc0
  long *******v148; // q0 | stack - 0x158 | stack - 0x258 | stack - 0xa8 | stack - 0xb8
  long *******v149; // d0 | d1 | stack - 0x150 | stack - 0x250 | stack - 0xa0 | stack - 0xb0
  long *******v150; // q0 | q1 | stack - 0x148 | stack - 0x248 | stack - 0x98 | stack - 0xa8
  long *******v151; // d0 | d1 | stack - 0x140 | stack - 0x240 | stack - 0x90 | stack - 0xa0 | w8 | x8
  long *******v152; // stack - 0x130 | stack - 0x230 | stack - 0x90 | x8 | x9
  char *v153; // stack - 0x220
  unsigned long v154; // stack - 0x218
  undefined7 v155; // stack - 0x1af
  long *******v156; // stack - 0x108 | stack - 0x1a8
  long *******v157; // d0 | q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x2a0 | stack - 0x438
  long *******v158; // d1 | q0 | stack - 0x198 | stack - 0x298 | stack - 0x2a0 | stack - 0xf8
  long ******v159; // d0 | d1 | q1 | stack - 0x190 | stack - 0x290 | stack - 0x298 | stack - 0x428 | stack - 0xf0
  unsigned long v160; // q0 | q1 | stack - 0x188 | stack - 0x288 | stack - 0x420 | stack - 0xe8 | x9
  long *******v161; // d0 | d1 | stack - 0x180 | stack - 0xe0 | x10
  long *******v162; // d1 | q0 | q1 | stack - 0x178 | stack - 0x288 | stack - 0xd8
  long *******v163; // d1 | q1 | stack - 0x170 | stack - 0x280 | stack - 0xd0
  long *******v164; // q1 | stack - 0x168 | stack - 0x278 | stack - 0xc8 | x9
  long *******v165; // d0 | stack - 0x160 | stack - 0x270 | stack - 0xc0
  long *******v166; // q0 | stack - 0x158 | stack - 0x268 | stack - 0xb8
  long *******v167; // d0 | d1 | stack - 0x150 | stack - 0x260 | stack - 0xb0
  long *******v168; // q0 | q1 | stack - 0x148 | stack - 0x258 | stack - 0xa8
  long *******v169; // d0 | d1 | stack - 0x140 | stack - 0x250 | stack - 0xa0
  long *******v170; // q0 | q1 | stack - 0x138 | stack - 0x248 | stack - 0x98
  long *******v171; // stack - 0x130 | stack - 0x240 | stack - 0x90 | x8 | x9
  undefined5 v172; // stack - 0x116
  char v173; // stack - 0x111
  long *******v174; // d0 | d1 | stack - 0x110 | stack - 0x1b0 | stack - 0x2c0 | stack - 0x4c8 | stack - 0x5e0 | x1 | x10 | x22 | x23 | x24 | x25 | x26 | x28 | x8 | x9
  long *******v175; // d0 | q0 | q1 | stack - 0x108 | stack - 0x1a8 | stack - 0x2b8 | stack - 0x440 | x23
  long *******v176; // d0 | q0 | stack - 0x100 | stack - 0x1a0 | stack - 0x2b0 | stack - 0x438 | x23
  long *******v177; // d1 | q0 | stack - 0x198 | stack - 0x2a8 | stack - 0x430 | stack - 0x4b0 | stack - 0xf8 | x8
  long ******v178; // d0 | d1 | q1 | stack - 0x190 | stack - 0x2a0 | stack - 0x428 | stack - 0xf0
  unsigned long v179; // q0 | q1 | stack - 0x188 | stack - 0x298 | stack - 0x420 | stack - 0xe8 | x9
  long *******v180; // d0 | d1 | stack - 0x180 | stack - 0x290 | stack - 0xe0 | x10
  long *******v181; // q0 | q1 | stack - 0x178 | stack - 0x288 | stack - 0xd8
  long *******v182; // d1 | stack - 0x170 | stack - 0x280 | stack - 0xd0
  long *******v183; // q1 | stack - 0x168 | stack - 0x278 | stack - 0xc8
  long *******v184; // d0 | stack - 0x160 | stack - 0x270 | stack - 0xc0
  long *******v185; // q0 | stack - 0x158 | stack - 0x268 | stack - 0xb8
  long *******v186; // d0 | d1 | stack - 0x150 | stack - 0x260 | stack - 0xb0
  long *******v187; // q0 | q1 | stack - 0x148 | stack - 0x258 | stack - 0xa8
  long *******v188; // d0 | d1 | stack - 0x140 | stack - 0x250 | stack - 0xa0
  long *******v189; // q0 | q1 | stack - 0x138 | stack - 0x248 | stack - 0x98
  long *******v190; // stack - 0x130 | stack - 0x240 | stack - 0x90 | x8 | x9
  
  v119 = (long *******)&a1[3][8];
  v77 = *v119;
  if (v77 == (long ******)0xffffffffffffffff) {
    if (a1[3][3] & 1) goto label_10001afb8;
label_10001b024:
    v57 = 0;
    v70 = *(long *)&a1[1][8];
label_10001b090:
    if (v70 != -1) {
      if (*(long *)&a1[2][8]) {
        __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v33,*(unsigned long *)a1[2],*(long *)&a1[2][8]);
        if ((long *******)v33 == (long *******)0xffffffffffffffff) {
          v139 = *(long ********)&a1[2][8];
          v68 = (long *******)v48;
          goto label_10001bb3c;
        }
        v174 = (long *******)CONCAT71(v155,v49);
        ((char *)&v34)[7] = (char)((unsigned long)v33 >> 0x38);
        *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v33 >> 0x28);
        ((char *)&v34)[4] = (char)((unsigned long)v33 >> 0x20);
        *(unsigned int *)&v34 = (unsigned int)v33;
        v173 = (unsigned long)v48 >> 0x38;
        v172 = (undefined5)((unsigned long)v48 >> 0x10);
        v38 = (unsigned short)v48;
        if (!(a1[3][3] & 1)) {
          v114 = a1[3][0];
          goto label_10001b5f4;
        }
label_10001b0f8:
        v77 = (long ******)0x2;
        v72 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
        v68 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
        v64 = v174;
        goto label_10001b108;
      }
      v139 = NULL;
      v68 = (long *******)0x1007602d8;
label_10001bb3c:
      ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)*(unsigned long *)a1[2] >> 0x20);
      *(unsigned int *)&v37 = (unsigned int)*(unsigned long *)a1[2];
      v52 = (long *******)__RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v35 = (char[8])&v37;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,v35);
      v68 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v68,v14);
label_10001b628:
      a0[1] = (long *****)v68;
      *(char *)a0 = 1;
      goto label_10001b64c;
    }
    v114 = a1[3][0];
    if (v114 & 1) { // branch-flip
      v66 = 0;
label_10001b0c4:
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths22channel_data_directory(v14,v66);
      v68 = v51;
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&v34,v51,*(unsigned long *)v15);
      if (*(unsigned long *)v14)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,*(unsigned long *)v14,1);
      if (v57) goto label_10001b0f8;
    }
    else {
      if (a1[3][1] & 1) {
        v66 = 1;
        goto label_10001b0c4;
      }
      if (a1[3][2] == '\x01') {
        v66 = 2;
        goto label_10001b0c4;
      }
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v14);
      v68 = v51;
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&v34,v51,*(unsigned long *)v15);
      if (*(unsigned long *)v14)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,*(unsigned long *)v14,1);
      if (v57) goto label_10001b0f8;
      v114 = 0;
    }
label_10001b5f4:
    v77 = (long ******)(unsigned long)((unsigned char)(v70 != -1 | v114 | a1[3][1] | a1[3][2]) & 1);
    v72 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
    v68 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
    v64 = v174;
label_10001b108:
    v174 = v64;
    if (v72 == (long *******)0xffffffffffffffff) {
      goto label_10001b628;
    }
    v78 = *v119;
    if (v78 != (long ******)0xffffffffffffffff) {
      v61 = (long *******)&v33;
      v70 = (long)v78 + 0x7fffffffffffffea;
      if (v78 <= (long ******)0x8000000000000015)
        v70 = 5;
      v110 = (int)v77; // branch-flip
      if (4 <= v70) {
        if (v70 <= 5) {
          if (v70 != 4) {
            if (0 <= (long)v78)
              v78 = (long ******)0x14;
            (*(void *)(*(unsigned short *)((long)v78 * 2 + 0x10067ad62) * 4UL + 0x10001ba9c))(); // jump-as-call
            return;
          }
          v70 = *(long *)a1[4];
          v66 = *(unsigned long *)*(char (*)[16])&a1[4][8];
          v114 = a1[5][8];
          v8 = a1[5][9];
          v35._0_6_ = *(void *)&a1[5][10];
          if (*(long *)*a1 != -1) { // branch-flip
            v87 = (char *)0x10067bb83;
            v73 = 0x23;
          }
          else {
            v61 = *(long ********)a1[6];
            v73 = *(unsigned long *)&a1[6][8];
            if ((v70 == -1) || (v114)) {
              if (v70 == -1) {
                v112 = (long *******)0xffffffffffffffff;
                v84 = 0xff;
                v60 = (long *******)0xffffffffffffffff;
                v71 = v68;
label_10001c540:
                if (3 <= v114) { // branch-flip
                  if (v114 != 3) { // branch-flip
                    if (v114 == 4) {
                      *(long *******)v45 = 0x8000000000000004;
                      goto label_10001cd20;
                    }
                    ((char *)&v34)[4] = SUB161(*(unsigned __int128 *)v35,3);
                    v34._1_3_ = SUB163(*(unsigned __int128 *)v35,0);
                    *(unsigned int *)&v34 = CONCAT31(SUB83(v34,1),v8);
                    *(unsigned short *)((char *)&v34 + 5) = *(unsigned short *)&v35[4];
                    v172 = (undefined5)((unsigned long)v61 >> 0x18);
                    v38 = (unsigned long)v61 >> 8;
                    ((char *)&v34)[7] = SUB81(v61,0);
                    v173 = v73;
                    __RNvXsC_NtCshxvaOLs88l5_5alloc6stringNtCsghpBqRFaYSg_4uuid4UuidNtB5_12SpecToString14spec_to_stringCs40CL2fjZNU_5delta(v14,&v34);
                    v134 = SUB163(*(unsigned __int128 *)v15,5);
                    v61 = v51;
                    v133 = *(unsigned int *)&v15[1];
                    v84 = v15[0];
                  }
                  else {
                    v84 = v8 & 1;
                    *(long *******)v14 = 0x8000000000000003;
                  }
label_10001cd0c:
                  *(long *******)v45 = *(long *******)v14;
                }
                else {
                  if (!v114) {
                    *(long *******)v14 = 0x8000000000000000;
                    goto label_10001cd0c;
                  }
                  *(long *******)v45 = (v114 != 1) ? 0x8000000000000002 : 0x8000000000000001; // branch-flip
                }
label_10001cd20:
                v51 = v112;
                *(unsigned long *)v14 = 0x800000000000000c;
                *(unsigned long *)&v15[8] = (unsigned long)v71;
                *(unsigned long *)v15 = (unsigned long)v60;
                v42 = v61;
                *(unsigned int *)&v143[1] = v133;
                v143[0] = v84;
                memcpy(&v143[5],&v134,3);
                v143[4] = ((char *)&v133)[3];
                v153 = "db";
                v154 = 2;
                ((char *)&v34)[7] = 0;
                *(unsigned short *)((char *)&v34 + 5) = 0;
                ((char *)&v34)[4] = 1;
                *(unsigned int *)&v34 = 0x7e0408;
                __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v33,v14,"db",2,v68,v64,v77,&v34);
                if ((long *******)v33 != (long *******)0xfffffffffffffffe) {
                  v174 = (long *******)CONCAT71(v155,v49);
                  v173 = (unsigned long)v48 >> 0x38;
                  v172 = (undefined5)((unsigned long)v48 >> 0x10);
                  v38 = (unsigned short)v48;
                  ((char *)&v34)[7] = (char)((unsigned long)v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)v33;
                  goto label_10001bd70;
                }
                a0[1] = (long *****)v48;
                goto label_10001cdac;
              }
              *(unsigned __int128 *)v20 = *(char (*)[16])&a1[4][8];
              v174 = SUB168(*(unsigned __int128 *)v20,8);
              v173 = SUB161(*(unsigned __int128 *)v20,7);
              v172 = SUB165(*(unsigned __int128 *)v20,2);
              v38 = SUB162(*(unsigned __int128 *)v20,0);
              ((char *)&v34)[7] = (char)((unsigned long)v70 >> 0x38);
              *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v70 >> 0x28);
              ((char *)&v34)[4] = (char)((unsigned long)v70 >> 0x20);
              *(unsigned int *)&v34 = (unsigned int)v70;
              if (v174) // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(v14,SUB168(*(unsigned __int128 *)v20,0),v174);
              else {
                v51 = (long *******)0x1007602d8;
                *(unsigned long *)v14 = 0xffffffffffffffff;
              }
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs82bWklYMk3w_3std4path7PathBufNtNtNtBD_2io5error5ErrorEINtB5_7ContextB1a_B1J_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCNvCs40CL2fjZNU_5delta22current_cli_executable0EB3p_(&v33,v14,&v34);
              v84 = v82;
              if (v70) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                v84 = v83;
              }
              if ((long *******)v33 != (long *******)0xffffffffffffffff) {
                v60 = (long *******)v48;
                v112 = (long *******)v33;
                v71 = (long *******)CONCAT71(v155,v49);
                goto label_10001c540;
              }
              a0[1] = (long *****)v48;
              v57 = 0;
              *(char *)a0 = 1;
              v2 = 1;
              goto label_10001ee70;
            }
            v87 = (char *)0x10067bba6;
            v73 = 0x39;
          }
          a0[1] = (long *****)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(v87,v73);
          *(char *)a0 = 1;
          if (0xfffffffffffffffe <= (unsigned long)(v70 - 1U)) { // branch-flip
            v57 = 0;
            v56 = 1;
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
            v57 = 0;
            v56 = 1;
          }
label_10001e008:
          v32 = 1;
          v92 = 1;
          goto label_10001f7c8;
        }
        if (v70 == 6) {
          *(unsigned __int128 *)v13 = a1[6];
          v135 = *(unsigned long *)a1[7];
          v136 = *(unsigned long *)&a1[7][8];
          v137 = *(unsigned long *)a1[8];
          v138 = *(unsigned long *)&a1[8][8];
          *(unsigned __int128 *)v35 = a1[4];
          *(unsigned __int128 *)v39 = a1[5];
          v61 = (long *******)0x10067eb58;
          v33 = (void *)0x10067eb58;
          v48 = (void *)0x8;
          if (*(long *)*a1 != -1) { // branch-flip
            ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
            ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
            *(unsigned int *)&v34 = (unsigned int)&v33;
            v66 = 0x10072c15a;
label_10001df88:
            v173 = '\0';
            v172 = 0x10008;
            v38 = 0xadcc;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
            *(unsigned short *)&v46 = 0xf00;
            *(unsigned long *)v143 = 0x12;
            v42 = &dat_10067ae81;
            *(unsigned long *)&v21[8] = 0;
            *(unsigned long *)v21 = (unsigned long)v51;
            *(unsigned __int128 *)v14 = *(unsigned __int128 *)v21 << 0x40;
            a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
            *(char *)a0 = 1;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta15WorktreeCommandEBD_(v35);
          }
          else {
            if (v110 == 2) {
              ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
              *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
              ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
              *(unsigned int *)&v34 = (unsigned int)&v33;
              v66 = 0x10072c175;
              goto label_10001df88;
            }
            v78 = *(long *******)a1[4];
            v117 = *(char (*)[8])&a1[4][8];
            v60 = *(long ********)a1[5];
            v4 = *(long ********)&a1[5][8];
            v112 = *(long ********)a1[6];
            v5 = *(long ********)&a1[6][8];
            v71 = *(long ********)a1[7];
            v62 = *(long ********)&a1[7][8];
            v101 = *(long ********)a1[8];
            v114 = a1[8][8];
            v115 = (long *******)(unsigned long)v114;
            v80 = (unsigned long)v78 ^ 0x8000000000000000;
            v90 = v80;
            if (0 <= (long)v78)
              v90 = 5;
            v67 = v112; // branch-flip
            v118 = v4;
            if (3 <= (long)v90) {
              if (v90 == 3) {
                v78 = (long ******)0x8000000000000003;
                goto label_10001dbb4;
              }
              if (v90 == 4) {
                if (v71) { // branch-flip
                  __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v34,v5,v71);
                  v67 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  v115 = v174;
                  if (v67 == (long *******)0xffffffffffffffff) {
                    goto label_100020958;
                  }
                }
                else {
                  v61 = (long *******)0x1007602d8;
label_100020958:
                  ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v5 >> 0x20);
                  *(unsigned int *)&v37 = (unsigned int)v5;
                  v33 = (long *******)&v37;
                  v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  v139 = v71;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&v33);
                  v61 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v61,v14);
                  v67 = (long *******)0xffffffffffffffff;
                  v115 = v91;
                }
                v71 = v115;
                v115 = v112;
                if (v112) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v112,1);
                  v115 = v61;
                }
                if (v67 != (long *******)0xffffffffffffffff) {
                  v78 = (long ******)(((unsigned long)v62 & 1) + 0x8000000000000004);
                  v62 = v113;
                  goto label_10001dbb4;
                }
                if (!v117) goto label_10001df50;
                goto label_10001def4;
              }
              if (v5) { // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v34,v112,v5);
                v118 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                v67 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                v61 = v174;
                if (v118 == (long *******)0xffffffffffffffff) {
                  goto label_100020a0c;
                }
              }
              else {
                v67 = (long *******)0x1007602d8;
label_100020a0c:
                ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v112 >> 0x20);
                *(unsigned int *)&v37 = (unsigned int)v112;
                v33 = (long *******)&v37;
                v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v139 = v5;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&v33);
                v67 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v67,v14);
                v118 = (long *******)0xffffffffffffffff;
                v61 = v119;
              }
              if (v4)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v112,v4,1);
              if (v118 != (long *******)0xffffffffffffffff) { // branch-flip
                if (v78 != (long ******)0xffffffffffffffff) goto label_10001dbd8;
              }
              else {
                if (v78)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v117,v78,1);
                v61 = v67;
                if (&((char *)v71)[-1] <= (char *)0xfffffffffffffffd) {
label_10001df40:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v62,v71,1);
                  v61 = v67;
                }
label_10001df50:
                v117 = (char[8])v61;
              }
              a0[1] = (long *****)v117;
              *(char *)a0 = 1;
            }
            else {
              v61 = v5;
              if (v90) {
                if (v90 == 1) {
                  v36._0_3_ = SUB43(*(unsigned int *)&a1[8][9],0);
                  *(unsigned int *)&v36[3] = *(unsigned int *)&a1[8][0xc];
                  v78 = (long ******)0x8000000000000001;
                  goto label_10001dbb4;
                }
                if (v4) { // branch-flip
                  __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v34,v60,v4);
                  v113 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  v118 = v174;
                  if (v113 == (long *******)0xffffffffffffffff) {
                    goto label_1000209b0;
                  }
                }
                else {
                  v61 = (long *******)0x1007602d8;
label_1000209b0:
                  ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v60 >> 0x20);
                  *(unsigned int *)&v37 = (unsigned int)v60;
                  v33 = (long *******)&v37;
                  v48 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  v139 = v4;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c889,&v33);
                  v61 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v61,v14);
                  v113 = (long *******)0xffffffffffffffff;
                  v118 = v4;
                }
                if (v117)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
                if (v113 != (long *******)0xffffffffffffffff) {
                  v78 = (long ******)0x8000000000000002;
                  v60 = v61;
                  v61 = v5;
                  v115 = v112;
                  v117 = (char[8])v113;
                  goto label_10001dbb4;
                }
                if (&((char *)v112)[-1] > (char *)0xfffffffffffffffd) goto label_10001df50;
                v60 = v5;
                v117 = (char[8])v112;
label_10001def4:
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
                goto label_10001df50;
              }
              if (v4) { // branch-flip
                __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(v14,v60,v4);
                v115 = v112;
              }
              else {
                v51 = (long *******)0x1007602d8;
                *(unsigned long *)v14 = 0xffffffffffffffff;
              }
              if (v117)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v117,1);
              if (*(unsigned long *)v14 == 0xffffffffffffffff) {
                v67 = (long *******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v51);
                v61 = v67;
                if (!v112) goto label_10001df50;
                v62 = v5;
                v71 = v112;
                goto label_10001df40;
              }
              v78 = (long ******)0x8000000000000000;
              v60 = v51;
              v117 = *(unsigned long *)v14;
              v118 = (long *******)*(unsigned long *)v15;
label_10001dbb4:
              v114 = (unsigned char)v115;
              v40._0_7_ = SUB167(*(unsigned __int128 *)v36,0);
              v80 = (unsigned long)v78 & 0x7fffffffffffffff;
label_10001dbd8:
              v125 = (undefined3)((unsigned long)v40 >> 0x20);
              v70 = 6;
              if (0 <= (long)v78)
                v80 = 6;
              v124 = *(unsigned int *)&v40; // branch-flip
              if (4 <= (long)v80) {
                if (2 <= v80 - 4) { // branch-flip
                  if (v80 != 6) {
                    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: thread mounts have their own subcommandsspecify only one path or URLorgcurrentswitchinvitecalled `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0xa5,0x10075d558);
                    v77 = v78;
                    v72 = v118;
                    v119 = v61;
                    v68 = (long *******)v117;
                    v60 = (long *******)a0;
                    goto label_100021854;
                  }
                  v89 = &dat_10067ba3c;
                  v70 = 7;
                }
                else {
                  v89 = &dat_10067ba37;
label_10001dc6c:
                  v70 = 5;
                }
              }
              else if (2 <= (long)v80) { // branch-flip
                if (v80 != 2) { // branch-flip
                  v89 = &dat_10067ebb8;
                  v70 = 4;
                }
                else {
                  v89 = &dat_10067ba2b;
                  v70 = 6;
                }
              }
              else {
                if (v80) {
                  v89 = &dat_10067ba43;
                  goto label_10001dc6c;
                }
                v89 = &dat_10067ba31;
              }
              *(unsigned long *)&v15[8] = (unsigned long)v60;
              *(unsigned long *)v15 = v117;
              v42 = v67;
              *(unsigned long *)v45 = (char[8])v118;
              v46 = v71;
              *(unsigned long *)v143 = (char[8])v61;
              v145._0_5_ = CONCAT41(*(unsigned int *)&v40,v114);
              v145 = (long *******)CONCAT44((int)((unsigned long)v40 >> 0x18),(unsigned int)v145);
              v51 = (long *******)v78;
              *(unsigned long *)v14 = 0x8000000000000004;
              *(void **)&v131[1] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
              *(undefined6 ***)v36 = &v40;
              v40 = v89;
              v123 = v70;
              v144 = v62;
              v47 = v101;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v37,0x10072c4a6,v36);
              v60 = v139;
              v70 = CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37);
              ((unsigned int *)&v37)[1] = 1;
              *(unsigned int *)&v37 = 0x7e0408;
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v34,v14,v139,v140,v68,v64,v77,&v37);
              v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
              v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
              if (v64 != (long *******)0xfffffffffffffffe) { // branch-flip
                v167 = v186;
                v168 = v187;
                v169 = v188;
                v170 = v189;
                v171 = v190;
                v159 = v178;
                v160 = v179;
                v161 = v180;
                v162 = v181;
                v165 = v184;
                v166 = v185;
                v163 = v182;
                v164 = v183;
                v158 = (long *******)v177;
                v157 = v176;
                v156 = (long *******)v175;
                v155 = (undefined7)((unsigned long)v174 >> 8);
                v49 = (unsigned char)v174;
                v33 = (void *)v64;
                v48 = (void *)v61;
                if (v70)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
                if (v64 != (long *******)0xffffffffffffffff) { // branch-flip
                  if (0x8000000000000006 <= v64) { // branch-flip
                    a0[1] = (long *****)__RNvCs40CL2fjZNU_5delta17unexpected_result("worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode\r",8);
                    *(char *)a0 = 1;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(&v33);
                  }
                  else {
                    v147 = v165;
                    v148 = v166;
                    v149 = v167;
                    v150 = v168;
                    v151 = v169;
                    v41 = v170;
                    v152 = v171;
                    v42 = v158;
                    *(unsigned long *)v45 = (char[8])v157;
                    v46 = (long *******)v160;
                    *(unsigned long *)v143 = (char[8])v159;
                    v144 = v161;
                    v47 = v162;
                    v145 = v163;
                    v146 = v164;
                    v51 = (long *******)v48;
                    *(unsigned long *)v14 = (char[8])v33;
                    memcpy(&v15[1],&v155,7);
                    v15[0] = v49;
                    *(unsigned long *)&v15[8] = (unsigned long)v156;
                    v59 = (long *****)__RNvCs40CL2fjZNU_5delta24validate_worktree_result(v40,v123,v33);
                    if (v59) { // branch-flip
                      a0[1] = v59;
                      *(char *)a0 = 1;
                    }
                    else {
                      v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(0);
                      ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v66 >> 0x20);
                      *(unsigned int *)&v37 = (unsigned int)v66;
                      v66 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&v37);
                      *(unsigned long *)v36 = (undefined6 **)v66;
                      __RNvCs40CL2fjZNU_5delta22render_worktree_result(&v34,v14,(unsigned char)a1[0xc][1]);
                      v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                      v59 = (long *****)CONCAT17(v173,CONCAT52(v172,v38));
                      if (v70 != -1) { // branch-flip
                        v81 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v59,v174);
                        if (!v81) {
                          if (v70)
                            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v70,1);
                          v110 = *(int *)&(*(unsigned long **)v36)[2];
                          *(int *)&(*(unsigned long **)v36)[2] = v110 + -1;
                          if (!(v110 + -1)) {
                            (*(unsigned long **)v36)[1] = NULL;
                            __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(**(unsigned long **)v36);
                          }
                          *(unsigned short *)a0 = 0;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v14);
                          goto label_100021410;
                        }
                        a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v81);
                        *(char *)a0 = 1;
                        if (v70)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v70,1);
                      }
                      else {
                        a0[1] = v59;
                        *(char *)a0 = 1;
                      }
                      v110 = *(int *)&(*(unsigned long **)v36)[2];
                      *(int *)&(*(unsigned long **)v36)[2] = v110 + -1;
                      if (!(v110 + -1)) {
                        (*(unsigned long **)v36)[1] = NULL;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(**(unsigned long **)v36);
                      }
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v14);
                  }
                }
                else {
                  a0[1] = (long *****)__RNvCs40CL2fjZNU_5delta17unexpected_result("worktreecontractkeywordsquestionKEYWORDSQUESTIONMESSAGESREVISIONLOGIN_IDdatabaseDATABASEcode\r",8);
                  *(char *)a0 = 1;
                }
              }
              else {
                a0[1] = (long *****)v61;
                *(char *)a0 = 1;
                if (v70)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
              }
            }
          }
          v56 = 0;
label_10001dfe4:
          v57 = 1;
          goto label_10001e008;
        }
        if (v70 != 7) { // branch-flip
          if (*(long *)a1[4] != -1) {
            v92 = 0;
            v32 = 1;
            goto label_10001b9bc;
          }
          v9 = 0;
          v55 = 1;
          v79 = (char (*)[16])&a1[4][8];
          v70 = *(long *)*v79;
          v66 = *(unsigned long *)a1[5];
          if (*(long *)*a1 != -1) goto label_10001bea0;
label_10001b194:
          v174 = *(long ********)v79[1];
          ((char *)&v34)[7] = (char)((unsigned long)v70 >> 0x38);
          *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v70 >> 0x28);
          ((char *)&v34)[4] = (char)((unsigned long)v70 >> 0x20);
          *(unsigned int *)&v34 = (unsigned int)v70;
          v173 = (unsigned long)v66 >> 0x38;
          v172 = (undefined5)((unsigned long)v66 >> 0x10);
          v38 = (unsigned short)v66;
          __RNvCs40CL2fjZNU_5delta21normalize_open_target(&v33,&v34);
          if ((long *******)v33 != (long *******)0xfffffffffffffffe) {
            memcpy(&v15[9],&v155,7);
            v15[8] = v49;
            v51 = (long *******)v33;
            *(unsigned long *)v14 = 0x8000000000000000;
            *(unsigned long *)v15 = (unsigned long)v48;
            v45[0] = a1[0xc][0] ^ 1;
            v153 = &dat_10067ebbc;
            v154 = 4;
            ((char *)&v34)[7] = 0;
            *(unsigned short *)((char *)&v34 + 5) = 0;
            ((char *)&v34)[4] = 1;
            *(unsigned int *)&v34 = 0x7e0408;
            __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v33,v14,0x10067ebbc,4,v68,v64,v77,&v34);
            if ((long *******)v33 != (long *******)0xfffffffffffffffe) { // branch-flip
              v184 = v165;
              v185 = v166;
              v186 = v167;
              v187 = v168;
              v188 = v169;
              v189 = v170;
              v190 = v171;
              v176 = v157;
              v177 = (void *)v158;
              v178 = v159;
              v179 = v160;
              v180 = v161;
              v181 = v162;
              v182 = v163;
              v183 = v164;
              v174 = (long *******)CONCAT71(v155,v49);
              v173 = (unsigned long)v48 >> 0x38;
              v172 = (undefined5)((unsigned long)v48 >> 0x10);
              v38 = (unsigned short)v48;
              ((char *)&v34)[7] = (char)((unsigned long)v33 >> 0x38);
              *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v33 >> 0x28);
              ((char *)&v34)[4] = (char)((unsigned long)v33 >> 0x20);
              *(unsigned int *)&v34 = (unsigned int)v33;
              v175 = (void *)v156;
              if ((long *******)v33 != (long *******)0xffffffffffffffff) {
                v87 = &((char *)v33)[0x7ffffffffffffffa];
                if (v33 <= (long *******)0x8000000000000005)
                  v87 = (char *)0x5;
                if (4 <= (long)v87) { // branch-flip
                  if (v87 != (char *)0x4) { // branch-flip
                    if (v87 == (char *)0x5)
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                  }
                  else {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                  }
                }
                else if (v87 != (char *)0x2) { // branch-flip
                  if (v87 == (char *)0x3)
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                }
              }
              *(unsigned short *)a0 = 0;
            }
            else {
              a0[1] = (long *****)v48;
              *(char *)a0 = 1;
            }
            goto label_100021410;
          }
          a0[1] = (long *****)v48;
          *(char *)a0 = 1;
        }
        else {
          v55 = 0;
          v9 = 1;
          v79 = &a1[4];
          v70 = *(long *)*v79;
          v66 = *(unsigned long *)&a1[4][8];
          if (*(long *)*a1 == -1) goto label_10001b194;
label_10001bea0:
          a0[1] = (long *****)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta("specify only one path or URLorgcurrentswitchinvitecalled `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0x1c);
          *(char *)a0 = 1;
          if ((unsigned long)(v70 - 1U) <= 0xfffffffffffffffd)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
        }
        v32 = 1;
        v2 = 1;
        v56 = 1;
        v57 = 1;
        v92 = 1;
      }
      else {
        if (v70 <= 1) {
          if (v70) { // branch-flip
            v114 = a1[4][0];
            v70 = *(long *)*a1;
            v8 = a1[0xc][1];
            v59 = (long *****)(unsigned long)v8;
            if (2 <= v114) { // branch-flip
              if (v114 == 2) {
                v78 = *(long *******)&a1[4][8];
                v61 = *(long ********)a1[5];
                v90 = *(unsigned long *)&a1[5][8];
                v33 = (void *)0x10067b39c;
                v48 = (void *)0x9;
                if (v70 != -1) { // branch-flip
                  ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)&v33;
                  v66 = 0x10072c15a;
label_1000204c4:
                  v173 = '\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
                  *(unsigned short *)&v46 = 0xf00;
                  *(unsigned long *)v143 = 0x12;
                  v42 = &dat_10067ae81;
                  *(unsigned long *)&v24[8] = 0;
                  *(unsigned long *)v24 = (unsigned long)v51;
                  *(unsigned __int128 *)v14 = *(unsigned __int128 *)v24 << 0x40;
                  a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                  *(char *)a0 = 1;
                }
                else {
                  if (v110 == 2) {
                    ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                    *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                    ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                    *(unsigned int *)&v34 = (unsigned int)&v33;
                    v66 = 0x10072c175;
                    goto label_1000204c4;
                  }
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs40CL2fjZNU_5delta(v14,v90,0,1,1);
                  v60 = v51;
                  if (*(unsigned long *)v14 == 1) {
label_100021854:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v60,*(unsigned long *)v15);
                    v112 = (long *******)v77;
                    v64 = v68;
                    v78 = (long ******)v60;
label_100021860:
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v112,*(unsigned long *)v15);
                    v68 = v64;
                    a0 = v78;
label_10002186c:
                    v61 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b712,0x2c);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&v33);
label_10001c968:
                    a0[1] = (long *****)v61;
                    goto label_10001c96c;
                  }
                  if (v90)
                    memcpy((void *)*(unsigned long *)v15,v61,v90);
                  *(unsigned long *)&v15[8] = v90;
                  *(unsigned long *)v14 = 0x8000000000000008;
                  *(unsigned long *)v35 = (char[8])INSTANCE;
                  __RNvCs40CL2fjZNU_5delta20request_auth_attempt(&v34,v14,"auth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",9,v68,v64,v77,v35);
                  v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v60 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  if (v64 != (long *******)0xffffffffffffffff) { // branch-flip
                    v155 = (undefined7)((unsigned long)v174 >> 8);
                    v49 = (unsigned char)v174;
                    v156 = (long *******)v175;
                    v158 = (long *******)v177;
                    v157 = v176;
                    v160 = v179;
                    v159 = v178;
                    v161 = v180;
                    v33 = (void *)v64;
                    v48 = (void *)v60;
                    __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(a0,&v33,v8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v33);
                  }
                  else {
                    a0[1] = (long *****)v60;
                    *(char *)a0 = 1;
                  }
                }
                if (!v78) goto label_100021410;
label_100020590:
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v78,1);
                goto label_100021410;
              }
              if (v114 == 3) {
                v78 = *(long *******)&a1[4][8];
                v61 = *(long ********)a1[5];
                v60 = *(long ********)&a1[5][8];
                v33 = (void *)0x10067b3c0;
                v48 = (void *)0xb;
                if (v70 != -1) { // branch-flip
                  ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)&v33;
                  v66 = 0x10072c15a;
label_100020538:
                  v173 = '\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
                  *(unsigned short *)&v46 = 0xf00;
                  *(unsigned long *)v143 = 0x12;
                  v42 = &dat_10067ae81;
                  *(unsigned long *)&v25[8] = 0;
                  *(unsigned long *)v25 = (unsigned long)v51;
                  *(unsigned __int128 *)v14 = *(unsigned __int128 *)v25 << 0x40;
                  a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                  *(char *)a0 = 1;
                }
                else {
                  if (v110 == 2) {
                    ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                    *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                    ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                    *(unsigned int *)&v34 = (unsigned int)&v33;
                    v66 = 0x10072c175;
                    goto label_100020538;
                  }
                  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCs40CL2fjZNU_5delta(v14,v60,0,1,1);
                  v112 = v51;
                  if (*(unsigned long *)v14 == 1) goto label_100021860;
                  if (v60)
                    memcpy((void *)*(unsigned long *)v15,v61,(unsigned long)v60);
                  *(unsigned long *)&v15[8] = (unsigned long)v60;
                  *(unsigned long *)v14 = 0x8000000000000009;
                  *(unsigned long *)v35 = (char[8])INSTANCE;
                  v66 = __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v34,v14,"auth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb,v68,v64,v77,v35);
                  v75 = v38;
                  v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v112 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  if (v64 != (long *******)0xfffffffffffffffe) { // branch-flip
                    v167 = v186;
                    v168 = v187;
                    v169 = v188;
                    v170 = v189;
                    v171 = v190;
                    v159 = v178;
                    v160 = v179;
                    v161 = v180;
                    v162 = v181;
                    v165 = v184;
                    v166 = v185;
                    v163 = v182;
                    v164 = v183;
                    v158 = (long *******)v177;
                    v157 = v176;
                    v156 = (long *******)v175;
                    v155 = (undefined7)((unsigned long)v174 >> 8);
                    v49 = (unsigned char)v174;
                    v33 = (void *)v64;
                    v48 = (void *)v112;
                    if (v64 == (long *******)0xffffffffffffffff) {
                      v112 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b6e6,0x2c);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&v33);
                      goto label_10001b8bc;
                    }
                    if (v64 != (long *******)0x800000000000000c) {
                      v112 = (long *******)__RNvCs40CL2fjZNU_5delta17unexpected_result("auth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb);
                      if (0x8000000000000006 <= v64) { // branch-flip
                        if (-0x7ffffffffffffff6 <= (long)v64) { // branch-flip
                          if (v64 != (long *******)0x800000000000000a) { // branch-flip
                            if (v64 == (long *******)0x800000000000000b) goto label_100021550;
                          }
                          else {
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v48);
                          }
                        }
                        else if (v64 != (long *******)0x8000000000000008) { // branch-flip
                          if (v64 == (long *******)0x8000000000000009)
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v48);
                        }
                        else {
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v48);
                        }
                      }
                      else {
label_100021550:
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                      }
                      goto label_10001b8bc;
                    }
                    v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v66);
                    *(unsigned long *)v36 = (undefined6 **)v66;
                    v40 = (undefined6 *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v36);
                    ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v61 >> 0x20);
                    *(unsigned int *)&v37 = (unsigned int)v61;
                    v139 = v60; // branch-flip
                    if (v8 & 1) {
                      v49 = (unsigned char)v75 & 1;
                      v33 = (void *)v61;
                      v48 = (void *)v60;
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                      if (!v70) goto label_100022380;
                      ((char *)&v34)[7] = 0;
                      *(unsigned short *)((char *)&v34 + 5) = 0;
                      ((char *)&v34)[4] = 0;
                      *(unsigned int *)&v34 = 0x80;
                      v173 = (unsigned long)v70 >> 0x38;
                      v172 = (undefined5)((unsigned long)v70 >> 0x10);
                      v38 = v70;
                      v174 = NULL;
                      v51 = (long *******)0x10067aea8;
                      *(unsigned long *)v14 = (char[8])&v34;
                      memcpy(&v15,&dat_10067e8d0,0x10);
                      v19[0xf] = 0;
                      memcpy(&v19,&v45[1],0xf);
                      *(unsigned __int128 *)v45 = *(unsigned __int128 *)v19 << 8;
                      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(&v34,"{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",1);
                      *(unsigned short *)v35 = 0x100;
                      v52 = (long *******)v14;
                      v70 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeReECs40CL2fjZNU_5delta(v35,"login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8,&v33);
                      if (v70) { // branch-flip
label_1000211cc:
                        v81 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                        if (v81)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v81,1);
                      }
                      else {
                        if (v35[0] == '\x01') {
                          v70 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value();
                          goto label_1000211cc;
                        }
                        v70 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryebECs40CL2fjZNU_5delta(v35,"cancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",9,&v49);
                        if (v70) goto label_1000211cc;
                        if ((!(v35[0] & 1)) && (v35[1])) {
                          v64 = v52;
                          v111 = (long *****)*v52;
                          v59 = (long *****)((long)v52[3] + -1);
                          v52[3] = (long ******)v59;
                          if ((*(char *)&v52[4] == '\x01') && (__RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,"\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",1), v59)) {
                            v3 = (long *****)v64[1];
                            v6 = (long *****)v64[2];
                            do {
                              __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,v3,v6);
                              v59 = (long *****)((long)v59 + -1);
                            } while (v59);
                          }
                          __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCs40CL2fjZNU_5delta(v111,"}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",1);
                        }
                        v70 = CONCAT17(v173,CONCAT52(v172,v38));
                        if (CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34))) != -1) {
                          v52 = (long *******)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          *(unsigned long *)v35 = (char[8])&v34;
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072bd8a,v35);
                          v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                          if (!v70) goto label_10001f558;
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                          v117 = *(unsigned long *)v14;
                          v64 = v51;
                          if (*(unsigned long *)v14 != 0xffffffffffffffff) goto label_10001f568;
                          goto label_10001d82c;
                        }
                      }
                      v64 = (long ******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v70);
                      v51 = v64;
                      *(unsigned long *)v14 = 0xffffffffffffffff;
label_10001d82c:
                      a0[1] = (long *****)v64;
                      *(char *)a0 = 1;
label_10001d83c:
                      v58 = *(unsigned int *)&v40[2];
                      *(unsigned int *)&v40[2] = v58 - 1;
                      if (!(v58 - 1)) {
                        *(unsigned long *)&v40[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)v40);
                      }
                    }
                    else {
                      ((char *)&v34)[4] = (char)((unsigned long)&v37 >> 0x20); // branch-flip
                      ((char *)&v34)[7] = (char)((unsigned long)&v37 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v37 >> 0x28);
                      *(unsigned int *)&v34 = (unsigned int)&v37;
                      v66 = (v75 & 1) ? 0x10072c07d : 0x10072c044;
                      v173 = '\0';
                      v172 = 0x10008;
                      v38 = 0xadcc;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,v66,&v34);
label_10001f558:
                      v117 = *(unsigned long *)v14;
                      v64 = v51;
                      if (*(unsigned long *)v14 == 0xffffffffffffffff) goto label_10001d82c;
label_10001f568:
                      v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v40,v64,*(unsigned long *)v15);
                      if (v70) {
                        a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70);
                        *(char *)a0 = 1;
                        if (v117)
                          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                        goto label_10001d83c;
                      }
                      if (v117)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                      v58 = *(unsigned int *)&v40[2];
                      *(unsigned int *)&v40[2] = v58 - 1;
                      if (!(v58 - 1)) {
                        *(unsigned long *)&v40[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)v40);
                      }
                      *(unsigned short *)a0 = 0;
                    }
                  }
                  else {
label_10001b8bc:
                    a0[1] = (long *****)v112;
                    *(char *)a0 = 1;
                  }
                }
                if (!v78) goto label_100021410;
                goto label_100020590;
              }
              v33 = (void *)0x10067b3cb;
              v48 = (void *)0xb;
              if (v70 != -1) {
                ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                *(unsigned int *)&v34 = (unsigned int)&v33;
                v66 = 0x10072c15a;
label_1000205bc:
                v173 = '\0';
                v172 = 0x10008;
                v38 = 0xadcc;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
                *(unsigned short *)&v46 = 0xf00;
                *(unsigned long *)v143 = 0x12;
                v42 = &dat_10067ae81;
                *(unsigned long *)&v26[8] = 0;
                *(unsigned long *)v26 = (unsigned long)v51;
                *(unsigned __int128 *)v14 = *(unsigned __int128 *)v26 << 0x40;
                a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
label_10001c96c:
                *(char *)a0 = 1;
                goto label_100021410;
              }
              if (v110 == 2) {
                ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                *(unsigned int *)&v34 = (unsigned int)&v33;
                v66 = 0x10072c175;
                goto label_1000205bc;
              }
              *(unsigned long *)v14 = 0x800000000000000a;
              *(unsigned long *)v35 = (char[8])INSTANCE;
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v34,v14,"auth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb,v68,v64,v77,v35);
              v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
              v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
              if (v64 == (long *******)0xfffffffffffffffe) goto label_10001c968;
              v167 = v186;
              v168 = v187;
              v169 = v188;
              v170 = v189;
              v171 = v190;
              v159 = v178;
              v160 = v179;
              v161 = v180;
              v162 = v181;
              v165 = v184;
              v166 = v185;
              v163 = v182;
              v164 = v183;
              v158 = (long *******)v177;
              v157 = v176;
              v156 = (long *******)v175;
              v155 = (undefined7)((unsigned long)v174 >> 8);
              v49 = (unsigned char)v174;
              v33 = (void *)v64;
              v48 = (void *)v61;
              if (v64 == (long *******)0xffffffffffffffff) goto label_10002186c;
              if (v64 != (long *******)0x8000000000000008) {
                v61 = (long *******)__RNvCs40CL2fjZNU_5delta17unexpected_result("auth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb);
                if (0x8000000000000006 <= v64) { // branch-flip
                  if (-0x7ffffffffffffff6 <= (long)v64) { // branch-flip
                    if (v64 != (long *******)0x800000000000000a) { // branch-flip
                      if (v64 == (long *******)0x800000000000000b) goto label_100021520;
                    }
                    else {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v48);
                    }
                  }
                  else {
                    if (v64 == (long *******)0x8000000000000008) goto label_100020e7c;
                    if (v64 == (long *******)0x8000000000000009)
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v48);
                  }
                }
                else {
label_100021520:
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                }
                goto label_10001c968;
              }
              if (v61 != (long *******)0x8000000000000000) {
                v61 = (long *******)__RNvCs40CL2fjZNU_5delta17unexpected_result("auth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb);
label_100020e7c:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v48);
                goto label_10001c968;
              }
              v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v48));
              ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v66 >> 0x20);
              *(unsigned int *)&v37 = (unsigned int)v66;
              v65 = (unsigned long *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&v37);
              *(unsigned long **)v36 = (undefined6 **)v65;
              if (v8 & 1) {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if (!v70) goto label_100022380;
                ((char *)&v34)[7] = 0;
                *(unsigned short *)((char *)&v34 + 5) = 0;
                ((char *)&v34)[4] = 0;
                *(unsigned int *)&v34 = 0x80;
                v173 = (unsigned long)v70 >> 0x38;
                v172 = (undefined5)((unsigned long)v70 >> 0x10);
                v38 = v70;
                v174 = NULL;
                v51 = (long *******)0x10067aea8;
                *(unsigned long *)v14 = (char[8])&v34;
                memcpy(&v15,&dat_10067e890,0x10);
                v17[0xf] = 0;
                memcpy(&v17,&v45[1],0xf);
                *(unsigned __int128 *)v45 = *(unsigned __int128 *)v17 << 8;
                v64 = (long *******)__RINvXNvCslVgUnQAawMN_9delta_ipcs11_1__NtB5_10AuthStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1N_15PrettyFormatterEECs40CL2fjZNU_5delta(0x10067b5b0,v14);
                if (v64) { // branch-flip
                  v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  if (v70)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
label_100021194:
                  v64 = (long ******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64);
                }
                else {
                  v61 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v64 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  if (v61 == (long *******)0xffffffffffffffff) goto label_100021194;
                  v155 = (undefined7)((unsigned long)v174 >> 8);
                  v49 = (unsigned char)v174;
                  v51 = (long *******)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                  *(unsigned long *)v14 = (char[8])&v33;
                  v33 = (void *)v61;
                  v48 = (void *)v64;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v35,0x10072bd8a,v14);
                  if ((long *******)v33)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
                  v117 = *(unsigned long *)v35;
                  v64 = v52;
                  if (*(unsigned long *)v35 != 0xffffffffffffffff) {
                    v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v52,*(unsigned long *)v39);
                    if (v70) goto label_100020fc8;
                    if (v117) goto label_10001ef84;
                    goto label_10001ef94;
                  }
                }
                a0[1] = (long *****)v64;
                *(char *)a0 = 1;
label_1000211a8:
                v110 = *(int *)&v65[2];
                *(int *)&v65[2] = v110 + -1;
                if (!(v110 + -1)) {
                  v65[1] = 0;
                  __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                }
                goto label_100021410;
              }
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v64 = (long ******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2c,1);
              if (!v64) goto label_1000223b0;
              v11[0xc] = s_10067ae99[0x703];
              v11[0xd] = s_10067ae99[0x704];
              v11[0xe] = s_10067ae99[0x705];
              v11[0xf] = s_10067ae99[0x706];
              v11[0] = s_10067ae99[0x6f7];
              v11[1] = s_10067ae99[0x6f8];
              v11[2] = s_10067ae99[0x6f9];
              v11[3] = s_10067ae99[0x6fa];
              v11[4] = s_10067ae99[0x6fb];
              v11[5] = s_10067ae99[0x6fc];
              v11[6] = s_10067ae99[0x6fd];
              v11[7] = s_10067ae99[0x6fe];
              v11[8] = s_10067ae99[0x6ff];
              v11[9] = s_10067ae99[0x700];
              v11[10] = s_10067ae99[0x701];
              v11[0xb] = s_10067ae99[0x702];
              *v64 = (long ******)*(unsigned long *)&s_10067ae99[0x6e7];
              v64[1] = (long ******)*(unsigned long *)&s_10067ae99[0x6ef];
              *(char (*)[16])&v64[2] = *(unsigned __int128 *)v11;
              v12[4] = s_10067ae99[0x707];
              v12[5] = s_10067ae99[0x708];
              v12[6] = s_10067ae99[0x709];
              v12[7] = s_10067ae99[0x70a];
              v12[8] = s_10067ae99[0x70b];
              v12[9] = s_10067ae99[0x70c];
              v12[10] = s_10067ae99[0x70d];
              v12[0xb] = s_10067ae99[0x70e];
              v12[0xc] = s_10067ae99[0x70f];
              v12[0xd] = s_10067ae99[0x710];
              v12[0xe] = s_10067ae99[0x711];
              v12[0xf] = s_10067ae99[0x712];
              v12[0] = s_10067ae99[0x703];
              v12[1] = s_10067ae99[0x704];
              v12[2] = s_10067ae99[0x705];
              v12[3] = s_10067ae99[0x706];
              *(char (*)[16])((long)v64 + 0x1c) = *(unsigned __int128 *)v12;
              v117 = 0x2c;
              v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(v36,v64,0x2c);
              if (v70) {
label_100020fc8:
                a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70);
                *(char *)a0 = 1;
                if (v117)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                v65 = (unsigned long *)*(unsigned long **)v36;
                goto label_1000211a8;
              }
label_10001ef84:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
label_10001ef94:
              v110 = *(int *)&(*(unsigned long **)v36)[2];
              *(int *)&(*(unsigned long **)v36)[2] = v110 + -1;
              if (!(v110 + -1)) {
                (*(unsigned long **)v36)[1] = NULL;
                __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(**(unsigned long **)v36);
              }
label_10001efb4:
              *(unsigned short *)a0 = 0;
            }
            else {
              if (v114) {
                v114 = a1[4][2];
                v84 = a1[4][3];
                v33 = (void *)0x10067b3b6;
                v48 = (void *)0xa;
                if (v70 != -1) { // branch-flip
                  ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)&v33;
                  v66 = 0x10072c15a;
label_100020674:
                  v173 = '\0';
                  v172 = 0x10008;
                  v38 = 0xadcc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
                  *(unsigned short *)&v46 = 0xf00;
                  *(unsigned long *)v143 = 0x12;
                  v42 = &dat_10067ae81;
                  *(unsigned long *)&v28[8] = 0;
                  *(unsigned long *)v28 = (unsigned long)v51;
                  *(unsigned __int128 *)v14 = *(unsigned __int128 *)v28 << 0x40;
                  a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                }
                else {
                  if (v110 == 2) {
                    ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                    *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                    ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                    *(unsigned int *)&v34 = (unsigned int)&v33;
                    v66 = 0x10072c175;
                    goto label_100020674;
                  }
                  v60 = v64;
                  if (a1[4][1] & 1) {
                    v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio5stdin();
                    ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v66 >> 0x20);
                    *(unsigned int *)&v37 = (unsigned int)v66;
                    v66 = __RNvMs1_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_5Stdin4lock(&v37);
                    *(unsigned char *)&v52 = v69 & 1;
                    *(unsigned long *)v35 = (char[8])v66;
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio5stdin();
                    if (isatty(0)) {
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v87 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x6c,1);
                      memcpy(&v20,&v143,0x10);
                      if (v87) {
                        *(unsigned long *)&v87[0x40] = *(unsigned long *)&s_10067ae99[0x5fd];
                        *(unsigned long *)&v87[0x48] = *(unsigned long *)&s_10067ae99[0x605];
                        *(unsigned long *)&v87[0x50] = *(unsigned long *)&s_10067ae99[0x60d];
                        *(unsigned long *)&v87[0x58] = CONCAT44(*(unsigned int *)&s_10067ae99[0x619],*(unsigned int *)&s_10067ae99[0x615]);
                        *(unsigned long *)&v87[0x5c] = CONCAT44(*(unsigned int *)&s_10067ae99[0x61d],*(unsigned int *)&s_10067ae99[0x619]);
                        *(unsigned long *)&v87[100] = *(unsigned long *)&s_10067ae99[0x621];
                        *(unsigned long *)v87 = *(unsigned long *)&s_10067ae99[0x5bd];
                        *(unsigned long *)&v87[8] = *(unsigned long *)&s_10067ae99[0x5c5];
                        *(unsigned long *)&v87[0x10] = *(unsigned long *)&s_10067ae99[0x5cd];
                        *(unsigned long *)&v87[0x18] = *(unsigned long *)&s_10067ae99[0x5d5];
                        *(char (*)[16])&v87[0x20] = *(unsigned __int128 *)&s_10067ae99[0x5dd];
                        *(char (*)[16])&v87[0x30] = *(unsigned __int128 *)&s_10067ae99[0x5ed];
                        *(unsigned long *)v143 = 0x12;
                        memcpy(&v23,&v143,0x10);
                        v46._2_6_ = SUB166(*(unsigned __int128 *)v20,10);
                        v143._0_9_ = SUB169(*(unsigned __int128 *)v23,0);
                        ((char *)&v46)[1] = 0xf;
                        v42 = &dat_10067ae81;
                        *(unsigned long *)v45 = 0x6c;
                        v143._0_9_ = (undefined9)0x12;
                        *(unsigned long *)&v15[8] = (unsigned long)v87;
                        *(unsigned long *)v15 = 0x6c;
                        *(unsigned long *)&v29[8] = 0;
                        *(unsigned long *)v29 = (unsigned long)v51;
                        *(unsigned __int128 *)v14 = *(unsigned __int128 *)v29 << 0x40;
                        v59 = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                        goto label_100020e54;
                      }
                      goto label_100022398;
                    }
                    v33 = NULL;
                    v48 = (void *)0x1;
                    v155 = 0;
                    v49 = 0;
                    v51 = (long *******)0x10075d4e8;
                    *(unsigned long *)v14 = (char[8])v35;
                    *(unsigned long *)&v15[8] = 0x4001;
                    *(unsigned long *)v15 = 0x4001;
                    *(unsigned __int128 *)v20 = __RINvNtCs82bWklYMk3w_3std2io19default_read_to_endINtNtNtCs8Mbv00yxnRz_4core2io4util4TakeQDNtB2_4ReadEL_EECs40CL2fjZNU_5delta(v14,&v33,0);
                    if (SUB168(*(unsigned __int128 *)v20,0) & 1) {
                      v59 = (long *****)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(SUB168(*(unsigned __int128 *)v20,8),"reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x1e);
                      if ((long *******)v33)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
label_100020e54:
                      v70 = -1;
                      v117 = *(unsigned long *)v35;
label_100020e60:
                      if (!((unsigned char)v52 & 1)) {
                        if ((dat_1007e0400 & 0x7fffffffffffffff) && (!(__RNvNtNtCs82bWklYMk3w_3std9panicking11panic_count17is_zero_slow_path() & 1)))
                          *(char *)((long)v117 + 8) = 1;
                      }
                      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)v117);
                      if (v70 != -1) goto label_10001d51c;
                      a0[1] = v59;
                      *(char *)a0 = 1;
                      goto label_100021410;
                    }
                    if (0x4000 < CONCAT71(v155,v49)) {
                      ((char *)&v34)[7] = 0;
                      *(unsigned short *)((char *)&v34 + 5) = 0;
                      ((char *)&v34)[4] = 1;
                      *(unsigned int *)&v34 = 0x67eb40;
                      v173 = '\0';
                      v172 = 0x10064;
                      v38 = 0xb080;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,0x10072c021,&v34);
                      *(unsigned short *)&v46 = 0xf00;
                      *(unsigned long *)v143 = 0x12;
                      v42 = &dat_10067ae81;
                      *(unsigned long *)&v30[8] = 0;
                      *(unsigned long *)v30 = (unsigned long)v51;
                      *(unsigned __int128 *)v14 = *(unsigned __int128 *)v30 << 0x40;
                      v59 = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                      v70 = -1;
label_10001ca88:
                      if ((long *******)v33)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v33,1);
                      v117 = *(unsigned long *)v35;
                      goto label_100020e60;
                    }
                    v51 = (long *******)CONCAT71(v155,v49);
                    *(unsigned long *)v14 = (char[8])v48;
                    *(unsigned __int128 *)v15 = ZEXT816(0);
                    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc15AuthCredentialsECs40CL2fjZNU_5delta(&v34,v14);
                    v60 = v174;
                    v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                    v111 = (long *****)CONCAT17(v173,CONCAT52(v172,v38));
                    if (v70 == -1) {
                      v59 = (long *****)__RNCNvCs40CL2fjZNU_5delta18decode_credentials0B3_(v111);
                      v60 = v64;
                      goto label_10001ca88;
                    }
                    v61 = (long *******)v175;
                    v59 = v111;
                    if (SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs40CL2fjZNU_5delta(v111,v174),8)) goto label_10001ca88;
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v87 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x35,1);
                    if (v87) {
                      *(unsigned long *)v87 = *(unsigned long *)&s_10067ae99[0x68f];
                      *(unsigned long *)&v87[8] = *(unsigned long *)&s_10067ae99[0x697];
                      *(char (*)[16])&v87[0x10] = *(unsigned __int128 *)&s_10067ae99[0x69f];
                      v10[0xd] = s_10067ae99[0x6bc];
                      v10[0xe] = s_10067ae99[0x6bd];
                      v10[0xf] = s_10067ae99[0x6be];
                      v10[0] = s_10067ae99[0x6af];
                      v10[1] = s_10067ae99[0x6b0];
                      v10[2] = s_10067ae99[0x6b1];
                      v10[3] = s_10067ae99[0x6b2];
                      v10[4] = s_10067ae99[0x6b3];
                      v10[5] = s_10067ae99[0x6b4];
                      v10[6] = s_10067ae99[0x6b5];
                      v10[7] = s_10067ae99[0x6b6];
                      v10[8] = s_10067ae99[0x6b7];
                      v10[9] = s_10067ae99[0x6b8];
                      v10[10] = s_10067ae99[0x6b9];
                      v10[0xb] = s_10067ae99[0x6ba];
                      v10[0xc] = s_10067ae99[0x6bb];
                      *(char (*)[16])&v87[0x20] = *(unsigned __int128 *)v10;
                      *(unsigned long *)&v87[0x2d] = CONCAT53(s_10067ae99._1727_5_,s_10067ae99._1724_3_);
                      v42 = &dat_10067ae81;
                      *(unsigned long *)v45 = 0x35;
                      *(unsigned short *)&v46 = 0xf00;
                      *(unsigned long *)v143 = 0x12;
                      *(unsigned long *)&v15[8] = (unsigned long)v87;
                      *(unsigned long *)v15 = 0x35;
                      *(unsigned long *)&v31[8] = 0;
                      *(unsigned long *)v31 = (unsigned long)v51;
                      *(unsigned __int128 *)v14 = *(unsigned __int128 *)v31 << 0x40;
                      v59 = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                      if (v70)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v111,v70,1);
                      v70 = -1;
                      goto label_10001ca88;
                    }
                    goto label_1000223a4;
                  }
                  v70 = -1;
label_10001d51c:
                  memcpy(&v20,&v45,0x10);
                  *(unsigned long *)&v15[8] = (unsigned long)v60;
                  *(unsigned long *)v15 = (unsigned long)v59;
                  *(unsigned char *)&v42 = v70 == -1 & (v114 ^ 1);
                  *(unsigned long *)v45 = (char[8])v61;
                  v42._2_6_ = SUB166(*(unsigned __int128 *)v20,10);
                  ((unsigned char *)&v42)[1] = v70 == -1 & v84 ^ 1;
                  v51 = (long *******)v70;
                  *(unsigned long *)v14 = 0x8000000000000007;
                  *(unsigned long *)v35 = (char[8])INSTANCE;
                  __RNvCs40CL2fjZNU_5delta20request_auth_attempt(&v34,v14,"auth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",10,v68,v64,v77,v35);
                  v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                  v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                  if (v64 != (long *******)0xffffffffffffffff) {
                    v155 = (undefined7)((unsigned long)v174 >> 8);
                    v49 = (unsigned char)v174;
                    v156 = (long *******)v175;
                    v158 = (long *******)v177;
                    v157 = v176;
                    v160 = v179;
                    v159 = v178;
                    v161 = v180;
                    v33 = (void *)v64;
                    v48 = (void *)v61;
                    __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(a0,&v33,v8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v33);
                    goto label_100021410;
                  }
                  a0[1] = (long *****)v61;
                }
                *(char *)a0 = 1;
                goto label_100021410;
              }
              v33 = (void *)0x10067b3d6;
              v48 = (void *)0xb;
              if (v70 != -1) { // branch-flip
                ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                *(unsigned int *)&v34 = (unsigned int)&v33;
                v66 = 0x10072c15a;
label_100020618:
                v173 = '\0';
                v172 = 0x10008;
                v38 = 0xadcc;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
                *(unsigned short *)&v46 = 0xf00;
                *(unsigned long *)v143 = 0x12;
                v42 = &dat_10067ae81;
                *(unsigned long *)&v27[8] = 0;
                *(unsigned long *)v27 = (unsigned long)v51;
                *(unsigned __int128 *)v14 = *(unsigned __int128 *)v27 << 0x40;
                a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
              }
              else {
                if (v110 == 2) {
                  ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)&v33;
                  v66 = 0x10072c175;
                  goto label_100020618;
                }
                *(unsigned long *)v14 = 0x8000000000000006;
                *(void **)v36 = (undefined6 **)INSTANCE;
                __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v34,v14,"auth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb,v68,v64,v77,v36);
                v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                if (v64 != (long *******)0xfffffffffffffffe) {
                  v167 = v186;
                  v168 = v187;
                  v169 = v188;
                  v170 = v189;
                  v171 = v190;
                  v159 = v178;
                  v160 = v179;
                  v161 = v180;
                  v162 = v181;
                  v165 = v184;
                  v166 = v185;
                  v163 = v182;
                  v164 = v183;
                  v158 = (long *******)v177;
                  v157 = v176;
                  v156 = (long *******)v175;
                  v155 = (undefined7)((unsigned long)v174 >> 8);
                  v49 = (unsigned char)v174;
                  v33 = (void *)v64;
                  v48 = (void *)v61;
                  if (v64 == (long *******)0xffffffffffffffff) {
                    v64 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b73e,0x2c);
                    goto label_10001b994;
                  }
                  if (v64 != (long *******)0x8000000000000008) {
                    v61 = (long *******)__RNvCs40CL2fjZNU_5delta17unexpected_result("auth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xb);
                    v87 = (char *)((long)v64 + 0x7ffffffffffffffa);
                    if (v64 <= (long *******)0x8000000000000005)
                      v87 = (char *)0x5;
                    if (4 <= (long)v87) { // branch-flip
                      if (v87 != (char *)0x4) { // branch-flip
                        if (v87 == (char *)0x5)
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                      }
                      else {
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v48);
                      }
                    }
                    else if (v87 != (char *)0x2) { // branch-flip
                      if (v87 == (char *)0x3)
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v48);
                    }
                    else {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v48);
                    }
                    goto label_10001bdfc;
                  }
                  v139 = v176;
                  v140 = (long *******)v177;
                  v141 = v178;
                  ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v175 >> 0x20);
                  *(unsigned int *)&v37 = (unsigned int)v175;
                  v142 = v179;
                  v64 = v174;
                  if (v61 == (long *******)0xffffffffffffffff) goto label_10001b994;
                  *(unsigned long *)&v39[8] = (unsigned long)v176;
                  *(unsigned long *)v39 = (unsigned long)v175;
                  *(unsigned long *)&v13[8] = (unsigned long)v178;
                  *(unsigned long *)v13 = (unsigned long)v177;
                  v135 = v179;
                  v52 = v174;
                  *(unsigned long *)v35 = (char[8])v61;
                  if (v8 & 1) {
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                    if (!v70) goto label_100022380;
                    ((char *)&v34)[7] = 0;
                    *(unsigned short *)((char *)&v34 + 5) = 0;
                    ((char *)&v34)[4] = 0;
                    *(unsigned int *)&v34 = 0x80;
                    v173 = (unsigned long)v70 >> 0x38;
                    v172 = (undefined5)((unsigned long)v70 >> 0x10);
                    v38 = v70;
                    v174 = NULL;
                    v51 = (long *******)0x10067aea8;
                    *(unsigned long *)v14 = (char[8])&v34;
                    memcpy(&v15,&dat_10067e890,0x10);
                    v18[0xf] = 0;
                    memcpy(&v18,&v45[1],0xf);
                    *(unsigned __int128 *)v45 = *(unsigned __int128 *)v18 << 8;
                    v64 = (long *******)__RINvXNvCslVgUnQAawMN_9delta_ipcs11_1__NtB5_10AuthStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1N_15PrettyFormatterEECs40CL2fjZNU_5delta(v35,v14);
                    if (!v64) {
                      v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                      v64 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                      if (v70 == -1) goto label_1000213ec;
                      ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v70 >> 0x20);
                      *(unsigned int *)&v37 = (unsigned int)v34;
                      v140 = v174;
                      v51 = (long *******)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      *(unsigned long *)v14 = (char[8])&v37;
                      v139 = v64;
                      v64 = (long *******)__RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v33,0x10072bd8a,v14);
                      v70 = CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37);
                      if (!v70) goto label_100021280;
                      v64 = v139;
                      v64 = (long *******)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v70,1); // crossjump-dupe
                      goto label_100021280;
                    }
                    v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                    if (v70)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
label_1000213ec:
                    v61 = (long *******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64);
label_1000213f4:
                    a0[1] = (long *****)v61;
                    *(char *)a0 = 1;
label_100021404:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(v35);
                    goto label_100021410;
                  }
                  v90 = (unsigned long)v61 ^ 0x8000000000000000;
                  if ('\0' <= v173)
                    v90 = 3;
                  if (2 <= (long)v90) {
                    if (v90 != 2) { // branch-flip
                      if (v90 != 3) {
                        if ((long *******)v177 != (long *******)0xffffffffffffffff) { // branch-flip
                          v33 = (long *******)v13;
                          v51 = (long *******)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                          *(unsigned long *)v14 = (char[8])&v33;
                          *(unsigned long *)&v15[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          *(unsigned long *)v15 = (unsigned long)&v52;
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v34,0x10072be2e,v14);
                        }
                        else {
                          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v34,&v52);
                        }
                        v66 = 0x10072c0d1;
                        goto label_100021260;
                      }
                      ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v35 >> 0x20);
                      *(unsigned int *)&v37 = (unsigned int)v35;
                      v1 = &v39[8];
                      ((char *)&v34)[7] = (char)((unsigned long)v1 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v1 >> 0x28);
                      ((char *)&v34)[4] = (char)((unsigned long)v1 >> 0x20);
                      *(unsigned int *)&v34 = (unsigned int)v1;
                      v51 = (long *******)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                      *(unsigned long *)v14 = (char[8])&v37;
                      *(unsigned long *)&v15[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                      *(unsigned long *)v15 = (unsigned long)&v34;
                      v64 = (long *******)__RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v33,0x10072c0b0,v14);
                    }
                    else {
                      if ((long *******)v177 != (long *******)0xffffffffffffffff) { // branch-flip
                        v33 = (long *******)v13;
                        v51 = (long *******)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                        *(unsigned long *)v14 = (char[8])&v33;
                        *(unsigned long *)&v15[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                        *(unsigned long *)v15 = (unsigned long)&v52;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v34,0x10072be2e,v14);
                      }
                      else {
                        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v34,&v52);
                      }
                      v66 = 0x10072c09d;
label_100021260:
                      v51 = (long *******)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      *(unsigned long *)v14 = (char[8])&v34;
                      v64 = (long *******)__RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v33,v66,v14);
                      v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                      if (v70) {
                        v64 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                        v64 = (long *******)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v70,1);
                      }
                    }
label_100021280:
                    v61 = (long *******)v48;
                    if ((long *******)v33 == (long *******)0xffffffffffffffff) goto label_1000213f4;
                    v66 = CONCAT71(v155,v49);
                    v60 = (long *******)v33;
label_100021294:
                    v73 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v64);
                    *(unsigned long *)v14 = (char[8])v73;
                    v73 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v14);
                    ((char *)&v34)[7] = (char)((unsigned long)v73 >> 0x38);
                    *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v73 >> 0x28);
                    ((char *)&v34)[4] = (char)((unsigned long)v73 >> 0x20);
                    *(unsigned int *)&v34 = (unsigned int)v73;
                    v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v34,v61,v66);
                    if (v70) { // branch-flip
                      a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70);
                      *(char *)a0 = 1;
                      v65 = (unsigned long *)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                      v110 = *(int *)&v65[2];
                      *(int *)&v65[2] = v110 + -1;
                      if (!(v110 + -1)) {
                        v65[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                      }
                    }
                    else {
                      v65 = (unsigned long *)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                      v110 = *(int *)&v65[2];
                      *(int *)&v65[2] = v110 + -1;
                      if (!(v110 + -1)) {
                        v65[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                      }
                      ((bool *)a0)[1] = *(unsigned long *)v35 != 0x8000000000000002;
                      *(char *)a0 = 0;
                    }
                    if (v60)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v60,1);
                    goto label_100021404;
                  }
                  if (v90) {
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v64 = (long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1);
                    if (!v64) {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                    }
                    *(unsigned int *)&v64[1] = 0xa2e6e69;
                    *v64 = dat_10067b618;
                    v66 = 0xc;
                    v33 = (void *)0xc;
                    v48 = (void *)v64;
                    v155 = 0;
                    v49 = 0xc;
                    v60 = (long *******)0xc;
                    v61 = v64;
                    goto label_100021294;
                  }
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = (long *******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,1);
                  if (v64) {
                    *v64 = dat_10067b5e8;
                    v64[1] = dat_10067b5f0;
                    v64[2] = dat_10067b5f8;
                    v64[3] = dat_10067b600;
                    *(char (*)[16])&v64[4] = dat_10067b608;
                    v66 = 0x30;
                    v33 = (void *)0x30;
                    v48 = (void *)v64;
                    v155 = 0;
                    v49 = 0x30;
                    v60 = (long *******)0x30;
                    v61 = v64;
                    goto label_100021294;
                  }
                  goto label_1000223bc;
                }
label_10001bdfc:
                v64 = v61;
label_10001b994:
                a0[1] = (long *****)v64;
              }
label_10001cdac:
              *(char *)a0 = 1;
            }
          }
          else {
            v114 = a1[4][0];
            v8 = a1[0xc][1];
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v35,v68,v64,"cli.sockapp_busy",8);
            *(unsigned __int128 *)v20 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
            v120 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(*(unsigned __int128 *)v20,0),SUB168(*(unsigned __int128 *)v20,8),0x1e,0,0x10075d410);
            v61 = v52;
            v66 = *(unsigned long *)v39;
label_10001b30c:
            if (v114) {
              v60 = (long *******)__RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(v14,v61,v66);
              if (*(unsigned int *)v14 != 1) {
                *(unsigned int *)v36 = *(unsigned int *)&v14[4];
                v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(v36,0x1e,0);
                if (!v70) goto label_10001b38c;
label_10001f14c:
                v64 = (long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v70);
                v58 = close(*(unsigned int *)v36);
                v60 = (long *******)(unsigned long)v58;
                goto label_10001f160;
              }
              v64 = v51;
              v90 = (unsigned long)v51 & 3;
              if (2 <= v90) { // branch-flip
                v61 = (long *******)((unsigned long)v51 >> 0x20);
                if (v90 == 2) {
                  v60 = (long *******)(**(void **)(__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8))(v61);
                  v61 = v60;
                }
              }
              else if (v90) // branch-flip
                v61 = (long *******)(unsigned long)((unsigned char *)v51)[0x1f];
              else {
                v61 = (long *******)(unsigned long)*(unsigned char *)&v51[2];
              }
              if ((unsigned long)v61 & 0xfd) { // branch-flip
                v60 = (long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v64);
                v57 = 1;
                v61 = v60;
              }
              else {
                if ((2 <= v90 - 2) && (v90)) {
                  v51 = (long *******)((long)v64 - 1);
                  v14[0] = 3;
                  v60 = (long *******)__RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v51);
                }
                v57 = 0;
                v61 = (long *******)&v34;
              }
              goto label_10001f170;
            }
            __RNvCs40CL2fjZNU_5delta20connect_or_start_app(&v37,v61,v66,v68,v64,2);
            if ((unsigned int)v37 & 1) {
              v64 = v139;
              v33 = (void *)v139;
              memcpy(&v14,&dat_100680d98,0x10);
              v60 = (long *******)(*(void *)(*v139)[4])(v139,v14);
              if (!v60) {
                ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                *(unsigned int *)&v34 = (unsigned int)&v33;
                v173 = '\0';
                v172 = 0x10060;
                v38 = 0x374;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,0x10067ae93,&v34);
                *(unsigned short *)&v46 = 0xe01;
                *(unsigned long *)v143 = 0xf;
                v42 = (long *******)"app_unavailable  ErrorDocumentreasonmessageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
                *(unsigned long *)&v20[8] = 0;
                *(unsigned long *)v20 = (unsigned long)v51;
                *(unsigned __int128 *)v14 = *(unsigned __int128 *)v20 << 0x40;
                v64 = (long *******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
                v60 = (long *******)__RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v33);
              }
              goto label_10001f160;
            }
            *(unsigned int *)v36 = ((unsigned int *)&v37)[1];
            v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(v36,0x1e,0);
            if (v70) goto label_10001f14c;
label_10001b38c:
            v70 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout(v36,0x1e,0);
            if (v70) goto label_10001f14c;
            v33 = INSTANCE;
            *(long *******)v14 = (char[8])*(long *******)(v114 * 8UL + 0x10067e6d8);
            __RNvCs40CL2fjZNU_5delta16exchange_request(&v34,v36,v14,"daemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",6,v77,&v33);
            v58 = close(*(unsigned int *)v36);
            v60 = (long *******)(unsigned long)v58;
            v112 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
            if (v112 != (long *******)0xfffffffffffffffe) {
              v64 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
              v42 = (long *******)v179;
              *(unsigned long *)v45 = (char[8])v178;
              v46 = v181;
              *(unsigned long *)v143 = (char[8])v180;
              v51 = (long *******)v175;
              *(unsigned long *)v14 = (char[8])v174;
              *(unsigned long *)&v15[8] = (unsigned long)v177;
              *(unsigned long *)v15 = (unsigned long)v176;
              goto label_10001c618;
            }
            v60 = (long *******)__RNvMs3_Cs40CL2fjZNU_5deltaNtB5_14CommandFailure10from_error(v14,&v38);
            if ((*(unsigned long *)v143 == 0xf) && (*v42 == (long ******)0x76616e755f707061 && *(long *)((long)v42 + 7) == 0x656c62616c696176)) {
              if (*(unsigned long *)v15)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v15[8],*(unsigned long *)v15,1);
              v121 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
              v60 = SUB128(v121,0);
              if (v60 != SUB128(v120,0)) { // branch-flip
                if ((long)SUB128(v120,0) <= (long)v60) goto label_10001be18;
              }
              else if (SUB124(v120,8) <= SUB124(v121,8)) goto label_10001be18;
              memcpy(&v14[2],&v172,5);
              *(unsigned short *)v14 = v38;
              v14[7] = v173;
              __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v14);
              v90 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
              if (0xfffffffffffffffe <= v90) goto label_10001b30c;
              v70 = v90 + 0x7ffffffffffffffa;
              if (v90 <= 0x8000000000000005)
                v70 = 5;
              if (3 < v70) {
                if (v70 != 4) {
                  if (v70 != 5) goto label_10001b30c;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v34);
                  goto label_10001b30c;
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v38);
                goto label_10001b30c;
              }
              if (v70 == 2) {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v38);
                goto label_10001b30c;
              }
              if (v70 != 3) goto label_10001b30c;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v38);
              goto label_10001b30c;
            }
            if (*(unsigned long *)v15)
              v60 = (long *******)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v15[8],*(unsigned long *)v15,1);
label_10001be18:
            v112 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
            v64 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
            v147 = v186;
            v148 = v187;
            v149 = v188;
            v150 = v189;
            v151 = v190;
            v42 = (long *******)v179;
            *(unsigned long *)v45 = (char[8])v178;
            v46 = v181;
            *(unsigned long *)v143 = (char[8])v180;
            v145 = v184;
            v146 = v185;
            v144 = v182;
            v47 = v183;
            v51 = (long *******)v175;
            *(unsigned long *)v14 = (char[8])v174;
            *(unsigned long *)&v15[8] = (unsigned long)v177;
            *(unsigned long *)v15 = (unsigned long)v176;
            if (v112 != (long *******)0xfffffffffffffffe) { // branch-flip
label_10001c618:
              v167 = v186;
              v168 = v187;
              v169 = v188;
              v170 = v189;
              v171 = v190;
              v159 = (long ******)*(unsigned long *)v45;
              v160 = (unsigned long)v42;
              v161 = (long *******)*(unsigned long *)v143;
              v162 = v46;
              v165 = v184;
              v166 = v185;
              v163 = v182;
              v164 = v183;
              v158 = SUB168(*(unsigned __int128 *)v15,8);
              v157 = SUB168(*(unsigned __int128 *)v15,0);
              v156 = SUB168(*(unsigned __int128 *)v14,8);
              v155 = SUB167(*(unsigned __int128 *)v14,1);
              v49 = SUB161(*(unsigned __int128 *)v14,0);
              v144 = v182;
              v47 = v183;
              v145 = v184;
              v146 = v185;
              v147 = v186;
              v148 = v187;
              v149 = v188;
              v150 = v189;
              v151 = v190;
              v33 = (void *)v112;
              v48 = (void *)v64;
              if (v114 != 1) { // branch-flip
                if (((v112 != (long *******)0xffffffffffffffff) && (v112 == (long *******)0x8000000000000006)) && (!((unsigned long)v64 & 1))) {
                  v110 = 0;
                  v57 = 0;
                  v61 = (long *******)((unsigned long)v64 >> 0x20);
                  goto label_10001f174;
                }
                v87 = "daemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
                v66 = 6;
label_10001f03c:
                v60 = (long *******)__RNvCs40CL2fjZNU_5delta17unexpected_result(v87,v66);
                v57 = 1;
                v61 = v60;
              }
              else {
                if ((v112 == (long *******)0xffffffffffffffff) || (v112 != (long *******)0x8000000000000007)) {
                  v87 = "daemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
                  v66 = 0xb;
                  goto label_10001f03c;
                }
                __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System3new(v14,v60);
                *(unsigned __int128 *)v20 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
                v120 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(*(unsigned __int128 *)v20,0),SUB168(*(unsigned __int128 *)v20,8),0x1e,0,0x10075d428);
                while( true ) {
                  *(unsigned int *)v36 = (int)v64;
                  ((char *)&v34)[7] = 0;
                  *(unsigned short *)((char *)&v34 + 5) = 0;
                  ((char *)&v34)[4] = 0;
                  v38 = 0;
                  *(unsigned int *)&v34 = 0x1000000;
                  __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System27refresh_processes_specifics(v14,v36,1,1,&v34);
                  v70 = __RNvMs_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB4_6System7process(v14,v64);
                  if ((!v70) || (__RNvMs5_NtNtCsjlhNuRGinmV_7sysinfo6common6systemNtB5_7Process6status(v70) == 4)) break;
                  v121 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
                  if (SUB128(v121,0) != SUB128(v120,0)) { // branch-flip
                    if (SUB128(v120,0) <= SUB128(v121,0)) {
label_10001c72c:
                      v61 = (long *******)__RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtCs6SvTSpOxgPN_6anyhow5ErrorEB6_(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(0x10067b76a,0x2a));
                      goto label_10001c774;
                    }
                  }
                  else if (SUB124(v120,8) <= SUB124(v121,8)) goto label_10001c72c;
                  __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
                }
                v61 = NULL;
label_10001c774:
                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3PidNtBR_7ProcessEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&v41);
                if ((int)v151 != -2) { // branch-flip
                  __RNvXs_NtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple5macos6systemNtB4_20ProcessorCpuLoadInfoNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v47);
                  v70 = *v42;
                  *v42 = (long ******)(v70 + -1);
                  LORelease();
                  if (v70 != 1) goto label_10001d124;
label_10001c7a0:
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCsjlhNuRGinmV_7sysinfo4unix5apple3cpu7CpuDataE9drop_slowBO_(&v42);
                  v60 = (long *******)__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v14);
                }
                else {
                  v70 = *v42;
                  *v42 = (long ******)(v70 + -1);
                  LORelease();
                  if (v70 == 1) goto label_10001c7a0;
label_10001d124:
                  v60 = (long *******)__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCsjlhNuRGinmV_7sysinfo6common6system3CpuENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v14);
                }
                if (*(long *******)v14)
                  v60 = (long *******)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,(long)*(long *******)v14 * 0x60,8);
                v57 = v61 != NULL;
              }
              if ((v112 != (long *******)0xffffffffffffffff) && (v112 != (long *******)0x8000000000000006)) {
                v87 = &((char *)v112)[0x7ffffffffffffffa];
                if (v112 <= (long *******)0x8000000000000005)
                  v87 = (char *)0x5;
                v110 = 1;
                if (4 <= (long)v87) { // branch-flip
                  if (v87 != (char *)0x4) { // branch-flip
                    if (v87 == (char *)0x5)
                      v60 = (long *******)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                  }
                  else {
                    v60 = (long *******)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v48);
                  }
                }
                else if (v87 != (char *)0x2) { // branch-flip
                  if (v87 == (char *)0x3)
                    v60 = (long *******)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v48);
                }
                else {
                  v60 = (long *******)__RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v48);
                }
              }
              else {
                v110 = 1;
              }
            }
            else {
label_10001f160:
              v57 = 1;
              v61 = v64;
label_10001f170:
              v110 = 1;
            }
label_10001f174:
            if (*(unsigned long *)v35)
              v60 = (long *******)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,*(unsigned long *)v35,1);
            if (v57) {
              a0[1] = (long *****)v61;
              *(char *)a0 = 1;
            }
            else {
              *(unsigned int *)&v36[4] = (int)v61;
              *(unsigned int *)v36 = v110;
              v66 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v60);
              *(unsigned long *)v35 = (char[8])v66;
              v65 = (unsigned long *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v35);
              ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v65 >> 0x20);
              *(unsigned int *)&v37 = (unsigned int)v65;
              if (v8 & 1) { // branch-flip
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if (!v70) {
label_100022380:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
label_10002238c:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,9);
label_100022398:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x6c);
label_1000223a4:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x35);
label_1000223b0:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2c);
label_1000223bc:
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x30);
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
                }
                v51 = (long *******)v70;
                *(unsigned long *)v14 = 0x80;
                *(unsigned long *)&v23[8] = 0;
                *(unsigned long *)v23 = *(unsigned long *)&v15[8];
                *(unsigned __int128 *)v15 = *(unsigned __int128 *)v23 << 0x40;
                v33 = (long *******)v14;
                v64 = (long ******)__RINvXNvCslVgUnQAawMN_9delta_ipcsL_1__NtB5_12DaemonStatusNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(v36,&v33);
                if (v64) { // branch-flip
                  if (*(unsigned long *)v14)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,*(unsigned long *)v14,1);
                }
                else {
                  v64 = v51;
                  if (*(unsigned long *)v14 != 0xffffffffffffffff) {
                    ((char *)&v34)[7] = SUB161(*(unsigned __int128 *)v14,7);
                    *(unsigned short *)((char *)&v34 + 5) = SUB162(*(unsigned __int128 *)v14,5);
                    ((char *)&v34)[4] = SUB161(*(unsigned __int128 *)v14,4);
                    *(unsigned int *)&v34 = SUB164(*(unsigned __int128 *)v14,0);
                    v173 = SUB161(*(unsigned __int128 *)v14,0xf);
                    v172 = SUB165(*(unsigned __int128 *)v14,10);
                    v38 = SUB162(*(unsigned __int128 *)v14,8);
                    v174 = (long *******)*(unsigned long *)v15;
                    v33 = (long *******)&v34;
                    v48 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072bd8a,&v33);
                    v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                    if (v70)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                    goto label_10001f2f4;
                  }
                }
                v51 = (long ******)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v64);
                *(unsigned long *)v14 = 0xffffffffffffffff;
                v64 = v51;
label_10001f370:
                a0[1] = (long *****)v64;
                *(char *)a0 = 1;
                v110 = *(int *)&v65[2] + -1;
                *(int *)&v65[2] = v110;
              }
              else {
                if (v110) { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v64 = (long ******)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(9,1);
                  if (!v64) goto label_10002238c;
                  *(char *)&v64[1] = 10;
                  *v64 = (long ******)dat_10067b82a;
                  v117 = 9;
                  v51 = v64;
                  *(unsigned long *)v14 = 9;
                  *(unsigned long *)v15 = 9;
                  v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v37,v64,9);
                  if (!v70) {
label_10001f31c:
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                    goto label_10001f32c;
                  }
                }
                else {
                  v33 = (long *******)&v36[4];
                  ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
                  *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
                  ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
                  *(unsigned int *)&v34 = (unsigned int)&v33;
                  v173 = '\0';
                  v172 = 0x10008;
                  v38 = 0xaddc;
                  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v14,0x10072c122,&v34);
label_10001f2f4:
                  v117 = *(unsigned long *)v14;
                  v64 = v51;
                  if (*(unsigned long *)v14 == 0xffffffffffffffff) goto label_10001f370;
                  v70 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v37,v51,*(unsigned long *)v15);
                  if (!v70) {
                    if (v117) goto label_10001f31c;
label_10001f32c:
                    v65 = (unsigned long *)CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37);
                    v7 = *(int *)&v65[2];
                    *(int *)&v65[2] = v7 + -1;
                    if (!(v7 + -1)) {
                      v65[1] = 0;
                      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
                    }
                    v7 = 0;
                    if (v114 == 2)
                      v7 = v110;
                    ((char *)a0)[1] = v7;
                    *(char *)a0 = 0;
                    goto label_100021410;
                  }
                }
                a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v70);
                *(char *)a0 = 1;
                if (v117)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v117,1);
                v65 = (unsigned long *)CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37);
                v110 = *(int *)&v65[2] + -1;
                *(int *)&v65[2] = v110;
              }
              if (!v110) {
                v65[1] = 0;
                __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v65);
              }
            }
          }
label_100021410:
          if (v72)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
          v72 = *(long ********)*a1;
          if (v72 != (long *******)0xffffffffffffffff && v72) {
            v68 = *(long ********)&(*a1)[8];
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1); // crossjump-dupe
          }
          goto label_100021440;
        }
        if (v70 != 2) {
          v70 = *(long *)a1[4];
          v66 = *(unsigned long *)&a1[4][8];
          v81 = *(long *)*(char (*)[16])&a1[5][8];
          v73 = *(unsigned long *)a1[6];
          v33 = (char *)s_10067bb79;
          v48 = (void *)0xa;
          if (*(long *)*a1 != -1) { // branch-flip
            ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
            ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
            *(unsigned int *)&v34 = (unsigned int)&v33;
            v63 = 0x10072c15a;
          }
          else {
            if (v110 != 2) {
              *(unsigned __int128 *)v15 = *(char (*)[16])&a1[4][8];
              *(unsigned __int128 *)v45 = *(char (*)[16])&a1[5][8];
              v51 = (long *******)*(unsigned long *)a1[4];
              *(unsigned long *)v14 = 0x8000000000000020;
              *(unsigned long *)v143 = (char[8])*(unsigned long *)&a1[6][8];
              v153 = s_10067bb79;
              v154 = 10;
              ((char *)&v34)[7] = 0;
              *(unsigned short *)((char *)&v34 + 5) = 0;
              ((char *)&v34)[4] = 1;
              *(unsigned int *)&v34 = 0x7e0408;
              __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v33,v14,s_10067bb79,10,v68,v64,v77,&v34);
              if ((long *******)v33 == (long *******)0xfffffffffffffffe) {
                v64 = (long *******)v48;
                goto label_10001b994;
              }
              v174 = (long *******)CONCAT71(v155,v49);
              v173 = (unsigned long)v48 >> 0x38;
              v172 = (undefined5)((unsigned long)v48 >> 0x10);
              v38 = (unsigned short)v48;
              ((char *)&v34)[7] = (char)((unsigned long)v33 >> 0x38);
              *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v33 >> 0x28);
              ((char *)&v34)[4] = (char)((unsigned long)v33 >> 0x20);
              *(unsigned int *)&v34 = (unsigned int)v33;
label_10001bd70:
              v175 = (void *)v156;
              v176 = v157;
              v177 = (void *)v158;
              v178 = v159;
              v179 = v160;
              v180 = v161;
              v181 = v162;
              v182 = v163;
              v183 = v164;
              v184 = v165;
              v185 = v166;
              v186 = v167;
              v187 = v168;
              v188 = v169;
              v189 = v170;
              v190 = v171;
              if ((long *******)v33 != (long *******)0xffffffffffffffff) {
                v87 = &((char *)v33)[0x7ffffffffffffffa];
                if (v33 <= (long *******)0x8000000000000005)
                  v87 = (char *)0x5;
                if (4 <= (long)v87) { // branch-flip
                  if (v87 != (char *)0x4) { // branch-flip
                    if (v87 == (char *)0x5)
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
                  }
                  else {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                  }
                }
                else if (v87 != (char *)0x2) { // branch-flip
                  if (v87 == (char *)0x3)
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
                }
              }
              goto label_10001efb4;
            }
            ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
            ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
            *(unsigned int *)&v34 = (unsigned int)&v33;
            v63 = 0x10072c175;
          }
          v173 = '\0';
          v172 = 0x10008;
          v38 = 0xadcc;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v63,&v34);
          *(unsigned short *)&v46 = 0xf00;
          *(unsigned long *)v143 = 0x12;
          v42 = &dat_10067ae81;
          *(unsigned long *)&v22[8] = 0;
          *(unsigned long *)v22 = (unsigned long)v51;
          *(unsigned __int128 *)v14 = *(unsigned __int128 *)v22 << 0x40;
          a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
          *(char *)a0 = 1;
          if ((unsigned long)(v81 - 1U) <= 0xfffffffffffffffd)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v81,1);
          if (v70) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
            v2 = 0;
            v57 = 1;
          }
          else {
            v2 = 0;
            v57 = 1;
          }
label_10001ee70:
          v32 = 1;
          v56 = 1;
          v55 = 1;
          v92 = 1;
          v9 = 1;
          goto label_10001f7cc;
        }
        v32 = 0;
        v92 = 1;
label_10001b9bc:
        v65 = (unsigned long *)v39;
        v122 = *(unsigned long *)a1[4];
        *(unsigned __int128 *)v35 = a1[4];
        *(unsigned __int128 *)v39 = a1[5];
        *(unsigned __int128 *)v13 = a1[6];
        v33 = (void *)0x10067c069;
        v48 = (void *)0x3;
        if (*(long *)*a1 != -1) { // branch-flip
          ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
          *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
          ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
          *(unsigned int *)&v34 = (unsigned int)&v33;
          v66 = 0x10072c15a;
label_10001d1c8:
          v173 = '\0';
          v172 = 0x10008;
          v38 = 0xadcc;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,v66,&v34);
          *(unsigned short *)&v46 = 0xf00;
          *(unsigned long *)v143 = 0x12;
          v42 = &dat_10067ae81;
          *(unsigned long *)&v16[8] = 0;
          *(unsigned long *)v16 = (unsigned long)v51;
          *(unsigned __int128 *)v14 = *(unsigned __int128 *)v16 << 0x40;
          a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v14);
          *(char *)a0 = 1;
          v90 = (unsigned long)*(unsigned long *)v35 ^ 0x8000000000000000;
          if (0 <= (long)*(unsigned long *)v35)
            v90 = 4;
          if ((v90 != 2) && (v90 != 3)) {
            v122 = (unsigned long)*(unsigned long *)v35;
            if (v90 == 4) {
label_10001f6bc:
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v35);
              if (v122)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v122 * 0x18,8);
              if (1 <= (long)*(unsigned long *)&v39[8]) {
                v65 = (unsigned long *)v13;
                v77 = (long ******)*(unsigned long *)&v39[8];
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v65,v77,1); // crossjump-dupe
              }
            }
          }
          else if (v52) {
label_10001f724:
            v77 = (long ******)v52;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v65,v77,1);
          }
        }
        else {
          if (v110 == 2) {
            ((char *)&v34)[7] = (char)((unsigned long)&v33 >> 0x38);
            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v33 >> 0x28);
            ((char *)&v34)[4] = (char)((unsigned long)&v33 >> 0x20);
            *(unsigned int *)&v34 = (unsigned int)&v33;
            v66 = 0x10072c175;
            goto label_10001d1c8;
          }
          v90 = v122 ^ 0x8000000000000000;
          v123 = 4;
          if (0 <= (long)v122)
            v90 = 4;
          if (2 <= (long)v90) { // branch-flip
            if (v90 != 2) { // branch-flip
              if (v90 != 3) {
                v57 = 0;
                v2 = 0;
                v9 = 0;
                v128 = *(unsigned long *)&a1[5][8];
                v129 = *(unsigned long *)a1[6];
                v130 = *(unsigned long *)&a1[6][8];
                v126 = *(unsigned long *)&a1[4][8];
                v127 = *(unsigned long *)a1[5];
                v40 = (undefined6 *)0x10067c079;
                v123 = 6;
                v51 = (long *******)v122;
                goto label_10001c03c;
              }
              v2 = 0;
              v126 = *(unsigned long *)&a1[4][8];
              v127 = *(unsigned long *)a1[5];
              v128 = *(unsigned long *)&a1[5][8];
              v51 = (long *******)0x8000000000000002;
              v40 = (undefined6 *)0x10067c073;
              v57 = 1;
            }
            else {
              v57 = 0;
              v126 = *(unsigned long *)&a1[4][8];
              v127 = *(unsigned long *)a1[5];
              v40 = &dat_10067ba2b;
              v128 = *(unsigned long *)&a1[5][8];
              v51 = (long *******)0x8000000000000003;
              v2 = 1;
            }
            v123 = 6;
            v9 = 1;
          }
          else if (v90) { // branch-flip
            v57 = 0;
            v2 = 0;
            v51 = (long *******)0x8000000000000001;
            v9 = 1;
            v123 = 7;
            v40 = (undefined6 *)0x10067c06c;
          }
          else {
            v57 = 0;
            v2 = 0;
            v51 = (long *******)0x8000000000000000;
            v9 = 1;
            v40 = &dat_10067ebb8;
          }
label_10001c03c:
          *(unsigned long *)&v15[8] = v127;
          *(unsigned long *)v15 = v126;
          v42 = (long *******)v129;
          *(unsigned long *)v45 = (char[8])v128;
          *(unsigned long *)v143 = (char[8])v130;
          *(unsigned long *)v14 = 0x800000000000000b;
          *(void **)&v131[1] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          *(undefined6 ***)v36 = &v40;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v37,0x10072c4b2,v36);
          v60 = v139;
          v70 = CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37);
          ((unsigned int *)&v37)[1] = 1;
          *(unsigned int *)&v37 = 0x7e0408;
          v66 = __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v34,v14,v139,v140,v68,v64,v77,&v37);
          v64 = (long *******)CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
          v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
          if (v64 != (long *******)0xfffffffffffffffe) { // branch-flip
            v167 = v186;
            v168 = v187;
            v169 = v188;
            v170 = v189;
            v171 = v190;
            v159 = v178;
            v160 = v179;
            v161 = v180;
            v162 = v181;
            v165 = v184;
            v166 = v185;
            v163 = v182;
            v164 = v183;
            v158 = (long *******)v177;
            v157 = v176;
            v156 = (long *******)v175;
            v155 = (undefined7)((unsigned long)v174 >> 8);
            v49 = (unsigned char)v174;
            v33 = (void *)v64;
            v48 = (void *)v61;
            if (v70)
              v66 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
            if ((v64 != (long *******)0xffffffffffffffff) && (v64 == (long *******)0x800000000000000a)) {
              v14[8] = v49;
              *(unsigned long *)v14 = (char[8])v48;
              memcpy(&v14[9],&v155,7);
              v46 = v161;
              *(unsigned long *)v143 = (char[8])v160;
              v42 = (long *******)v159;
              *(unsigned long *)v45 = (char[8])v158;
              v144 = v162;
              v47 = v163;
              v145 = v164;
              *(unsigned long *)&v15[8] = (unsigned long)v157;
              *(unsigned long *)v15 = (unsigned long)v156;
              if ((long)v48 <= 1) {
                if ((long *******)v48) {
                  if (v123 == 7) {
                    v58 = 0x63757272;
                    v86 = (*(unsigned int *)v40 & 0xff00ff00) >> 8 | (*(unsigned int *)v40 & 0xff00ff) << 8;
                    v86 = v86 >> 0x10 | v86 << 0x10;
                    if (v86 == 0x63757272) {
                      v58 = 0x72656e74;
                      v86 = (*(unsigned int *)((long)v40 + 3) & 0xff00ff00) >> 8 | (*(unsigned int *)((long)v40 + 3) & 0xff00ff) << 8;
                      v86 = v86 >> 0x10 | v86 << 0x10;
                      if (v86 == 0x72656e74) {
                        v76 = 0;
                        goto label_10001ced0;
                      }
                    }
                    v76 = 1;
                    if (v86 < v58)
                      v76 = 0xffffffff;
                    goto label_10001ced0;
                  }
                  goto label_100021678;
                }
                if (v123 != 4) goto label_100021678;
                v58 = (*(unsigned int *)v40 & 0xff00ff00) >> 8 | (*(unsigned int *)v40 & 0xff00ff) << 8;
                v58 = v58 >> 0x10 | v58 << 0x10;
                v55 = 0x6c697374 <= v58;
                v56 = v58 == 0x6c697374;
label_10001cec8:
                v76 = v55 && !v56;
                if (!v55)
                  v76 = 0xffffffff;
label_10001ced0:
                if (v76) goto label_100021678;
                v43 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout(v66);
                v54 = (unsigned long *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&v43);
                if (!(a1[0xc][1] & 1)) {
                  ((unsigned int *)&v37)[1] = 0;
                  *(unsigned int *)&v37 = 0;
                  v139 = (long *******)0x1;
                  v140 = NULL;
                  if (3 <= (long)*(unsigned long *)v14) { // branch-flip
                    if (*(unsigned long *)v14 == 3) {
                      ((char *)&v34)[7] = (char)((unsigned long)v45 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v45 >> 0x28);
                      ((char *)&v34)[4] = (char)((unsigned long)v45 >> 0x20);
                      *(unsigned int *)&v34 = (unsigned int)v45;
                      v173 = '\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v174 = (long *******)&v46;
                      v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,0x10072c35d,&v34) & 1) goto label_100020a88;
                      if (v51 != (long *******)0xffffffffffffffff) {
                        v44[0] = (long *******)((unsigned long)v14 | 8);
                        ((char *)&v34)[7] = (char)((unsigned long)v44 >> 0x38);
                        *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v44 >> 0x28);
                        ((char *)&v34)[4] = (char)((unsigned long)v44 >> 0x20);
                        *(unsigned int *)&v34 = (unsigned int)v44;
                        v173 = '\0';
                        v172 = 0x10008;
                        v38 = 0x418;
                        __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10072c364,&v34);
                      }
                      goto label_10001f43c;
                    }
                    ((char *)&v34)[7] = (char)((unsigned long)v45 >> 0x38);
                    *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v45 >> 0x28);
                    ((char *)&v34)[4] = (char)((unsigned long)v45 >> 0x20);
                    *(unsigned int *)&v34 = (unsigned int)v45;
                    v173 = '\0';
                    v172 = 0x10004;
                    v38 = 0x2268;
                    v174 = (long *******)((unsigned long)v14 | 8);
                    v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    if (!(__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,0x10072c3a7,&v34) & 1)) {
                      v61 = v145;
                      v53 = 0;
                      if (v145) { // branch-flip
                        v70 = 0;
                        v81 = (long)v145 * 0x38;
                        v60 = v47;
                        v112 = v47;
                        do {
                          v71 = &v112[7];
                          if (*v112 != (long ******)0xffffffffffffffff) { // branch-flip
                            v44[0] = &v60[3];
                            ((char *)&v34)[7] = (char)((unsigned long)v50 >> 0x38);
                            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v50 >> 0x28);
                            ((char *)&v34)[4] = (char)((unsigned long)v50 >> 0x20);
                            *(unsigned int *)&v34 = (unsigned int)v50;
                            v175 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
                            v66 = 0x10072c3ce;
                            v174 = (long *******)v44;
                            v50[0] = v60;
                          }
                          else {
                            v44[0] = &v60[1];
                            v70 += 1;
                            ((char *)&v34)[7] = (char)((unsigned long)v44 >> 0x38);
                            *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v44 >> 0x28);
                            ((char *)&v34)[4] = (char)((unsigned long)v44 >> 0x20);
                            *(unsigned int *)&v34 = (unsigned int)v44;
                            v66 = 0x10072c3c0;
                            v53 = v70;
                          }
                          v173 = '\0';
                          v172 = 0x10008;
                          v38 = 0x418;
                          if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,v66,&v34) & 1) goto label_100020a60;
                          v81 -= 0x38;
                          v60 = v71;
                          v112 = v71;
                        } while (v81);
                      }
                      else {
                        v70 = 0;
                      }
                      v44[0] = (long *******)((long)v61 - v70);
                      ((char *)&v34)[7] = (char)((unsigned long)&v53 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v53 >> 0x28);
                      ((char *)&v34)[4] = (char)((unsigned long)&v53 >> 0x20);
                      *(unsigned int *)&v34 = (unsigned int)&v53;
                      v173 = '\0';
                      v172 = 0x10064;
                      v38 = 0xb080;
                      v174 = (long *******)v44;
                      v175 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                      if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,0x10072c3e3,&v34) & 1) {
label_100020a60:
                        *(unsigned long *)&v131[1] = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
                        *(unsigned long *)v36 = (undefined6 **)0xffffffffffffffff;
                        goto label_10001cf74;
                      }
                      goto label_10001f43c;
                    }
label_100020a88:
                    *(unsigned long *)&v131[1] = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
                    *(unsigned long *)v36 = (undefined6 **)0xffffffffffffffff;
label_10001cf74:
                    if (CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37))
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,CONCAT44(((unsigned int *)&v37)[1],(unsigned int)v37),1);
                  }
                  else {
                    if (2 <= (unsigned long)((long)*(unsigned long *)v14 - 1U)) { // branch-flip
                      if (*(unsigned long *)&v15[8]) {
                        v70 = *(unsigned long *)&v15[8] * 0x38;
                        v61 = (long *******)(*(unsigned long *)v15 + 0x18);
                        do {
                          v174 = &v61[-3];
                          v116 = 0x2a;
                          if (!*(char *)&v61[3])
                            v116 = 0x20;
                          v44[0] = (long *******)CONCAT44(((unsigned int *)&v44[0])[1],v116);
                          ((char *)&v34)[7] = (char)((unsigned long)v44 >> 0x38);
                          *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v44 >> 0x28);
                          ((char *)&v34)[4] = (char)((unsigned long)v44 >> 0x20);
                          *(unsigned int *)&v34 = (unsigned int)v44;
                          v173 = '\0';
                          v172 = 0x10064;
                          v38 = 0xb768;
                          v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          v177 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                          v176 = v61;
                          if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,0x10072c353,&v34) & 1) goto label_100020a60;
                          v61 = &v61[7];
                          v70 -= 0x38;
                        } while (v70);
                      }
                    }
                    else {
                      *(unsigned int *)&v34 = (unsigned int)v14 | 8;
                      ((char *)&v34)[7] = (char)((unsigned long)v14 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v14 >> 0x28);
                      ((char *)&v34)[4] = (char)((unsigned long)v14 >> 0x20);
                      v173 = '\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v174 = (long *******)v45;
                      v175 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                      if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v37,0x10075d458,0x10072c35d,&v34) & 1) {
                        *(unsigned long *)&v131[1] = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtBN_3fmt5ErrorE4fromCs40CL2fjZNU_5delta();
                        *(unsigned long *)v36 = (undefined6 **)0xffffffffffffffff;
                        goto label_10001cf74;
                      }
                    }
label_10001f43c:
                    *(unsigned int *)&v36[4] = ((unsigned int *)&v37)[1];
                    *(unsigned int *)v36 = (unsigned int)v37;
                    *(unsigned long *)&v131[1] = (void *)v139;
                    v132 = v140;
                  }
                  v70 = (long)*(long *)v36;
                  v66 = (unsigned long)*(unsigned long *)&v131[1];
                  v59 = (long *****)*(unsigned long *)&v131[1];
                  if (*(long *)v36 != (undefined6 **)0xffffffffffffffff) { // branch-flip
                    v81 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v54,*(unsigned long *)&v131[1],v132);
                    if (!v81) {
                      if (v70)
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
                      v110 = *(int *)&v54[2];
                      *(int *)&v54[2] = v110 + -1;
                      if (!(v110 + -1)) {
                        v54[1] = 0;
                        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v54);
                      }
                      if (*(unsigned long *)v14 != 4) // branch-flip
                        v57 = 0;
                      else {
                        v64 = v47;
                        v70 = (long)v145 * 0x38;
                        do {
                          v81 = v70;
                          if (!v81) break;
                          v61 = &v64[7];
                          v77 = *v64;
                          v64 = v61;
                          v70 = v81 + -0x38;
                        } while (v77 == (long ******)0xffffffffffffffff);
                        v57 = v81 != 0;
                      }
                      ((bool *)a0)[1] = v57;
                      *(char *)a0 = 0;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(v14);
                      goto label_100021410;
                    }
                    a0[1] = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v81);
                    *(char *)a0 = 1;
                    if (v70)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,1);
                  }
                  else {
label_10001f648:
                    a0[1] = v59;
                    *(char *)a0 = 1;
                  }
                  v110 = *(int *)&v54[2];
                  *(int *)&v54[2] = v110 + -1;
                  if (!(v110 + -1)) {
                    v54[1] = 0;
                    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v54);
                  }
                  goto label_10001f674;
                }
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v70 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
                if (v70) {
                  ((char *)&v34)[7] = 0;
                  *(unsigned short *)((char *)&v34 + 5) = 0;
                  ((char *)&v34)[4] = 0;
                  *(unsigned int *)&v34 = 0x80;
                  v173 = (unsigned long)v70 >> 0x38;
                  v172 = (undefined5)((unsigned long)v70 >> 0x10);
                  v38 = v70;
                  v174 = NULL;
                  v44[0] = (long *******)&v34;
                  v61 = (long *******)__RINvXNvCslVgUnQAawMN_9delta_ipcsD_1__NtB5_18OrganizationResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs40CL2fjZNU_5delta(v14,v44);
                  if (v61) { // branch-flip
                    v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                    if (v70)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v173,CONCAT52(v172,v38)),v70,1);
                  }
                  else {
                    v70 = CONCAT17(((char *)&v34)[7],CONCAT25(*(unsigned short *)((char *)&v34 + 5),CONCAT14(((char *)&v34)[4],(unsigned int)v34)));
                    v61 = (long *******)CONCAT17(v173,CONCAT52(v172,v38));
                    if (v70 != -1) {
                      ((unsigned int *)&v37)[1] = (unsigned int)((unsigned long)v70 >> 0x20);
                      *(unsigned int *)&v37 = (unsigned int)v34;
                      v140 = v174;
                      ((char *)&v34)[7] = (char)((unsigned long)&v37 >> 0x38);
                      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v37 >> 0x28);
                      ((char *)&v34)[4] = (char)((unsigned long)&v37 >> 0x20);
                      *(unsigned int *)&v34 = (unsigned int)&v37;
                      v173 = '\0';
                      v172 = 0x10004;
                      v38 = 0x2268;
                      v139 = v61;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v36,0x10072bd8a,&v34);
                      goto label_10001cf74;
                    }
                  }
                  v59 = (long *****)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v61);
                  goto label_10001f648;
                }
                goto label_100022380;
              }
              if ((long *******)v48 != (long *******)0x2) { // branch-flip
                if ((long *******)v48 != (long *******)0x3) { // branch-flip
                  if (v123 == 6) {
                    v80 = ((unsigned long)*v40 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*v40 & 0xff00ff00ff00ff) << 8;
                    v88 = v80 & 0xffff0000ffff;
                    v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                    v88 = 0x696e766974650000;
label_10001cec4:
                    v55 = v88 <= v80;
                    v56 = v80 == v88;
                    goto label_10001cec8;
                  }
                }
                else if (v123 == 6) {
                  v80 = ((unsigned long)*v40 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*v40 & 0xff00ff00ff00ff) << 8;
                  v88 = v80 & 0xffff0000ffff;
                  v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                  v88 = 0x6372656174650000;
                  goto label_10001cec4;
                }
              }
              else if (v123 == 6) {
                v80 = ((unsigned long)*v40 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*v40 & 0xff00ff00ff00ff) << 8;
                v88 = v80 & 0xffff0000ffff;
                v80 = v88 >> 0x10 | ((v80 & 0xffff0000ffff0000) >> 0x10 | v88 << 0x10) << 0x20;
                v88 = 0x7377697463680000;
                goto label_10001cec4;
              }
label_100021678:
              ((char *)&v34)[7] = (char)((unsigned long)&v40 >> 0x38);
              *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)&v40 >> 0x28);
              ((char *)&v34)[4] = (char)((unsigned long)&v40 >> 0x20);
              *(unsigned int *)&v34 = (unsigned int)&v40;
              v173 = '\0';
              v172 = 0x10008;
              v38 = 0xadcc;
              a0[1] = (long *****)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072c4b9,&v34);
              *(char *)a0 = 1;
label_10001f674:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(v14);
            }
            else {
              a0[1] = (long *****)__RNvCs40CL2fjZNU_5delta17unexpected_result("orgcurrentswitchinvitecalled `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",3);
              *(char *)a0 = 1;
            }
            if ((v64 != (long *******)0xffffffffffffffff) && (v64 != (long *******)0x800000000000000a))
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(&v33);
          }
          else {
            a0[1] = (long *****)v61;
            *(char *)a0 = 1;
            if (v70)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v70,1);
          }
          if (v90 == 2) {
            if (!v52)
              v2 = 1;
            if (v2) goto label_10001f734;
            goto label_10001f724;
          }
          if (v90 != 3) {
            if ((v90 != 4) || (!v9)) goto label_10001f734;
            goto label_10001f6bc;
          }
          if (!v52)
            v57 = 1;
          if (!v57) goto label_10001f724;
        }
label_10001f734:
        v56 = 1;
        v57 = 1;
label_10001f7c8:
        v2 = 1;
        v55 = 1;
        v9 = 1;
      }
label_10001f7cc:
      if (v72)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
      v70 = *(long *)*a1;
      goto label_10001f7ec;
    }
    if (*(long *)*a1 != -1) {
      __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v14,*(unsigned long *)&(*a1)[8],*(unsigned long *)a1[1]);
      if (*(unsigned long *)v14 != 1) {
        ((char *)&v34)[7] = SUB161(*(unsigned __int128 *)v14,0xf);
        *(unsigned short *)((char *)&v34 + 5) = SUB162(*(unsigned __int128 *)v14,0xd);
        ((char *)&v34)[4] = SUB161(*(unsigned __int128 *)v14,0xc);
        *(unsigned int *)&v34 = SUB164(*(unsigned __int128 *)v14,8);
        v173 = SUB161(*(unsigned __int128 *)v15,7);
        v172 = SUB165(*(unsigned __int128 *)v15,2);
        v38 = SUB162(*(unsigned __int128 *)v15,0);
        if (5 <= (long)*(unsigned long *)v15) { // branch-flip
          if (*(unsigned long *)v15 != 5) { // branch-flip
            if (*(unsigned long *)v15 != 10) { // branch-flip
              if (*(unsigned long *)v15 != 6) goto label_10001c21c;
              v75 = ((unsigned short *)v51)[2];
              v57 = *(int *)v51 == 0x65726874;
              v85 = 0x6461;
            }
            else {
              v75 = *(unsigned short *)&v51[1];
              v57 = *v51 == (long ******)0x6974616d6f747561;
              v85 = 0x6e6f;
            }
          }
          else {
            v75 = ((unsigned char *)v51)[4];
            v57 = *(int *)v51 == 0x696d6461;
            v85 = 0x6e;
          }
label_10001c214:
          if (v57 && v75 == v85) goto label_10001c470;
        }
        else if (*(unsigned long *)v15 != 2) { // branch-flip
          if (*(unsigned long *)v15 == 3) {
            if (*(short *)v51 != 0x7572 || ((char *)v51)[2] != 'n') {
              v75 = ((unsigned char *)v51)[2];
              v57 = *(short *)v51 == 0x6c63;
              v85 = 0x69;
              goto label_10001c214;
            }
label_10001c470:
            v51 = (long *******)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
            *(unsigned long *)v14 = (char[8])&v34;
            a0[1] = (long *****)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10067bb18,v14);
            v56 = 1;
            *(char *)a0 = 1;
            goto label_10001dfe4;
          }
        }
        else if (*(short *)v51 == 0x6264) goto label_10001c470;
      }
    }
label_10001c21c:
    *(unsigned __int128 *)v20 = *a1;
    v173 = SUB161(*(unsigned __int128 *)v20,0xf);
    v172 = SUB165(*(unsigned __int128 *)v20,10);
    v38 = SUB162(*(unsigned __int128 *)v20,8);
    ((char *)&v34)[7] = SUB161(*(unsigned __int128 *)v20,7);
    *(unsigned short *)((char *)&v34 + 5) = SUB162(*(unsigned __int128 *)v20,5);
    ((char *)&v34)[4] = SUB161(*(unsigned __int128 *)v20,4);
    *(unsigned int *)&v34 = SUB164(*(unsigned __int128 *)v20,0);
    v174 = *(long ********)a1[1];
    __RNvCs40CL2fjZNU_5delta21normalize_open_target(&v33,&v34);
    if ((long *******)v33 == (long *******)0xfffffffffffffffe) {
      a0[1] = (long *****)v48;
      *(char *)a0 = 1;
      if (v72)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
      v2 = 1;
      v56 = 1;
      v32 = 1;
      v57 = 1;
      v55 = 1;
      v92 = 1;
      v9 = 1;
      v70 = *(long *)&a1[1][8];
      goto label_10001c320;
    }
    memcpy(&v15[9],&v155,7);
    v15[8] = v49;
    v51 = (long *******)v33;
    *(unsigned long *)v14 = 0x8000000000000000;
    *(unsigned long *)v15 = (unsigned long)v48;
    v45[0] = a1[0xc][0] ^ 1;
    v153 = &dat_10067ebbc;
    v154 = 4;
    ((char *)&v34)[7] = 0;
    *(unsigned short *)((char *)&v34 + 5) = 0;
    ((char *)&v34)[4] = 1;
    *(unsigned int *)&v34 = 0x7e0408;
    __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v33,v14,0x10067ebbc,4,v68,v64,v77,&v34);
    if ((long *******)v33 != (long *******)0xfffffffffffffffe) { // branch-flip
      v184 = v165;
      v185 = v166;
      v186 = v167;
      v187 = v168;
      v188 = v169;
      v189 = v170;
      v190 = v171;
      v176 = v157;
      v177 = (void *)v158;
      v178 = v159;
      v179 = v160;
      v180 = v161;
      v181 = v162;
      v182 = v163;
      v183 = v164;
      v174 = (long *******)CONCAT71(v155,v49);
      v173 = (unsigned long)v48 >> 0x38;
      v172 = (undefined5)((unsigned long)v48 >> 0x10);
      v38 = (unsigned short)v48;
      ((char *)&v34)[7] = (char)((unsigned long)v33 >> 0x38);
      *(unsigned short *)((char *)&v34 + 5) = (unsigned short)((unsigned long)v33 >> 0x28);
      ((char *)&v34)[4] = (char)((unsigned long)v33 >> 0x20);
      *(unsigned int *)&v34 = (unsigned int)v33;
      v175 = (void *)v156;
      if ((long *******)v33 != (long *******)0xffffffffffffffff) {
        v87 = &((char *)v33)[0x7ffffffffffffffa];
        if (v33 <= (long *******)0x8000000000000005)
          v87 = (char *)0x5;
        if (4 <= (long)v87) { // branch-flip
          if (v87 != (char *)0x4) { // branch-flip
            if (v87 == (char *)0x5)
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v33);
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
          }
        }
        else if (v87 != (char *)0x2) { // branch-flip
          if (v87 == (char *)0x3)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
        }
        else {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta((unsigned long)&v34 | 8);
        }
      }
      v74 = 0;
      ((char *)a0)[1] = 0;
    }
    else {
      a0[1] = (long *****)v48;
      v74 = 1;
    }
    *(char *)a0 = v74;
    if (v72)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v72,1);
label_100021440:
    v70 = *(long *)&a1[1][8];
    if ((v70 != -1) && (v70))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[2],v70,1);
    v77 = *v119;
    if (v77 == (long ******)0xffffffffffffffff)
      return;
    if ((long ******)0x8000000000000016 <= v77)
      return;
    v90 = (unsigned long)v77 ^ 0x8000000000000000;
    if (0 <= (long)v77)
      v90 = 0x14;
    if (v90 - 9 <= 0xc)
      return;
    if (6 < v90) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119); // return-dupe
      return;
    }
    if (1L << (v90 & 0x3f) & 0x5aU)
      return;
    if (v90 != 2) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119);
      return;
    }
label_1000214c4:
    v70 = *(long *)&a1[5][8];
label_10001f944:
    if (!v70)
      return;
    v66 = *(unsigned long *)a1[6]; // return-dupe
    v73 = 1; // return-dupe
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73); // return-dupe
    return;
  }
  if (v77 != (long ******)0x8000000000000016) { // branch-flip
    if (!(a1[3][3] & 1)) goto label_10001b024;
    v70 = (long)v77 + 0x7fffffffffffffea;
    if (v77 <= (long ******)0x8000000000000015)
      v70 = 5;
    if (v70 != 8) { // branch-flip
      if (v70 != 7) {
label_10001b084:
        v57 = 1;
        v70 = *(long *)&a1[1][8];
        goto label_10001b090;
      }
    }
    else if (*(long *)a1[4] != -1) goto label_10001b084;
label_10001afb8:
    v59 = (long *****)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta("--in-memory cannot open a Delta window; use a thread or db commandthreaddb",0x42);
  }
  else {
    if ((!(a1[3][3] & 1)) && (*(long *)*a1 == -1)) goto label_10001b024;
    v59 = (long *****)__RINvCs40CL2fjZNU_5delta18invalid_invocationReEB2_("daemon commands reject paths and --in-memory--in-memory cannot open a Delta window; use a thread or db commandthreaddb",0x2c);
  }
  a0[1] = v59;
  *(char *)a0 = 1;
label_10001b64c:
  v32 = 1;
  v2 = 1;
  v56 = 1;
  v57 = 1;
  v55 = 1;
  v92 = 1;
  v9 = 1;
  v70 = *(long *)*a1;
label_10001f7ec:
  if (v70 != -1) {
    if (v70)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&(*a1)[8],v70,1);
  }
  v70 = *(long *)&a1[1][8];
label_10001c320:
  if (v70 != -1) {
    if (v70)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[2],v70,1);
  }
  v77 = *v119;
  if (v77 == (long ******)0xffffffffffffffff)
    return;
  v70 = (long)v77 + 0x7fffffffffffffea;
  if (v77 <= (long ******)0x8000000000000015)
    v70 = 5;
  if (v70 <= 3) {
    if (v70 <= 1) {
      if (!v70)
        return;
      if ((a1[4][0] & 6) != 2)
        return;
      v70 = *(long *)&a1[4][8];
      if (!v70)
        return;
      v66 = *(unsigned long *)a1[5]; // return-dupe
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    if (v70 == 2) {
      if (!v32)
        return;
      v79 = &a1[4];
      v90 = *(unsigned long *)*v79 ^ 0x8000000000000000;
      if (0 <= (long)*(unsigned long *)*v79)
        v90 = 4;
      if (v90 <= 1)
        return;
      if (2 <= v90 - 2) { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v79);
        if (*(long *)*v79)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)*v79 * 0x18,8);
        v70 = *(long *)&a1[5][8];
        if (v70 == -1)
          return;
        v81 = 0x58;
      }
      else {
        v70 = *(long *)&a1[4][8];
        v81 = 0x48;
      }
      if (!v70)
        return;
      v66 = *(unsigned long *)&(*a1)[v81 + 8];
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
    if (!v2)
      return;
    if (*(long *)a1[4])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
    v70 = *(long *)&a1[5][8];
    if (v70 == -1)
      return;
    goto label_10001f944;
  }
  if (6 <= v70) {
    if (v70 == 6) {
      if (v56) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta15WorktreeCommandEBD_(&a1[4]);
        return;
      }
      return;
    }
    v57 = v55;
    if (v70 != 7) {
      if (*(long *)a1[4] != -1) {
        if (v92) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta10OrgCommandEBD_(&a1[4]);
          return;
        }
        return;
      }
      if (!v9)
        return;
      v70 = *(long *)&a1[4][8];
      if (v70 < 1)
        return;
      v66 = *(unsigned long *)a1[5];
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    }
label_10001f86c:
    if (!v57)
      return;
    v70 = *(long *)a1[4];
    if (v70 == -1)
      return;
    if (!v70)
      return;
    v66 = *(unsigned long *)&a1[4][8]; // return-dupe
    v73 = 1;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
    return;
  }
  if (v70 == 4) goto label_10001f86c;
  v90 = (unsigned long)v77 ^ 0x8000000000000000;
  if (0 <= (long)v77)
    v90 = 0x14;
  switch(v90) {
    case 1:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta20OptionalProducerArgsEBD_(&a1[4]);
      return;
    case 2:
      if (*(long *)a1[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
      goto label_1000214c4;
    case 3:
      if (*(long *)a1[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta12ProducerArgsEBD_(&a1[5][8]);
      return;
    case 4:
      goto label_10001fb10;
    default:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta13ThreadCommandEBD_(v119);
      return;
    case 6:
      goto label_10001fbb4;
    case 9:
      break;
    case 10:
      if (1 <= *(long *)a1[9])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[9][8],*(long *)a1[9],1);
      if (*(long *)a1[6])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[6][8],*(long *)a1[6],1);
      v70 = *(long *)&a1[7][8];
      if (!v70)
        return;
      v66 = *(unsigned long *)a1[8];
      goto label_1000214d0;
    case 0xb:
      goto label_10001fc40;
    case 0xc:
      break;
    case 0xd:
      break;
    case 0xe:
      if (*(long *)a1[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
      if (1 <= *(long *)&a1[5][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[6],*(long *)&a1[5][8],1);
      if (1 <= *(long *)a1[7])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[7][8],*(long *)a1[7],1);
      if (1 <= *(long *)&a1[8][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[9],*(long *)&a1[8][8],1);
      v70 = *(long *)a1[10];
      if (v70 < 1)
        return;
      v66 = *(unsigned long *)&a1[10][8];
      goto label_1000214d0;
    case 0xf:
label_10001fb10:
      if (*(long *)a1[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta20OptionalProducerArgsEBD_(&a1[5][8]);
      return;
    case 0x10:
      break;
    case 0x11:
      if (1 <= *(long *)a1[4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[4][8],*(long *)a1[4],1);
      v70 = *(long *)&a1[5][8];
      if (v70 <= 0)
        return;
      v66 = *(unsigned long *)a1[6];
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    case 0x12:
label_10001fbb4:
      v70 = *(long *)a1[4];
      if (v70 <= 0)
        return;
      v66 = *(unsigned long *)&a1[4][8];
      v73 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    case 0x13:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&a1[5]);
      if (*(long *)a1[5])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[5][8],*(long *)a1[5] * 0x18,8);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&a1[6][8]);
      v70 = *(long *)&a1[6][8];
      if (!v70)
        return;
      v66 = *(unsigned long *)a1[7];
      v70 *= 0x18; // return-dupe
      v73 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    case 0x14:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v119);
      if (*v119)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[4],(long)*v119 * 0x18,8);
      if (1 <= *(long *)&a1[9][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[10],*(long *)&a1[9][8],1);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&a1[5]);
      if (*(long *)a1[5])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[5][8],*(long *)a1[5] * 0x18,8);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&a1[6][8]);
      if (*(long *)&a1[6][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[7],*(long *)&a1[6][8] * 0x18,8);
      v70 = *(long *)a1[8];
      if (!v70)
        return;
      v66 = *(unsigned long *)&a1[8][8];
      goto label_1000214d0;
    case 0x15:
      if (1 <= *(long *)&a1[5][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[6],*(long *)&a1[5][8],1);
label_10001fc40:
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(&a1[4]);
      v70 = *(long *)a1[4];
      if (!v70)
        return;
      v66 = *(unsigned long *)&a1[4][8];
      v70 *= 0x18;
      v73 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
      return;
    
  }
  v70 = *(long *)a1[4];
  if (!v70)
    return;
  v66 = *(unsigned long *)&a1[4][8];
label_1000214d0:
  v73 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v70,v73);
  return;
}