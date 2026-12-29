// Generated c pseudocode; not original source.
// Address: 0x105eb1d18; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend47unpublished_history_replication_delta_batch_idsB9_(int *a0,long a1,unsigned long a2,char (*a3)[16],char (*a4)[16]) // return-dupe x3, ite-dedupe
{
  unsigned short *v1; // tmp
  int v2; // stack - 0x32f | stack - 0x39f | stack - 0x3cf | w14 | w21
  unsigned long v3; // tmp
  char v4 [16]; // q0 | stack - 0x360 | x8
  char v5 [16]; // q0 | stack - 0x323 | stack - 0x328 | stack - 0xb8
  char v6 [16]; // q0 | stack - 0x230 | stack - 0x23b
  char v7 [16]; // q0 | stack - 0x10b | stack - 0x110 | stack - 0x223 | stack - 0x228 | stack - 0x22b | stack - 0x230
  char v8 [32]; // q0 | stack - 0x1f8 | stack - 0x1fc | stack - 0x200 | stack - 0x318 | stack - 0x320 | stack - 0x440 | tmpzr | w19 | x23 | x24 | x8 | x9 | zr
  char v9 [16]; // stack - 0xd8
  char v10; // tmp
  undefined7 v11; // stack - 0x33f | stack - 0x3af | stack - 0x3df
  unsigned int v12; // stack - 0x3a7
  unsigned int v13; // stack - 0x3a3
  char v14; // stack - 0x330 | stack - 0x3a8 | stack - 0x3d8
  undefined7 v15; // stack - 0x33f
  undefined3 v16; // stack - 0x32b
  undefined5 v17; // stack - 0x328
  undefined3 v18; // stack - 0x323
  int v19; // stack - 0x240 | w8 | w9
  char (*v20)[16]; // stack - 0x238 | stack - 0x408 | x10 | x20 | x26 | x8
  char v21 [17]; // stack - 0x81
  char (*v22)[16]; // stack - 0x90 | stack - 0xa0 | x20 | x23 | x3 | x8
  unsigned char v23; // stack - 0x340 | stack - 0x3b0 | stack - 0x3e0 | w10 | w12
  unsigned long v24; // d0 | stack - 0x1e0
  unsigned char v25; // stack - 0x340 | stack - 0x3b0 | stack - 0x3e0 | stack - 0x440 | w11 | w22
  char (*v26)[16]; // d0 | stack - 0x238 | stack - 0xf0 | x8
  unsigned char v27; // stack - 0x3b0 | stack - 0x440 | w22
  long *v28; // d0 | stack - 0xc0 | w8 | x22
  unsigned char v29; // stack - 0x120 | stack - 0x3e0 | w9
  unsigned long v30 [2]; // stack - 0x1f8
  unsigned int v31; // stack - 0x337 | stack - 0x338
  char (*v32)[16]; // d0 | q0 | stack - 0x118 | stack - 0x238 | stack - 0x458 | stack - 0x460 | stack - 0xf0 | x10 | x12 | x19 | x21 | x22 | x26 | x8
  unsigned long v33; // d0 | stack - 0x360 | x1 | x8
  long v34; // stack - 0x3c0 | x0 | x10
  long v35; // stack - 0xd0 | x1 | x26
  char v36 [16]; // d0 | q0 | ram 0x10993c138 | ram 0x10993c140 | stack - 0x390 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x418 | stack - 0x420 | x9
  undefined5 v37; // stack - 0x228
  long *v38; // stack - 0x108 | x8
  undefined5 v39; // stack - 0x210
  unsigned long v40; // q1 | stack - 0x1c8
  unsigned long v41; // d0 | stack - 0x400
  bool v42; // stack - 0x320 | tmpzr | w19 | w8 | zr
  long v43; // stack - 0x228 | stack - 0x440 | stack - 0x460 | tmp_ldxn | x1 | x10 | x12 | x21 | x23 | x28 | x8 | x9
  long *v44; // stack - 0xc0 | x0 | x20 | x22 | x23 | x26 | x8
  char (*v45)[16]; // stack - 0x118 | stack - 0x238 | stack - 0x240 | stack - 0x358 | stack - 0x430 | stack - 0x448 | stack - 0x450 | stack - 0x460 | stack - 0x90 | stack - 0x98 | stack - 0xa0 | x0 | x10 | x2 | x20 | x21 | x22 | x23 | x24 | x8 | x9
  long v46; // x0 | x10 | x22
  char (*v47)[16]; // d1 | ram 0x10993c148 | stack - 0x238 | stack - 0x380 | stack - 0x3d0 | stack - 0x430 | stack - 0x438 | stack - 0x448 | stack - 0x458 | stack - 0x90 | stack - 0xe8 | x0 | x20 | x21 | x24 | x26 | x8 | x9
  unsigned long v48; // stack - 0x3c8 | stack - 0xb8 | x0 | x13 | x14 | x15 | x19 | x20 | x25 | x27 | x8
  unsigned long v49; // d0 | stack - 0x350 | stack - 0x3b0 | stack - 0x420 | stack - 0x438 | x0 | x11 | x19 | x2 | x22 | x24 | x27 | x9
  char (*v50)[16]; // stack - 0x118 | stack - 0x238 | stack - 0x460 | stack - 0xe0 | x0 | x10 | x20 | x21 | x22 | x23 | x5
  unsigned char v51; // b0 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | stack - 0x340 | stack - 0x3b0 | stack - 0x3e0 | stack - 0x440 | w10 | w11 | w22 | w8
  unsigned long v52; // stack - 0x318 | stack - 0xb8 | x10 | x12 | x14 | x16 | x20 | x27 | x3 | x8 | x9
  long *v53; // stack - 0xc0 | x22 | x26 | x8
  long v54; // x13 | x8
  unsigned long v55; // d1 | stack - 0x333 | x8
  unsigned long v56; // stack - 0x470 | x19 | x9
  undefined8 v57; // d0 | d1 | q0 | ram 0x10993c138 | stack - 0x320 | stack - 0x32b | stack - 0x333 | stack - 0x338 | stack - 0x3a3 | stack - 0x3cb | stack - 0x3d3 | stack - 0x3e0 | stack - 0x3f3 | stack - 0x420 | stack - 0x458 | x0 | x12 | x20 | x24 | x8 | x9
  long v58; // d0 | stack - 0x120 | stack - 0x468 | stack - 0xb0 | x1 | x10 | x11 | x2 | x20 | x25 | x27 | x8 | x9
  long *v59; // stack - 0xc0 | x10 | x11 | x22 | x26 | x8
  int *v60; // stack - 0x478 | x10 | x19 | x20 | x21 | x8 | x9
  char (*v61)[16]; // x10
  unsigned char v62; // b0 | d0 | h0 | h1 | s0 | stack - 0x340 | w11
  long v63; // stack - 0x328 | stack - 0xd0 | x1 | x10 | x11 | x25 | x26 | x8
  unsigned long v64; // x15 | x9
  unsigned long v65; // x0 | x11 | x16
  long v66; // x17 | x23 | x8
  unsigned long v67; // d0 | stack - 0x350 | stack - 0x3df | stack - 0x438 | stack - 0x470 | x0 | x12 | x14 | x19 | x22 | x8 | x9
  char (*v68)[16]; // stack - 0x238 | stack - 0x90 | stack - 0xa0 | stack - 0xe8 | x1 | x19 | x20 | x23 | x27 | x3
  char (*v69)[16]; // d1 | ram 0x10993c148 | stack - 0x118 | stack - 0x238 | stack - 0x380 | stack - 0x3d0 | stack - 0x408 | stack - 0x430 | stack - 0x438 | stack - 0x460 | stack - 0x98 | x0 | x10 | x20 | x21 | x22 | x23 | x26 | x8 | x9
  char (*v70)[16]; // stack - 0x430 | stack - 0x448 | stack - 0x90 | x21 | x23 | x27 | x8
  long v71; // stack - 0x240 | stack - 0x3d7 | stack - 0x420 | stack - 0xc8 | stack - 0xd0 | x1 | x11 | x12 | x14 | x15 | x17 | x23 | x26 | x28 | x8 | x9
  long *v72; // stack - 0x240 | stack - 0xc0 | x10 | x11 | x22 | x26 | x8
  undefined8 v73; // q0 | ram 0x10993c140 | stack - 0x2f8 | stack - 0x338 | stack - 0x340 | stack - 0x3d8 | stack - 0x3e0 | stack - 0x418 | stack - 0xe0 | x22 | x26 | x5
  unsigned long *v74; // x28
  char v75 [16]; // d1 | q0 | q1 | stack - 0x120 | stack - 0x230 | stack - 0x340 | stack - 0x3d8 | stack - 0x3e0 | x1:x0
  char v76 [16]; // d1 | q1
  unsigned char v77; // h1 | s1
  unsigned char v78; // s1
  unsigned char v79; // d1 | s1
  unsigned char v80; // d1
  unsigned char v81; // d1
  unsigned char v82; // d1
  unsigned char v83; // d1
  unsigned long v84; // d9 | q1 | ram 0x10993c150 | stack - 0x113 | stack - 0x378 | stack - 0x3c8 | stack - 0x428 | x9
  long v85; // stack - 0x240 | stack - 0x480 | x10
  char (*v86)[16]; // stack - 0x240 | stack - 0x450 | x2 | x22 | x24 | x8 | x9
  char (*v87)[16]; // stack - 0x430 | stack - 0x448 | stack - 0x90 | x19 | x21 | x23 | x8
  char (*v88)[16]; // d1 | ram 0x10993c148 | stack - 0x380 | stack - 0x3d0 | stack - 0x430 | stack - 0x448 | stack - 0x90 | stack - 0x98 | x0 | x20 | x21 | x23 | x24 | x8 | x9
  undefined5 v89; // stack - 0x3f8
  undefined3 v90; // stack - 0x3f3
  undefined5 v91; // stack - 0x3f0
  undefined7 v92; // stack - 0x33f | stack - 0x3af | stack - 0x3df
  char v93; // stack - 0x3a8 | stack - 0x3d8
  unsigned int v94; // stack - 0x3a7 | stack - 0x3d7
  unsigned int v95; // stack - 0x110 | stack - 0x113 | stack - 0x3a3 | stack - 0x3d3
  int v96; // stack - 0x10f | stack - 0x39f | stack - 0x3cf | w14 | w21 | w4
  undefined3 v97; // stack - 0x10b | stack - 0x3cb
  undefined5 v98; // stack - 0x3c8 | x9
  undefined3 v99; // stack - 0x3c3 | x9
  long v100; // stack - 0x3b8 | x1
  undefined7 v101; // stack - 0x3af | stack - 0x3df
  char v102; // stack - 0x3a8 | stack - 0x3d8
  unsigned int v103; // stack - 0x3a7
  unsigned int v104; // stack - 0x333 | stack - 0x3a3
  int v105; // stack - 0x39f | stack - 0x3cf | w14 | w17 | w21
  undefined3 v106; // stack - 0x39b
  char v107 [16]; // q1 | ram 0x10993c150 | stack - 0x378 | stack - 0x380 | stack - 0x3c8 | stack - 0x428
  long v108; // stack - 0x370 | x0 | x8
  long v109; // stack - 0x368 | x1
  char (*v110)[16]; // q0 | stack - 0x238 | stack - 0x358 | x0 | x8
  unsigned long v111; // stack - 0x350 | x19 | x8
  undefined7 v112; // stack - 0x33f | stack - 0x3af | stack - 0x3df
  unsigned int v113; // stack - 0x334 | stack - 0xbd | w8
  char v114; // stack - 0x330
  int v115; // stack - 0x32f | stack - 0x39f | w16 | w2
  undefined3 v116; // stack - 0x20b | stack - 0x32b | stack - 0x3f3
  undefined5 v117; // stack - 0x208 | stack - 0x328 | stack - 0x3f0
  undefined3 v118; // stack - 0x203 | stack - 0x323
  unsigned long v119; // d0 | stack - 0x1e0 | stack - 0x300
  unsigned long v120; // q0 | stack - 0x1d8 | stack - 0x2f8 | stack - 0x340 | stack - 0x3e0 | x22
  unsigned long v121; // d1 | stack - 0x1d0 | stack - 0x2f0
  unsigned long v122; // q1 | stack - 0x1c8 | stack - 0x2e8
  unsigned long v123; // d0 | stack - 0x1c0 | stack - 0x2e0
  unsigned long v124; // q0 | stack - 0x1b8 | stack - 0x2d8
  unsigned long v125; // d1 | stack - 0x1b0 | stack - 0x2d0
  unsigned long v126; // q1 | stack - 0x1a8 | stack - 0x2c8
  unsigned long v127; // d0 | stack - 0x1a0 | stack - 0x2c0
  unsigned long v128; // q0 | stack - 0x198 | stack - 0x2b8
  unsigned long v129; // d1 | stack - 0x190 | stack - 0x2b0
  unsigned long v130; // q1 | stack - 0x188 | stack - 0x2a8
  unsigned long v131; // d0 | stack - 0x180 | stack - 0x2a0
  unsigned long v132; // q0 | stack - 0x178 | stack - 0x298
  unsigned long v133; // d1 | stack - 0x170 | stack - 0x290
  unsigned long v134; // q1 | stack - 0x168 | stack - 0x288
  unsigned long v135; // d0 | stack - 0x160 | stack - 0x280
  unsigned long v136; // q0 | stack - 0x158 | stack - 0x278
  unsigned long v137; // d1 | stack - 0x150 | stack - 0x270
  unsigned long v138; // q1 | stack - 0x148 | stack - 0x268
  unsigned long v139; // d0 | stack - 0x140 | stack - 0x260
  unsigned long v140; // q0 | stack - 0x138 | stack - 0x258
  unsigned long v141; // stack - 0x130 | stack - 0x250 | x8
  unsigned int v142; // stack - 0x23c | w8 | w9
  undefined5 v143; // stack - 0x230
  undefined3 v144; // stack - 0x10b | stack - 0x22b
  undefined3 v145; // stack - 0x223
  undefined5 v146; // stack - 0x220 | stack - 0x3c8 | x9
  undefined3 v147; // stack - 0x21b | stack - 0x3c3 | x9
  undefined5 v148; // stack - 0x218
  undefined3 v149; // stack - 0x213
  undefined3 v150; // stack - 0x20b
  undefined5 v151; // stack - 0x208
  undefined3 v152; // stack - 0x203
  unsigned int v153; // stack - 0x200
  int v154; // stack - 0x1fc | w10
  unsigned long v155; // stack - 0x1e8
  unsigned long v156; // q0 | stack - 0x1d8
  unsigned long v157; // d1 | stack - 0x1d0
  unsigned long v158; // d0 | stack - 0x1c0
  unsigned long v159; // q0 | stack - 0x1b8
  unsigned long v160; // d1 | stack - 0x1b0
  unsigned long v161; // q1 | stack - 0x1a8
  unsigned long v162; // d0 | stack - 0x1a0
  unsigned long v163; // q0 | stack - 0x198
  unsigned long v164; // d1 | stack - 0x190
  unsigned long v165; // q1 | stack - 0x188
  unsigned long v166; // d0 | stack - 0x180
  unsigned long v167; // q0 | stack - 0x178
  unsigned long v168; // d1 | stack - 0x170
  unsigned long v169; // q1 | stack - 0x168
  unsigned long v170; // d0 | stack - 0x160
  unsigned long v171; // q0 | stack - 0x158
  unsigned long v172; // d1 | stack - 0x150
  unsigned long v173; // q1 | stack - 0x148
  unsigned long v174; // d0 | stack - 0x140
  unsigned long v175; // q0 | stack - 0x138
  unsigned long v176; // stack - 0x130 | x8
  undefined7 v177; // stack - 0x11f | stack - 0x3df
  char v178; // stack - 0x118 | stack - 0x3d8
  unsigned int v179; // stack - 0x117 | stack - 0x3d7
  unsigned int v180; // stack - 0x113 | stack - 0x3d3
  int v181; // stack - 0x10f | stack - 0x3cf | w13
  undefined3 v182; // stack - 0x10b | stack - 0x22b | stack - 0x3cb
  long v183; // stack - 0x100 | stack - 0x3c0 | x10 | x8
  char (*v184)[16]; // q0 | stack - 0xe8 | x0 | x20 | x8
  char v185 [16]; // q0 | q1 | stack - 0x228 | stack - 0xe0 | x22 | x5 | x8
  long v186; // stack - 0xc8 | x1 | x28
  unsigned long v187; // q0 | stack - 0xb8 | x20
  long v188; // stack - 0xb0 | x27
  unsigned long v189; // stack - 0xa8
  char (*v190)[16]; // stack - 0x430 | stack - 0x438 | stack - 0x98 | x0 | x24 | x8 | x9
  char (*v191)[16]; // stack - 0x430 | stack - 0x448 | stack - 0x90 | stack - 0xa0 | x21 | x23 | x3 | x5 | x8
  
  v85 = 0;
  if (!a4) {
    a0[2] = 0;
    a0[3] = 0;
    a0[4] = 8;
    a0[5] = 0;
    a0[6] = 0;
    a0[7] = 0;
    *a0 = -1;
    return;
  }
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v19,a1,a2);
  if (v19 != -1) {
    *(unsigned long *)&a0[4] = CONCAT35(v144,v143);
    *(unsigned long *)&a0[6] = CONCAT35(v145,v37);
    *(unsigned long *)&a0[8] = CONCAT35(v147,v146);
    *(unsigned long *)&a0[10] = CONCAT35(v149,v148);
    *(unsigned long *)&a0[0xc] = CONCAT35(v150,v39);
    *(unsigned long *)&a0[0xe] = CONCAT35(v152,v151);
    *(unsigned long *)&a0[0x10] = CONCAT44(v154,v153);
    *a0 = v19;
    a0[1] = v142;
    *(char (**)[16])&a0[2] = v32;
    return;
  }
  v20 = v32;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v19,a1,a2);
  if (v19 == -1) {
    v56 = (long)a4 * 0x20;
    v86 = a3;
    if (v142 & 1) {
      v33 = 0;
      v110 = (char (*)[16])0x8;
      v111 = 0;
      v44 = (long *)(*dat_1099fcff8)();
      if (*(char *)&v44[2] != '\x01') { // branch-flip
        *(unsigned __int128 *)v75 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v109 = SUB168(*(unsigned __int128 *)v75,8);
        v108 = SUB168(*(unsigned __int128 *)v75,0);
        v44[1] = v109;
        *(char *)&v44[2] = 1;
      }
      else {
        v108 = *v44;
        v109 = v44[1];
      }
      *(unsigned long *)&v36[8] = dat_10993c140;
      *(unsigned long *)v36 = dat_10993c138;
      *(unsigned long *)&v107[8] = dat_10993c150;
      *(unsigned long *)v107 = (unsigned long)dat_10993c148;
      *v44 = v108 + 1;
      v85 = a1 + 0x88;
      v142 = (unsigned long)v85 >> 0x20;
      v19 = v85;
      v32 = (char (*)[16])0x10993e048;
      v144 = (undefined3)((unsigned long)&v20[1] >> 0x28);
      v143 = SUB85(&v20[1],0);
      v145 = 0;
      v37 = 0;
      v159 = 0;
      v150 = 0;
      v39 = 0;
      v149 = 0;
      v148 = 0;
      v30[0] = 0;
      v154 = 0;
      v153 = 0;
      v24 = 0;
      v155 = 0;
      v40 = 0;
      v157 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v44);
      v45 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v56,8);
      v67 = v56;
      v68 = a4;
      if (!v45) goto label_105eb3624;
      memcpy(v45,a3,v56);
      v190 = v45;
      v112 = (undefined7)((unsigned long)v21 >> 8);
      v23 = (unsigned char)v21;
      v22 = a4;
      v191 = a4;
      if (a4 != (char (*)[16])0x1) goto label_105eb312c;
      __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&v22);
      if (!v191) goto label_105eb3170;
      goto label_105eb1f58;
    }
    v44 = (long *)(*dat_1099fcff8)();
    if (*(char *)&v44[2] != '\x01') { // branch-flip
      *(unsigned __int128 *)v75 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v100 = SUB168(*(unsigned __int128 *)v75,8);
      v34 = SUB168(*(unsigned __int128 *)v75,0);
      v44[1] = v100;
      *(char *)&v44[2] = 1;
    }
    else {
      v34 = *v44;
      v100 = v44[1];
    }
    *v44 = v34 + 1;
    v84 = dat_10993c150;
    v47 = dat_10993c148;
    v73 = dat_10993c140;
    v57 = dat_10993c138;
    v92 = (undefined7)((unsigned long)dat_10993c138 >> 8);
    v25 = (unsigned char)dat_10993c138;
    v95._0_3_ = (undefined3)((unsigned long)dat_10993c140 >> 0x28);
    v94 = (unsigned int)((unsigned long)dat_10993c140 >> 8);
    v93 = (char)dat_10993c140;
    v97 = (undefined3)((unsigned long)dat_10993c148 >> 0x28);
    v96 = (unsigned long)dat_10993c148 >> 8;
    ((char *)&v95)[3] = SUB81(dat_10993c148,0);
    v99 = (undefined3)((unsigned long)dat_10993c150 >> 0x28);
    v98 = (undefined5)dat_10993c150;
    v68 = &a3[(long)a4 * 2];
    v88 = dat_10993c148;
    v45 = a3; // branch-flip
    if (((long *)v20[2])[1]) {
      do {
        v69 = v20;
        v32 = ((char (**)[16])*v45)[1];
        *(unsigned __int128 *)v75 = v45[1];
        v142 = (unsigned long)*(unsigned long *)*v45 >> 0x20;
        v19 = (int)*(unsigned long *)*v45;
        v145 = SUB163(*(unsigned __int128 *)v75,0xd);
        v37 = SUB165(*(unsigned __int128 *)v75,8);
        v144 = SUB163(*(unsigned __int128 *)v75,5);
        v143 = SUB165(*(unsigned __int128 *)v75,0);
        *(unsigned __int128 *)v75 = *(char (*)[16])((long)*v45 + 8);
        v31 = SUB164(*(unsigned __int128 *)v75,8);
        v112 = SUB167(*(unsigned __int128 *)v75,1);
        v23 = SUB161(*(unsigned __int128 *)v75,0);
        v55 = *(unsigned long *)((long)v45[1] + 5);
        v115 = (unsigned long)v55 >> 0x20;
        v114 = (char)((unsigned long)v55 >> 0x18);
        *(char *)&v113 = SUB161(*(unsigned __int128 *)v75,0xc);
        v113._1_3_ = (undefined3)v55;
        if (((long *)v20[2])[1]) {
          v67 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v20[3],&v32);
          v43 = *(long *)v69[1];
          v49 = ((unsigned long *)v69[1])[1];
          v51 = v67 >> 0x39;
          if (!(v23 & 1)) {
            v58 = 0;
            v67 &= v49;
            *(unsigned long *)v75 = *(unsigned long *)(v43 + v67);
            *(unsigned long *)&v75[8] = 0;
            v48 = CONCAT17(-((unsigned char)(*(unsigned long *)v75 >> 0x38) == v51),CONCAT16(-((unsigned char)(*(unsigned long *)v75 >> 0x30) == v51),CONCAT15(-((unsigned char)(*(unsigned long *)v75 >> 0x28) == v51),CONCAT14(-((unsigned char)(*(unsigned long *)v75 >> 0x20) == v51),CONCAT13(-((unsigned char)(*(unsigned long *)v75 >> 0x18) == v51),CONCAT12(-((unsigned char)(*(unsigned long *)v75 >> 0x10) == v51),CONCAT11(-((unsigned char)(*(unsigned long *)v75 >> 8) == v51),-((unsigned char)*(unsigned long *)v75 == v51)))))))) & 0x8080808080808080;
            while( true ) {
              if (v48) {
                v52 = (v48 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v48 >> 7 & 0xff00ff00ff00ff) << 8;
                v52 = (v52 & 0xffff0000ffff0000) >> 0x10 | (v52 & 0xffff0000ffff) << 0x10;
                v52 = v67 + ((unsigned long)LZCOUNT(v52 >> 0x20 | v52 << 0x20) >> 3) & v49;
                v71 = v43 + v52 * -0x20;
                if ((*(unsigned char *)(v71 + -0x20) != v23) || (!((CONCAT17((char)v31,v112) == *(long *)(v71 + -0x1f) && CONCAT17(v114,CONCAT43(v113,SUB43(v31,1))) == *(long *)(v71 + -0x17)) && v115 == *(int *)(v71 + -0xf)))) {
                  v48 = v48 - 1 & v48;
                  continue;
                }
label_105eb27b4:
                __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend13StoredDeltaIdNtNtBT_7history12DeltaBatchIdNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBT_(&v19,&v25,*(unsigned long *)(v43 + v52 * -0x20 + -8),CONCAT44(v142,v19),v45);
                goto label_105eb27d0;
              }
              if (NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v75,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v75,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v75,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v75,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v75,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v75,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v75,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v75,0) == '\xff')))))))),1) & 1) goto label_105eb27d0;
              v58 += 8;
              v67 = v67 + v58 & v49;
              *(unsigned long *)v75 = *(unsigned long *)(v43 + v67);
              *(unsigned long *)&v75[8] = 0;
              v48 = CONCAT17(-((unsigned char)(*(unsigned long *)v75 >> 0x38) == v51),CONCAT16(-((unsigned char)(*(unsigned long *)v75 >> 0x30) == v51),CONCAT15(-((unsigned char)(*(unsigned long *)v75 >> 0x28) == v51),CONCAT14(-((unsigned char)(*(unsigned long *)v75 >> 0x20) == v51),CONCAT13(-((unsigned char)(*(unsigned long *)v75 >> 0x18) == v51),CONCAT12(-((unsigned char)(*(unsigned long *)v75 >> 0x10) == v51),CONCAT11(-((unsigned char)(*(unsigned long *)v75 >> 8) == v51),-((unsigned char)*(unsigned long *)v75 == v51)))))))) & 0x8080808080808080;
            }
          }
          v58 = 0;
          while( true ) {
            v67 &= v49;
            v55 = *(unsigned long *)(v43 + v67);
            v62 = (unsigned long)v55 >> 8;
            v77 = (unsigned long)v55 >> 0x10;
            v78 = (unsigned long)v55 >> 0x18;
            v79 = (unsigned long)v55 >> 0x20;
            v80 = (unsigned long)v55 >> 0x28;
            v81 = (unsigned long)v55 >> 0x30;
            v82 = (unsigned long)v55 >> 0x38;
            for (v48 = CONCAT17(-(v82 == v51),CONCAT16(-(v81 == v51),CONCAT15(-(v80 == v51),CONCAT14(-(v79 == v51),CONCAT13(-(v78 == v51),CONCAT12(-(v77 == v51),CONCAT11(-(v62 == v51),-((unsigned char)v55 == v51)))))))) & 0x8080808080808080; v48; v48 = v48 - 1 & v48) {
              v52 = (v48 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v48 >> 7 & 0xff00ff00ff00ff) << 8;
              v52 = (v52 & 0xffff0000ffff0000) >> 0x10 | (v52 & 0xffff0000ffff) << 0x10;
              v52 = v67 + ((unsigned long)LZCOUNT(v52 >> 0x20 | v52 << 0x20) >> 3) & v49;
              v71 = v43 + v52 * -0x20;
              if ((*(unsigned char *)(v71 + -0x20) == v23) && (CONCAT17(v114,CONCAT43(v113,SUB43(v31,1))) == *(long *)(v71 + -0x17) && CONCAT17((char)v31,v112) == *(long *)(v71 + -0x1f))) goto label_105eb27b4;
            }
            if (NEON_umaxv(CONCAT17(-(v82 == 0xff),CONCAT16(-(v81 == 0xff),CONCAT15(-(v80 == 0xff),CONCAT14(-(v79 == 0xff),CONCAT13(-(v78 == 0xff),CONCAT12(-(v77 == 0xff),CONCAT11(-(v62 == 0xff),-((unsigned char)v55 == 0xff)))))))),1) & 1) break;
            v58 += 8;
            v67 += v58;
          }
        }
