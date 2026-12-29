// Generated c pseudocode; not original source.
// Address: 0x1009356e8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18prepare_text_mergeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(long *a0,char (*a1)[16],long a2,long a3,long a4) // return-dupe x2, warn: iteboolean: re-rolled 1 0/1 select diamond(s) to a boolean assignment in __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18prepare_text_mergeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app
{
  long v1; // tmp
  char *v2; // tmp
  char (*v3)[16]; // x20
  int v4; // stack - 0x4c0 | w21 | w23 | w27 | w8
  int v5; // stack - 0x4c8 | w20 | w21 | w8
  char *v6; // x25
  unsigned char *v7; // stack - 0x530 | x8
  unsigned long *v8; // stack - 0x508 | x10 | x27 | x8
  unsigned long *v9; // stack - 0x510 | x8 | x9
  unsigned long *v10; // stack - 0x508 | x10 | x20 | x25 | x27 | x8
  int v11; // stack - 0x4e0 | w19 | w24 | w8 | w9
  int v12; // w23
  unsigned int v13; // w8
  int v14; // stack - 0x508 | w8
  char v15; // stack - 0x3e0 | w24
  char v16 [16]; // q1 | stack - 0x3c8 | stack - 0x3ef | stack - 0x3f0 | stack - 0x3f7 | stack - 0x3f8 | stack - 0x90 | stack - 0xf0 | x8
  char v17 [16]; // q0 | q2 | stack - 0x3d4 | stack - 0x3d8 | stack - 0x3db | stack - 0x3df | stack - 0x3e3 | stack - 0x3e7 | stack - 0x3e8 | stack - 0x80 | stack - 0xe0 | w8
  char v18 [16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x158 | stack - 0x160 | stack - 0xc8 | stack - 0xd0 | x10 | x12 | x8
  char v19 [16]; // d1 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x150 | stack - 0xb8 | stack - 0xc0
  char v20 [16]; // d1 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x150 | stack - 0xb8 | stack - 0xc0
  char v21 [16]; // q0 | stack - 0x108 | stack - 0x110 | stack - 0x138 | stack - 0xa7 | stack - 0xa8 | stack - 0xb0 | w8
  char v22 [16]; // stack - 0x88
  char v23 [16]; // stack - 0x88
  char v24 [16]; // q0
  char v25 [16]; // tmp
  undefined8 v26; // stack - 0x380 | stack - 0x430 | x23
  int v27; // stack - 0x4b8 | w25 | w8
  char **v28; // stack - 0x410 | x21
  char v29; // stack - 0x108 | stack - 0xa8 | w8
  char v30 [8]; // d0 | q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x428 | stack - 0x460 | stack - 0x470 | stack - 0x480 | stack - 0x530 | stack - 0x568 | stack - 0x570 | x19 | x20 | x21 | x22 | x23 | x24 | x3 | x8 | x9
  char *v31; // d0 | stack - 0x100 | stack - 0x3b0 | stack - 0x408 | x10
  long v32; // d0 | stack - 0xd0 | w9 | x8
  char v33 [16]; // q0 | stack - 0x100 | stack - 0x378 | stack - 0x4a0 | stack - 0x4d0 | stack - 0x4d8 | stack - 0x520 | stack - 0x98 | stack - 0xa0 | stack - 0xc8 | x0 | x1 | x12 | x19 | x20 | x21 | x23 | x24 | x26 | x28 | x8 | x9
  long v34; // d0 | stack - 0x130 | stack - 0x160 | stack - 0xd0 | x10 | x12
  char v35 [16]; // d1 | q0 | stack - 0x100 | stack - 0x3d0 | stack - 0x400 | stack - 0x578 | stack - 0x598 | stack - 0xa0 | stack - 0xf8 | x10 | x8 | x9
  char **v36; // stack - 0x420 | x8 | x9
  char v37 [16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  char v38 [16]; // stack - 0x380 | stack - 0x448 | stack - 0x450 | x19 | x20
  char v39 [16]; // q0 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x4d8 | stack - 0xa0 | x19 | x23 | x25 | x8 | x9
  long v40; // stack - 0x498 | x22
  char v41 [16]; // d1 | q0 | q1 | stack - 0x360 | stack - 0x364 | stack - 0x368 | stack - 0x370 | stack - 0x378 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480 | stack - 0x4f8 | stack - 0x500 | stack - 0x528 | w19 | w20 | w8 | x0 | x1 | x13 | x19 | x20 | x22 | x26 | x3 | x8 | x9
  bool v42; // stack - 0x4c8 | tmpzr | w20 | w8 | zr
  bool v43; // tmpzr | w21 | w22 | zr
  bool v44; // tmpzr | w27 | zr
  unsigned long v45; // stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x528 | stack - 0xa0 | x0 | x1 | x12 | x13 | x23 | x26 | x8
  unsigned long v46; // x0
  char v47 [8]; // stack - 0x380 | x3
  unsigned char v48; // w22 | w24 | w8
  long v49; // stack - 0x378 | stack - 0x490 | stack - 0x4a0 | stack - 0x4c0 | stack - 0x90 | stack - 0xa0 | x1 | x10 | x11 | x19 | x20 | x21 | x23 | x24 | x25 | x8 | x9
  char (*v50)[16]; // stack - 0x5a0 | x8 | x9
  char *v51; // stack - 0x4c8 | x1 | x20 | x21 | x22 | x23 | x8
  unsigned long *v52; // stack - 0x508 | x10 | x25 | x27 | x8
  char **v53; // x8
  long v54; // stack - 0x4a8 | stack - 0x4b8 | stack - 0x98 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x22 | x23 | x24 | x25 | x8 | x9
  long v55; // stack - 0x378 | stack - 0x488 | stack - 0x4e0 | stack - 0x90 | x1 | x20 | x21 | x22 | x23 | x24 | x25 | x28 | x8 | x9
  long *v56; // x9
  unsigned long v57; // stack - 0x538 | stack - 0xc0 | x10 | x12 | x26 | x28 | x8 | x9
  unsigned long v58; // d0 | stack - 0x4d0 | stack - 0x518 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x0 | x1 | x10 | x11 | x19 | x20 | x21 | x23 | x24 | x28 | x8 | x9
  char **v59; // stack - 0x378 | stack - 0x410 | stack - 0x4b8 | stack - 0x528 | stack - 0x550 | stack - 0x5d8 | x10 | x11 | x20 | x21 | x22 | x23 | x28 | x8 | x9
  unsigned long *v60; // stack - 0x508 | x10 | x27 | x8 | x9
  long v61; // stack - 0x4a0 | stack - 0x540 | x10 | x21 | x27 | x8
  char **v62; // stack - 0x4d0 | x10 | x8
  char (*v63)[16]; // stack - 0x418 | stack - 0x580 | stack - 0x588 | stack - 0x590 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x8
  unsigned char *v64; // stack - 0x4e8 | x10 | x25
  long v65; // stack - 0x4d8 | x11 | x8
  unsigned long v66; // stack - 0x4c8 | stack - 0x518 | stack - 0x90 | x10 | x11 | x15 | x19 | x21 | x23 | x28 | x8
  unsigned long v67; // stack - 0x378 | stack - 0x4d8 | stack - 0xa0 | x1 | x11 | x12 | x13 | x20 | x22 | x23 | x26 | x28 | x9
  unsigned long v68; // stack - 0x370 | stack - 0x4c8 | stack - 0x528 | x10 | x11 | x12 | x13 | x23 | x26 | x8 | x9
  int v69; // stack - 0x368 | stack - 0x378 | w19 | w20
  char (*v70)[16]; // stack - 0x418 | stack - 0x580 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x22 | x8
  undefined8 v71; // stack - 0x380 | stack - 0x450 | stack - 0x530 | stack - 0x568 | x19 | x8 | x9
  char **v72; // stack - 0x378 | stack - 0x410 | stack - 0x528 | stack - 0x5d8 | x10 | x20 | x21 | x23 | x8 | x9
  char (*v73)[16]; // stack - 0x418 | stack - 0x588 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x22 | x8
  unsigned long v74; // d0 | q0 | stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x528 | stack - 0xa0 | x0 | x1 | x10 | x12 | x13 | x19 | x20 | x23 | x26 | x8 | x9
  undefined8 v75; // stack - 0x380 | stack - 0x448 | stack - 0x570 | x20 | x8
  unsigned char v76; // w21 | w9
  unsigned long v77; // stack - 0x4c8 | stack - 0x4d0 | stack - 0x98 | stack - 0xa0 | x10 | x11 | x12 | x19 | x20 | x21 | x23 | x24 | x28 | x9
  char v78 [8]; // stack - 0x380 | stack - 0x438 | x22
  char (*v79)[16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x12 | x19 | x20 | x22 | x8 | x9
  unsigned long v80; // d0 | q0 | stack - 0x370 | stack - 0x378 | stack - 0x4d8 | stack - 0x520 | stack - 0x528 | stack - 0x538 | stack - 0xa0 | stack - 0xc0 | stack - 0xc8 | x0 | x1 | x10 | x12 | x13 | x19 | x21 | x22 | x23 | x26 | x4 | x8 | x9
  unsigned long v81; // q0 | stack - 0x4d0 | stack - 0x518 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x24 | x26 | x28 | x8 | x9
  char **v82; // stack - 0x378 | stack - 0x410 | stack - 0x4b8 | stack - 0x558 | stack - 0x5d8 | x10 | x20 | x21 | x22 | x23 | x28 | x8 | x9
  unsigned long v83; // stack - 0x4d0 | stack - 0x518 | stack - 0x520 | stack - 0x538 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | stack - 0xc0 | stack - 0xc8 | x0 | x1 | x11 | x14 | x19 | x20 | x21 | x24 | x26 | x28 | x8 | x9
  undefined8 v84; // stack - 0x380 | stack - 0x440 | x21 | x24
  long v85; // stack - 0x498 | stack - 0x548 | x10 | x19 | x20 | x21 | x22 | x25 | x8
  unsigned long *v86; // stack - 0x508 | x10 | x25 | x27 | x8
  char (*v87)[16]; // stack - 0x560 | x26 | x27
  char *v88; // x1 | x20 | x22 | x23 | x26
  unsigned long v89; // stack - 0x520 | stack - 0xa0 | stack - 0xc8 | x1 | x13 | x19 | x21 | x22 | x26 | x28
  char (*v90)[16]; // stack - 0x418 | stack - 0x560 | stack - 0x580 | stack - 0x588 | stack - 0x590 | stack - 0x5a8 | x0 | x10 | x11 | x19 | x20 | x21 | x22 | x26 | x27 | x8
  unsigned long *v91; // x11 | x12 | x14 | x28
  char v92 [16]; // b0 | d0 | h0 | q0 | s0
  char v93 [16]; // b0 | q0
  char v94 [16]; // b0 | d0 | h0 | q0 | s0
  char v95 [16]; // b0 | q0
  char v96 [16]; // b0 | d0 | h0 | q0 | s0
  char v97 [16]; // b0 | q0
  undefined8 v98; // q1 | stack - 0x100 | stack - 0x380 | stack - 0x4b0 | stack - 0x4d0 | stack - 0x518 | stack - 0x598 | x23 | x8 | x9
  undefined8 v99; // d2 | stack - 0x380 | stack - 0x4a8 | stack - 0x4d8 | stack - 0x520 | stack - 0x578 | stack - 0xf8 | x10 | x25 | x8 | x9
  undefined8 v100; // q0 | q2 | stack - 0x108 | stack - 0x138 | stack - 0x370 | x19
  char **v101; // stack - 0x420 | stack - 0x5e0 | x8 | x9
  long v102; // stack - 0x5c0 | x8
  long v103; // stack - 0x5b8 | x9
  long v104; // stack - 0x5b0 | x8
  char (*v105)[16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x12 | x14 | x19 | x20 | x22 | x8 | x9
  unsigned long v106; // stack - 0x510 | x11 | x13 | x8 | x9
  long v107; // stack - 0x4a0 | stack - 0x90 | stack - 0xa0 | x20 | x21 | x25 | x8
  long v108; // stack - 0x490 | x20
  long v109; // stack - 0x488 | x24
  char v110 [16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  char v111 [16]; // q0 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480
  unsigned long v112; // stack - 0x380 | stack - 0x440 | x21
  unsigned long v113; // stack - 0x380 | stack - 0x438 | x22
  unsigned long v114; // stack - 0x380 | stack - 0x430 | x23
  unsigned long v115; // stack - 0x380 | stack - 0x428 | x8
  char (*v116)[16]; // stack - 0x418 | stack - 0x5a8 | x0 | x11 | x19 | x20 | x22 | x8
  char **v117; // stack - 0x410 | stack - 0x5d8 | x10 | x20 | x21 | x23 | x8
  unsigned long v118; // d1 | q0 | stack - 0x3d0 | stack - 0x400 | stack - 0xf8 | x9
  char v119; // stack - 0x3a0 | stack - 0x3f8 | w9
  undefined7 v120; // stack - 0x3f7
  char v121; // stack - 0x3f0
  undefined7 v122; // stack - 0x3ef
  char v123; // stack - 0x390 | stack - 0x3e8
  int v124; // stack - 0x38f | stack - 0x3e7 | w13
  unsigned int v125; // stack - 0x3e3
  unsigned int v126; // stack - 0x3d8 | stack - 0x3df | w8
  undefined3 v127; // stack - 0x3d4 | stack - 0x3db
  unsigned int v128; // stack - 0x3d8 | stack - 0x3df | w8
  undefined3 v129; // stack - 0x3d4 | stack - 0x3db
  char v130 [16]; // d1 | q0 | q1 | stack - 0x3d0 | stack - 0x3f8 | stack - 0x400 | stack - 0xf8
  char *v131; // d0 | d1 | stack - 0x3c0 | stack - 0x3f0
  char *v132; // q0 | q1 | stack - 0x3b8 | stack - 0x3e8
  char *v133; // d0 | stack - 0x100 | stack - 0x3b0 | stack - 0x408 | x10 | x11
  unsigned long v134; // d1 | q0 | stack - 0x3a8 | stack - 0x3d0 | stack - 0x400 | stack - 0xf8 | x9
  char v135; // stack - 0x3a0 | stack - 0x3f8 | w9
  long v136; // stack - 0x39f | x10 | x9
  undefined7 v137; // stack - 0x397 | stack - 0x3ef
  char v138; // stack - 0x390 | stack - 0x3e8
  int v139; // stack - 0x38f | stack - 0x3e7 | w13
  unsigned int v140; // stack - 0x38b | stack - 0x3e3 | w9
  char v141 [7]; // stack - 0x387 | stack - 0x3d4 | stack - 0x3d8 | stack - 0x3db | stack - 0x3df | w8
  char **v142; // q0 | stack - 0x378 | stack - 0x528 | stack - 0x550 | stack - 0x558 | w19 | w20 | x11 | x20 | x8 | x9
  char v143 [16]; // q0 | stack - 0x358 | stack - 0x360 | stack - 0x370 | stack - 0x380 | stack - 0x460 | stack - 0x470 | stack - 0x480 | x8
  unsigned int v144; // stack - 0x350
  unsigned int v145; // stack - 0x34c
  unsigned long v146; // stack - 0x348 | x11
  char v147; // stack - 0x150 | w8
  long v148; // stack - 0x14f | x8
  undefined7 v149; // stack - 0x147
  char v150; // stack - 0x140
  int v151; // stack - 0x13f | w12
  undefined3 v152; // stack - 0x13b
  unsigned long v153; // q0 | stack - 0x108 | stack - 0x138 | w8
  unsigned long v154; // q0 | stack - 0x128 | stack - 0x158 | stack - 0xc8 | x8
  unsigned long v155; // d1 | stack - 0x120 | stack - 0xc0
  unsigned long v156; // q1 | stack - 0x118 | stack - 0xb8
  unsigned long v157; // q0 | stack - 0x520 | stack - 0xa0 | stack - 0xc8 | x1 | x19 | x21 | x26
  unsigned long v158; // d1 | stack - 0x538 | stack - 0xc0 | x8 | x9
  unsigned long v159; // q1 | stack - 0xb8
  unsigned long v160; // stack - 0xb0
  char v161; // stack - 0x108 | stack - 0xa8 | w8
  undefined7 v162; // stack - 0xa7
  char v163 [16]; // q1 | stack - 0x518 | stack - 0x90 | stack - 0xf0 | x11 | x21 | x28 | x8
  char v164 [16]; // q2 | stack - 0x80 | stack - 0xe0
  
  v101 = NULL;
  *(unsigned __int128 *)v39 = ZEXT816(8) << 0x40;
  v107 = 0;
  v40 = 0;
  v108 = 8;
  v109 = 0;
  *(unsigned __int128 *)v37 = ZEXT816(0);
  v61 = *(long *)(a2 + 0x118);
  v144 = 0;
  memcpy(&v110,&v37,0x10); // branch-flip
  memcpy(&v111,&v37,0x10);
  if (*(unsigned int *)(v61 + 0x20)) {
    v85 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
    v49 = v61 + 0x28;
    memcpy(&v30,&v37,0x10);
    memcpy(&v41,&v37,0x10);
    memcpy(&v143,&v37,0x10);
    do {
      v54 = v49 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v49,1);
      v85 -= 0x38;
      v49 = v54;
    } while (v85);
    v71 = *(unsigned long *)v30;
    v144 = 0;
    *(unsigned __int128 *)v41 = ZEXT816(0);
    if (*(unsigned int *)(v61 + 0x20)) {
      v85 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
      v49 = v61 + 0x28;
      memcpy(&v30,&v41,0x10);
      memcpy(&v143,&v41,0x10);
      do {
        v54 = v49 + 0x38;
        __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v49,1);
        v85 -= 0x38;
        v49 = v54;
      } while (v85);
      v75 = *(unsigned long *)v30;
      goto label_1009357d0;
    }
  }
  else {
    *(unsigned long *)v30 = 0;
  }
  v75 = 0;
  v71 = *(unsigned long *)v30;
label_1009357d0:
  v87 = *(char (**)[16])(a3 + 0x118);
  v144 = 0;
  *(unsigned __int128 *)v30 = ZEXT816(0);
  if (*(unsigned int *)v87[2]) { // branch-flip
    v85 = *(unsigned int *)v87[2] * 0x38UL;
    v51 = &v87[2][8];
    memcpy(&v41,&v30,0x10);
    memcpy(&v143,&v30,0x10);
    do {
      v88 = &v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v85 -= 0x38;
      v51 = v88;
    } while (v85);
    v13 = *(unsigned int *)v87[2];
    v84 = *(unsigned long *)v30;
  }
  else {
    v13 = *(unsigned int *)v87[2];
    v84 = (char[8])0;
  }
  if (v13) { // branch-flip
    *(unsigned __int128 *)v143 = ZEXT816(0);
    *(unsigned __int128 *)v41 = ZEXT816(0);
    *(unsigned __int128 *)v30 = ZEXT816(0);
    v144 = 0;
    v85 = v13 * 0x38UL;
    v51 = &v87[2][8];
    do {
      v88 = &v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v85 -= 0x38;
      v51 = v88;
    } while (v85);
    v78 = *(unsigned long *)v30;
  }
  else {
    v78 = 0;
  }
  v85 = *(long *)(a4 + 0x118);
  v144 = 0;
  *(unsigned __int128 *)v30 = ZEXT816(0);
  if (*(unsigned int *)(v85 + 0x20)) { // branch-flip
    v49 = *(unsigned int *)(v85 + 0x20) * 0x38UL;
    v54 = v85 + 0x28;
    memcpy(&v41,&v30,0x10);
    memcpy(&v143,&v30,0x10);
    do {
      v55 = v54 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
      v49 -= 0x38;
      v54 = v55;
    } while (v49);
    v13 = *(unsigned int *)(v85 + 0x20);
    v26 = *(unsigned long *)v30;
  }
  else {
    v13 = *(unsigned int *)(v85 + 0x20);
    v26 = (char[8])0;
  }
  if (v13) { // branch-flip
    *(unsigned __int128 *)v143 = ZEXT816(0);
    *(unsigned __int128 *)v41 = ZEXT816(0);
    *(unsigned __int128 *)v30 = ZEXT816(0);
    v144 = 0;
    v49 = v13 * 0x38UL;
    v54 = v85 + 0x28;
    do {
      v55 = v54 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
      v49 -= 0x38;
      v54 = v55;
    } while (v49);
  }
  else {
    *(unsigned long *)v30 = 0;
  }
  v36 = NULL;
  v116 = (char (*)[16])0x8;
  v117 = NULL;
  v144 = 0;
  *(unsigned __int128 *)v41 = ZEXT816(0);
  *(unsigned long *)v38 = v71; // branch-flip
  *(unsigned long *)&v38[8] = v75;
  v112 = v84;
  v113 = v78;
  v114 = v26;
  v115 = *(unsigned long *)v30;
  memcpy(&v30,&v41,0x10);
  memcpy(&v143,&v41,0x10);
  if (*(unsigned int *)v87[2]) {
    v49 = *(unsigned int *)v87[2] * 0x38UL;
    v51 = &v87[2][8];
    do {
      v88 = &v51[0x38];
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
      v49 -= 0x38;
      v51 = v88;
    } while (v49);
    v47 = *(unsigned long *)v30;
  }
  else {
    v47 = 0;
  }
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE32visible_fragment_ranges_in_rangeCs8hsSsqM5tuH_9delta_app(v30,a3,0,v47);
  v59 = v142;
  v71 = *(unsigned long *)v30;
  if (*(unsigned long *)v41) {
    v79 = NULL;
    v82 = &v31;
    v62 = &v142[*(unsigned long *)v41 * 7];
    v54 = *(long *)(a4 + 8U);
    v49 = *(long *)(a4 + 0x20);
    v98 = 1;
    if (!v49)
      v98 = 2;
    v65 = *(long *)(a2 + 8U);
    v55 = *(long *)(a2 + 0x20);
    v99 = 1;
    if (!v55)
      v99 = 2;
    v72 = v142;
    do {
      v15 = *(char *)&v72[6];
      if (v15 == '\x02') break;
      v70 = (char (*)[16])*v72;
      v51 = v72[1];
      *(unsigned __int128 *)v130 = *(char (*)[16])&v72[2];
      v131 = v72[4];
      v132 = v72[5];
      v129 = (undefined3)((unsigned int)((unsigned int *)v72)[0xd] >> 8);
      v128._0_3_ = (undefined3)*(unsigned int *)((long)v72 + 0x31);
      ((char *)&v128)[3] = (char)((unsigned int *)v72)[0xd];
      if (v70) {
        v90 = NULL;
        while( true ) {
          v31 = &(*v90)[(long)v51];
          v122 = (undefined7)((unsigned long)v131 >> 8);
          v121 = SUB81(v131,0);
          v125._0_3_ = (undefined3)((unsigned long)v132 >> 0x28);
          v124 = (unsigned long)v132 >> 8;
          v123 = SUB81(v132,0);
          v118 = *(unsigned long *)v130;
          v120 = SUB167(*(unsigned __int128 *)v130,9);
          v119 = SUB161(*(unsigned __int128 *)v130,8);
          v125 = CONCAT13(v15,(undefined3)v125);
          v127 = v129;
          v126 = v128;
          v134 = *(unsigned long *)v130;
          v137 = v122;
          v136 = CONCAT17(v121,v120);
          memcpy(&v141[4],&v129,3);
          *(unsigned int *)v141 = v128;
          v140 = v125;
          v133 = v31;
          v135 = v119;
          v138 = v123;
          v139 = v124;
          if (!v54) break;
          if (v49) {
label_1009373fc:
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
            v59 = v53;
            goto label_100937414;
          }
          *(unsigned int *)&v41[8] = 0;
          *(unsigned long *)v41 = a4;
          *(unsigned long *)&v24[8] = 0;
          *(unsigned long *)v24 = (unsigned long)(long *)(a4 + 8U);
          *(unsigned __int128 *)v30 = *(unsigned __int128 *)v24 << 0x40;
          *(unsigned long *)&v35[8] = *(unsigned long *)v130;
          *(unsigned long *)v35 = (unsigned long)v31;
          v16[8] = v121;
          *(unsigned long *)v16 = *(unsigned long *)&v130[8];
          memcpy(&v16[9],&v122,7);
          *(unsigned int *)&v17[5] = v125;
          v17._0_5_ = (undefined5)v132;
          *(unsigned int *)&v17[9] = v128;
          memcpy(&v17[0xd],&v129,3);
          memcpy(&v33,&v35,0x10);
          memcpy(&v163,&v16,0x10);
          memcpy(&v164,&v17,0x10);
          __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v32,a4,v33);
          if (v161 != '\x02') // branch-flip
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(v30,&v32);
          else {
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE11seek_to_endCs8hsSsqM5tuH_9delta_app(v30);
          }
          v34 = v32;
          v154 = v157;
          v155 = v158;
          v156 = v159;
          v21[8] = v161;
          *(unsigned long *)v21 = v160;
          memcpy(&v21[9],&v162,7);
          if (v161 == '\x02') goto label_100935a40;
label_100935be8:
          v88 = &(*v90)[(long)v51];
          v152 = SUB163(*(unsigned __int128 *)v21,5);
          v151 = SUB164(*(unsigned __int128 *)v21,1);
          v150 = SUB161(*(unsigned __int128 *)v21,0);
          v153 = *(unsigned long *)&v21[8];
          v100 = v153;
          *(unsigned long *)&v18[8] = v154;
          *(unsigned long *)v18 = v34;
          *(unsigned long *)&v19[8] = v156;
          *(unsigned long *)v19 = v155;
          v149 = (undefined7)((unsigned long)v156 >> 8);
          v148 = SUB168(*(unsigned __int128 *)v19,1);
          v147 = v155;
          *(char *)&v153 = SUB161(*(unsigned __int128 *)v21,8);
          v42 = (char)v153 != ((char *)&v140)[3];
          v153 = v100;
          if (((v42) || (v154 != v134)) || (v147 != v135)) goto label_100935a40;
          if (v155 & 1) { // branch-flip
            if (CONCAT17(v150,v149) != CONCAT17(v138,v137) || v148 != v136) goto label_100935a40;
          }
          else if ((v148 != v136 || CONCAT17(v150,v149) != CONCAT17(v138,v137)) || v151 != v139) goto label_100935a40;
          if (!*(unsigned int *)&v41[8]) goto label_100935a40;
          v1 = (unsigned int)*(unsigned int *)&v41[8] * 0x20UL;
          v56 = *(long **)&v41[v1];
          if (*v56 != 1) goto label_100935a40;
          v57 = *(unsigned long *)&v41[v1 + 8];
          if ((*(unsigned int *)&v56[0x43] <= v57) || (*(unsigned int *)&v56[v57 * 0xd + 0x44] & 1)) goto label_100935a40;
          v67 = (long)v133 - v34;
          v66 = v56[v57 * 0xd + 0x45] - v67;
          if ((unsigned long)v56[v57 * 0xd + 0x45] < v67 || !v66) goto label_100935a40;
          v68 = v56[v57 * 0xd + 0x4d];
          if ((unsigned long)v56[v57 * 0xd + 0x50] <= 1)
            v68 = v56[v57 * 0xd + 0x50];
          if ((v68) || (*(unsigned int *)&v30[v1] & 1)) {
            v76 = 0;
            if (v65) goto label_100935d0c;
label_100935da8:
            *(unsigned int *)&v41[8] = 0;
            *(unsigned long *)v41 = a2;
            v142 = (char **)v55;
            *(unsigned long *)v30 = (char[8])v99;
            memcpy(&v16[1],&v120,7);
            v16[0] = v119;
            v16[8] = v121;
            memcpy(&v16[9],&v122,7);
            *(unsigned long *)&v35[8] = v118;
            *(unsigned long *)v35 = (unsigned long)v31;
            *(unsigned int *)&v17[1] = v124;
            v17[0] = v123;
            *(unsigned int *)&v17[5] = v125;
            *(unsigned int *)&v17[9] = v126;
            memcpy(&v17[0xd],&v127,3);
            if (!v55) {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("fragment indexes require parent trackinglocate_fragment_id positioned the cursorstored seal intervals must resolve while rebuilding effective seal runsrebuilt effective seal runs must be uniquecaptured payload would replace existing inline backingcaptured payload would replace existing merge backingretained insertion source range overflowedretained insertion stored range overflowedretained insertion stored range splits a UTF-8 characterretained insertion stored range exceeds its byte storageretained insertion source range exceeds its logical extentretained insertion runs must be ordered and disjointretained insertion run must not be emptyselected insertion backing is unboundedinsertion extent overflowedinsertion extent splits a UTF-8 characterinsertion extent exceeds its byte storagesplit prefixes are boundedinternal error: entered unreachable code: empty internal node",0x28,0x10953c580); // return-dupe
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE25seek_to_item_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v34,v30,v35);
            v28 = v117;
            v29 = v21[8];
          }
          else {
            v106 = *(long *)&v41[v1 + -8] + v67;
            v76 = 1;
            if (!v65) goto label_100935da8;
label_100935d0c:
            if (v55) goto label_1009373fc;
            *(unsigned int *)&v41[8] = 0;
            *(unsigned long *)v41 = a2;
            *(unsigned long *)&v25[8] = 0;
            *(unsigned long *)v25 = (unsigned long)(long *)(a2 + 8U);
            *(unsigned __int128 *)v30 = *(unsigned __int128 *)v25 << 0x40;
            *(unsigned long *)&v35[8] = v118;
            *(unsigned long *)v35 = (unsigned long)v31;
            memcpy(&v16[1],&v120,7);
            v16[0] = v119;
            v16[8] = v121;
            memcpy(&v16[9],&v122,7);
            *(unsigned int *)&v17[1] = v124;
            v17[0] = v123;
            *(unsigned int *)&v17[5] = v125;
            *(unsigned int *)&v17[9] = v126;
            memcpy(&v17[0xd],&v127,3);
            memcpy(&v33,&v35,0x10);
            memcpy(&v163,&v16,0x10);
            memcpy(&v164,&v17,0x10);
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24fragment_id_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v32,a2,v33);
            if (v161 != '\x02') // branch-flip
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE12seek_to_itemCs8hsSsqM5tuH_9delta_app(v30,&v32);
            else {
              __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE11seek_to_endCs8hsSsqM5tuH_9delta_app(v30);
            }
            v34 = v32;
            v154 = v157;
            v155 = v158;
            v156 = v159;
            v21[8] = v161;
            *(unsigned long *)v21 = v160;
            memcpy(&v21[9],&v162,7);
            v28 = v117;
            v29 = v161;
          }
          v117 = v28;
          if (v29 == '\x02') goto label_100935a40;
          v152 = SUB163(*(unsigned __int128 *)v21,5);
          v151 = SUB164(*(unsigned __int128 *)v21,1);
          v150 = SUB161(*(unsigned __int128 *)v21,0);
          v153 = *(unsigned long *)&v21[8];
          v100 = v153;
          *(unsigned long *)&v18[8] = v154;
          *(unsigned long *)v18 = v34;
          *(unsigned long *)&v20[8] = v156;
          *(unsigned long *)v20 = v155;
          v149 = (undefined7)((unsigned long)v156 >> 8);
          v148 = SUB168(*(unsigned __int128 *)v20,1);
          v147 = v155;
          *(char *)&v153 = SUB161(*(unsigned __int128 *)v21,8);
          v42 = (char)v153 != v15;
          v153 = v100;
          if (((v42) || (v154 != v118)) || (v147 != v119)) goto label_100935a40;
          if (v155 & 1) { // branch-flip
            if (CONCAT17(v150,v149) != CONCAT17(v123,v122) || v148 != CONCAT17(v121,v120)) goto label_100935a40;
          }
          else if ((v148 != CONCAT17(v121,v120) || CONCAT17(v150,v149) != CONCAT17(v123,v122)) || v151 != v124) goto label_100935a40;
          if (!*(unsigned int *)&v41[8]) goto label_100935a40;
          v1 = (unsigned int)*(unsigned int *)&v41[8] * 0x20UL;
          v56 = *(long **)&v41[v1];
          if (((*v56 != 1) || (v57 = *(unsigned long *)&v41[v1 + 8], *(unsigned int *)&v56[0x43] <= v57)) || (*(unsigned int *)&v56[v57 * 0xd + 0x44] & 1)) goto label_100935a40;
          v68 = (long)v88 - v34;
          v67 = v56[v57 * 0xd + 0x45] - v68;
          if ((unsigned long)v56[v57 * 0xd + 0x45] < v68 || !v67) goto label_100935a40;
          v77 = v56[v57 * 0xd + 0x4d];
          if ((unsigned long)v56[v57 * 0xd + 0x50] <= 1)
            v77 = v56[v57 * 0xd + 0x50];
          if ((v77) || (*(unsigned int *)&v30[v1] & 1))
            v48 = 0;
          else {
            v88 = (char *)(*(long *)&v41[v1 + -8] + v68);
            v48 = 1;
          }
          if (v66 <= v67)
            v67 = v66;
          v57 = (long)v70 - (long)v90;
          if (v67 <= (unsigned long)((long)v70 - (long)v90))
            v57 = v67;
          if ((bool)(v76 & v48)) {
            v6 = &(*v79)[(long)*v90];
            if (v28) { // branch-flip
              if ((*(unsigned long *)&v116[(long)v28 * 3 + -1][8] <= v106) && (*(char **)&v116[(long)v28 * 3 + -3][8] <= v88)) {
                if ((*(unsigned long *)&v116[(long)v28 * 3 + -1][8] != v106) || ((*(char **)&v116[(long)v28 * 3 + -2][8] != v6 || (*(char **)&v116[(long)v28 * 3 + -3][8] != v88)))) goto label_100935f94;
                *(char **)&v116[(long)v28 * 3 + -2][8] = &v6[v57];
                *(unsigned long *)&v116[(long)v28 * 3 + -1][8] = v57 + v106;
                *(char **)&v116[(long)v28 * 3 + -3][8] = &v88[v57];
              }
            }
            else {
label_100935f94:
              if (v28 == v36)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCsd3o7nXBhynO_6thread16LanguageModelKeyyEE8grow_oneB1S_(&v36);
              v73 = &v116[(long)v28 * 3];
              *(char **)*v73 = v88;
              *(char **)&(*v73)[8] = &v88[v57];
              *(char **)v73[1] = v6;
              *(char **)&v73[1][8] = &v6[v57];
              *(unsigned long *)v73[2] = v106;
              *(unsigned long *)&v73[2][8] = v57 + v106;
              v117 = (char **)((long)v28 + 1);
            }
          }
          v90 = (char (*)[16])&(*v90)[v57];
          if (v70 <= v90) goto label_100935a40;
        }
        *(unsigned int *)&v41[8] = 0;
        *(unsigned long *)v41 = a4;
        v142 = (char **)v49;
        *(unsigned long *)v30 = (char[8])v98;
        v16[8] = v121;
        *(unsigned long *)v16 = *(unsigned long *)&v130[8];
        memcpy(&v16[9],&v122,7);
        *(unsigned long *)&v35[8] = *(unsigned long *)v130;
        *(unsigned long *)v35 = (unsigned long)v31;
        *(unsigned int *)&v17[5] = v125;
        v17._0_5_ = (undefined5)v132;
        *(unsigned int *)&v17[9] = v128;
        memcpy(&v17[0xd],&v129,3);
        if (!v49) {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("fragment indexes require parent trackinglocate_fragment_id positioned the cursorstored seal intervals must resolve while rebuilding effective seal runsrebuilt effective seal runs must be uniquecaptured payload would replace existing inline backingcaptured payload would replace existing merge backingretained insertion source range overflowedretained insertion stored range overflowedretained insertion stored range splits a UTF-8 characterretained insertion stored range exceeds its byte storageretained insertion source range exceeds its logical extentretained insertion runs must be ordered and disjointretained insertion run must not be emptyselected insertion backing is unboundedinsertion extent overflowedinsertion extent splits a UTF-8 characterinsertion extent exceeds its byte storagesplit prefixes are boundedinternal error: entered unreachable code: empty internal node",0x28,0x10953c580);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdENtB16_6LengthNtNtB7_9allocator12ArcAllocatorE25seek_to_item_at_or_beforeCs8hsSsqM5tuH_9delta_app(&v34,v30,v35);
        if (v21[8] != '\x02') goto label_100935be8;
      }
label_100935a40:
      v72 = &v72[7];
      v79 = (char (*)[16])&(*v79)[(long)*v70];
    } while (v72 != v62);
  }
  v103 = a2 + 0x118;
  v104 = a3 + 0x118;
  v102 = a4 + 0x118;
  if (v71)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,(long)v71 * 0x38,8);
  v72 = v117;
  v79 = v116;
  v101 = v36;
  v50 = &v116[(long)v117 * 3];
  v105 = v116;
  v70 = &v38;
  v90 = &v37;
  v73 = v116;
label_100936018:
  if ((v73) && (v73 != v50)) {
    v3 = &v73[3];
    v63 = v73;
    v73 = v3;
  }
  else {
    if (!v70) goto label_100936ad8;
    v73 = NULL;
    v63 = v70;
    v70 = NULL;
  }
  v89 = *(unsigned long *)&(*v90)[8];
  v57 = *(unsigned long *)*v63;
  v77 = *(unsigned long *)&v90[1][8];
  v66 = *(unsigned long *)v63[1];
  v67 = *(unsigned long *)&v90[2][8];
  v68 = *(unsigned long *)v63[2];
  v90 = v63;
  if ((v89 < v57 || v77 < v66) || v67 < v68) {
    v32 = a2 + 0x118;
    *(unsigned long *)&v33[8] = v77;
    *(unsigned long *)v33 = a3 + 0x118;
    *(unsigned long *)v163 = v66;
    v142 = (char **)v67;
    *(unsigned long *)v30 = (char[8])(a4 + 0x118);
    *(unsigned long *)v41 = v68;
    v157 = v89;
    v158 = v57;
    __RINvNtCs3D23YHuNlAj_7deltadb4diff11diff3_hunksINtB2_14RopeLineTokensNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs8hsSsqM5tuH_9delta_app(v35,&v32,v33,v30);
    v98 = *(unsigned long *)v35;
    v99 = *(unsigned long *)&v35[8];
    if (*(unsigned long *)v16) {
      v27 = 0;
      v4 = 0;
      v5 = 0;
      v7 = (unsigned char *)(*(unsigned long *)&v35[8] + *(unsigned long *)v16 * 0x10);
      v64 = (unsigned char *)*(unsigned long *)&v35[8];
      do {
        v76 = *v64;
        if (v76 == 0xff) break;
        v48 = v64[1];
        v11 = *(int *)&v64[4];
        v12 = *(int *)&v64[8];
        v14 = *(int *)&v64[0xc];
        v83 = v89;
        if (v27) {
          *(unsigned long *)v33 = v89;
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          memcpy(&v41,&v30,0x10); // branch-flip
          memcpy(&v143,&v30,0x10);
          if (*(unsigned int *)(v61 + 0x20)) {
            v49 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
            v54 = v61 + 0x28;
            do {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
            } while (v49);
            if ((unsigned long)*(unsigned long *)v30 <= v89) // branch-flip
              v69 = *(unsigned int *)&v41[8];
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a2 + 0x118,v33,0);
              v69 = (int)v142;
              if ((unsigned int *)*(unsigned long *)v41) {
                v74 = v89 - (long)*(unsigned long *)v30;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(unsigned int *)(*(unsigned long *)v41 + 4),*(unsigned int *)*(unsigned long *)v41);
                v58 = -1L << (v74 & 0x3f);
                v42 = (v74 & 0x40) == 0;
                v83 = 0;
                if (v42)
                  v83 = v58;
                if (v42)
                  v58 |= 0x7fffffffffffffffU >> (~(unsigned int)v74 & 0x3fUL);
                v42 = (v74 & 0xffffff80) == 0;
                v74 = 0xffffffffffffffff;
                if (v42)
                  v74 = ~v58;
                v58 = 0xffffffffffffffff;
                if (v42)
                  v58 = ~v83;
                v58 = CONCAT44(v145,v144) & v58;
                v74 = v146 & v74;
                if (v58 || v74) {
                  v92[0] = POPCOUNT((char)v58);
                  v92[1] = POPCOUNT((char)(v58 >> 8));
                  v92[2] = POPCOUNT((char)(v58 >> 0x10));
                  v92[3] = POPCOUNT((char)(v58 >> 0x18));
                  v92[4] = POPCOUNT((char)(v58 >> 0x20));
                  v92[5] = POPCOUNT((char)(v58 >> 0x28));
                  v92[6] = POPCOUNT((char)(v58 >> 0x30));
                  v92[7] = POPCOUNT((char)(v58 >> 0x38));
                  v92[8] = POPCOUNT((char)v74);
                  v92[9] = POPCOUNT((char)(v74 >> 8));
                  v92[10] = POPCOUNT((char)(v74 >> 0x10));
                  v92[0xb] = POPCOUNT((char)(v74 >> 0x18));
                  v92[0xc] = POPCOUNT((char)(v74 >> 0x20));
                  v92[0xd] = POPCOUNT((char)(v74 >> 0x28));
                  v92[0xe] = POPCOUNT((char)(v74 >> 0x30));
                  v92[0xf] = POPCOUNT((char)(v74 >> 0x38));
                  v93._1_15_ = SUB1615(*(unsigned __int128 *)v92,1);
                  v93[0] = v92[0] + v92[1] + v92[2] + v92[3] + v92[4] + v92[5] + v92[6] + v92[7] + v92[8] + v92[9] + v92[10] + v92[0xb] + v92[0xc] + v92[0xd] + v92[0xe] + v92[0xf];
                  v69 += SUB164(*(unsigned __int128 *)v93,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v58 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v69 + v27,0);
          v83 = v57;
          if (v58 <= v57)
            v83 = v58;
        }
        v58 = v77;
        if (v4) {
          *(unsigned long *)v33 = v77;
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          memcpy(&v41,&v30,0x10); // branch-flip
          memcpy(&v143,&v30,0x10);
          if (*(unsigned int *)v87[2]) {
            v49 = *(unsigned int *)v87[2] * 0x38UL;
            v51 = &v87[2][8];
            do {
              v88 = &v51[0x38];
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
              v49 -= 0x38;
              v51 = v88;
            } while (v49);
            if ((unsigned long)*(unsigned long *)v30 <= v77) // branch-flip
              v69 = *(unsigned int *)&v41[8];
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a3 + 0x118,v33,0);
              v69 = (int)v142;
              if ((unsigned int *)*(unsigned long *)v41) {
                v80 = v77 - (long)*(unsigned long *)v30;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(unsigned int *)(*(unsigned long *)v41 + 4),*(unsigned int *)*(unsigned long *)v41);
                v74 = -1L << (v80 & 0x3f);
                v42 = (v80 & 0x40) == 0;
                v58 = 0;
                if (v42)
                  v58 = v74;
                if (v42)
                  v74 |= 0x7fffffffffffffffU >> (~(unsigned int)v80 & 0x3fUL);
                v42 = (v80 & 0xffffff80) == 0;
                v80 = 0xffffffffffffffff;
                if (v42)
                  v80 = ~v74;
                v74 = 0xffffffffffffffff;
                if (v42)
                  v74 = ~v58;
                v74 = CONCAT44(v145,v144) & v74;
                v80 = v146 & v80;
                if (v74 || v80) {
                  v94[0] = POPCOUNT((char)v74);
                  v94[1] = POPCOUNT((char)(v74 >> 8));
                  v94[2] = POPCOUNT((char)(v74 >> 0x10));
                  v94[3] = POPCOUNT((char)(v74 >> 0x18));
                  v94[4] = POPCOUNT((char)(v74 >> 0x20));
                  v94[5] = POPCOUNT((char)(v74 >> 0x28));
                  v94[6] = POPCOUNT((char)(v74 >> 0x30));
                  v94[7] = POPCOUNT((char)(v74 >> 0x38));
                  v94[8] = POPCOUNT((char)v80);
                  v94[9] = POPCOUNT((char)(v80 >> 8));
                  v94[10] = POPCOUNT((char)(v80 >> 0x10));
                  v94[0xb] = POPCOUNT((char)(v80 >> 0x18));
                  v94[0xc] = POPCOUNT((char)(v80 >> 0x20));
                  v94[0xd] = POPCOUNT((char)(v80 >> 0x28));
                  v94[0xe] = POPCOUNT((char)(v80 >> 0x30));
                  v94[0xf] = POPCOUNT((char)(v80 >> 0x38));
                  v95._1_15_ = SUB1615(*(unsigned __int128 *)v94,1);
                  v95[0] = v94[0] + v94[1] + v94[2] + v94[3] + v94[4] + v94[5] + v94[6] + v94[7] + v94[8] + v94[9] + v94[10] + v94[0xb] + v94[0xc] + v94[0xd] + v94[0xe] + v94[0xf];
                  v69 += SUB164(*(unsigned __int128 *)v95,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v74 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v69 + v4,0);
          v58 = v66;
          if (v74 <= v66)
            v58 = v74;
        }
        v74 = v67;
        if (v5) {
          *(unsigned long *)v33 = v67;
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          memcpy(&v41,&v30,0x10); // branch-flip
          memcpy(&v143,&v30,0x10);
          if (*(unsigned int *)(v85 + 0x20)) {
            v49 = *(unsigned int *)(v85 + 0x20) * 0x38UL;
            v54 = v85 + 0x28;
            do {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
            } while (v49);
            if ((unsigned long)*(unsigned long *)v30 <= v67) // branch-flip
              v69 = *(unsigned int *)&v41[8];
            else {
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB8_9allocator12ArcAllocatorE4seekTjNtNtB11_5point5PointEjECs8hsSsqM5tuH_9delta_app(v30,a4 + 0x118,v33,0);
              v69 = (int)v142;
              if ((unsigned int *)*(unsigned long *)v41) {
                v81 = v67 - (long)*(unsigned long *)v30;
                __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(v30,(unsigned int *)(*(unsigned long *)v41 + 4),*(unsigned int *)*(unsigned long *)v41);
                v80 = -1L << (v81 & 0x3f);
                v42 = (v81 & 0x40) == 0;
                v74 = 0;
                if (v42)
                  v74 = v80;
                if (v42)
                  v80 |= 0x7fffffffffffffffU >> (~(unsigned int)v81 & 0x3fUL);
                v42 = (v81 & 0xffffff80) == 0;
                v81 = 0xffffffffffffffff;
                if (v42)
                  v81 = ~v80;
                v80 = 0xffffffffffffffff;
                if (v42)
                  v80 = ~v74;
                v80 = CONCAT44(v145,v144) & v80;
                v81 = v146 & v81;
                if (v80 || v81) {
                  v96[0] = POPCOUNT((char)v80);
                  v96[1] = POPCOUNT((char)(v80 >> 8));
                  v96[2] = POPCOUNT((char)(v80 >> 0x10));
                  v96[3] = POPCOUNT((char)(v80 >> 0x18));
                  v96[4] = POPCOUNT((char)(v80 >> 0x20));
                  v96[5] = POPCOUNT((char)(v80 >> 0x28));
                  v96[6] = POPCOUNT((char)(v80 >> 0x30));
                  v96[7] = POPCOUNT((char)(v80 >> 0x38));
                  v96[8] = POPCOUNT((char)v81);
                  v96[9] = POPCOUNT((char)(v81 >> 8));
                  v96[10] = POPCOUNT((char)(v81 >> 0x10));
                  v96[0xb] = POPCOUNT((char)(v81 >> 0x18));
                  v96[0xc] = POPCOUNT((char)(v81 >> 0x20));
                  v96[0xd] = POPCOUNT((char)(v81 >> 0x28));
                  v96[0xe] = POPCOUNT((char)(v81 >> 0x30));
                  v96[0xf] = POPCOUNT((char)(v81 >> 0x38));
                  v97._1_15_ = SUB1615(*(unsigned __int128 *)v96,1);
                  v97[0] = v96[0] + v96[1] + v96[2] + v96[3] + v96[4] + v96[5] + v96[6] + v96[7] + v96[8] + v96[9] + v96[10] + v96[0xb] + v96[0xc] + v96[0xd] + v96[0xe] + v96[0xf];
                  v69 += SUB164(*(unsigned __int128 *)v97,0);
                }
              }
            }
          }
          else {
            v69 = 0;
          }
          v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v69 + v5,0);
          v74 = v68;
          if (v80 <= v68)
            v74 = v80;
        }
        if (2 <= v76) { // branch-flip
          if (v76 != 2) { // branch-flip
            v80 = v89;
            if (v11 + v27) {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a2 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v89) + v11 + v27,0);
              v80 = v57;
              if (v81 <= v57)
                v80 = v81;
            }
            v4 = v12 + v4;
            v81 = v77;
            if (v4) {
              v45 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v81 = v66;
              if (v45 <= v66)
                v81 = v45;
            }
            v5 = v14 + v5;
            v45 = v67;
            if (v5) {
              v46 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v5,0);
              v45 = v68;
              if (v46 <= v68)
                v45 = v46;
            }
            if (v81 <= v58) { // branch-flip
              v42 = 0;
              if (v80 > v83) goto label_100936a54;
label_1009369e8:
              v43 = 0;
              if (v74 >= v45) goto label_1009369fc;
label_100936a7c:
              v44 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v45),8) != 0;
              if (v107 == *(unsigned long *)v39) {
label_10093610c:
                v49 = v107;
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v39);
                v107 = v49;
              }
            }
            else {
              v42 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v81),8) != 0;
              if (v83 >= v80) goto label_1009369e8;
label_100936a54:
              v43 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a2 + 0x118,v80),8) != 0;
              if (v45 > v74) goto label_100936a7c;
