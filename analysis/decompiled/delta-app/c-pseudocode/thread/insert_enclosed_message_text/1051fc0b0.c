// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::insert_enclosed_message_text
// Address: 0x1051fc0b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsd3o7nXBhynO_6thread28insert_enclosed_message_text(struct_100 *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  unsigned long v1; // x22
  unsigned long v2; // x23
  unsigned long v3 [138]; // stack - 0xe10
  unsigned long v4; // d0 | stack - 0x3f0 | stack - 0x9c0 | w8 | x0 | x24
  unsigned long v5; // d0 | stack - 0x3f0 | stack - 0x9c0
  char v6; // stack - 0x370 | w8
  unsigned long v7; // d0 | stack - 0x2f0 | stack - 0x570
  unsigned long v8 [2]; // stack - 0x65
  unsigned long *v9; // x1
  unsigned long v10; // stack - 0x9c0 | x24
  unsigned long v11; // stack - 0x9b8 | x25
  unsigned __int128 v12; // x1:x0
  unsigned long v13; // q0 | stack - 0x3e8 | stack - 0x9b8 | x0 | x25
  unsigned long v14; // d1 | stack - 0x3e0 | stack - 0x9b0 | x0 | x24
  unsigned long v15; // q1 | stack - 0x3d8 | stack - 0x9a8 | x1 | x25
  unsigned long v16; // d2 | stack - 0x3d0 | stack - 0x9a0 | x0
  unsigned long v17; // q2 | stack - 0x3c8 | stack - 0x998 | x0
  unsigned long v18; // d3 | stack - 0x3c0 | stack - 0x990 | x2 | x23
  unsigned long v19; // q3 | stack - 0x3b8 | stack - 0x988 | x22 | x3
  unsigned long v20; // d0 | stack - 0x3b0 | stack - 0x980 | x0
  unsigned long v21; // q0 | stack - 0x3a8 | stack - 0x978 | x0
  unsigned long v22; // d1 | stack - 0x3a0 | stack - 0x970
  unsigned long v23; // q1 | stack - 0x398 | stack - 0x968
  unsigned long v24; // d0 | d2 | stack - 0x390 | stack - 0x960
  unsigned long v25; // q0 | q2 | stack - 0x388 | stack - 0x958
  unsigned long v26; // d1 | d3 | stack - 0x380 | stack - 0x950
  unsigned long v27; // q1 | q3 | stack - 0x378 | stack - 0x948
  unsigned long *v28; // q0 | stack - 0x368 | stack - 0x938
  long v29; // d1 | stack - 0x360 | stack - 0x930
  unsigned long v30; // q1 | stack - 0x358 | stack - 0x928
  unsigned long v31; // d0 | d2 | stack - 0x350 | stack - 0x920
  unsigned long v32; // q0 | q2 | stack - 0x348 | stack - 0x918
  unsigned long v33; // d1 | d3 | stack - 0x340 | stack - 0x910
  unsigned long v34; // q1 | q3 | stack - 0x338 | stack - 0x908
  unsigned long v35; // d0 | stack - 0x330 | stack - 0x900
  unsigned long v36; // q0 | stack - 0x328 | stack - 0x8f8
  unsigned long v37; // d1 | stack - 0x320 | stack - 0x8f0
  unsigned long v38; // q1 | stack - 0x318 | stack - 0x8e8
  unsigned long v39; // d0 | d2 | stack - 0x310 | stack - 0x8e0
  unsigned long v40; // q0 | q2 | stack - 0x308 | stack - 0x8d8
  unsigned long v41; // d1 | d3 | stack - 0x300 | stack - 0x8d0
  unsigned long v42; // q1 | q3 | stack - 0x2f8 | stack - 0x8c8
  unsigned long v43; // d0 | stack - 0x570 | stack - 0x9c0
  unsigned long v44; // q0 | stack - 0x568 | stack - 0x9b8
  unsigned long v45; // d1 | stack - 0x560 | stack - 0x9b0
  unsigned long v46; // q1 | stack - 0x558 | stack - 0x9a8
  char v47 [16]; // d2 | q0 | q2 | stack - 0x550 | stack - 0x998 | stack - 0x9a0
  char v48 [16]; // d3 | q1 | q3 | stack - 0x540 | stack - 0x988 | stack - 0x990
  unsigned long v49; // d0 | stack - 0x530 | stack - 0x980
  unsigned long v50; // q0 | stack - 0x528 | stack - 0x978
  unsigned long v51; // d1 | stack - 0x520 | stack - 0x970
  unsigned long v52; // q1 | stack - 0x518 | stack - 0x968
  unsigned long v53; // d0 | d2 | stack - 0x510 | stack - 0x960
  unsigned long v54; // q0 | q2 | stack - 0x508 | stack - 0x958
  unsigned long v55; // d1 | d3 | stack - 0x500 | stack - 0x950
  unsigned long v56; // q1 | q3 | stack - 0x4f8 | stack - 0x948
  unsigned long v57; // d0 | stack - 0x4f0 | stack - 0x9c0
  unsigned long v58; // q0 | stack - 0x4e8 | stack - 0x9b8
  unsigned long v59; // d1 | stack - 0x4e0 | stack - 0x9b0
  unsigned long v60; // q1 | stack - 0x4d8 | stack - 0x9a8
  char v61 [16]; // d0 | q0 | stack - 0x4d0 | stack - 0x998 | stack - 0x9a0
  char v62 [16]; // d1 | q1 | stack - 0x4c0 | stack - 0x988 | stack - 0x990
  unsigned long v63; // d0 | stack - 0x4b0 | stack - 0x980
  unsigned long v64; // q0 | stack - 0x4a8 | stack - 0x978
  unsigned long v65; // d1 | stack - 0x4a0 | stack - 0x970
  unsigned long v66; // q1 | stack - 0x498 | stack - 0x968
  unsigned long v67; // d0 | stack - 0x490 | stack - 0x960
  unsigned long v68; // q0 | stack - 0x488 | stack - 0x958
  unsigned long v69; // d1 | stack - 0x480 | stack - 0x950
  unsigned long v70; // q1 | stack - 0x478 | stack - 0x948
  unsigned long v71; // d0 | stack - 0x470 | stack - 0x9c0
  unsigned long v72; // q0 | stack - 0x468 | stack - 0x9b8
  unsigned long v73; // d1 | stack - 0x460 | stack - 0x9b0
  unsigned long v74; // q1 | stack - 0x458 | stack - 0x9a8
  char v75 [16]; // d2 | q0 | q2 | stack - 0x450 | stack - 0x998 | stack - 0x9a0
  char v76 [16]; // d3 | q1 | q3 | stack - 0x440 | stack - 0x988 | stack - 0x990
  unsigned long v77; // d0 | stack - 0x430 | stack - 0x980
  unsigned long v78; // q0 | stack - 0x428 | stack - 0x978
  unsigned long v79; // d1 | stack - 0x420 | stack - 0x970
  unsigned long v80; // q1 | stack - 0x418 | stack - 0x968
  unsigned long v81; // d0 | d2 | stack - 0x410 | stack - 0x960
  unsigned long v82; // q0 | q2 | stack - 0x408 | stack - 0x958
  unsigned long v83; // d1 | d3 | stack - 0x400 | stack - 0x950
  unsigned long v84; // q1 | q3 | stack - 0x3f8 | stack - 0x948
  unsigned long v85; // q0 | stack - 0x3e8 | stack - 0x9b8
  unsigned long v86; // d1 | stack - 0x3e0 | stack - 0x9b0
  unsigned long v87; // q1 | stack - 0x3d8 | stack - 0x9a8
  char v88 [16]; // d2 | q0 | q2 | stack - 0x3d0 | stack - 0x998 | stack - 0x9a0
  char v89 [16]; // d3 | q1 | q3 | stack - 0x3c0 | stack - 0x988 | stack - 0x990
  unsigned long v90; // d0 | stack - 0x3b0 | stack - 0x980
  unsigned long v91; // q0 | stack - 0x3a8 | stack - 0x978
  unsigned long v92; // d1 | stack - 0x3a0 | stack - 0x970
  unsigned long v93; // q1 | stack - 0x398 | stack - 0x968
  unsigned long v94; // d0 | d2 | stack - 0x390 | stack - 0x960
  unsigned long v95; // q0 | q2 | stack - 0x388 | stack - 0x958
  unsigned long v96; // d1 | d3 | stack - 0x380 | stack - 0x950
  unsigned long v97; // q1 | q3 | stack - 0x378 | stack - 0x948
  undefined7 v98; // stack - 0x36f
  unsigned long *v99; // q0 | stack - 0x368 | stack - 0x938 | x0
  long v100; // d1 | stack - 0x360 | stack - 0x930 | x8
  unsigned long v101; // q1 | stack - 0x358 | stack - 0x928
  unsigned long v102; // d0 | d2 | stack - 0x350 | stack - 0x920
  unsigned long v103; // q0 | q2 | stack - 0x348 | stack - 0x918
  unsigned long v104; // d1 | d3 | stack - 0x340 | stack - 0x910
  unsigned long v105; // q1 | q3 | stack - 0x338 | stack - 0x908
  unsigned long v106; // d0 | stack - 0x330 | stack - 0x900
  unsigned long v107; // q0 | stack - 0x328 | stack - 0x8f8
  unsigned long v108; // d1 | stack - 0x320 | stack - 0x8f0
  unsigned long v109; // q1 | stack - 0x318 | stack - 0x8e8
  unsigned long v110; // d0 | d2 | stack - 0x310 | stack - 0x8e0
  unsigned long v111; // q0 | q2 | stack - 0x308 | stack - 0x8d8
  unsigned long v112; // d1 | d3 | stack - 0x300 | stack - 0x8d0
  unsigned long v113; // q1 | q3 | stack - 0x2f8 | stack - 0x8c8
  unsigned long v114; // q0 | stack - 0x2e8 | stack - 0x568
  unsigned long v115; // d1 | stack - 0x2e0 | stack - 0x560
  unsigned long v116; // q1 | stack - 0x2d8 | stack - 0x558
  unsigned long v117; // d2 | stack - 0x2d0 | stack - 0x550
  unsigned long v118; // q2 | stack - 0x2c8 | stack - 0x548
  unsigned long v119; // d3 | stack - 0x2c0 | stack - 0x540
  unsigned long v120; // q3 | stack - 0x2b8 | stack - 0x538
  unsigned long v121; // d0 | stack - 0x2b0 | stack - 0x530
  unsigned long v122; // q0 | stack - 0x2a8 | stack - 0x528
  unsigned long v123; // d1 | stack - 0x2a0 | stack - 0x520
  unsigned long v124; // q1 | stack - 0x298 | stack - 0x518
  unsigned long v125; // d2 | stack - 0x290 | stack - 0x510
  unsigned long v126; // q2 | stack - 0x288 | stack - 0x508
  unsigned long v127; // d3 | stack - 0x280 | stack - 0x500
  unsigned long v128; // q3 | stack - 0x278 | stack - 0x4f8
  unsigned long v129; // d0 | stack - 0x270 | stack - 0x3f0 | stack - 0x9c0
  unsigned long v130; // q0 | stack - 0x268 | stack - 0x3e8 | stack - 0x9b8
  unsigned long v131; // d1 | stack - 0x260 | stack - 0x3e0 | stack - 0x9b0
  unsigned long v132; // q1 | stack - 0x258 | stack - 0x3d8 | stack - 0x9a8
  unsigned long v133; // d2 | stack - 0x250 | stack - 0x3d0 | stack - 0x9a0
  unsigned long v134; // q2 | stack - 0x248 | stack - 0x3c8 | stack - 0x998
  unsigned long v135; // d3 | stack - 0x240 | stack - 0x3c0 | stack - 0x990
  unsigned long v136; // q3 | stack - 0x238 | stack - 0x3b8 | stack - 0x988
  unsigned long v137; // d0 | stack - 0x230 | stack - 0x3b0 | stack - 0x980
  unsigned long v138; // q0 | stack - 0x228 | stack - 0x3a8 | stack - 0x978
  unsigned long v139; // d1 | stack - 0x220 | stack - 0x3a0 | stack - 0x970
  unsigned long v140; // q1 | stack - 0x218 | stack - 0x398 | stack - 0x968
  unsigned long v141; // d2 | stack - 0x210 | stack - 0x390 | stack - 0x960
  unsigned long v142; // q2 | stack - 0x208 | stack - 0x388 | stack - 0x958
  unsigned long v143; // d3 | stack - 0x200 | stack - 0x380 | stack - 0x950
  unsigned long v144; // q3 | stack - 0x1f8 | stack - 0x378 | stack - 0x948
  unsigned long *v145; // q0 | stack - 0x1e8 | stack - 0x368 | stack - 0x938
  long v146; // d1 | stack - 0x1e0 | stack - 0x360 | stack - 0x930
  unsigned long v147; // q1 | stack - 0x1d8 | stack - 0x358 | stack - 0x928
  unsigned long v148; // d0 | d2 | stack - 0x1d0 | stack - 0x350 | stack - 0x920
  unsigned long v149; // q0 | q2 | stack - 0x1c8 | stack - 0x348 | stack - 0x918
  unsigned long v150; // d1 | d3 | stack - 0x1c0 | stack - 0x340 | stack - 0x910
  unsigned long v151; // q1 | q3 | stack - 0x1b8 | stack - 0x338 | stack - 0x908
  unsigned long v152; // d0 | stack - 0x1b0 | stack - 0x330 | stack - 0x900
  unsigned long v153; // q0 | stack - 0x1a8 | stack - 0x328 | stack - 0x8f8
  unsigned long v154; // d1 | stack - 0x1a0 | stack - 0x320 | stack - 0x8f0
  unsigned long v155; // q1 | stack - 0x198 | stack - 0x318 | stack - 0x8e8
  unsigned long v156; // d0 | d2 | stack - 0x190 | stack - 0x310 | stack - 0x8e0
  unsigned long v157; // q0 | q2 | stack - 0x188 | stack - 0x308 | stack - 0x8d8
  unsigned long v158; // d1 | d3 | stack - 0x180 | stack - 0x300 | stack - 0x8d0
  unsigned long v159; // q1 | q3 | stack - 0x178 | stack - 0x2f8 | stack - 0x8c8
  unsigned long v160; // d0 | stack - 0x170 | stack - 0x4f0
  unsigned long v161; // q0 | stack - 0x168 | stack - 0x4e8
  unsigned long v162; // d1 | stack - 0x160 | stack - 0x4e0
  unsigned long v163; // q1 | stack - 0x158 | stack - 0x4d8
  unsigned long v164; // d0 | stack - 0x150 | stack - 0x4d0
  unsigned long v165; // q0 | stack - 0x148 | stack - 0x4c8
  unsigned long v166; // d1 | stack - 0x140 | stack - 0x4c0
  unsigned long v167; // q1 | stack - 0x138 | stack - 0x4b8
  unsigned long v168; // d0 | stack - 0x130 | stack - 0x4b0
  unsigned long v169; // q0 | stack - 0x128 | stack - 0x4a8
  unsigned long v170; // d1 | stack - 0x120 | stack - 0x4a0
  unsigned long v171; // q1 | stack - 0x118 | stack - 0x498
  unsigned long v172; // d0 | stack - 0x110 | stack - 0x490
  unsigned long v173; // q0 | stack - 0x108 | stack - 0x488
  unsigned long v174; // d1 | stack - 0x100 | stack - 0x480
  unsigned long v175; // q1 | stack - 0x478 | stack - 0xf8
  unsigned long v176; // d0 | stack - 0x470 | stack - 0xf0
  unsigned long v177; // q0 | stack - 0x468 | stack - 0xe8
  unsigned long v178; // d1 | stack - 0x460 | stack - 0xe0
  unsigned long v179; // q1 | stack - 0x458 | stack - 0xd8
  unsigned long v180; // d0 | d2 | stack - 0x450 | stack - 0xd0
  unsigned long v181; // q0 | q2 | stack - 0x448 | stack - 0xc8
  unsigned long v182; // d1 | d3 | stack - 0x440 | stack - 0xc0
  unsigned long v183; // q1 | q3 | stack - 0x438 | stack - 0xb8
  unsigned long v184; // d0 | stack - 0x430 | stack - 0xb0
  unsigned long v185; // q0 | stack - 0x428 | stack - 0xa8
  unsigned long v186; // d1 | stack - 0x420 | stack - 0xa0
  unsigned long v187; // q1 | stack - 0x418 | stack - 0x98
  unsigned long v188; // d0 | d2 | stack - 0x410 | stack - 0x90
  unsigned long v189; // q0 | q2 | stack - 0x408 | stack - 0x88
  unsigned long v190; // d1 | d3 | stack - 0x400 | stack - 0x80
  unsigned long v191; // q1 | q3 | stack - 0x3f8 | stack - 0x78
  
  v3[0] = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot9from_data(v3,a1,a4);
  v12 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot35next_composer_draft_opening_storage(v3);
  memcpy(&v4,v3,0x450);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(&v4);
  v4 = __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer3len(a1,a4);
  v13 = v4;
  v16 = v4;
  v17 = v4;
  v20 = v4;
  v21 = v4;
  v22 = 0x1090f13dd;
  v23 = 1;
  v14 = SUB168(v12,0);
  v15 = SUB168(v12,8);
  v18 = a2;
  v19 = a3;
  __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&v5,a4);
  __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej3_ECsd3o7nXBhynO_6thread(&v6,a1,&v5,&v4,a4);
  if (v100 != 3) goto label_1051fc5dc;
  v10 = *v99;
  v1 = v99[2];
  v2 = v99[3];
  v11 = v99[5];
  if (CONCAT71(v98,v6))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,CONCAT71(v98,v6) << 4,8);
  __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&v4,a1,v1,0,a4);
  if ((char)v4 != '\xff') { // branch-flip
    v49 = v20;
    v50 = v21;
    v51 = v22;
    v52 = v23;
    v53 = v24;
    v54 = v25;
    v55 = v26;
    v56 = v27;
    v43 = v4;
    v44 = v13;
    v45 = v14;
    v46 = v15;
    *(unsigned long *)&v47[8] = v17;
    *(unsigned long *)v47 = v16;
    *(unsigned long *)&v48[8] = v19;
    *(unsigned long *)v48 = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&v4,a1,v10,1,a4);
    if ((char)v4 == '\xff') goto label_1051fc5a4;
    v63 = v20;
    v64 = v21;
    v65 = v22;
    v66 = v23;
    v67 = v24;
    v68 = v25;
    v69 = v26;
    v70 = v27;
    v57 = v4;
    v58 = v13;
    v59 = v14;
    v60 = v15;
    *(unsigned long *)&v61[8] = v17;
    *(unsigned long *)v61 = v16;
    *(unsigned long *)&v62[8] = v19;
    *(unsigned long *)v62 = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&v4,a1,v2,1,a4);
    if ((char)v4 == '\xff') goto label_1051fc5a4;
    v77 = v20;
    v78 = v21;
    v79 = v22;
    v80 = v23;
    v81 = v24;
    v82 = v25;
    v83 = v26;
    v84 = v27;
    v71 = v4;
    v72 = v13;
    v73 = v14;
    v74 = v15;
    *(unsigned long *)&v75[8] = v17;
    *(unsigned long *)v75 = v16;
    *(unsigned long *)&v76[8] = v19;
    *(unsigned long *)v76 = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&v4,a1,v1,1,a4);
    if ((char)v4 == '\xff') goto label_1051fc5a4;
    v90 = v20;
    v91 = v21;
    v92 = v22;
    v93 = v23;
    v94 = v24;
    v95 = v25;
    v96 = v26;
    v97 = v27;
    v5 = v4;
    v85 = v13;
    v86 = v14;
    v87 = v15;
    *(unsigned long *)&v88[8] = v17;
    *(unsigned long *)v88 = v16;
    *(unsigned long *)&v89[8] = v19;
    *(unsigned long *)v89 = v18;
    __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer13create_anchor(&v6,a1,v2,0,a4);
    if (v6 != '\xff') {
      v35 = v106;
      v36 = v107;
      v37 = v108;
      v38 = v109;
      v39 = v110;
      v40 = v111;
      v41 = v112;
      v42 = v113;
      v28 = v99;
      v29 = v100;
      v30 = v101;
      v31 = v102;
      v32 = v103;
      v33 = v104;
      v34 = v105;
      v119 = *(unsigned long *)v48;
      v120 = *(unsigned long *)&v48[8];
      v117 = *(unsigned long *)v47;
      v118 = *(unsigned long *)&v47[8];
      v115 = v45;
      v116 = v46;
      v7 = v43;
      v114 = v44;
      v127 = v55;
      v128 = v56;
      v125 = v53;
      v126 = v54;
      v123 = v51;
      v124 = v52;
      v121 = v49;
      v122 = v50;
      v18 = *(unsigned long *)v89;
      v19 = *(unsigned long *)&v89[8];
      v16 = *(unsigned long *)v88;
      v17 = *(unsigned long *)&v88[8];
      v14 = v86;
      v15 = v87;
      v4 = v5;
      v13 = v85;
      v26 = v96;
      v27 = v97;
      v24 = v94;
      v25 = v95;
      v22 = v92;
      v23 = v93;
      v20 = v90;
      v21 = v91;
      v135 = *(unsigned long *)v89;
      v136 = *(unsigned long *)&v89[8];
      v133 = *(unsigned long *)v88;
      v134 = *(unsigned long *)&v88[8];
      v131 = v86;
      v132 = v87;
      v129 = v5;
      v130 = v85;
      v143 = v96;
      v144 = v97;
      v141 = v94;
      v142 = v95;
      v139 = v92;
      v140 = v93;
      v137 = v90;
      v138 = v91;
      v150 = v104;
      v151 = v105;
      v148 = v102;
      v149 = v103;
      v146 = v100;
      v147 = v101;
      v145 = v99;
      v158 = v112;
      v159 = v113;
      v156 = v110;
      v157 = v111;
      v154 = v108;
      v155 = v109;
      v152 = v106;
      v153 = v107;
      v168 = v63;
      v169 = v64;
      v170 = v65;
      v171 = v66;
      v172 = v67;
      v173 = v68;
      v174 = v69;
      v175 = v70;
      v160 = v57;
      v161 = v58;
      v162 = v59;
      v163 = v60;
      v164 = *(unsigned long *)v61;
      v165 = *(unsigned long *)&v61[8];
      v166 = *(unsigned long *)v62;
      v167 = *(unsigned long *)&v62[8];
      v182 = *(unsigned long *)v76;
      v183 = *(unsigned long *)&v76[8];
      v180 = *(unsigned long *)v75;
      v181 = *(unsigned long *)&v75[8];
      v178 = v73;
      v179 = v74;
      v176 = v71;
      v177 = v72;
      v190 = v83;
      v191 = v84;
      v188 = v81;
      v189 = v82;
      v186 = v79;
      v187 = v80;
      v184 = v77;
      v185 = v78;
      memcpy(a0,&v7,0x180);
      a0->field_0x180 = v1;
      a0->field_0x188 = v2;
      a0->field_0x250 = v184;
      a0->field_0x258 = v185;
      a0->field_0x260 = v186;
      a0->field_0x268 = v187;
      a0->field_0x270 = v188;
      a0->field_0x278 = v189;
      a0->field_0x280 = v190;
      a0->field_0x288 = v191;
      a0->field_0x210 = v176;
      a0->field_0x218 = v177;
      a0->field_0x220 = v178;
      a0->field_0x228 = v179;
      a0->field_0x230 = v180;
      a0->field_0x238 = v181;
      a0->field_0x240 = v182;
      a0->field_0x248 = v183;
      a0->field_0x1d0 = v168;
      a0->field_0x1d8 = v169;
      a0->field_0x1e0 = v170;
      a0->field_0x1e8 = v171;
      a0->field_0x1f0 = v172;
      a0->field_0x1f8 = v173;
      a0->field_0x200 = v174;
      a0->field_0x208 = v175;
      a0->field_0x190 = v160;
      a0->field_0x198 = v161;
      a0->field_0x1a0 = v162;
      a0->field_0x1a8 = v163;
      a0->field_0x1b0 = v164;
      a0->field_0x1b8 = v165;
      a0->field_0x1c0 = v166;
      a0->field_0x1c8 = v167;
      return;
    }
    v14 = 1;
    v15 = 0;
    v4 = v10;
    v13 = v11;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v8,a4);
    v9 = v8;
  }
  else {
label_1051fc5a4:
    v14 = 1;
    v15 = 0;
    v4 = v10;
    v13 = v11;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(&v5,a4);
    v9 = &v5;
  }
  __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorReATINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_Ej1_ECsd3o7nXBhynO_6thread(&v6,a1,v9,&v4,a4);
label_1051fc5dc:
  if (CONCAT71(v98,v6))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,CONCAT71(v98,v6) << 4,8);
  a0->field_0x0 = 0xff;
  return;
}