label_105eb27d0:
        v45 = &v45[2];
      } while (v45 != v68);
      v72 = (long *)CONCAT71(v92,v25);
      v43 = CONCAT35((undefined3)v95,CONCAT41(v94,v93));
      v146 = v98;
      v147 = v99;
    }
    else {
      if (0x60 <= v56 - 0x20) {
        v67 = (v56 - 0x20 >> 5) + 1;
        v45 = &a3[(v67 & 0xffffffffffffffc) * 2];
        v49 = v67 & 0xffffffffffffffc;
        do {
          v49 -= 4;
        } while (v49);
        if (v67 == (v67 & 0xffffffffffffffc)) {
          v146 = 0;
          v147 = 0;
          v43 = 0;
          v72 = &dat_1091dded0;
          goto label_105eb2950;
        }
      }
      v72 = &dat_1091dded0;
      do {
        v45 = &v45[2];
      } while (v45 != v68);
      v146 = 0;
      v147 = 0;
      v43 = 0;
    }
label_105eb2950:
    v58 = *v72;
    v32 = (char (*)[16])(CONCAT17(-(0 <= v58),CONCAT16(-('\0' <= (char)((unsigned long)v58 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v58 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v58 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v58 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v58 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v58 >> 8)),-('\0' <= (char)v58)))))))) & 0x8080808080808080);
    v142 = (unsigned long)v72 >> 0x20;
    v19 = (int)v72;
    v43 = (long)v72 + v43 + 1;
    v144 = (undefined3)((unsigned long)&v72[1] >> 0x28);
    v143 = SUB85(&v72[1],0);
    v145 = (undefined3)((unsigned long)v43 >> 0x28);
    v37 = (undefined5)v43;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend13StoredDeltaIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_NtNtB17_7history12DeltaBatchIdEEE9from_iterB17_(&v27,&v19);
    if (*(char *)&v44[2] != '\x01') { // branch-flip
      *(unsigned __int128 *)v75 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v109 = SUB168(*(unsigned __int128 *)v75,8);
      v108 = SUB168(*(unsigned __int128 *)v75,0);
      v44[1] = v109;
      *(char *)&v44[2] = 1;
    }
    else {
      v108 = *v44;
      v109 = v44[1];
    }
    *(unsigned long *)&v36[8] = v73;
    *(unsigned long *)v36 = v57;
    *v44 = v108 + 1;
    *(unsigned long *)&v107[8] = v84;
    *(unsigned long *)v107 = (unsigned long)v47;
    v67 = CONCAT35(v106,CONCAT41(v105,((char *)&v104)[3]));
    if (v67) {
      v43 = CONCAT35((undefined3)v104,CONCAT41(v103,v102));
      do {
        v49 = v67;
        if (0x31 <= v67)
          v49 = 0x31;
        __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend20padded_values_clauseNtB2_13StoredDeltaIdKj2_EB6_(&v19,v43,v49,__RNvYNCINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend39load_history_delta_headers_by_stored_idNtNtB9_19rusqlite_connection18RusqliteConnectionE0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTjRNtB7_18StoredDeltaBatchIdEE9call_onceBb_);
        v33 = CONCAT44(v142,v19);
        v110 = v32;
        v111 = CONCAT35(v144,v143);
        v58 = CONCAT35(v145,v37);
        v135 = v170;
        v136 = v171;
        v137 = v172;
        v138 = v173;
        v139 = v174;
        v140 = v175;
        v141 = v176;
        v127 = v162;
        v128 = v163;
        v129 = v164;
        v130 = v165;
        v131 = v166;
        v132 = v167;
        v133 = v168;
        v134 = v169;
        v119 = v24;
        v120 = v156;
        v121 = v157;
        v122 = v40;
        v123 = v158;
        v124 = v159;
        v125 = v160;
        v126 = v161;
        v112 = (undefined7)(CONCAT35(v147,v146) >> 8);
        v23 = (unsigned char)v146;
        v113 = (unsigned int)(CONCAT35(v149,v148) >> 0x20);
        v31 = (unsigned int)v148;
        v116 = v150;
        v115 = (int)((undefined5)v39 >> 8);
        v114 = (char)v39;
        v118 = v152;
        v117 = v151;
        *(unsigned int *)&v8[4] = v154;
        *(unsigned int *)v8 = v153;
        *(unsigned long *)&v8[8] = v30[0];
        v177 = (undefined7)((unsigned long)&v33 >> 8);
        v29 = (unsigned char)&v33;
        v180 &= 0xff000000;
        v179 = 0x105eccd;
        v178 = 0xcc;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v19,0x10935e8b5,&v29);
        v47 = v32;
        v57 = 0;
        v45 = (char (*)[16])(v58 + 1);
        v69 = v88;
        if (((unsigned long)v45 >> 0x3b) || (v70 = (char (*)[16])((long)v45 * 0x20), (char (*)[16])0x7ffffffffffffff8 < v70)) {
label_105eb2ed4:
          v88 = v69;
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v57,v88);
label_105eb2edc:
          v57 = 3;
label_105eb2ee8:
          v44 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(v57);
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&v28);
label_105eb2f10:
          v45 = v86;
          if (v26)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v184,(long)v26 << 3,8);