label_1009369fc:
              v44 = 0;
              if (v107 == *(unsigned long *)v39) goto label_10093610c;
            }
            v51 = (char *)(*(unsigned long *)&v39[8] + v107 * 0x38);
            *v51 = 1;
            v51[1] = v42;
            v51[2] = v43;
            v51[3] = v44;
            *(unsigned long *)&v51[8] = v58;
            *(unsigned long *)&v51[0x10] = v81;
            *(unsigned long *)&v51[0x18] = v83;
            *(unsigned long *)&v51[0x20] = v80;
            *(unsigned long *)&v51[0x28] = v74;
            *(unsigned long *)&v51[0x30] = v45;
            v107 += 1;
          }
          else {
            v4 = v12 + v4;
            v83 = v77;
            if (v4) {
              v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v83 = v66;
              if (v80 <= v66)
                v83 = v80;
            }
            v80 = v67;
            if (v12 + v5) {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v12 + v5,0);
              v80 = v68;
              if (v81 <= v68)
                v80 = v81;
            }
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text31record_worktree_text_merge_copy(&v40,v58,v83,v74,v80);
label_1009368e0:
            v5 = v12 + v5;
          }
        }
        else if (v76) { // branch-flip
          if (v48 & 1) {
            v4 = v11 + v4;
            v83 = v77;
            if (v4) {
              v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
              v83 = v66;
              if (v80 <= v66)
                v83 = v80;
            }
            v80 = v67;
            if (v12 + v5) {
              v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v12 + v5,0);
              v80 = v68;
              if (v81 <= v68)
                v80 = v81;
            }
            __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text18push_incoming_hunk(v39,v58,v83,v74,v80);
            goto label_1009368e0;
          }
          v4 = v12 + v4;
          v5 = v11 + v5;
        }
        else {
          v4 = v11 + v4;
          v83 = v77;
          if (v4) {
            v80 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a3 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a3 + 0x118,v77) + v4,0);
            v83 = v66;
            if (v80 <= v66)
              v83 = v80;
          }
          v5 = v11 + v5;
          v80 = v67;
          if (v5) {
            v81 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15point_to_offsetCs8hsSsqM5tuH_9delta_app(a4 + 0x118,__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(a4 + 0x118,v67) + v5,0);
            v80 = v68;
            if (v81 <= v68)
              v80 = v81;
          }
          __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18base_visible_spansNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(v30,a2,a3,v58,v83);
          v100 = *(unsigned long *)v41;
          v59 = v142;
          v71 = *(unsigned long *)v30;
          __RINvNtCs3D23YHuNlAj_7deltadb13worktree_text18base_visible_spansNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorECs8hsSsqM5tuH_9delta_app(v30,a2,a4,v74,v80);
          v82 = v142;
          v75 = *(unsigned long *)v30;
          if ((v100) && (*(unsigned long *)v41)) {
            v8 = (unsigned long *)&v59[v100 * 2];
            v76 = *(unsigned char *)&v59[1];
            v60 = (unsigned long *)&v59[2];
            v91 = (unsigned long *)&v142[2];
            v83 = (unsigned long)*v142;
            v48 = *(unsigned char *)&v142[1];
            v9 = (unsigned long *)&v142[*(unsigned long *)v41 * 2];
            v86 = (unsigned long *)*v59;
label_100936680:
            do {
              v10 = (unsigned long *)v83;
              if (v86 <= v83)
                v10 = v86;
              v80 = (long)v10 + v58;
              v81 = (long)v10 + v74;
              if (v76 & 1) { // branch-flip
                if (v48 & 1) { // branch-flip
label_1009366b4:
                  __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text31record_worktree_text_merge_copy(&v40,v58,v80,v74,v81);
                }
                else {
                  __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text18push_incoming_hunk(v39,v58,v80,v74,v81);
                }
              }
              else if (!(v48 & 1)) goto label_1009366b4;
              v74 = v81;
              v58 = v80;
              if (v86 <= v83) {
                if (v60 == v8) {
                  v76 = 2;
                  v52 = v8;
                  v60 = v8;
                  goto label_1009366d8;
                }
                v52 = (unsigned long *)*v60;
                v76 = *(unsigned char *)&v60[1];
                v60 = &v60[2];
                if (v83 > v86) goto label_100936664;
label_100936714:
                if (v91 == v9) break;
                v83 = *v91;
                v48 = *(unsigned char *)&v91[1];
                v91 = &v91[2];
                v86 = v52;
                if (v76 == 2) break;
                goto label_100936680;
              }
              v52 = (unsigned long *)((long)v86 - (long)v10);
label_1009366d8:
              if (v86 >= v83) goto label_100936714;
label_100936664:
              v83 -= (long)v10;
              v86 = v52;
            } while (v76 != 2);
          }
          if (v75)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,(long)v75 << 4,8);
          if (v71)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,(long)v71 << 4,8);
        }
        v27 = v11 + v27;
        v64 = &v64[0x10];
      } while (v64 != v7);
    }
    if (v98)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v98 << 4,4);
  }
  goto label_100936018;
