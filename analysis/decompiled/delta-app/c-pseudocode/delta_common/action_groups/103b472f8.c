// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::action_groups::ActionGroupIndex>::apply_transition
// Address: 0x103b472f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex16apply_transition(void *a0,unsigned long *a1,char (*a2)[16],unsigned long *a3,unsigned long a4) // return-dupe x2, return-dupe x3
{
  unsigned long v1; // x10 | x8
  unsigned char v2; // w8 | w9
  char v3 [16]; // q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  char v4 [16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x2f8 | stack - 0x300
  char v5 [16]; // d1 | q1 | q2 | stack - 0x100 | stack - 0x2e8 | stack - 0x2f0 | stack - 0xf8
  char v6 [16]; // q0 | q1 | ram 0x109766cb0 | stack - 0x148 | stack - 0x150
  char v7 [16]; // q1 | q2 | ram 0x109766cc0 | stack - 0x138 | stack - 0x140
  unsigned char v8; // stack - 0x5e8 | w8
  char v9 [16]; // d0 | q0 | q1 | stack - 0x168 | stack - 0x170 | stack - 0x268 | stack - 0x270 | stack - 0x3d8 | stack - 0x3e0 | w8
  unsigned long v10; // d0 | stack - 0x460 | stack - 0x4e8 | w8
  char v11 [16]; // d1 | q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  char v12 [16]; // q0 | q1 | ram 0x109766cb0 | stack - 0x2b0
  long v13; // tmp_ldxn | x8
  unsigned long *v14; // x0 | x20 | x8
  unsigned char *v15; // x0
  unsigned long v16; // x8
  unsigned long v17; // x20 | x9
  unsigned long v18; // x0 | x22
  unsigned long v19; // x24 | x9
  undefined7 v20; // stack - 0x5e7
  unsigned long v21; // q0 | stack - 0x5e0
  unsigned long v22; // d1 | stack - 0x5d8
  unsigned long v23; // q1 | stack - 0x5d0
  unsigned long v24; // d0 | stack - 0x5c8
  unsigned long v25; // q0 | stack - 0x5c0
  unsigned long v26; // d1 | stack - 0x5b8
  unsigned long v27; // q1 | stack - 0x5b0
  unsigned long v28; // d0 | stack - 0x5a8
  unsigned long v29; // q0 | stack - 0x5a0
  unsigned long v30; // d1 | stack - 0x598
  unsigned long v31; // q1 | stack - 0x590
  unsigned long v32; // d0 | stack - 0x588
  unsigned long v33; // q0 | stack - 0x580
  unsigned long v34; // d1 | stack - 0x578
  unsigned long v35; // q1 | stack - 0x570
  unsigned long v36; // d0 | stack - 0x568
  unsigned long v37; // q0 | stack - 0x560
  unsigned long v38; // d1 | stack - 0x558
  unsigned long v39; // q1 | stack - 0x550
  unsigned long v40; // d0 | stack - 0x548
  unsigned long v41; // q0 | stack - 0x540
  unsigned long v42; // d1 | stack - 0x538
  unsigned long v43; // q1 | stack - 0x530
  unsigned long v44; // d0 | stack - 0x528
  unsigned long v45; // q0 | stack - 0x520
  unsigned long v46; // d1 | stack - 0x518
  unsigned long v47; // q1 | stack - 0x510
  unsigned long v48; // d0 | stack - 0x508
  unsigned long v49; // q0 | stack - 0x500
  unsigned long v50; // d1 | stack - 0x4f8
  unsigned long v51; // q1 | stack - 0x4f0
  unsigned long v52; // d0 | stack - 0x4e8
  long *v53; // q0 | stack - 0x4e0
  unsigned long v54; // d1 | stack - 0x4d8
  unsigned long v55; // q1 | stack - 0x4d0
  unsigned long v56; // d0 | stack - 0x4c8
  unsigned long v57; // q0 | stack - 0x4c0
  unsigned long v58; // d1 | stack - 0x4b8
  unsigned long v59; // q1 | stack - 0x4b0
  unsigned long v60; // d0 | stack - 0x4a8
  unsigned long v61; // q0 | stack - 0x4a0
  unsigned long v62; // d1 | stack - 0x498
  unsigned long v63; // q1 | stack - 0x490
  unsigned long v64; // d0 | stack - 0x488
  unsigned long v65; // q0 | stack - 0x480
  unsigned long v66; // d1 | stack - 0x478
  unsigned long v67; // q1 | stack - 0x470
  unsigned char v68; // stack - 0x468 | w24
  long *v69; // q0 | stack - 0x458 | stack - 0x4e0 | x1 | x8
  unsigned long v70; // d1 | stack - 0x450 | stack - 0x4d8 | x2
  unsigned long v71; // q1 | stack - 0x448 | stack - 0x4d0
  unsigned long v72; // d0 | stack - 0x420 | stack - 0x4a8
  unsigned long v73; // q0 | stack - 0x418 | stack - 0x4a0
  unsigned long v74; // d1 | stack - 0x410 | stack - 0x498
  unsigned long v75; // q1 | stack - 0x408 | stack - 0x490
  unsigned long v76; // d0 | stack - 0x400 | stack - 0x488
  unsigned long v77; // q0 | stack - 0x3f8 | stack - 0x480
  unsigned long v78; // d1 | stack - 0x3f0 | stack - 0x478
  unsigned long v79; // q1 | stack - 0x3e8 | stack - 0x470
  unsigned long v80; // d0 | stack - 0x170 | stack - 0x3e0
  unsigned long v81; // q0 | stack - 0x168 | stack - 0x3d8
  unsigned long v82; // d1 | stack - 0x160 | stack - 0x3d0
  unsigned long v83; // q1 | stack - 0x158 | stack - 0x3c8
  char v84 [16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x3c0
  char v85 [16]; // d1 | q1 | stack - 0x138 | stack - 0x140 | stack - 0x3b0
  unsigned long v86; // d0 | stack - 0x130 | stack - 0x3a0
  unsigned long v87; // q0 | stack - 0x128 | stack - 0x398
  void *v88; // d1 | stack - 0x120 | stack - 0x390
  unsigned long *v89; // q1 | stack - 0x118 | stack - 0x388
  unsigned long v90; // d0 | stack - 0x110 | stack - 0x380
  unsigned long v91; // q0 | stack - 0x108 | stack - 0x378
  unsigned long v92; // d1 | stack - 0x100 | stack - 0x370
  unsigned long v93; // q1 | stack - 0x368 | stack - 0xf8
  unsigned long v94; // d0 | stack - 0x170 | stack - 0x360
  unsigned long v95; // q0 | stack - 0x168 | stack - 0x358
  unsigned long v96; // d1 | d2 | stack - 0x160 | stack - 0x350
  unsigned long v97; // q1 | q2 | stack - 0x158 | stack - 0x348
  unsigned long v98; // d0 | d2 | stack - 0x150 | stack - 0x340
  unsigned long v99; // q0 | q2 | stack - 0x148 | stack - 0x338
  unsigned long v100; // d1 | d2 | d3 | stack - 0x140 | stack - 0x330
  unsigned long v101; // q1 | q2 | q3 | stack - 0x138 | stack - 0x328
  unsigned long v102; // d0 | stack - 0x130 | stack - 0x320
  unsigned long v103; // q0 | stack - 0x128 | stack - 0x318
  void *v104; // d1 | stack - 0x120 | stack - 0x310
  unsigned long *v105; // q1 | stack - 0x118 | stack - 0x308
  unsigned long v106; // d0 | stack - 0x110 | stack - 0x300
  unsigned long v107; // q0 | stack - 0x108 | stack - 0x2f8
  unsigned long v108; // d1 | stack - 0x100 | stack - 0x2f0
  unsigned long v109; // q1 | stack - 0x2e8 | stack - 0xf8
  char v110 [16]; // d0 | q0 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  char v111 [16]; // d1 | q0 | q1 | stack - 0x2c0 | stack - 0x2d0 | stack - 0x2e0
  char v112 [16]; // q1 | q2 | ram 0x109766cc0 | stack - 0x2a0
  char v113 [16]; // d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x258 | stack - 0x260 | stack - 0x3c8 | stack - 0x3d0
  unsigned long v114; // d0 | stack - 0x150 | stack - 0x250 | stack - 0x3c0
  unsigned long v115; // q0 | stack - 0x148 | stack - 0x248 | stack - 0x3b8
  unsigned long v116; // d1 | stack - 0x140 | stack - 0x240 | stack - 0x3b0
  unsigned long v117; // q1 | stack - 0x138 | stack - 0x238 | stack - 0x3a8
  unsigned long v118; // d0 | d1 | stack - 0x130 | stack - 0x230 | stack - 0x3a0
  unsigned long v119; // q0 | q1 | stack - 0x128 | stack - 0x228 | stack - 0x398
  void *v120; // d0 | d1 | stack - 0x120 | stack - 0x220 | stack - 0x390
  unsigned long *v121; // q0 | q1 | stack - 0x118 | stack - 0x218 | stack - 0x388
  unsigned long v122; // d0 | stack - 0x110 | stack - 0x210 | stack - 0x380
  unsigned long v123; // q0 | stack - 0x108 | stack - 0x208 | stack - 0x378
  unsigned long v124; // d1 | stack - 0x100 | stack - 0x200 | stack - 0x370
  unsigned long v125; // q1 | stack - 0x1f8 | stack - 0x368 | stack - 0xf8
  unsigned long v126; // d0 | d1 | stack - 0x170 | stack - 0x1f0 | stack - 0x360 | stack - 0xf0
  unsigned long v127; // q0 | q1 | stack - 0x168 | stack - 0x1e8 | stack - 0x358 | stack - 0xe8
  unsigned long v128; // d0 | d1 | stack - 0x160 | stack - 0x1e0 | stack - 0x350 | stack - 0xe0
  unsigned long v129; // q0 | q1 | stack - 0x158 | stack - 0x1d8 | stack - 0x348 | stack - 0xd8
  unsigned long v130; // d0 | d2 | stack - 0x150 | stack - 0x1d0 | stack - 0x340 | stack - 0xd0
  unsigned long v131; // q0 | q2 | stack - 0x148 | stack - 0x1c8 | stack - 0x338 | stack - 0xc8
  unsigned long v132; // d1 | d3 | stack - 0x140 | stack - 0x1c0 | stack - 0x330 | stack - 0xc0
  unsigned long v133; // q1 | q3 | stack - 0x138 | stack - 0x1b8 | stack - 0x328 | stack - 0xb8
  unsigned long v134; // d0 | stack - 0x130 | stack - 0x1b0 | stack - 0x320 | stack - 0xb0 | x8
  unsigned long v135; // q0 | stack - 0x128 | stack - 0x1a8 | stack - 0x318 | stack - 0xa8 | x20 | x4
  void *v136; // d1 | stack - 0x120 | stack - 0x1a0 | stack - 0x310 | stack - 0xa0 | x0 | x22
  unsigned long *v137; // q1 | stack - 0x118 | stack - 0x198 | stack - 0x308 | stack - 0x98 | x21 | x3
  char v138 [16]; // d0 | q0 | q2 | stack - 0x108 | stack - 0x110 | stack - 0x188 | stack - 0x190 | stack - 0x2f8 | stack - 0x300 | stack - 0x90
  char v139 [16]; // d1 | d2 | q1 | q2 | q3 | stack - 0x100 | stack - 0x178 | stack - 0x180 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x80 | stack - 0xf8
  char v140 [16]; // d0 | q0 | stack - 0x288 | stack - 0x290 | stack - 0x2b0 | stack - 0x70
  char v141 [16]; // d1 | q1 | stack - 0x278 | stack - 0x280 | stack - 0x2a0 | stack - 0x60
  
  v130 = *(unsigned long *)a2[10];
  v131 = *(unsigned long *)&a2[10][8];
  v132 = *(unsigned long *)a2[0xb];
  v133 = *(unsigned long *)&a2[0xb][8];
  v134 = *(unsigned long *)a2[0xc];
  v122 = *(unsigned long *)a2[6];
  v123 = *(unsigned long *)&a2[6][8];
  v124 = *(unsigned long *)a2[7];
  v125 = *(unsigned long *)&a2[7][8];
  v126 = *(unsigned long *)a2[8];
  v127 = *(unsigned long *)&a2[8][8];
  v128 = *(unsigned long *)a2[9];
  v129 = *(unsigned long *)&a2[9][8];
  v114 = *(unsigned long *)a2[2];
  v115 = *(unsigned long *)&a2[2][8];
  v116 = *(unsigned long *)a2[3];
  v117 = *(unsigned long *)&a2[3][8];
  v118 = *(unsigned long *)a2[4];
  v119 = *(unsigned long *)&a2[4][8];
  v120 = *(void **)a2[5];
  v121 = *(unsigned long **)&a2[5][8];
  *(unsigned __int128 *)v9 = *a2;
  *(unsigned __int128 *)v113 = a2[1];
  v135 = a4;
  v136 = a0;
  v137 = a3;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateNtNtCs5yj3heXl1W2_12delta_common13action_groups16ActionTransitionNCNvMs2_B1y_NtB1y_16ActionGroupIndex16apply_transition0EB1A_(&v8,a0,v9);
  v2 = v8 - 3;
  if (v8 <= 2)
    v2 = 1;
  if (2 <= v2) {
    if (v2 == 2) {
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,(unsigned char)((char *)a0)[0xe88]);
      return 0;
    }
    if (v2 != 3) {
      __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,(unsigned char)((char *)a0)[0xe88]);
      *(char *)&a1[0x83] = 1;
      return 1;
    }
    __RNvMs3_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_21CachedResponseActions17close_pending_run(a1,(unsigned char)((char *)a0)[0xe88]);
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,a3[1],0);
    a1[0x7a] = v118;
    a1[0x7b] = v119;
    a1[0x7c] = (unsigned long)v120;
    a1[0x7d] = (unsigned long)v121;
    a1[0x7e] = v122;
    a1[0x7f] = v123;
    a1[0x80] = v124;
    a1[0x81] = v125;
    a1[0x72] = *(unsigned long *)v9;
    a1[0x73] = *(unsigned long *)&v9[8];
    a1[0x74] = *(unsigned long *)v113;
    a1[0x75] = *(unsigned long *)&v113[8];
    a1[0x76] = v114;
    a1[0x77] = v115;
    a1[0x78] = v116;
    a1[0x79] = v117;
    return 0;
  }
  if (!v2)
    return 0;
  v72 = v60;
  v73 = v61;
  v74 = v62;
  v75 = v63;
  v76 = v64;
  v77 = v65;
  v78 = v66;
  v79 = v67;
  v10 = v52;
  v69 = v53;
  v70 = v54;
  v71 = v55;
  v19 = v68;
  v18 = a3[1];
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,v18,0);
  a1[0x7a] = v118;
  a1[0x7b] = v119;
  a1[0x7c] = (unsigned long)v120;
  a1[0x7d] = (unsigned long)v121;
  a1[0x7e] = v122;
  a1[0x7f] = v123;
  a1[0x80] = v124;
  a1[0x81] = v125;
  a1[0x72] = *(unsigned long *)v9;
  a1[0x73] = *(unsigned long *)&v9[8];
  a1[0x74] = *(unsigned long *)v113;
  a1[0x75] = *(unsigned long *)&v113[8];
  *(unsigned long *)&v6[8] = v115;
  *(unsigned long *)v6 = v114;
  *(unsigned long *)&v7[8] = v117;
  *(unsigned long *)v7 = v116;
  *(char (*)[16])&a1[0x76] = *(unsigned __int128 *)v6;
  *(char (*)[16])&a1[0x78] = *(unsigned __int128 *)v7;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,*a3,1);
  if (v9[0] == '\xff') {
label_103b4763c:
    if ((char)v10 != '\x03')
      return 0;
    v13 = *v69;
    *v69 = v13 + -1;
    LORelease();
    if (v13 != 1)
      return 0;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((unsigned long)&v10 | 8);
    return 0;
  }
  v86 = v118;
  v87 = v119;
  v88 = v120;
  v89 = v121;
  v90 = v122;
  v91 = v123;
  v92 = v124;
  v93 = v125;
  v80 = *(unsigned long *)v9;
  v81 = *(unsigned long *)&v9[8];
  v82 = *(unsigned long *)v113;
  v83 = *(unsigned long *)&v113[8];
  *(unsigned long *)&v84[8] = v115;
  *(unsigned long *)v84 = v114;
  *(unsigned long *)&v85[8] = v117;
  *(unsigned long *)v85 = v116;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(v9,a4,v18,0);
  memcpy(&v7,&dat_109766cc0,0x10);
  memcpy(&v6,&dat_109766cb0,0x10);
  if (v9[0] == '\xff') goto label_103b4763c;
  v102 = v118;
  v103 = v119;
  v104 = v120;
  v105 = v121;
  v106 = v122;
  v107 = v123;
  v108 = v124;
  v109 = v125;
  v94 = *(unsigned long *)v9;
  v95 = *(unsigned long *)&v9[8];
  v96 = *(unsigned long *)v113;
  v97 = *(unsigned long *)&v113[8];
  v98 = v114;
  v99 = v115;
  v100 = v116;
  v101 = v117;
  v16 = *a1;
  if (v16 != 0xffffffffffffffff) {
    a1[0x5b] = a1[0x5b] + 1;
    v17 = a1[3];
    if (v17 == 5) {
      v1 = 0;
      if (v16 <= a1[2] + 1)
        v1 = v16;
      v17 = 4;
      a1[2] = (a1[2] + 1) - v1;
      a1[3] = 4;
    }
    if (v17 == v16) {
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorE4growCs5yj3heXl1W2_12delta_common(a1);
      v17 = a1[3];
      v16 = *a1;
    }
    a1[3] = v17 + 1;
    v1 = 0;
    if (v16 <= a1[2] + v17)
      v1 = v16;
    v14 = (unsigned long *)(a1[1] + ((a1[2] + v17) - v1) * 0x80);
    v14[8] = v86;
    v14[9] = v87;
    v14[10] = (unsigned long)v88;
    v14[0xb] = (unsigned long)v89;
    v14[0xc] = v90;
    v14[0xd] = v91;
    v14[0xe] = v92;
    v14[0xf] = v93;
    *v14 = v80;
    v14[1] = v81;
    v14[2] = v82;
    v14[3] = v83;
    *(char (*)[16])&v14[4] = *(unsigned __int128 *)v84;
    *(char (*)[16])&v14[6] = *(unsigned __int128 *)v85;
    if ((char)v10 == '\x03')
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(&a1[0x57],v69,v70);
    v16 = 0;
    *(unsigned long *)&v3[8] = (unsigned long)v105;
    *(unsigned long *)v3 = (unsigned long)v104;
    a1[0x1f] = v102;
    a1[0x20] = v103;
    a1[0x17] = v94;
    a1[0x18] = v95;
    a1[0x19] = v96;
    a1[0x1a] = v97;
    a1[0x1b] = v98;
    a1[0x1c] = v99;
    a1[0x1d] = v100;
    a1[0x1e] = v101;
    *(unsigned long *)&v4[8] = v107;
    *(unsigned long *)v4 = v106;
    *(unsigned long *)&v5[8] = v109;
    *(unsigned long *)v5 = v108;
    *(char (*)[16])&a1[0x21] = *(unsigned __int128 *)v3;
    *(char (*)[16])&a1[0x23] = *(unsigned __int128 *)v4;
    *(char (*)[16])&a1[0x25] = *(unsigned __int128 *)v5;
    *(int *)((long)a1 + v19 * 4 + 0x2e0) = *(int *)((long)a1 + v19 * 4 + 0x2e0) + 1;
    v19 = a1[5];
    v17 = a1[6];
    do {
      if (v17 == v16) {
        if (v17 == a1[4]) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs5yj3heXl1W2_12delta_common13action_groups14ActionCategoryE8grow_oneBQ_(&a1[4]);
          v19 = a1[5];
        }
        *(unsigned char *)(v19 + v17) = v68;
        a1[6] = v17 + 1;
        return 0;
      }
      v15 = (unsigned char *)(v19 + v16);
      v16 += 1;
    } while (*v15 != v68);
    return 0;
  }
  *(unsigned __int128 *)v3 = ZEXT816(0);
  memcpy(&v11,&v3,0x10);
  *(unsigned int *)&v11[v19 * 4] = 1;
  memcpy(&v12,&v6,0x10);
  memcpy(&v112,&v7,0x10);
  memcpy(&v110,&v3,0x10);
  memcpy(&v111,&v3,0x10);
  if ((char)v10 == '\x03') {
    v13 = *v69;
    *v69 = v13 + 1;
    if (v13 < 0) {
      v18 = (*(void *)SoftwareBreakpoint(1,0x103b4792c))(); // jump-as-call, return-dupe
      return v18;
    }
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapINtNtCshxvaOLs88l5_5alloc4sync3ArceEuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(v12,v69,v70);
  }
  v118 = v86;
  v119 = v87;
  v120 = v88;
  v121 = v89;
  v122 = v90;
  v123 = v91;
  v124 = v92;
  v125 = v93;
  *(unsigned long *)&v9[8] = v81;
  *(unsigned long *)v9 = v80;
  *(unsigned long *)&v113[8] = v83;
  *(unsigned long *)v113 = v82;
  v114 = *(unsigned long *)v84;
  v115 = *(unsigned long *)&v84[8];
  v116 = *(unsigned long *)v85;
  v117 = *(unsigned long *)&v85[8];
  v130 = v98;
  v131 = v99;
  v132 = v100;
  v133 = v101;
  v126 = v94;
  v127 = v95;
  v128 = v96;
  v129 = v97;
  v134 = v102;
  v135 = v103;
  v136 = v104;
  v137 = v105;
  *(unsigned long *)&v138[8] = v107;
  *(unsigned long *)v138 = v106;
  *(unsigned long *)&v139[8] = v109;
  *(unsigned long *)v139 = v108;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8);
  if (v14) {
    v14[8] = v86;
    v14[9] = v87;
    v14[10] = (unsigned long)v88;
    v14[0xb] = (unsigned long)v89;
    v14[0xc] = v90;
    v14[0xd] = v91;
    v14[0xe] = v92;
    v14[0xf] = v93;
    *v14 = v80;
    v14[1] = v81;
    v14[2] = v82;
    v14[3] = v83;
    v14[4] = *(unsigned long *)v84;
    v14[5] = *(unsigned long *)&v84[8];
    v14[6] = *(unsigned long *)v85;
    v14[7] = *(unsigned long *)&v85[8];
    memcpy(&v140,&v12,0x10);
    memcpy(&v141,&v112,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = (unsigned char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(1,1);
    if (v15) {
      *v15 = v68;
      *a1 = 1;
      a1[1] = (unsigned long)v14;
      a1[2] = dat_106fe7050;
      a1[3] = dat_106fe7058;
      a1[4] = 1;
      a1[5] = (unsigned long)v15;
      a1[6] = 1;
      a1[0x1f] = v134;
      a1[0x20] = v135;
      a1[0x21] = (unsigned long)v136;
      a1[0x22] = (unsigned long)v137;
      a1[0x23] = *(unsigned long *)v138;
      a1[0x24] = *(unsigned long *)&v138[8];
      a1[0x25] = *(unsigned long *)v139;
      a1[0x26] = *(unsigned long *)&v139[8];
      a1[0x17] = v126;
      a1[0x18] = v127;
      a1[0x19] = v128;
      a1[0x1a] = v129;
      a1[0x1b] = v130;
      a1[0x1c] = v131;
      a1[0x1d] = v132;
      a1[0x1e] = v133;
      a1[0xf] = v118;
      a1[0x10] = v119;
      a1[0x11] = (unsigned long)v120;
      a1[0x12] = (unsigned long)v121;
      a1[0x13] = v122;
      a1[0x14] = v123;
      a1[0x15] = v124;
      a1[0x16] = v125;
      a1[7] = *(unsigned long *)v9;
      a1[8] = *(unsigned long *)&v9[8];
      a1[9] = *(unsigned long *)v113;
      a1[10] = *(unsigned long *)&v113[8];
      a1[0xb] = v114;
      a1[0xc] = v115;
      a1[0xd] = v116;
      a1[0xe] = v117;
      a1[0x3f] = v44;
      a1[0x40] = v45;
      a1[0x41] = v46;
      a1[0x42] = v47;
      a1[0x43] = v48;
      a1[0x44] = v49;
      a1[0x45] = v50;
      a1[0x46] = v51;
      a1[0x37] = v36;
      a1[0x38] = v37;
      a1[0x39] = v38;
      a1[0x3a] = v39;
      a1[0x3b] = v40;
      a1[0x3c] = v41;
      a1[0x3d] = v42;
      a1[0x3e] = v43;
      a1[0x2f] = v28;
      a1[0x30] = v29;
      a1[0x31] = v30;
      a1[0x32] = v31;
      a1[0x33] = v32;
      a1[0x34] = v33;
      a1[0x35] = v34;
      a1[0x36] = v35;
      a1[0x27] = CONCAT71(v20,v8);
      a1[0x28] = v21;
      a1[0x29] = v22;
      a1[0x2a] = v23;
      a1[0x2b] = v24;
      a1[0x2c] = v25;
      a1[0x2d] = v26;
      a1[0x2e] = v27;
      a1[0x4f] = v60;
      a1[0x50] = v61;
      a1[0x51] = v62;
      a1[0x52] = v63;
      a1[0x53] = v64;
      a1[0x54] = v65;
      a1[0x55] = v66;
      a1[0x56] = v67;
      a1[0x47] = v52;
      a1[0x48] = (unsigned long)v53;
      a1[0x49] = v54;
      a1[0x4a] = v55;
      a1[0x4b] = v56;
      a1[0x4c] = v57;
      a1[0x4d] = v58;
      a1[0x4e] = v59;
      a1[0x57] = *(unsigned long *)v140;
      a1[0x58] = *(unsigned long *)&v140[8];
      a1[0x59] = *(unsigned long *)v141;
      a1[0x5a] = *(unsigned long *)&v141[8];
      a1[0x5b] = 1;
      a1[0x5e] = *(unsigned long *)v110;
      a1[0x5f] = *(unsigned long *)&v110[8];
      a1[0x60] = *(unsigned long *)v111;
      a1[0x61] = *(unsigned long *)&v111[8];
      a1[0x5c] = *(unsigned long *)v11;
      a1[0x5d] = *(unsigned long *)&v11[8];
      return 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,1);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x80);
  v18 = (*(void *)SoftwareBreakpoint(1,0x103b4792c))();
  return v18;
}