label_105eb3174:
          if (v22)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,(long)v22 << 5,8);
          if (!v44) {
            v47 = &v45[(long)a4 * 2];
            v67 = v56;
            while( true ) {
              *(unsigned __int128 *)v75 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader9candidate(&v19,v45);
              v68 = SUB168(*(unsigned __int128 *)v75,8);
              v60 = a0;
              if (SUB168(*(unsigned __int128 *)v75,0) & 1) {
label_105eb3510:
                *v60 = 10;
                *(char (**)[16])&v60[2] = v68;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v19);
                goto label_105eb3584;
              }
              if (v68) {
                __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7history9delta_runNtB4_21HistoryDeltaRunHeader11batch_bytes(&v23,&v68[1],v45);
                if (CONCAT71(v112,v23)) {
                  if (!*(long *)v68[2]) goto label_105eb35d8;
                  v73 = *(unsigned long *)(((long *)v68[1])[1] + 0x30);
                  v41 = ((unsigned long *)v68[2])[1];
                  v89 = (undefined5)*(unsigned long *)v68[3];
                  v57 = *(unsigned long *)((long)v68[3] + 5);
                  v91 = (undefined5)((unsigned long)v57 >> 0x18);
                  v90 = (undefined3)v57;
                  v92 = (undefined7)((unsigned long)v73 >> 8);
                  v11 = v92;
                  v25 = (unsigned char)v73;
                  v51 = v25;
                  *(unsigned __int128 *)v75 = *(char (*)[16])((long)v68[2] + 8);
                  v96 = SUB164(*(unsigned __int128 *)v75,9);
                  v95 = SUB164(*(unsigned __int128 *)v75,5);
                  v94 = SUB164(*(unsigned __int128 *)v75,1);
                  v93 = SUB161(*(unsigned __int128 *)v75,0);
                  v57 = *(unsigned long *)((long)v68[3] + 5);
                  v98 = (undefined5)((unsigned long)v57 >> 0x18);
                  v97 = (undefined3)v57;
                  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdbNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB13_(&v23,v36,&v25);
                  v18 = v118;
                  v17 = v117;
                  v16 = v116;
                  v2 = v115;
                  v14 = v114;
                  v15 = v112;
                  v62 = v23;
                  if ((v31 & 0xff) != 2) {
                    v69 = v20;
                    v10 = (char)v31;
                    v28._0_3_ = (undefined3)(v31 >> 8);
                    v28._0_7_ = CONCAT43(v113,(undefined3)v28);
                    v57 = *(unsigned long *)v8;
                    v68 = (char (*)[16])*(unsigned long *)&v8[8];
                    v115 = (int)((undefined5)v89 >> 8);
                    v114 = (char)v89;
                    v113 = (unsigned int)(v41 >> 0x20);
                    v31 = v41;
                    v117 = v91;
                    v116 = v90;
                    v23 = v51;
                    v112 = v11;
                    if (((long *)v20[2])[1]) {
                      v49 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v20[3],&v31);
                      v43 = 0;
                      v58 = *(long *)v69[1];
                      v60 = ((int **)v69[1])[1];
                      v51 = v49 >> 0x39;
                      v49 &= (unsigned long)v60;
                      v84 = *(unsigned long *)(v58 + v49);
                      v67 = CONCAT17(-((unsigned char)((unsigned long)v84 >> 0x38) == v51),CONCAT16(-((unsigned char)((unsigned long)v84 >> 0x30) == v51),CONCAT15(-((unsigned char)((unsigned long)v84 >> 0x28) == v51),CONCAT14(-((unsigned char)((unsigned long)v84 >> 0x20) == v51),CONCAT13(-((unsigned char)((unsigned long)v84 >> 0x18) == v51),CONCAT12(-((unsigned char)((unsigned long)v84 >> 0x10) == v51),CONCAT11(-((unsigned char)((unsigned long)v84 >> 8) == v51),-((unsigned char)v84 == v51))))))));
                      while( true ) {
                        v67 &= 0x8080808080808080;
                        if (v67) {
                          do {
                            v48 = (v67 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v67 >> 7 & 0xff00ff00ff00ff) << 8;
                            v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
                            v71 = v58 + (v49 + ((unsigned long)LZCOUNT(v48 >> 0x20 | v48 << 0x20) >> 3) & (unsigned long)v60) * -0x20;
                            if (__RNvXCs3fRkGY2FHAU_9hashbrownNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdINtB2_10EquivalentBq_E10equivalentBu_(&v41,v71 + -0x20) & 1) {
                              v112 = 0;
                              v23 = 1;
                              v113 = (unsigned int)((unsigned long)*(unsigned long *)v69[7] >> 0x20);
                              v31 = (unsigned int)*(unsigned long *)v69[7];
                              *(unsigned long *)&v8[8] = *(unsigned long *)(v71 + -8);
                              *(unsigned long *)v8 = 1;
                              v119 = 1;
                              v120 = v73;
                              __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v25,v85,0x1091fb5ee,0x8d,&v23,3,1);
                              if (CONCAT71(v92,v25) == -1) {
                                *a0 = 10;
                                *(unsigned long *)&a0[2] = CONCAT35((undefined3)v95,CONCAT41(v94,v93));
                                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v23,3);
                                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v19);
                                goto label_105eb3584;
                              }
                              v38 = (long *)CONCAT35(v99,v98);
                              v182 = v97;
                              v181 = v96;
                              v183 = v34;
                              v177 = v92;
                              v29 = v25;
                              v180 = v95;
                              v179 = v94;
                              v178 = v93;
                              v43 = CONCAT35(v97,CONCAT41(v96,((char *)&v95)[3]));
                              v58 = *v38;
                              *v38 = v58 + -1;
                              if (!(v58 + -1))
                                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v38);
                              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v29);
                              if (CONCAT71(v177,v29))
                                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v180,CONCAT41(v179,v178)),CONCAT71(v177,v29) * 0x28,8);
                              v42 = v43 != 0;
                              v67 = v42;
                              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v23,3);
                              v31._1_3_ = SUB83(v28,0);
                              v31 = CONCAT31(SUB43(v31,1),v10);
                              v113 = *(unsigned int *)((char *)&v28 + 3);
                              v8[0] = v42;
                              v23 = v62;
                              v112 = v15;
                              v114 = v14;
                              v115 = v2;
                              v116 = v16;
                              v117 = v17;
                              v118 = v18;
                              v51 = *(unsigned char *)(__RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdbEE14insert_no_growBT_(v57,v68,&v23) + -8);
                              v86 = v45;
                              v49 = v111;
                              goto label_105eb34e4;
                            }
                            v67 = v67 - 1 & v67;
                          } while (v67);
                        }
                        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v84 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v84 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v84 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v84 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v84 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v84 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v84 >> 8) == '\xff'),-((char)v84 == '\xff')))))))),1) & 1) break;
                        v43 += 8;
                        v49 = v49 + v43 & (unsigned long)v60;
                        v84 = *(unsigned long *)(v58 + v49);
                        v67 = CONCAT17(-((unsigned char)((unsigned long)v84 >> 0x38) == v51),CONCAT16(-((unsigned char)((unsigned long)v84 >> 0x30) == v51),CONCAT15(-((unsigned char)((unsigned long)v84 >> 0x28) == v51),CONCAT14(-((unsigned char)((unsigned long)v84 >> 0x20) == v51),CONCAT13(-((unsigned char)((unsigned long)v84 >> 0x18) == v51),CONCAT12(-((unsigned char)((unsigned long)v84 >> 0x10) == v51),CONCAT11(-((unsigned char)((unsigned long)v84 >> 8) == v51),-((unsigned char)v84 == v51))))))));
                      }
                    }
                    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993f880);
                    goto label_105eb3510;
                  }
                  v51 = *(unsigned char *)(CONCAT35(v116,CONCAT41(v115,v114)) + -8);
                  v49 = v111;