label_100937414:
  if (v59 < v72) {
    v49 = ~(unsigned long)v82 + (long)v72;
    do {
      v73 = &v70[3];
      if (__RNCINvNtCs3D23YHuNlAj_7deltadb13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs_0Cs8hsSsqM5tuH_9delta_app(v30,v73)) {
        v50 = &v79[(long)v82 * 3];
        *(unsigned __int128 *)v24 = *v73;
        v98 = *(unsigned long *)&v70[4][8];
        v99 = *(unsigned long *)v70[5];
        v100 = *(unsigned long *)&v70[5][8];
        *(unsigned long *)v50[1] = *(unsigned long *)v70[4];
        *(unsigned long *)&v50[1][8] = v98;
        *(unsigned long *)v50[2] = v99;
        *(unsigned long *)&v50[2][8] = v100;
        *v50 = *(unsigned __int128 *)v24;
        v82 = (char **)((long)v82 + 1);
      }
      v49 -= 1;
      v70 = v73;
    } while (v49);
  }
  goto label_100936b54;
label_100936ad8:
  v49 = 0;
  do {
    v54 = *(unsigned long *)&v39[8];
    if (v107 * 0x38 == v49) goto label_100937320;
    v2 = (char *)(*(unsigned long *)&v39[8] + v49);
    v49 += 0x38;
  } while (*v2 != '\x01');
  v142 = (char **)a2;
  *(unsigned long *)v30 = (char[8])a3;
  *(unsigned long *)v41 = a4;
  v82 = NULL;
  v90 = v87;
  if (v72) {
    v70 = v79;
    do {
      v59 = (char **)((long)v82 + 1);
      if (!(__RNCINvNtCs3D23YHuNlAj_7deltadb13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs_0Cs8hsSsqM5tuH_9delta_app(v30,v70) & 1)) goto label_100937414;
      v70 = &v70[3];
      v82 = v59;
    } while (v72 != v59);
    v82 = v72;
  }
label_100936b54:
  v49 = v107;
  v98 = *(unsigned long *)v39;
  v99 = *(unsigned long *)&v39[8];
  if (v107) { // branch-flip
    v70 = (char (*)[16])(v107 * 0x38);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v54 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v70,8);
    if (!v54)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v70);
    v55 = 0;
    *(unsigned long *)&v33[8] = v54;
    *(unsigned long *)v33 = v49;
    *(unsigned long *)&v22[8] = 0;
    *(unsigned long *)v22 = *(unsigned long *)&v163[8];
    *(unsigned __int128 *)v163 = *(unsigned __int128 *)v22 << 0x40;
    v64 = (unsigned char *)v99;
    do {
      if (*v64 == 2) break;
      v57 = *(unsigned long *)&v64[8];
      v71 = *(char (*)[8])&v64[0x10];
      v66 = *(unsigned long *)&v64[0x18];
      v75 = *(char (*)[8])&v64[0x20];
      v67 = *(unsigned long *)&v64[0x28];
      v84 = *(char (*)[8])&v64[0x30];
      v32._0_3_ = (undefined3)*(unsigned int *)&v64[1];
      v32._0_7_ = CONCAT43(*(unsigned int *)&v64[4],(undefined3)v32);
      if (*v64 & 1) { // branch-flip
        if ((SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v57),8)) || (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v66),8))) {
label_100936c08:
          v68 = 0;
          v77 = 0;
          v89 = 0;
          if (v82) {
            if (v82 != (char **)0x1) { // branch-flip
              v49 = 0;
              v59 = v82;
              do {
                v54 = ((unsigned long)v59 >> 1) + v49;
                if (((*(unsigned long *)&v105[v54 * 3 + 1][8] <= v57) && (*(unsigned long *)&v105[v54 * 3][8] <= v66)) && (*(unsigned long *)&v105[v54 * 3 + 2][8] <= v67))
                  v49 = v54;
                v59 = (char **)((long)v59 - ((unsigned long)v59 >> 1));
              } while ((char **)0x2 <= v59);
            }
            else {
              v49 = 0;
            }
            if ((*(unsigned long *)&v105[v49 * 3 + 1][8] <= v57) && (*(unsigned long *)&v105[v49 * 3][8] <= v66))
              v49 = (unsigned long)(*(unsigned long *)&v105[v49 * 3 + 2][8] <= v67) + v49;
            if (v49) { // branch-flip
              v68 = *(unsigned long *)&v105[v49 * 3 + -2][8];
              v77 = *(unsigned long *)&v105[v49 * 3 + -3][8];
              v89 = *(unsigned long *)&v105[v49 * 3 + -1][8];
            }
            else {
              v68 = 0;
              v77 = 0;
              v89 = 0;
            }
          }
        }
        else {
          v68 = v57;
          v77 = v66;
          v89 = v67;
          if (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v67),8)) goto label_100936c08;
        }
        v67 = v89;
        v144 = 0;
        *(unsigned __int128 *)v30 = ZEXT816(0);
        memcpy(&v41,&v30,0x10); // branch-flip
        memcpy(&v143,&v30,0x10);
        if (*(unsigned int *)v90[2]) {
          v49 = *(unsigned int *)v90[2] * 0x38UL;
          v51 = &v90[2][8];
          do {
            v88 = &v51[0x38];
            __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
            v49 -= 0x38;
            v51 = v88;
          } while (v49);
          if (v71 == *(unsigned long *)v30) goto label_100936ddc;
label_100936dcc:
          if (!SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v71),8)) goto label_100936ddc;