label_105eb34e4:
                  v111 = v49;
                  if (v51 & 1) {
                    if (v49 == v33)
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v33);
                    *(unsigned __int128 *)v75 = v45[1];
                    v110[v49 * 2] = *v45;
                    (&v110[v49 * 2])[1] = *(unsigned __int128 *)v75;
                    v111 = v49 + 1;
                    v67 = v49;
                  }
                }
              }
              v45 = &v45[2];
              if (v45 == v47) {
                *(unsigned long *)&v4[8] = (unsigned long)v110;
                *(unsigned long *)v4 = v33;
                *(char (*)[16])&a0[2] = *(unsigned __int128 *)v4;
                *(unsigned long *)&a0[6] = v111;
                *a0 = -1;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v19);
                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReNtNtCs3D23YHuNlAj_7deltadb3git9CommitOidEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(v36);
                goto label_105eb1e18;
              }
            }
          }
          *a0 = 10;
          *(long **)&a0[2] = v44;
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v37);
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v39);
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(v30);
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&v24);
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(&v40);
label_105eb3584:
          if (*(long *)&v36[8]) {
            v43 = *(long *)&v36[8] * 0x29 + 0x31;
            if (v43)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v36 + *(long *)&v36[8] * -0x28 + -0x28,v43,8);
          }
          if (!v33) goto label_105eb1e18;
          v43 = v33 << 5;
          v45 = v110;
          goto label_105eb320c;
        }
        v87 = (char (*)[16])CONCAT44(v142,v19);
        v73 = CONCAT35(v144,v143);
        if (v70) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
          v88 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v70,8);
          v57 = 8;
          v69 = v70;
          if (!v88) goto label_105eb2ed4;
        }
        else {
          v45 = NULL;
          v88 = (char (*)[16])0x8;
        }
        v191 = NULL;
        v22 = v45;
        v190 = v88;
        __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueE16extend_desugaredINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtB26_7flatten7FlatMapINtNtB26_9enumerate9EnumerateINtNtNtB2a_5slice4iter4IterNtNtBK_7backend13StoredDeltaIdEEINtNtNtB2a_5array4iter8IntoIterBG_Kj2_ENCINvB4e_20padded_values_clauseB4c_KB5h_E0EINtNtNtB28_7sources8repeat_n7RepeatNBG_EEEBM_(&v22,&v23);
        v45 = v191;
        v57 = *(unsigned long *)v20[7];
        if (v191 == v22)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v22);
        v69 = &v190[(long)v45 * 2];
        ((int *)v69)[0] = 1;
        ((int *)v69)[1] = 0;
        ((unsigned long *)*v69)[1] = v57;
        v191 = (char (*)[16])((long)*v45 + 1);
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v19,a1 + 0x88,v47,v73,v190,v191,1);
        v45 = v32;
        v58 = CONCAT44(v142,v19);
        if (v58 == -1) goto label_105eb3048;
        memcpy(&v7[5],&v144,3);
        memcpy(&v7,&v143,5);
        memcpy(&v7[8],&v37,5);
        memcpy(&v7[0xd],&v145,3);
        v38 = SUB168(*(unsigned __int128 *)v7,8);
        v182 = v144;
        v181 = (int)((undefined5)v143 >> 8);
        v183 = CONCAT35(v147,v146);
        v177 = (undefined7)((unsigned long)v58 >> 8);
        v29 = v19;
        v180._0_3_ = (undefined3)((unsigned long)v32 >> 0x28);
        v180 = CONCAT13((char)v143,(undefined3)v180);
        v179 = (unsigned int)((unsigned long)v32 >> 8);
        v178 = SUB81(v32,0);
        v48 = CONCAT35(v144,v143) * 0x28;
        v70 = (char (*)[16])((long)v32 + v48);
        v69 = v32; // branch-flip
        if (CONCAT35(v144,v143)) {
          v50 = v32;
          do {
            v50 = (char (*)[16])((long)v50[2] + 8);
            v48 -= 0x28;
            v71 = *(long *)*v69;
            v26 = ((char (**)[16])*v69)[1];
            v184 = *(char (**)[16])v69[1];
            *(unsigned __int128 *)v185 = *(char (*)[16])((long)v69[1] + 8);
            v69 = (char (*)[16])((long)v69[2] + 8);
            if (v71 == -1) goto label_105eb2d40;
            v142 = (unsigned long)v71 >> 0x20;
            v19 = v71;
            v144 = (undefined3)((unsigned long)v184 >> 0x28);
            v143 = SUB85(v184,0);
            v147 = SUB163(*(unsigned __int128 *)v185,0xd);
            v146 = SUB165(*(unsigned __int128 *)v185,8);
            v145 = SUB163(*(unsigned __int128 *)v185,5);
            v37 = SUB165(*(unsigned __int128 *)v185,0);
            v32 = v26;
            *(unsigned __int128 *)v75 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v19,0x1091de300,5);
            v63 = SUB168(*(unsigned __int128 *)v75,8);
            v71 = v63;
            if (SUB168(*(unsigned __int128 *)v75,0) & 1) {
label_105eb2f30:
              *a0 = 10;
              *(long *)&a0[2] = v71;
              v43 = *(long *)CONCAT35(v145,v37) + -1;
              *(long *)CONCAT35(v145,v37) = v43;
              if (!v43)
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v37);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v19);
              if (CONCAT44(v142,v19))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,CONCAT44(v142,v19) << 5,8);
              if (v70 != v69) {
                v48 /= 0x28;
                do {
                  v44 = *(long **)(int *)((long)v50[1] + 8);
                  v43 = *v44 + -1;
                  *v44 = v43;
                  if (!v43)
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb((int *)((long)v50[1] + 8));
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v50);
                  if (*(long *)*v50)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*v50)[1],*(long *)*v50 << 5,8);
                  v50 = (char (*)[16])((long)v50[2] + 8);
                  v48 -= 1;
                } while (v48);
              }
              if (v58)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v58 * 0x28,8);
              v43 = *v38;
              *v38 = v43 + -1;
              if (!(v43 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v38);
              goto label_105eb305c;
            }
            *(unsigned __int128 *)v75 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v19,"timestamprefs/heads/",9);
            v71 = SUB168(*(unsigned __int128 *)v75,8);
            if (SUB168(*(unsigned __int128 *)v75,0) & 1) goto label_105eb2f30;
            v35 = v63;
            v186 = v71;
            if (CONCAT35(v99,v98)) {
              v65 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredDeltaBatchIdEB1L_(&v34,&v35);
              v66 = 0;
              v46 = CONCAT71(v92,v25);
              v64 = CONCAT35((undefined3)v95,CONCAT41(v94,v93));
              v51 = v65 >> 0x39;
              v65 &= v64;
              *(unsigned long *)v76 = *(unsigned long *)(v46 + v65);
              *(unsigned long *)&v76[8] = 0;
              v52 = CONCAT17(-((unsigned char)(*(unsigned long *)v76 >> 0x38) == v51),CONCAT16(-((unsigned char)(*(unsigned long *)v76 >> 0x30) == v51),CONCAT15(-((unsigned char)(*(unsigned long *)v76 >> 0x28) == v51),CONCAT14(-((unsigned char)(*(unsigned long *)v76 >> 0x20) == v51),CONCAT13(-((unsigned char)(*(unsigned long *)v76 >> 0x18) == v51),CONCAT12(-((unsigned char)(*(unsigned long *)v76 >> 0x10) == v51),CONCAT11(-((unsigned char)(*(unsigned long *)v76 >> 8) == v51),-((unsigned char)*(unsigned long *)v76 == v51)))))))) & 0x8080808080808080;
label_105eb2c60:
              if (!v52) {
                if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v76,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v76,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v76,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v76,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v76,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v76,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v76,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v76,0) == '\xff')))))))),1) & 1)) {
                  v66 += 8;
                  v65 = v65 + v66 & v64;
                  *(unsigned long *)v76 = *(unsigned long *)(v46 + v65);
                  *(unsigned long *)&v76[8] = 0;
                  v52 = CONCAT17(-((unsigned char)(*(unsigned long *)v76 >> 0x38) == v51),CONCAT16(-((unsigned char)(*(unsigned long *)v76 >> 0x30) == v51),CONCAT15(-((unsigned char)(*(unsigned long *)v76 >> 0x28) == v51),CONCAT14(-((unsigned char)(*(unsigned long *)v76 >> 0x20) == v51),CONCAT13(-((unsigned char)(*(unsigned long *)v76 >> 0x18) == v51),CONCAT12(-((unsigned char)(*(unsigned long *)v76 >> 0x10) == v51),CONCAT11(-((unsigned char)(*(unsigned long *)v76 >> 8) == v51),-((unsigned char)*(unsigned long *)v76 == v51)))))))) & 0x8080808080808080;
                  goto label_105eb2c60;
                }
                goto label_105eb2cf4;
              }
              v3 = (v52 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v52 >> 7 & 0xff00ff00ff00ff) << 8;
              v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
              v54 = v46 + (v65 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v64) * -0x30;
              if (*(long *)(v54 + -0x30) != v63 || *(long *)(v54 + -0x28) != v71) {
                v52 = v52 - 1 & v52;
                goto label_105eb2c60;
              }
              v28 = *(long **)(v54 + -0x20);
              v187 = *(unsigned long *)(v54 + -0x18);
              v189 = SUB168(*(char (*)[16])(v54 + -0x10),8);
              v188 = SUB168(*(char (*)[16])(v54 + -0x10),0);
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v36,&v28);
            }