label_100936ec4:
          v59 = NULL;
          if (v82) {
            if (v82 != (char **)0x1) { // branch-flip
              v59 = v82;
              v49 = 0;
              do {
                v54 = ((unsigned long)v59 >> 1) + v49;
                v79 = &v105[v54 * 3];
                if ((((unsigned long)v71 <= *(unsigned long *)v79[1]) && ((unsigned long)v75 <= *(unsigned long *)*v79)) && ((unsigned long)v84 <= *(unsigned long *)v79[2]))
                  v54 = v49;
                v59 = (char **)((long)v59 - ((unsigned long)v59 >> 1));
                v49 = v54;
              } while ((char **)0x2 <= v59);
            }
            else {
              v54 = 0;
            }
            v79 = &v105[v54 * 3];
            v49 = !((((unsigned long)v71 <= *(unsigned long *)v79[1]) && ((unsigned long)v75 <= *(unsigned long *)*v79)) && ((unsigned long)v84 <= *(unsigned long *)v79[2]));
            v59 = (char **)(v49 + v54);
          }
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          if (*(unsigned int *)v90[2]) { // branch-flip
            v49 = *(unsigned int *)v90[2] * 0x38UL;
            v51 = &v90[2][8];
            memcpy(&v41,&v30,0x10);
            memcpy(&v143,&v30,0x10);
            do {
              v88 = &v51[0x38];
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v51,1);
              v49 -= 0x38;
              v51 = v88;
            } while (v49);
            v71 = *(unsigned long *)v30;
          }
          else {
            v71 = (char[8])0;
          }
          if (v82 <= v59) { // branch-flip
            v144 = 0;
            *(unsigned __int128 *)v30 = ZEXT816(0);
            if (*(unsigned int *)(v61 + 0x20)) { // branch-flip
              v49 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
              v54 = v61 + 0x28;
              memcpy(&v41,&v30,0x10);
              memcpy(&v143,&v30,0x10);
              do {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
              } while (v49);
              v75 = *(unsigned long *)v30;
            }
            else {
              v75 = 0;
            }
            v144 = 0;
            *(unsigned __int128 *)v30 = ZEXT816(0);
            memcpy(&v41,&v30,0x10);
            memcpy(&v143,&v30,0x10);
            if (*(unsigned int *)(v85 + 0x20)) {
              v49 = *(unsigned int *)(v85 + 0x20) * 0x38UL;
              v54 = v85 + 0x28;
              do {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
              } while (v49);
              v84 = *(unsigned long *)v30;
              goto label_1009371f8;
            }
            v84 = 0;
            v49 = *(unsigned long *)v163;
          }
          else {
            v79 = &v105[(long)v59 * 3];
            v71 = *(char (*)[8])v79[1];
            v144 = 0;
            *(unsigned __int128 *)v30 = ZEXT816(0);
            if (*(unsigned int *)(v61 + 0x20)) {
              v49 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
              v54 = v61 + 0x28;
              memcpy(&v41,&v30,0x10);
              memcpy(&v143,&v30,0x10);
              do {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
              } while (v49);
            }
            v75 = *(char (*)[8])*v79;
            v144 = 0;
            *(unsigned __int128 *)v30 = ZEXT816(0);
            memcpy(&v41,&v30,0x10);
            memcpy(&v143,&v30,0x10);
            if (*(unsigned int *)(v85 + 0x20)) {
              v49 = *(unsigned int *)(v85 + 0x20) * 0x38UL;
              v54 = v85 + 0x28;
              do {
                v55 = v54 + 0x38;
                __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
                v49 -= 0x38;
                v54 = v55;
              } while (v49);
            }
            v84 = *(char (*)[8])v79[2];
            v49 = *(unsigned long *)v163;
          }
          if (v49) {
label_100937200:
            v60 = (unsigned long *)(*(unsigned long *)&v33[8] + v49 * 0x38 + -0x18);
            do {
              v91 = &v60[1];
              if (!*(unsigned char *)&v60[-4])
                v91 = &v60[-1];
              v57 = v60[-3];
              if (((unsigned long)v71 <= v57) || (v66 = v60[-2], v66 <= v68)) {
                v89 = *v91;
                if (((unsigned long)v84 <= v89) || (v83 = v91[1], v83 <= v67)) break;
                v66 = v60[-2];
              }
              else {
                v89 = *v91;
                v83 = v91[1];
              }
              if (v68 <= v57)
                v57 = v68;
              if (v66 <= (unsigned long)v71)
                v66 = (unsigned long)v71;
              if (v67 <= v89)
                v89 = v67;
              if (v83 <= (unsigned long)v84)
                v83 = (unsigned long)v84;
              v67 = (unsigned long)v75;
              v68 = v77;
              if ((&v60[-1]) && (*(unsigned char *)&v60[-4] & 1)) {
                v68 = v60[-1];
                if (v77 <= v60[-1])
                  v68 = v77;
                v67 = *v60;
                if (*v60 <= (unsigned long)v75)
                  v67 = (unsigned long)v75;
              }
              v60 = &v60[-7];
              v49 -= 1;
              *(unsigned long *)v163 = v49;
              v71 = (char[8])v66;
              v75 = (char[8])v67;
              v67 = v89;
              v77 = v68;
              v84 = (char[8])v83;
              v68 = v57;
            } while (v49);
          }
        }
        else {
          if (v71) goto label_100936dcc;
label_100936ddc:
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          memcpy(&v41,&v30,0x10); // branch-flip
          memcpy(&v143,&v30,0x10);
          if (*(unsigned int *)(v61 + 0x20)) {
            v49 = *(unsigned int *)(v61 + 0x20) * 0x38UL;
            v54 = v61 + 0x28;
            do {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
            } while (v49);
            if (v75 != *(unsigned long *)v30) {
label_100936e40:
              if (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v75),8)) goto label_100936ec4;
            }
          }
          else if (v75) goto label_100936e40;
          v144 = 0;
          *(unsigned __int128 *)v30 = ZEXT816(0);
          memcpy(&v41,&v30,0x10); // branch-flip
          memcpy(&v143,&v30,0x10);
          if (*(unsigned int *)(v85 + 0x20)) {
            v49 = *(unsigned int *)(v85 + 0x20) * 0x38UL;
            v54 = v85 + 0x28;
            do {
              v55 = v54 + 0x38;
              __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v30,v54,1);
              v49 -= 0x38;
              v54 = v55;
            } while (v49);
            if (v84 != *(unsigned long *)v30) {
label_100936eb4:
              if (SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v84),8)) goto label_100936ec4;
            }
          }
          else if (v84) goto label_100936eb4;