label_105eb2cf4:
            v71 = *(long *)CONCAT35(v145,v37) + -1;
            *(long *)CONCAT35(v145,v37) = v71;
            if (!v71)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v37);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v19);
            if (CONCAT44(v142,v19))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,CONCAT44(v142,v19) << 5,8);
          } while (v69 != v70);
        }
        else {
label_105eb2d40:
          if ((long)v70 - (long)v69) {
            v48 = (unsigned long)((long)v70 - (long)v69) / 0x28;
            do {
              v44 = *(long **)(int *)((long)v69[1] + 8);
              v71 = *v44 + -1;
              *v44 = v71;
              if (!v71)
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb((int *)((long)v69[1] + 8));
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v69);
              if (*(long *)*v69)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*v69)[1],*(long *)*v69 << 5,8);
              v69 = (char (*)[16])((long)v69[2] + 8);
              v48 -= 1;
            } while (v48);
          }
        }
        if (v58)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v58 * 0x28,8);
        v58 = *v38;
        *v38 = v58 + -1;
        if (!(v58 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v38);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v22);
        if (v22)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,(long)v22 << 5,8);
        if (v87)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v87,1);
        if (v33)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,v33,1);
        v43 += v49 * 0x10;
        v67 -= v49;
      } while (v67);
    }
    v142 = (unsigned long)a3 >> 0x20;
    v19 = (int)a3;
    v144 = (undefined3)((unsigned long)v36 >> 0x28);
    v143 = SUB85(v36,0);
    v32 = v68;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB29_6copied6CopiedINtNtNtB2d_5slice4iter4IterBU_EENCNvXsd_NtNtBY_7storage7backendINtB3Z_20SqliteStorageBackendNtNtB41_19rusqlite_connection18RusqliteConnectionENtB3Z_14StorageBackend47unpublished_history_replication_delta_batch_idss0_0EE9from_iterBY_(&a0[2],&v19);
    *a0 = -1;
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(v36);
    if (CONCAT71(v101,v27))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v104,CONCAT41(v103,v102)),CONCAT71(v101,v27) << 4,8);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredDeltaBatchIdNtNtBV_7history12DeltaBatchIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(&v25);
    goto label_105eb1e18;
  }
  *(unsigned long *)((long)a0 + 0x15) = CONCAT53(v37,v144);
  *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v146,v145);
  *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v148,v147);
  *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v39,v149);
  *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v151,v150);
  *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v154,CONCAT43(v153,v152));
  a0[0x11] = v154;
  *(unsigned long *)&v6[3] = (unsigned long)v32;
  memcpy(&v6,(char *)&v142 + 1,3);
  memcpy(&v6[0xb],&v143,5);
  *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v6;
  *a0 = v19;
  *(char *)&a0[1] = (char)v142;
  goto label_105eb1e18;
label_105eb35d8:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993f898);
label_105eb35e4:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v47,v87,0x10993c1e8);
label_105eb35f8:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
label_105eb3604:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x310);
label_105eb3610:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v45,v87,0x10993c200);
  a3 = v45;
label_105eb3624:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v67);
  v45 = a3;
label_105eb3630:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB6_SBT_20sort_unstable_by_keyTNtBV_7ActorIdINtNtB8_3cmp7ReverseyEENCINvMs_NtNtBX_7storage10delta_runsNtB2P_9RunReader8prefetchINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterNtNtBX_7history12DeltaBatchIdENCNvXsd_NtB2R_7backendINtB57_20SqliteStorageBackendNtNtB2R_19rusqlite_connection18RusqliteConnectionENtB57_14StorageBackend47unpublished_history_replication_delta_batch_ids0EE0E0EBX_(v45,v68,&v23);
label_105eb3148:
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&v22);
  if (v191) {
label_105eb1f58:
    v70 = v191;
    v69 = v190;
    v43 = (long)v191 * 0x20;
    v87 = v191;
    v45 = NULL;
    v60 = &((int *)v69[(long)v45 * 2])[2];
    v63 = v43 + (long)v45 * -0x20;
label_105eb2550:
    v68 = (char (*)[16])&v19;
    v47 = &v69[(long)v45 * 2];
    v49 = ((unsigned long *)*v47)[1];
    v101 = (undefined7)(v49 >> 8);
    v11 = v101;
    v27 = v49;
    v51 = v27;
    v103 = (unsigned int)((unsigned long)*(unsigned long *)v47[1] >> 8);
    v12 = v103;
    v102 = (char)*(unsigned long *)v47[1];
    v14 = v102;
    v57 = *(unsigned long *)((long)v47[1] + 5);
    v105 = (unsigned long)v57 >> 0x20;
    v104 = (unsigned int)v57;
    v13 = v104;
    v71 = CONCAT44(v104,v103);
    v67 = CONCAT17(v102,v101);
    v58 = 0;
    if (v49 & 1) { // branch-flip
      do {
        v57 = *(unsigned long *)&v60[2];
        v112 = (undefined7)((unsigned long)*(unsigned long *)v60 >> 8);
        v23 = (unsigned char)*(unsigned long *)v60;
        v114 = (char)((unsigned long)*(unsigned long *)((long)v60 + 0xd) >> 0x18);
        *(char *)&v113 = (char)((unsigned long)v57 >> 0x20);
        v113._1_3_ = (undefined3)*(unsigned long *)((long)v60 + 0xd);
        if (!v23) goto label_105eb263c;
        *(char *)&v31 = (char)v57;
        v31._1_3_ = (undefined3)((unsigned long)v57 >> 8);
        if (CONCAT17(v114,CONCAT43(v113,SUB43(v31,1))) != v71 || CONCAT17((char)v31,v112) != v67) goto label_105eb263c;
        v58 += 1;
        v60 = &v60[8];
        v63 -= 0x20;
      } while (v63);
    }
    else {
      do {
        v73 = *(unsigned long *)&v60[2];
        v112 = (undefined7)((unsigned long)*(unsigned long *)v60 >> 8);
        v23 = (unsigned char)*(unsigned long *)v60;
        v57 = *(unsigned long *)((long)v60 + 0xd);
        v115 = (unsigned long)v57 >> 0x20;
        v114 = (char)((unsigned long)v57 >> 0x18);
        *(char *)&v113 = (char)((unsigned long)v73 >> 0x20);
        v113._1_3_ = (undefined3)v57;
        if (v23) goto label_105eb263c;
        *(char *)&v31 = (char)v73;
        v31._1_3_ = (undefined3)((unsigned long)v73 >> 8);
        if ((CONCAT17((char)v31,v112) != CONCAT17(v102,v101) || CONCAT17(v114,CONCAT43(v113,SUB43(v31,1))) != CONCAT44(v104,v103)) || v115 != v105) goto label_105eb263c;
        v58 += 1;
        v60 = &v60[8];
        v63 -= 0x20;
      } while (v63);
    }
    v88 = v70;
    goto label_105eb2644;
  }