label_1009371f8:
          v49 = *(unsigned long *)v163;
          if (*(unsigned long *)v163) goto label_100937200;
        }
        if ((unsigned long)v71 <= v68) { // branch-flip
          v42 = 0;
          if ((unsigned long)v75 > v77) goto label_100937064;
label_100937034:
          v43 = 0;
          if (v67 >= (unsigned long)v84) goto label_100937040;
label_100937080:
          v44 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v102,v84),8) != 0;
          v55 = *(unsigned long *)v163;
          if (*(unsigned long *)v163 == *(unsigned long *)v33) {
label_1009370a4:
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v33);
          }
        }
        else {
          v42 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v104,v71),8) != 0;
          if (v77 >= (unsigned long)v75) goto label_100937034;
label_100937064:
          v43 = SUB164(__RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE15offset_to_pointCs8hsSsqM5tuH_9delta_app(v103,v75),8) != 0;
          if ((unsigned long)v84 > v67) goto label_100937080;
label_100937040:
          v44 = 0;
          v55 = *(unsigned long *)v163;
          if (*(unsigned long *)v163 == *(unsigned long *)v33) goto label_1009370a4;
        }
        v51 = (char *)(*(unsigned long *)&v33[8] + v55 * 0x38);
        *v51 = 1;
        v51[1] = v42;
        v51[2] = v43;
        v51[3] = v44;
        v66 = v77;
        v57 = v68;
        v90 = v87;