label_105eb3170:
  v44 = NULL;
  v45 = v86;
  goto label_105eb3174;
label_105eb263c:
  v88 = (char (*)[16])((long)*v45 + v58);
label_105eb2644:
  v44 = (long *)CONCAT35(v144,v143);
  v73 = *(unsigned long *)*v47;
  v112 = (undefined7)((unsigned long)v73 >> 8);
  v23 = (unsigned char)v73;
  v113 = (unsigned int)((unsigned long)((unsigned long *)*v47)[1] >> 0x20);
  v31 = (unsigned int)((unsigned long *)*v47)[1];
  v115 = (unsigned long)*(unsigned long *)v47[1] >> 8;
  v114 = (char)*(unsigned long *)v47[1];
  v57 = *(unsigned long *)((long)v47[1] + 5);
  v117 = (undefined5)((unsigned long)v57 >> 0x18);
  v116 = (undefined3)v57;
  *(unsigned __int128 *)v75 = *(char (*)[16])((long)*v47 + 8);
  v94 = SUB164(*(unsigned __int128 *)v75,9);
  v93 = SUB161(*(unsigned __int128 *)v75,8);
  v92 = SUB167(*(unsigned __int128 *)v75,1);
  v25 = SUB161(*(unsigned __int128 *)v75,0);
  v57 = *(unsigned long *)((long)v47[1] + 5);
  v96 = (unsigned long)v57 >> 0x20;
  v95 = (unsigned int)v57;
  if (v44[3]) {
    v48 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v44[4],&v31);
    v2 = v105;
    v58 = 0;
    v63 = *v44;
    v52 = v44[1];
    v62 = v48 >> 0x39;
    while( true ) {
      v48 &= v52;
      v57 = *(unsigned long *)(v63 + v48);
      v77 = (unsigned long)v57 >> 8;
      v78 = (unsigned long)v57 >> 0x10;
      v79 = (unsigned long)v57 >> 0x18;
      v80 = (unsigned long)v57 >> 0x20;
      v81 = (unsigned long)v57 >> 0x28;
      v82 = (unsigned long)v57 >> 0x30;
      v83 = (unsigned long)v57 >> 0x38;
      v64 = CONCAT17(-(v83 == v62),CONCAT16(-(v82 == v62),CONCAT15(-(v81 == v62),CONCAT14(-(v80 == v62),CONCAT13(-(v79 == v62),CONCAT12(-(v78 == v62),CONCAT11(-(v77 == v62),-((unsigned char)v57 == v62)))))))) & 0x8080808080808080;
      if (v64) {
        if (v25 & 1) { // branch-flip
          do {
            v65 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
            v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
            v65 = v48 + ((unsigned long)LZCOUNT(v65 >> 0x20 | v65 << 0x20) >> 3) & v52;
            v66 = v63 + v65 * -0x20;
            if ((*(unsigned char *)(v66 + -0x20) == v25) && (v46 = *(long *)(v66 + -0x1f), CONCAT44(v95,v94) == *(long *)(v66 + -0x17) && CONCAT17(v93,v92) == v46)) goto label_105eb205c;
            v64 = v64 - 1 & v64;
          } while (v64);
        }
        else {
          do {
            v65 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
            v65 = (v65 & 0xffff0000ffff0000) >> 0x10 | (v65 & 0xffff0000ffff) << 0x10;
            v65 = v48 + ((unsigned long)LZCOUNT(v65 >> 0x20 | v65 << 0x20) >> 3) & v52;
            v66 = v63 + v65 * -0x20;
            if ((*(unsigned char *)(v66 + -0x20) == v25) && (v46 = CONCAT17(v93,v92), (v46 == *(long *)(v66 + -0x1f) && CONCAT44(v95,v94) == *(long *)(v66 + -0x17)) && v96 == *(int *)(v66 + -0xf))) goto label_105eb205c;
            v64 = v64 - 1 & v64;
          } while (v64);
        }
      }
      if (NEON_umaxv(CONCAT17(-(v83 == 0xff),CONCAT16(-(v82 == 0xff),CONCAT15(-(v81 == 0xff),CONCAT14(-(v80 == 0xff),CONCAT13(-(v79 == 0xff),CONCAT12(-(v78 == 0xff),CONCAT11(-(v77 == 0xff),-((unsigned char)v57 == 0xff)))))))),1) & 1) break;
      v58 += 8;
      v48 += v58;
    }
  }
  if (v70 <= v45) goto label_105eb3610;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v19,&v27,0,v73);
label_105eb26cc:
  v45 = v88;
  if (v70 <= v88) goto label_105eb3170;
  goto label_105eb2588;
label_105eb205c:
  if (v45 < v88) {
    v57 = *(unsigned long *)(v63 + v65 * -0x20 + -8);
    do {
      v68 = (char (*)[16])&v19;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v46);
      v47 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8);
      if (!v47) goto label_105eb3604;
      v26 = (char (*)[16])0x62;
      v184 = v47;
      *(unsigned long *)&v9[8] = 0;
      *(unsigned long *)v9 = *(unsigned long *)&v185[8];
      *(unsigned __int128 *)v185 = *(unsigned __int128 *)v9 << 0x40;
      if (v88 <= v45) { // branch-flip
        v58 = 0x310;
        v46 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v58,8); // crossjump-dupe
      }
      else {
        v50 = NULL;
        v47 = v45;
        if (v45 <= v70)
          v47 = v70;
        do {
          while( true ) {
            if ((char (*)[16])0x62 <= v50) goto label_105eb2258;
            if (v45 == v47) goto label_105eb35e4;
            v48 = *(unsigned long *)v69[(long)v45 * 2];
            v25 = v51;
            v95 = v13;
            v94 = v12;
            v93 = v14;
            v92 = v11;
            v96 = v2;
            v99 = (undefined3)(v48 >> 0x28);
            v98 = (undefined5)v48;
            v46 = __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEyE5rangeB18_INtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusiveB18_EEB1d_(&v23,&v24,&v25);
            v58 = CONCAT35(v118,v117);
            v73 = *(unsigned long *)v185;
            if (CONCAT71(v112,v23)) break;
            if (v58) goto label_105eb215c;
label_105eb2220:
            if ((char (*)[16])*(unsigned long *)v185 == v26)
              v46 = __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecdE8grow_oneCslBJGJYIEZkg_4tiff(&v26);
            *(unsigned long *)((long)*v184 + v73 * 2 * 4) = v48;
            v50 = (char (*)[16])((long)(int *)v73 + 1);
            *(unsigned long *)v185 = (unsigned long)v50;
            v45 = (char (*)[16])((long)*v45 + 1);
            if (v45 == v88) goto label_105eb2250;
          }
          if (CONCAT71(v112,v23) != v58) { // branch-flip
            if (!v58) goto label_105eb3030;
          }
          else if (CONCAT35(v116,CONCAT41(v115,v114)) == *(unsigned long *)&v8[8]) goto label_105eb2220;
label_105eb215c:
          if (*(unsigned long *)&v8[8]) { // branch-flip
            v52 = *(unsigned long *)&v8[8];
            if (!v58) goto label_105eb3114;
          }
          else {
            v63 = v58;
            do {
              v58 = *(long *)(v63 + 0x160);
              if (!v58) goto label_105eb3114;
              v52 = *(unsigned short *)(v63 + 0x1c0);
              v63 = v58;
            } while (!v52);
          }
          v50 = (char (*)[16])(v58 + (v52 - 1) * 0x20);
          *(unsigned __int128 *)v75 = *v50;
          v179 = SUB164(*(unsigned __int128 *)v75,9);
          v178 = SUB161(*(unsigned __int128 *)v75,8);
          v177 = SUB167(*(unsigned __int128 *)v75,1);
          v29 = SUB161(*(unsigned __int128 *)v75,0);
          v84 = *(unsigned long *)&(*v50)[0xd];
          v181 = (unsigned long)v84 >> 0x20;
          v180 = v84;
          v93 = v14;
          v92 = v11;
          v96 = v2;
          v94 = v12;
          v95 = v13;
          if (v29 != v51) goto label_105eb2220;
          if (!(v49 & 1)) {
            if ((SUB168(*(unsigned __int128 *)v75,1) == CONCAT17(v14,v11) && CONCAT44(v180,v179) == v71) && v181 == v2) goto label_105eb2218;
            goto label_105eb2220;
          }
          if (CONCAT44(v180,v179) != v71 || SUB168(*(unsigned __int128 *)v75,1) != v67) goto label_105eb2220;
label_105eb2218:
          if (*(unsigned long *)(v58 + (v52 - 1) * 8 + 0x168) < v48) goto label_105eb2220;
          v45 = (char (*)[16])((long)*v45 + 1);
          v50 = (char (*)[16])*(unsigned long *)v185;
        } while (v45 != v88);
label_105eb2250:
        v45 = v88;
        if (v50) {
label_105eb2258:
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17predecessor_pages(&v23,CONCAT44(v142,v19),v32,*(unsigned long *)(CONCAT35(v144,v143) + 0x60),v57,v184,v50);
          v44 = (long *)CONCAT44(v113,v31);
          if (CONCAT71(v112,v23) == 1) goto label_105eb2f10;
          v187 = CONCAT35(v116,CONCAT41(v115,v114));
          memcpy(&v5[8],&v117,5);
          *(unsigned long *)v5 = v187;
          memcpy(&v5[0xd],&v118,3);
          v188 = SUB168(*(unsigned __int128 *)v5,8);
          v28 = v44;
          if (*(unsigned long *)v185) {
            v47 = (char (*)[16])((long)*v184 + *(unsigned long *)v185 * 2 * 4);
            v68 = v184;
            do {
              while( true ) {
                v50 = (char (*)[16])((long)*v68 + 8);
                v48 = *(unsigned long *)*v68;
                if ((long)v48 < 0) {
                  v57 = 2;
                  goto label_105eb2ee8;
                }
                __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapxINtNtBc_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEE5rangexINtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusivexEEB1v_(&v23,&v28,v48);
                v72 = (long *)CONCAT35(v118,v117);
                v68 = v50;
                if ((long *)CONCAT71(v112,v23)) break;
                if (v72) goto label_105eb2304;
label_105eb22ac:
                __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v19,&v27,0,v48);
                if (v50 == v47) goto label_105eb238c;
              }
              if ((long *)CONCAT71(v112,v23) != v72) { // branch-flip
                if (!v72) goto label_105eb3030;
              }
              else if (CONCAT35(v116,CONCAT41(v115,v114)) == *(unsigned long *)&v8[8]) goto label_105eb22ac;
label_105eb2304:
              if (*(unsigned long *)&v8[8]) { // branch-flip
                v52 = *(unsigned long *)&v8[8];
                if (!v72) goto label_105eb3114;
              }
              else {
                v59 = v72;
                do {
                  v72 = (long *)*v59;
                  if (!v72) goto label_105eb3114;
                  v52 = *(unsigned short *)&v59[0x2d];
                  v59 = v72;
                } while (!v52);
              }
              if (!&v72[v52]) goto label_105eb22ac;
              v58 = v72[v52];
              if (v58 <= -1) goto label_105eb2edc;
              if (!v72[v52 * 3 + 0xb]) goto label_105eb303c;
              v52 = *(unsigned long *)(v72[v52 * 3 + 10] + v72[v52 * 3 + 0xb] * 0x58 + -0x28);
              if (v52 <= v48)
                v52 = v48;
              __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v19,&v27,v58,v52);
            } while (v50 != v47);
          }
label_105eb238c:
          v42 = v44 != NULL;
          if ((v44) && (v188)) {
            v72 = NULL;
            v48 = v187;
            v58 = v188;
            do {
              v68 = (char (*)[16])&v19;
              if (!v42) goto label_105eb35f8;
              v59 = v44; // branch-flip
              if (v72) {
                v52 = v48;
                v59 = v72;
                v53 = v72;
                if (((unsigned short *)v72)[0xb5] <= v48) {
label_105eb2400:
                  do {
                    v53 = (long *)*v59;
                    if (!v53) goto label_105eb3120;
                    v44 = (long *)((long)v44 + 1);
                    v1 = (unsigned short *)&v59[0x2d];
                    v52 = *v1;
                    v59 = v53;
                  } while (((unsigned short *)v53)[0xb5] <= *v1);
                }
              }
              else {
                while (v48) {
                  v48 -= 1;
                  v59 = (long *)v59[0x2e];
                }
                v44 = NULL;
                v52 = 0;
                v53 = v59;
                if (!((short *)v59)[0xb5]) goto label_105eb2400;
              }
              if (v44) { // branch-flip
                v59 = &v53[v52 + 0x2f];
                do {
                  v72 = (long *)*v59;
                  v59 = &v72[0x2e];
                  v44 = (long *)((long)v44 + -1);
                } while (v44);
                v48 = 0;
                v63 = v53[v52 + 1];
              }
              else {
                v48 = v52 + 1;
                v63 = v53[v52 + 1];
                v72 = v53;
              }
              if (v63 < 0) goto label_105eb2edc;
              v31 = CONCAT31((undefined3)v103,v102);
              v112 = v101;
              v23 = v27;
              v115 = v105;
              v114 = (char)(v104 >> 0x18);
              v113 = CONCAT31((undefined3)v104,(char)((unsigned int)v103 >> 0x18));
              v118 = (undefined3)((unsigned long)v63 >> 0x28);
              v117 = (undefined5)v63;
              __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(&v25,&v53[v52 * 3 + 0xc]);
              __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEE6insertB1c_(&v29,v30,&v23,&v25);
              v63 = CONCAT71(v177,v29);
              if (v63 != -1) {
                v46 = CONCAT35((undefined3)v180,CONCAT41(v179,v178));
                v66 = CONCAT35(v182,CONCAT41(v181,((char *)&v180)[3]));
                if (v66) {
                  v74 = (unsigned long *)(v46 + 0x20);
                  do {
                    if (v74[-4])
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v74[-3],v74[-4] << 4,8);
                    v54 = v74[-1];
                    if (v54 != -1 && v54)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v74,v54 << 4,8);
                    v74 = &v74[0xb];
                    v66 -= 1;
                  } while (v66);
                }
                if (v63)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v63 * 0x58,8);
              }
              v44 = NULL;
              v42 = 1;
              v58 -= 1;
            } while (v58);
          }
          v46 = __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&v28);
        }
        if (v26) {
          v58 = (long)v26 << 3;
          v47 = v184;
          v46 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v58,8);
        }
      }
    } while (v45 < v88);
  }
  goto label_105eb26cc;
label_105eb3030:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993fd40);
label_105eb303c:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993c1d0);
  v45 = v61;
  goto label_105eb3048;
label_105eb3114:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099401b0);
label_105eb3120:
  v68 = (char (*)[16])&v19;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
label_105eb312c:
  if ((char (*)[16])0x15 <= v68) goto label_105eb3630;
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB8_SB1m_20sort_unstable_by_keyTNtB1o_7ActorIdINtNtBa_3cmp7ReverseyEENCINvMs_NtNtB1q_7storage10delta_runsNtB3k_9RunReader8prefetchINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterTNtNtB3m_7backend13StoredDeltaIdNtNtB1q_7history12DeltaBatchIdEENCNvMs2_B54_INtB54_20SqliteStorageBackendNtNtB3m_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas0_0EE0E0EB1q_(v45,v68,1,&v23);
  goto label_105eb3148;
label_105eb3048:
  *a0 = 10;
  *(char (**)[16])&a0[2] = v45;
label_105eb305c:
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v22);
  if (v22)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v190,(long)v22 << 5,8);
  if (v87)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v87,1);
  if (v33)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v110,v33,1);
  if ((*(unsigned long *)&v36[8]) && (v43 = *(unsigned long *)&v36[8] * 0x21 + 0x29, v43))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v36 + *(unsigned long *)&v36[8] * -0x20 + -0x20,v43,8);
  if (CONCAT71(v101,v27))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35((undefined3)v104,CONCAT41(v103,v102)),CONCAT71(v101,v27) << 4,8);
  v58 = CONCAT35((undefined3)v95,CONCAT41(v94,v93));
  if ((v58) && (v43 = v58 * 0x31 + 0x39, v43)) {
    v45 = (char (*)[16])(CONCAT71(v92,v25) + v58 * -0x30 + -0x30);
label_105eb320c:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v43,8);
  }
label_105eb1e18:
  v43 = *(long *)*v20;
  *(long *)*v20 = v43 + -1;
  LORelease();
  if (v43 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v20);
  return;
}