label_1009370d8:
        *(unsigned long *)&v51[8] = v57;
        *(char (*)[8])&v51[0x10] = v71;
        *(unsigned long *)&v51[0x18] = v66;
        *(char (*)[8])&v51[0x20] = v75;
        *(unsigned long *)&v51[0x28] = v67;
        *(char (*)[8])&v51[0x30] = v84;
        v55 += 1;
        *(unsigned long *)v163 = v55;
      }
      else {
        if (!v55) {
label_100936cb4:
          if (v55 == *(unsigned long *)v33)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(v33);
          v51 = (char *)(*(unsigned long *)&v33[8] + v55 * 0x38);
          *v51 = 0;
          *(unsigned int *)&v51[1] = (unsigned int)v32;
          *(unsigned int *)&v51[4] = *(unsigned int *)((char *)&v32 + 3);
          goto label_1009370d8;
        }
        v49 = *(unsigned long *)&v33[8] + v55 * 0x38;
        if ((!(*(unsigned char *)(v49 + -0x38) & 1)) || ((((unsigned long)v71 <= *(unsigned long *)(v49 + -0x30) || (*(unsigned long *)(v49 + -0x28) <= v57)) && (((unsigned long)v75 <= *(unsigned long *)(v49 + -0x10) || (*(unsigned long *)(v49 + -8) <= v66)))))) goto label_100936cb4;
      }
      v64 = &v64[0x38];
    } while (v64 != &((unsigned char *)v70)[v99]);
  }
  else {
    *(unsigned __int128 *)v33 = ZEXT816(8) << 0x40;
    *(unsigned long *)&v23[8] = 0;
    *(unsigned long *)v23 = *(unsigned long *)&v163[8];
    *(unsigned __int128 *)v163 = *(unsigned __int128 *)v23 << 0x40;
  }
  if (v98)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v98 * 0x38,8);
  memcpy(&v39,&v33,0x10);
  v107 = *(unsigned long *)v163;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history21WorktreeTextMergeCopyE6retainNCINvNtBJ_13worktree_text10merge_textNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEs0_0ECs8hsSsqM5tuH_9delta_app(&v40,v39);
  v54 = *(unsigned long *)&v39[8];
label_100937320:
  v55 = v109;
  v49 = v108;
  v85 = v40;
  v61 = v107;
  v98 = *(unsigned long *)v39;
  if (v101)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,(long)v101 * 0x30,8);
  if (v61) { // branch-flip
    *(unsigned __int128 *)v30 = *a1;
    *(unsigned __int128 *)v41 = a1[1];
    *(long *)v143 = *(long *)a1[2];
  }
  else {
    *(unsigned __int128 *)v30 = *a1;
    *(unsigned __int128 *)v41 = a1[1];
    *(long *)v143 = *(long *)a1[2];
    if (!v55) {
      *a0 = -1;
      if (v98)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v98 * 0x38,8);
      if (v85) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v85 << 5,8);
        return;
      }
      return;
    }
  }
  *a0 = v98;
  a0[1] = v54;
  a0[2] = v61;
  a0[3] = v85;
  a0[4] = v49;
  a0[5] = v55;
  a0[6] = (long)*(unsigned long *)v30;
  a0[7] = (long)v142;
  a0[8] = *(unsigned long *)v41;
  a0[9] = *(unsigned long *)&v41[8];
  a0[10] = *(unsigned long *)v143;
  *(char *)&a0[0xb] = 2;
  return;
}
