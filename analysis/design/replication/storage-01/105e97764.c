// Generated c pseudocode; not original source.
// Address: 0x105e97764; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend33append_history_replication_outboxB9_(char (*a0)[16],char (*a1)[16],char (*a2)[16],char (*a3)[16],char (*a4)[16],long a5,long a6) // return-dupe x2, ite-dedupe
{
  unsigned int v1; // stack - 0x30f | stack - 0xef | w14 | w23
  char v2 [16]; // q0 | ram 0x1091dee50 | ram 0x1091dee55
  char v3 [16]; // q0 | stack - 0x333 | stack - 0x338 | stack - 0x340
  char v4 [16]; // q0 | stack - 0x313 | stack - 0x317 | stack - 0x318 | stack - 0x319 | stack - 0x31a | stack - 0x31b | stack - 0x31c | stack - 0x31d | stack - 0x31e | stack - 0x31f | stack - 0x320
  char v5 [16]; // q1 | stack - 0x30b | stack - 0x30f | stack - 0x310
  char v6 [16]; // q0 | stack - 0x298 | stack - 0x2d3 | stack - 0x2d7 | stack - 0x2db
  char v7 [16]; // q0 | stack - 0x2d3 | stack - 0x2d7 | stack - 0x2db | stack - 0x2df | stack - 0x2e0
  char v8 [16]; // q0 | stack - 0x21b | stack - 0x227 | stack - 0x228 | stack - 0x2d3 | stack - 0x2d7 | stack - 0x2db | stack - 0x2df | stack - 0x2e0
  char v9 [16]; // q1 | stack - 0x1a0 | stack - 0x263 | stack - 0x264 | stack - 0x265 | stack - 0x266 | stack - 0x267 | stack - 0x268
  char v10 [16]; // q0 | stack - 0x190 | stack - 0x258 | stack - 0x25b | stack - 0x25f | stack - 0x260
  char v11 [16]; // q0 | stack - 0x250 | stack - 0x258 | stack - 0x288 | x8
  char v12 [16]; // q0 | q1 | q3 | stack - 0x230 | stack - 0x23b | stack - 0x260 | stack - 0x270 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x300 | stack - 0x320 | x1:x0
  char v13 [16]; // q0 | stack - 0x22b | stack - 0x230
  char v14 [16]; // q0 | stack - 0x223 | stack - 0x227 | stack - 0x22b | stack - 0x230 | stack - 0x310
  char v15 [16]; // q1 | stack - 0x213 | stack - 0x218 | stack - 0x21b | stack - 0x220 | stack - 0x260 | stack - 0x2e0
  char v16 [16]; // q0 | stack - 0x20b | stack - 0x210 | stack - 0x213 | stack - 0x218 | stack - 0x22b | stack - 0x230 | stack - 0xb8 | stack - 0xc0 | x0 | x22 | x8
  char v17 [16]; // q0 | stack - 0x203 | stack - 0x208 | stack - 0x20b | stack - 0x210
  char v18 [16]; // q0 | q2 | stack - 0x203 | stack - 0x208 | stack - 0x20b | stack - 0x210
  char v19 [16]; // q0 | stack - 0x203 | stack - 0x208 | stack - 0x20b | stack - 0x210
  char v20 [16]; // q0 | stack - 0x203 | stack - 0x208 | stack - 0x20b | stack - 0x210
  char v21 [16]; // q0 | stack - 0x203 | stack - 0x208 | stack - 0x20b | stack - 0x210
  char v22 [16]; // d2 | q1 | q2 | stack - 0x1fc | stack - 0x200 | stack - 0x2c0
  undefined4 v23; // stack - 0x317
  unsigned int v24; // stack - 0xf3
  undefined5 v25; // stack - 0x220
  undefined3 v26; // stack - 0x21b
  undefined7 v27; // stack - 0xff
  undefined7 v28; // stack - 0x31f | stack - 0xff
  undefined4 v29; // stack - 0xf7
  undefined4 v30; // stack - 0xf7
  int v31; // stack - 0x200 | stack - 0x240 | w22 | w8 | w9
  char v32 [17]; // stack - 0x71
  char v33 [4]; // stack - 0x2f0 | w13
  char (*v34)[16]; // stack - 0x2a0 | stack - 0x2f0 | stack - 0x388 | stack - 0x390 | stack - 0x3a0 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x1 | x19 | x20 | x22 | x28 | x3 | x8 | x9
  unsigned char v35 [13]; // stack - 0x100 | stack - 0x318 | stack - 0x31f | stack - 0xf7 | stack - 0xf8 | stack - 0xff | w10
  unsigned long v36; // stack - 0x1e0
  unsigned char v37 [8]; // stack - 0x100 | stack - 0x31f | stack - 0x320 | stack - 0xf9 | stack - 0xfa | stack - 0xfb | stack - 0xfc | stack - 0xfd | stack - 0xfe | stack - 0xff | w10 | w11
  char (*v38)[16]; // stack - 0x2a0 | stack - 0x2d0 | x19 | x8
  unsigned char v39 [13]; // stack - 0x267 | stack - 0x268 | stack - 0x26f | stack - 0x270 | w9
  char (*v40)[16]; // q0 | stack - 0x1f8 | stack - 0x238 | stack - 0x2b0 | stack - 0x368 | stack - 0xf8 | x27 | x8 | x9
  unsigned char v41 [5]; // stack - 0x2e7 | stack - 0x2e8 | stack - 0xf4 | stack - 0xf5 | stack - 0xf6 | stack - 0xf7 | stack - 0xf8 | w9
  char v42 [16]; // q0 | stack - 0x21b | stack - 0x220 | stack - 0x2a0 | stack - 0x300 | x1:x0 | x8
  char (*v43)[16]; // stack - 0x358 | x8
  char (*v44)[16]; // d1 | q0 | q1 | stack - 0x118 | stack - 0x138 | stack - 0x218 | stack - 0x228 | stack - 0x238 | stack - 0x2a0 | stack - 0x2f0 | stack - 0x308 | stack - 0x318 | stack - 0x370 | stack - 0x3b8 | stack - 0xd0 | stack - 0xd8 | x1 | x10 | x19 | x20 | x21 | x26 | x27 | x28 | x8 | x9
  char (*v45)[16]; // stack - 0x120 | stack - 0x238 | x10 | x8
  unsigned int v46; // stack - 0x22b | stack - 0x2e0
  undefined5 v47; // stack - 0x210
  unsigned long v48; // q0 | stack - 0x1c8 | stack - 0xc8
  char (*v49)[16]; // d0 | d1 | stack - 0x2d0 | x0 | x8
  unsigned long v50; // stack - 0x98
  unsigned long *v51; // stack - 0x88 | x8
  unsigned long v52; // stack - 0x140
  bool v53; // cy | tmpcy | tmpzr | w8 | zr
  char (*v54)[16]; // d0 | q0 | stack - 0x230 | stack - 0x268 | stack - 0x2a0 | stack - 0x2f0 | stack - 0x348 | stack - 0x390 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x3c0 | stack - 0xd8 | x0 | x1 | x19 | x21 | x22 | x23 | x25 | x26 | x27 | x28 | x8 | x9
  unsigned long v55; // x0 | x10 | x11 | x13 | x14
  char (*v56)[16]; // stack - 0x348 | stack - 0x398 | x0 | x1 | x24 | x27 | x8 | x9
  unsigned long *v57; // stack - 0x230 | x0
  int *v58; // x0
  unsigned long v59; // x1
  unsigned long v60; // x1
  unsigned long v61; // x1
  unsigned long v62; // d1 | x1
  unsigned char *v63; // stack - 0x240 | x1 | x12 | x9
  unsigned char v64; // b0 | b2 | d0 | h0 | s0 | stack - 0x100 | w10 | w8
  int v65; // stack - 0x240 | w22 | w8
  char *v66; // stack - 0x2f0 | x8
  long *v67; // x0 | x10 | x27 | x8
  char (*v68)[16]; // stack - 0x2a0 | stack - 0x2c8 | x19 | x21 | x28 | x3 | x8 | x9
  unsigned char v69; // b0 | d0 | d1 | h0 | s0 | w10
  unsigned int v70; // stack - 0x368 | w10 | w8 | w9
  long *v71; // x10 | x8
  long v72; // stack - 0x2d8 | stack - 0x320 | stack - 0xb8 | tmp_ldxn | x0 | x10 | x19 | x2 | x8 | x9
  unsigned char v73; // b0 | d0 | h0 | s0 | s1 | s2 | w11
  long v74; // x0 | x1 | x10 | x11 | x20 | x24 | x8
  unsigned long v75; // x10 | x12 | x14
  unsigned long v76; // x13 | x15
  unsigned long v77; // x16
  long v78; // x14 | x16 | x17 | x8
  char (*v79)[16]; // stack - 0x198 | stack - 0x230 | stack - 0x31f | stack - 0x350 | stack - 0x398 | stack - 0x3b0 | stack - 0x3b8 | x19 | x2 | x21 | x22 | x23 | x24 | x25 | x28 | x8 | x9
  char (*v80)[16]; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x218 | stack - 0x238 | stack - 0x2a0 | stack - 0x308 | stack - 0x370 | stack - 0x3b8 | stack - 0xb0 | stack - 0xd0 | x0 | x1 | x10 | x19 | x20 | x21 | x26 | x28 | x5
  char (*v81)[16]; // stack - 0x348 | stack - 0x370 | stack - 0x398 | stack - 0x3c0 | stack - 0xd0 | x0 | x10 | x19 | x21 | x23 | x26 | x27 | x28 | x8
  char (*v82)[16]; // stack - 0x238 | stack - 0x240 | stack - 0xb0 | stack - 0xc0 | x20 | x5
  char (*v83)[16]; // stack - 0xd8 | x0 | x21
  char (*v84)[16]; // stack - 0x3b8 | stack - 0xd0 | x19 | x21 | x22 | x8
  char (*v85)[16]; // stack - 0x2a0 | stack - 0x2f0 | stack - 0x390 | stack - 0x3a0 | stack - 0xb0 | stack - 0xd8 | stack - 0xe0 | x1 | x19 | x20 | x22 | x28 | x5 | x8
  char (*v86)[16]; // stack - 0x398 | stack - 0x3b0 | x2 | x20 | x23 | x25 | x28 | x8
  unsigned long v87; // d0 | stack - 0x100 | stack - 0x220 | x13 | x20 | x24
  char (*v88)[16]; // stack - 0x31f | stack - 0x350 | stack - 0x3b0 | x23 | x25 | x28 | x8
  char (*v89)[16]; // q0 | stack - 0x1f8 | stack - 0x200 | stack - 0x220 | stack - 0x238 | stack - 0x240 | stack - 0xf8 | x11 | x27 | x9
  char (*v90)[16]; // stack - 0x2a0 | stack - 0x2f0 | stack - 0x390 | stack - 0x3a0 | stack - 0x3b0 | stack - 0x3c0 | stack - 0xd8 | x0 | x1 | x19 | x22 | x23 | x25 | x26 | x27 | x28 | x8
  char (*v91)[16]; // stack - 0x290 | stack - 0x2f0 | stack - 0x3a0 | x0 | x1 | x10 | x21 | x22 | x28
  unsigned char v92; // wzr
  undefined7 v93; // xzr
  unsigned long v94; // d0 | d1 | q0 | stack - 0x263 | stack - 0x2e8 | x0 | x1 | x9
  unsigned char v95; // h1 | s1 | s2
  unsigned char v96; // h1 | h2 | stack - 0x318 | stack - 0xf8
  unsigned char v97; // d1 | d2 | s1
  unsigned char v98; // d1 | d2 | s1
  unsigned char v99; // d1 | d2
  unsigned char v100; // d1 | d2
  unsigned char v101; // d1
  unsigned long v102; // q1
  unsigned long v103; // d2
  unsigned long v104; // q2
  char (*v105)[16]; // stack - 0x238 | stack - 0x3a8 | x10 | x8
  char (*v106)[16]; // stack - 0x398 | x1 | x2 | x23 | x8
  char (*v107)[16]; // stack - 0x238 | stack - 0x268 | stack - 0x390 | stack - 0xd8 | x28 | x8 | x9
  char (*v108)[16]; // q1 | stack - 0x1b8 | stack - 0x238 | stack - 0x388 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | x19 | x20 | x3 | x8 | x9
  long v109; // stack - 0x378 | x4 | x8
  char (*v110)[16]; // q1 | stack - 0x238 | stack - 0x370 | stack - 0xd0 | stack - 0xd8 | x10 | x19 | x21 | x26 | x8 | x9
  char (*v111)[16]; // stack - 0x238 | stack - 0x368 | stack - 0xf8 | x8 | x9
  char (*v112)[16]; // q0 | stack - 0x118 | stack - 0x218 | stack - 0x238 | stack - 0x317 | stack - 0x360 | x11 | x12 | x13 | x15 | x8 | x9
  char (*v113)[16]; // stack - 0x350 | x25 | x8 | x9
  char (*v114)[16]; // stack - 0x348 | x23 | x24 | x26 | x8 | x9
  unsigned long v115; // d0 | stack - 0x340
  undefined5 v116; // stack - 0x338
  undefined3 v117; // stack - 0x333
  undefined5 v118; // stack - 0x330
  unsigned char v119; // stack - 0x2e8 | stack - 0x318 | stack - 0xf8
  char v120; // stack - 0x2e7 | stack - 0x317 | stack - 0xf7
  undefined4 v121; // stack - 0x317
  char v122; // stack - 0x2e6 | stack - 0x316 | stack - 0xf6
  undefined3 v123; // stack - 0x316
  char v124; // stack - 0x2e5 | stack - 0x315 | stack - 0xf5
  unsigned short v125; // stack - 0x315
  char v126; // stack - 0x2e4 | stack - 0x314 | stack - 0xf4
  unsigned int v127; // stack - 0x2e3 | stack - 0x313 | stack - 0xf3
  unsigned int v128; // stack - 0x2df | stack - 0x30f | stack - 0xef | w14 | w23 | w4
  undefined3 v129; // stack - 0x2db | stack - 0x30b
  char (*v130)[16]; // q1 | ram 0x10993c150 | stack - 0x1d8 | stack - 0x308 | x19 | x8
  int v131; // stack - 0x2ec | w8
  unsigned int v132; // stack - 0x22b | stack - 0x2e3 | stack - 0xf3
  unsigned int v133; // stack - 0x227 | stack - 0x2df | stack - 0xef | w17
  unsigned int v134; // stack - 0x2db
  int v135; // stack - 0x2d7 | w1
  undefined3 v136; // stack - 0x21b | stack - 0x2d3
  char (*v137)[16]; // q0 | q1 | stack - 0x2c8 | x1 | x9
  char (*v138)[16]; // stack - 0x1f8 | stack - 0x2b0 | x8 | x9
  char (*v139)[16]; // stack - 0x298 | x27 | x9
  char (*v140)[16]; // stack - 0x290 | x10 | x22
  unsigned int v141; // stack - 0x260 | stack - 0x263
  unsigned int v142; // stack - 0x25f | w13
  undefined3 v143; // stack - 0x25b
  unsigned long v144; // stack - 0x258
  unsigned long v145; // stack - 0x250
  unsigned int v146; // stack - 0x1fc | stack - 0x23c | w8 | w9
  undefined5 v147; // stack - 0x230
  unsigned int v148; // stack - 0x227 | stack - 0x2df
  undefined3 v149; // stack - 0x223 | stack - 0x2db
  undefined5 v150; // stack - 0x220
  undefined3 v151; // stack - 0x21b | stack - 0x2d3
  undefined5 v152; // stack - 0x218
  undefined3 v153; // stack - 0x213
  undefined3 v154; // stack - 0x20b
  undefined5 v155; // stack - 0x208 | stack - 0x220
  undefined3 v156; // stack - 0x203 | stack - 0x21b
  int v157; // stack - 0x200 | stack - 0x240
  unsigned int v158; // stack - 0x1fc | stack - 0x23c | w10
  unsigned long v159; // d1 | stack - 0x1f0
  unsigned long v160; // q1 | stack - 0x1e8 | stack - 0xe8
  char (*v161)[16]; // q1 | stack - 0x1d8 | stack - 0x238 | stack - 0x370 | stack - 0xd0 | stack - 0xd8 | x10 | x19 | x21 | x26 | x8 | x9
  char (*v162)[16]; // d0 | stack - 0x1d0 | stack - 0x300 | stack - 0xd0 | x8
  char v163 [16]; // q0 | stack - 0x1c0 | stack - 0xc0
  char v164 [16]; // q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0xa8
  unsigned long v165; // stack - 0x180
  char (*v166)[16]; // stack - 0x178 | stack - 0x238 | stack - 0x3a8 | x10 | x8
  unsigned long v167; // stack - 0x160
  unsigned long v168; // stack - 0x158 | x8
  char (*v169)[16]; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x218 | stack - 0x238 | stack - 0x2a0 | stack - 0x308 | stack - 0x370 | stack - 0x3b8 | stack - 0xd0 | x1 | x10 | x19 | x21 | x26 | x28 | x8
  unsigned long v170; // d1 | stack - 0x130 | stack - 0x230
  unsigned long v171; // q1 | stack - 0x128 | stack - 0x228
  char (*v172)[16]; // q0 | stack - 0x118 | stack - 0x218 | stack - 0x238 | stack - 0x2a0 | stack - 0x308 | stack - 0x317 | stack - 0x360 | stack - 0x3b8 | x1 | x11 | x12 | x13 | x15 | x19 | x21 | x28 | x8 | x9
  unsigned long v173; // d1 | stack - 0x110 | stack - 0x210
  unsigned long v174; // q1 | stack - 0x108 | stack - 0x208
  unsigned int v175; // stack - 0xf0 | stack - 0xf3
  unsigned int v176; // stack - 0x30f | stack - 0xef | w0 | w14 | w23
  undefined3 v177; // stack - 0xeb
  unsigned long v178; // q1 | stack - 0xe8
  char (*v179)[16]; // q1 | stack - 0x238 | stack - 0x370 | stack - 0x390 | stack - 0xd0 | stack - 0xd8 | x0 | x10 | x19 | x21 | x26 | x28 | x8 | x9
  char (*v180)[16]; // d0 | stack - 0x388 | stack - 0xd0 | stack - 0xe0 | x1 | x19 | x20 | x21 | x3 | x8 | x9
  unsigned long v181; // q0 | stack - 0xc8
  char (*v182)[16]; // d0 | stack - 0x1b0 | stack - 0xb0 | x20 | x5 | x8
  unsigned long v183; // q0 | stack - 0x1a8 | stack - 0xa8
  unsigned long v184; // stack - 0x90
  void *v185; // stack - 0x80
  
  if (!a6 && !a4) {
    *(int *)*a0 = -1;
    return;
  }
  v43 = NULL;
  v113 = (char (*)[16])0x8;
  v114 = NULL;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v31);
  if (v31 != -1) {
    *(unsigned long *)((long)a0[1] + 5) = CONCAT44(v148,v46);
    *(unsigned long *)((long)a0[1] + 0xd) = CONCAT53(v150,v149);
    *(unsigned long *)((long)a0[2] + 5) = CONCAT53(v152,v151);
    *(unsigned long *)((long)a0[2] + 0xd) = CONCAT53(v47,v153);
    *(unsigned long *)((long)a0[3] + 5) = CONCAT53(v155,v154);
    *(unsigned long *)((long)a0[3] + 0xd) = CONCAT17((char)v158,CONCAT43(v157,v156));
    ((unsigned int *)a0[4])[1] = v158;
    *(unsigned long *)&v12[3] = (unsigned long)v44;
    memcpy(&v12,(char *)&v146 + 1,3);
    memcpy(&v12[0xb],&v147,5);
    *(char (*)[16])((long)*a0 + 5) = *(unsigned __int128 *)v12;
    *(int *)*a0 = v31;
    ((unsigned char *)*a0)[4] = v146;
    goto label_105e977fc;
  }
  v109 = a5;
  if (!(v146 & 1)) {
    __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend37history_delta_batch_planning_metadataB9_(&v31,a1,a2,a3,a4);
    v26 = v151;
    v25 = v150;
    if (v31 == -1) {
      v72 = CONCAT35((undefined3)v46,v147);
      v54 = *(char (**)[16])*v44;
      if (v72) { // branch-flip
        v82 = (char (*)[16])(v72 * 0xa1 + 0xa9);
        v65 = 8;
        v79 = &v44[v72 * -10 + -10];
      }
      else {
        v65 = 0;
        v79 = a3;
      }
      v87 = CONCAT17(-(0 <= (long)v54),CONCAT16(-('\0' <= (char)((unsigned long)v54 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v54 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v54 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v54 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v54 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v54 >> 8)),-('\0' <= (char)v54)))))))) & 0x8080808080808080;
      v67 = (long *)(*dat_1099fcff8)();
      if (*(char *)&v67[2] != '\x01') { // branch-flip
        *(unsigned __int128 *)v12 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v137 = SUB168(*(unsigned __int128 *)v12,8);
        v49 = SUB168(*(unsigned __int128 *)v12,0);
        v67[1] = (long)v137;
        *(char *)&v67[2] = 1;
      }
      else {
        v49 = (char (*)[16])*v67;
        v137 = (char (*)[16])v67[1];
      }
      *v67 = (long)&(*v49)[1];
      v132._0_3_ = SUB163(dat_10994f728,0xd);
      *(unsigned int *)&v41[1] = SUB164(dat_10994f728,9);
      v41[0] = SUB161(dat_10994f728,8);
      v131 = SUB164(dat_10994f728,4);
      *(unsigned int *)v33 = SUB164(dat_10994f728,0);
      v136 = SUB163(dat_10994f738,0xd);
      v135 = SUB164(dat_10994f738,9);
      v134 = SUB164(dat_10994f738,5);
      v133 = SUB164(dat_10994f738,1);
      ((char *)&v132)[3] = SUB161(dat_10994f738,0);
      if (CONCAT35(v151,v150))
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtBS_32HistoryDeltaBatchStorageMetadataEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1C_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(v33,CONCAT35(v151,v150),&v49,1);
      v146 = 0;
      v46._0_3_ = (undefined3)((unsigned long)v79 >> 0x28);
      v147 = SUB85(v79,0);
      v149 = (undefined3)((unsigned long)v44 >> 0x28);
      v148 = (unsigned long)v44 >> 8;
      ((char *)&v46)[3] = SUB81(v44,0);
      v151 = (undefined3)(v87 >> 0x28);
      v150 = (undefined5)v87;
      v153 = (undefined3)((unsigned long)&(*v44)[8] >> 0x28);
      v152 = SUB85(&(*v44)[8],0);
      v154 = (undefined3)((unsigned long)&(*v44)[v72 + 1] >> 0x28);
      v47 = SUB85(&(*v44)[v72 + 1],0);
      v156 = v26;
      v155 = v25;
      v31 = v65;
      v44 = v82;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map8IntoIterNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtB1V_33HistoryDeltaBatchPlanningMetadataENCNvXsd_NtNtB1X_7storage7backendINtB3t_20SqliteStorageBackendNtNtB3v_19rusqlite_connection18RusqliteConnectionENtB3t_14StorageBackend36history_delta_batch_storage_metadata0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB68_8for_each4callTB1T_NtB1V_32HistoryDeltaBatchStorageMetadataENCINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB85_7HashMapB1T_B7g_NtNtNtB16_4hash6random11RandomStateEINtNtB6c_7collect6ExtendB7b_E6extendBN_E0E0EB1X_(&v31,v33);
      v72 = CONCAT44(v131,*(unsigned int *)v33);
      v87 = CONCAT35(SUB43(v132,0),CONCAT41(*(unsigned int *)&v41[1],v41[0]));
      *(unsigned long *)&v42[8] = (unsigned long)v137;
      *(unsigned long *)v42 = (unsigned long)v49;
      v139 = (void *)v137;
      v38 = v49;
      v130 = (char (*)[16])CONCAT35(v136,CONCAT41(v135,((char *)&v134)[3]));
      v37._1_7_ = SUB87((unsigned long)v72 >> 8,0);
      v37[0] = SUB41(*(unsigned int *)v33,0);
      v129 = (undefined3)v134;
      v128 = v133;
      v127 = v132;
      v120 = v41[1];
      v122 = v41[2];
      v124 = v41[3];
      v126 = v41[4];
      v119 = v41[0];
      v54 = a1;
      if (a4) {
        if (v130) {
          v106 = a3;
label_105e98284:
          *(unsigned __int128 *)v12 = *v106;
          *(unsigned __int128 *)v15 = v106[1];
          v132._0_3_ = SUB163(*(unsigned __int128 *)v12,0xd);
          *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v12,9);
          v41[0] = SUB161(*(unsigned __int128 *)v12,8);
          v131 = SUB164(*(unsigned __int128 *)v12,4);
          *(unsigned int *)v33 = SUB164(*(unsigned __int128 *)v12,0);
          v136 = SUB163(*(unsigned __int128 *)v15,0xd);
          v135 = SUB164(*(unsigned __int128 *)v15,9);
          v134 = SUB164(*(unsigned __int128 *)v15,5);
          v133 = SUB164(*(unsigned __int128 *)v15,1);
          ((char *)&v132)[3] = SUB161(*(unsigned __int128 *)v15,0);
          v55 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEB1J_(v42,v106);
          v54 = v114;
          v64 = v55 >> 0x39;
          if (v41[0] & 1) { // branch-flip
            v74 = 0;
            while( true ) {
              v55 &= v87;
              v94 = *(unsigned long *)(v72 + v55);
              v96 = (unsigned long)v94 >> 8;
              v73 = (unsigned long)v94 >> 0x10;
              v95 = (unsigned long)v94 >> 0x18;
              v97 = (unsigned long)v94 >> 0x20;
              v98 = (unsigned long)v94 >> 0x28;
              v99 = (unsigned long)v94 >> 0x30;
              v100 = (unsigned long)v94 >> 0x38;
              for (v75 = CONCAT17(-(v100 == v64),CONCAT16(-(v99 == v64),CONCAT15(-(v98 == v64),CONCAT14(-(v97 == v64),CONCAT13(-(v95 == v64),CONCAT12(-(v73 == v64),CONCAT11(-(v96 == v64),-((unsigned char)v94 == v64)))))))) & 0x8080808080808080; v75; v75 = v75 - 1 & v75) {
                v76 = (v75 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v75 >> 7 & 0xff00ff00ff00ff) << 8;
                v76 = (v76 & 0xffff0000ffff0000) >> 0x10 | (v76 & 0xffff0000ffff) << 0x10;
                v76 = v55 + ((unsigned long)LZCOUNT(v76 >> 0x20 | v76 << 0x20) >> 3) & v87;
                v78 = v72 + v76 * -0x30;
                if (((CONCAT44(v131,*(unsigned int *)v33) == *(long *)(v78 + -0x30)) && (*(unsigned char *)(v78 + -0x28) == v41[0])) && (CONCAT44(v134,v133) == *(long *)(v78 + -0x1f) && CONCAT44(v132,*(unsigned int *)&v41[1]) == *(long *)(v78 + -0x27))) goto label_105e98400;
              }
              if (NEON_umaxv(CONCAT17(-(v100 == 0xff),CONCAT16(-(v99 == 0xff),CONCAT15(-(v98 == 0xff),CONCAT14(-(v97 == 0xff),CONCAT13(-(v95 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v96 == 0xff),-((unsigned char)v94 == 0xff)))))))),1) & 1) break;
              v74 += 8;
              v55 += v74;
            }
          }
          else {
            v74 = 0;
            while( true ) {
              v55 &= v87;
              v94 = *(unsigned long *)(v72 + v55);
              v96 = (unsigned long)v94 >> 8;
              v73 = (unsigned long)v94 >> 0x10;
              v95 = (unsigned long)v94 >> 0x18;
              v97 = (unsigned long)v94 >> 0x20;
              v98 = (unsigned long)v94 >> 0x28;
              v99 = (unsigned long)v94 >> 0x30;
              v100 = (unsigned long)v94 >> 0x38;
              for (v75 = CONCAT17(-(v100 == v64),CONCAT16(-(v99 == v64),CONCAT15(-(v98 == v64),CONCAT14(-(v97 == v64),CONCAT13(-(v95 == v64),CONCAT12(-(v73 == v64),CONCAT11(-(v96 == v64),-((unsigned char)v94 == v64)))))))) & 0x8080808080808080; v75; v75 = v75 - 1 & v75) {
                v76 = (v75 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v75 >> 7 & 0xff00ff00ff00ff) << 8;
                v76 = (v76 & 0xffff0000ffff0000) >> 0x10 | (v76 & 0xffff0000ffff) << 0x10;
                v76 = v55 + ((unsigned long)LZCOUNT(v76 >> 0x20 | v76 << 0x20) >> 3) & v87;
                v78 = v72 + v76 * -0x30;
                if (((CONCAT44(v131,*(unsigned int *)v33) == *(long *)(v78 + -0x30)) && (*(unsigned char *)(v78 + -0x28) == v41[0])) && ((CONCAT44(v132,*(unsigned int *)&v41[1]) == *(long *)(v78 + -0x27) && CONCAT44(v134,v133) == *(long *)(v78 + -0x1f)) && v135 == *(int *)(v78 + -0x17))) goto label_105e98400;
              }
              if (NEON_umaxv(CONCAT17(-(v100 == 0xff),CONCAT16(-(v99 == 0xff),CONCAT15(-(v98 == 0xff),CONCAT14(-(v97 == 0xff),CONCAT13(-(v95 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v96 == 0xff),-((unsigned char)v94 == 0xff)))))))),1) & 1) break;
              v74 += 8;
              v55 += v74;
            }
          }
          goto label_105e9850c;
        }
        *(unsigned __int128 *)v12 = *a3;
        *(unsigned __int128 *)v15 = a3[1];
        v132._0_3_ = SUB163(*(unsigned __int128 *)v12,0xd);
        *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v12,9);
        v41[0] = SUB161(*(unsigned __int128 *)v12,8);
        v131 = SUB164(*(unsigned __int128 *)v12,4);
        *(unsigned int *)v33 = SUB164(*(unsigned __int128 *)v12,0);
        v136 = SUB163(*(unsigned __int128 *)v15,0xd);
        v135 = SUB164(*(unsigned __int128 *)v15,9);
        v134 = SUB164(*(unsigned __int128 *)v15,5);
        v133 = SUB164(*(unsigned __int128 *)v15,1);
        ((char *)&v132)[3] = SUB161(*(unsigned __int128 *)v15,0);
label_105e9850c:
        v39._1_7_ = SUB87((unsigned long)v33 >> 8,0);
        v39[0] = (unsigned char)v33;
        v141 &= 0xff000000;
        v39[9] = 0x69;
        v39[10] = 0xe6;
        v39[0xb] = 5;
        v39[0xc] = 1;
        v39[8] = 0x5c;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v44,0x109359543,v39);
        memcpy(&v15[5],&v151,3);
        memcpy(&v15,&v150,5);
        memcpy(&v15[8],&v152,5);
        memcpy(&v15[0xd],&v153,3);
        *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
        ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
        a0[2] = *(unsigned __int128 *)v15;
        memcpy(&v18[5],&v154,3);
        memcpy(&v18,&v47,5);
        memcpy(&v18[8],&v155,5);
        memcpy(&v18[0xd],&v156,3);
        a0[3] = *(unsigned __int128 *)v18;
        *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
        *(int *)*a0 = 8;
        ((unsigned int *)*a0)[1] = v146;
        ((char (**)[16])*a0)[1] = v44;
        if ((v87) && (v74 = v87 * 0x31 + 0x39, v74))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72 + v87 * -0x30 + -0x30,v74,8);
        goto label_105e977fc;
      }
label_105e98424:
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend18StoredDeltaBatchIdNtNtBV_7history12DeltaBatchIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(v37);
      v94 = v59;
      goto label_105e98430;
    }
    memcpy(&v16[5],&v153,3);
    memcpy(&v16,&v152,5);
    memcpy(&v16[8],&v47,5);
    memcpy(&v16[0xd],&v154,3);
    ((char (**)[16])a0[3])[1] = (char (*)[16])CONCAT35(v156,v155);
    *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
    ((char (**)[16])*a0)[1] = v44;
    *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
    ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
    *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
    *(char (*)[16])((long)a0[2] + 8) = *(unsigned __int128 *)v16;
    *(int *)*a0 = v31;
    ((unsigned int *)*a0)[1] = v146;
    goto label_105e977fc;
  }
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v31,a1,a2);
  v66 = (char *)CONCAT44(v131,*(unsigned int *)v33);
  if (v31 != -1) {
    *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
    ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
    *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
    ((char (**)[16])a0[2])[1] = (char (*)[16])CONCAT35(v153,v152);
    memcpy(&v17[5],&v154,3);
    memcpy(&v17,&v47,5);
    memcpy(&v17[8],&v155,5);
    memcpy(&v17[0xd],&v156,3);
    a0[3] = *(unsigned __int128 *)v17;
    *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
    *(int *)*a0 = v31;
    ((unsigned int *)*a0)[1] = v146;
    ((char (**)[16])*a0)[1] = v44;
    goto label_105e977fc;
  }
  v45 = v44;
  v54 = &v44[1];
  v63 = &a1[8][8];
  v146 = (unsigned long)v63 >> 0x20;
  v31 = (int)v63;
  v44 = (char (*)[16])0x10993e048;
  v46._0_3_ = (undefined3)((unsigned long)v54 >> 0x28);
  v147 = SUB85(v54,0);
  v149 = 0;
  v148 = 0;
  v46 = (unsigned int)(undefined3)v46;
  *(unsigned long *)&v163[8] = 0;
  v153 = 0;
  v152 = 0;
  v154 = 0;
  v47 = 0;
  v158 = 0;
  v157 = 0;
  v40 = NULL;
  v160 = 0;
  v36 = 0;
  v79 = (char (*)[16])((long)a4 << 5);
  v162 = NULL;
  v48 = 0;
  if (a4) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v54 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v79,8);
    if (v54) { // branch-flip
      memcpy(v54,a3,(unsigned long)v79);
      v63 = (unsigned char *)CONCAT44(v146,v31);
      v179 = v54;
      v66 = v32;
      v131 = (unsigned long)v66 >> 0x20;
      *(unsigned int *)v33 = SUB84(v66,0);
      v34 = a4;
      v180 = a4;
      if (a4 == (char (*)[16])0x1) goto label_105e979e4;
      v83 = v54;
      if ((char (*)[16])0x15 <= a4) goto label_105e9921c;
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB8_SB1m_20sort_unstable_by_keyTNtB1o_7ActorIdINtNtBa_3cmp7ReverseyEENCINvMs_NtNtB1q_7storage10delta_runsNtB3k_9RunReader8prefetchINtNtNtNtBa_4iter8adapters3map3MapINtNtB8_4iter4IterTNtNtB3m_7backend13StoredDeltaIdNtNtB1q_7history12DeltaBatchIdEENCNvMs2_B54_INtB54_20SqliteStorageBackendNtNtB3m_19rusqlite_connection18RusqliteConnectionE53prepared_history_replication_delta_batch_ids_metadatas0_0EE0E0EB1q_(v54,a4,1,v33);
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v79);
      v66 = (char *)CONCAT44(v131,*(unsigned int *)v33);
label_105e9921c:
      v131 = (unsigned long)v66 >> 0x20;
      *(unsigned int *)v33 = SUB84(v66,0);
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNCINvMB6_SBT_20sort_unstable_by_keyTNtBV_7ActorIdINtNtB8_3cmp7ReverseyEENCINvMs_NtNtBX_7storage10delta_runsNtB2P_9RunReader8prefetchINtNtNtNtB8_4iter8adapters3map3MapINtNtB6_4iter4IterNtNtBX_7history12DeltaBatchIdENCNvXsd_NtB2R_7backendINtB57_20SqliteStorageBackendNtNtB2R_19rusqlite_connection18RusqliteConnectionENtB57_14StorageBackend33append_history_replication_outbox0EE0E0EBX_(v83,a4,v33);
    }
    v66 = (char *)CONCAT44(v131,*(unsigned int *)v33);
    v63 = (unsigned char *)CONCAT44(v146,v31);
  }
  else {
    v34 = NULL;
    v179 = (char (*)[16])0x8;
    v180 = NULL;
  }
label_105e979e4:
  v131 = (unsigned long)v66 >> 0x20;
  *(unsigned int *)v33 = SUB84(v66,0);
  v146 = (unsigned long)v63 >> 0x20;
  v31 = (int)v63;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdE8dedup_byNCNvMs4_B5_Bv_5dedup0EBJ_(&v34);
  if (v180) {
    v81 = NULL;
    v72 = 0;
    v74 = (long)v180 * 0x20 + (long)v81 * -0x20;
    v63 = &(*v54)[8];
label_105e97fd0:
    v84 = v180;
    v90 = v179;
    v89 = (char (*)[16])v33;
    v56 = (char (*)[16])v35;
    v107 = v179;
    v54 = &v179[(long)v81 * 2];
    v87 = *(unsigned long *)&(*v54)[8];
    v35._1_7_ = SUB87(v87 >> 8,0);
    v28 = v35._1_7_;
    v35[0] = (unsigned char)v87;
    v64 = v35[0];
    *(unsigned int *)&v35[9] = SUB84((unsigned long)*(unsigned long *)v54[1] >> 8,0);
    v30 = *(unsigned int *)&v35[9];
    v35[8] = (unsigned char)*(unsigned long *)v54[1];
    v96 = v35[8];
    v176 = (unsigned long)*(unsigned long *)&v54[1][5] >> 0x20;
    v175 = (unsigned int)*(unsigned long *)&v54[1][5];
    v24 = v175;
    v112 = (char (*)[16])CONCAT44(v175,*(unsigned int *)&v35[9]);
    v88 = (char (*)[16])CONCAT17(v35[8],v35._1_7_);
    v70 = (unsigned int)v35[0];
    v111 = (char (*)[16])CONCAT44(((unsigned int *)&v111)[1],v70);
    if (v87 & 1) { // branch-flip
      do {
        *(unsigned int *)&v41[1] = SUB84((unsigned long)*(unsigned long *)&v63[8] >> 8,0);
        v41[0] = (unsigned char)*(unsigned long *)&v63[8];
        v132 = (unsigned int)*(unsigned long *)&v63[0xd];
        v33[0] = (char)*(unsigned long *)v63;
        if ((!v33[0]) || ((char (*)[16])CONCAT44(v132,*(unsigned int *)&v41[1]) != v112 || (char (*)[16])CONCAT17(v41[0],(undefined7)((unsigned long)*(unsigned long *)v63 >> 8)) != v88)) goto label_105e980c8;
        v72 += 1;
        v63 = &v63[0x20];
        v74 -= 0x20;
      } while (v74);
    }
    else {
      do {
        *(unsigned int *)&v41[1] = SUB84((unsigned long)*(unsigned long *)&v63[8] >> 8,0);
        v41[0] = (unsigned char)*(unsigned long *)&v63[8];
        v133 = (unsigned long)*(unsigned long *)&v63[0xd] >> 0x20;
        v132 = (unsigned int)*(unsigned long *)&v63[0xd];
        v33[0] = (char)*(unsigned long *)v63;
        if ((v33[0]) || ((CONCAT17(v41[0],(undefined7)((unsigned long)*(unsigned long *)v63 >> 8)) != CONCAT17(v35[8],v35._1_7_) || CONCAT44(v132,*(unsigned int *)&v41[1]) != CONCAT44(v175,*(unsigned int *)&v35[9])) || v133 != v176)) goto label_105e980c8;
        v72 += 1;
        v63 = &v63[0x20];
        v74 -= 0x20;
      } while (v74);
    }
    v110 = v180;
    goto label_105e980d0;
  }
label_105e984f4:
  v80 = NULL;
label_105e9863c:
  v89 = (char (*)[16])v33;
  if (v34)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v179,(long)v34 << 5,8);
  if (!v80) {
    *(unsigned __int128 *)v42 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
    v127._0_3_ = SUB163(dat_10993c138,0xd);
    v121 = SUB164(dat_10993c138,9);
    v119 = SUB161(dat_10993c138,8);
    v37._1_7_ = SUB167(dat_10993c138,1);
    v37[0] = SUB161(dat_10993c138,0);
    v129 = (undefined3)((unsigned long)dat_10993c148 >> 0x28);
    v128 = (unsigned long)dat_10993c148 >> 8;
    ((char *)&v127)[3] = (char)dat_10993c148;
    v130 = dat_10993c150;
    if (a4) {
      v80 = v79;
      v85 = v90;
      do {
        v82 = (char (*)[16])v33;
        *(unsigned __int128 *)v12 = *a3;
        *(unsigned __int128 *)v15 = a3[1];
        v141._0_3_ = SUB163(*(unsigned __int128 *)v12,0xd);
        *(unsigned int *)&v39[9] = SUB164(*(unsigned __int128 *)v12,9);
        v39[8] = SUB161(*(unsigned __int128 *)v12,8);
        v39._1_7_ = SUB167(*(unsigned __int128 *)v12,1);
        v39[0] = SUB161(*(unsigned __int128 *)v12,0);
        v144 = SUB168(*(unsigned __int128 *)v15,8);
        v143 = SUB163(*(unsigned __int128 *)v15,5);
        v142 = SUB164(*(unsigned __int128 *)v15,1);
        ((char *)&v141)[3] = SUB161(*(unsigned __int128 *)v15,0);
        *(unsigned __int128 *)v12 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader9candidate(&v31,a3);
        v56 = SUB168(*(unsigned __int128 *)v12,8);
        if (SUB168(*(unsigned __int128 *)v12,0) & 1) {
label_105e98ae0:
          *(int *)*a0 = 10;
label_105e98ae8:
          ((char (**)[16])*a0)[1] = v56;
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(v37);
          goto label_105e98af4;
        }
        if ((!v56) || (__RNvMs_NtNtCs3D23YHuNlAj_7deltadb7history9delta_runNtB4_21HistoryDeltaRunHeader11batch_bytes(v33,&v56[1],a3), !CONCAT44(v131,*(unsigned int *)v33))) {
          v38 = (char (*)[16])v39;
          v139 = __RNvXs35_NtCs3D23YHuNlAj_7deltadb7historyNtB6_12DeltaBatchIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v41,0x10935957f,&v38);
          v56 = (char (*)[16])CONCAT35(SUB43(v132,0),CONCAT41(*(unsigned int *)&v41[1],v41[0]));
          *(unsigned int *)&v7[1] = v133;
          v7[0] = ((char *)&v132)[3];
          *(unsigned int *)&v7[5] = v134;
          *(unsigned int *)&v7[9] = v135;
          memcpy(&v7[0xd],&v136,3);
          a0[1] = *(unsigned __int128 *)v7;
          *(char (**)[16])a0[2] = v49;
          ((char (**)[16])a0[2])[1] = v137;
          *(unsigned long *)a0[3] = *(unsigned long *)v22;
          ((unsigned long *)a0[3])[1] = *(unsigned long *)&v22[8];
          *(char (**)[16])a0[4] = v138;
          *(int *)*a0 = 8;
          ((int *)*a0)[1] = v131;
          goto label_105e98ae8;
        }
        v84 = v80;
        v91 = a2;
        v86 = a3;
        v88 = a0;
        v81 = a1;
        if (!*(long *)v56[2]) goto label_105e98d7c;
        v54 = *(char (**)[16])(*(long *)&v56[1][8] + 0x30);
        v115 = *(unsigned long *)&v56[2][8];
        v116 = (undefined5)*(unsigned long *)v56[3];
        v118 = (undefined5)((unsigned long)*(unsigned long *)&v56[3][5] >> 0x18);
        v117 = (undefined3)*(unsigned long *)&v56[3][5];
        v131 = (unsigned long)v54 >> 0x20;
        *(unsigned int *)v33 = SUB84(v54,0);
        *(unsigned __int128 *)v12 = *(char (*)[16])&v56[2][8];
        v133 = SUB164(*(unsigned __int128 *)v12,9);
        v132 = SUB164(*(unsigned __int128 *)v12,5);
        *(unsigned int *)&v41[1] = SUB164(*(unsigned __int128 *)v12,1);
        v41[0] = SUB161(*(unsigned __int128 *)v12,0);
        v135 = (unsigned long)*(unsigned long *)&v56[3][5] >> 0x20;
        v134 = (unsigned int)*(unsigned long *)&v56[3][5];
        v90 = v85;
        if (!(__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBR_(v37,v33) & 1)) {
          v79 = *(char (**)[16])v56[2];
          *(unsigned __int128 *)v12 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7history9delta_runNtB4_21HistoryDeltaRunHeader11encoded_len(&v56[1]);
          v56 = SUB168(*(unsigned __int128 *)v12,8);
          if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98ae0;
          v81 = v114;
          if (v114 == v43)
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&v43);
          v84 = &v113[(long)v81 * 3];
          *(char (**)[16])*v84 = v54;
          memcpy(&v3[8],&v116,5);
          *(unsigned long *)v3 = v115;
          memcpy(&v3[0xd],&v117,3);
          *(char (*)[16])((long)*v84 + 8) = *(unsigned __int128 *)v3;
          *(unsigned long *)((long)v84[1] + 5) = CONCAT53(v118,v117);
          *(char (**)[16])v84[2] = v79;
          ((char (**)[16])v84[2])[1] = v56;
          v114 = (char (*)[16])&(*v81)[1];
          v90 = a2;
        }
        a3 = &a3[2];
        v80 = &v80[-2];
        v85 = v90;
      } while (v80);
    }
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBU_(v37);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v31);
    v72 = *(long *)*v45;
    *(long *)*v45 = v72 + -1;
    LORelease();
    v94 = v60;
    v54 = v90;
    if (v72 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v45);
      v94 = v61;
    }
label_105e98430:
    v89 = (char (*)[16])v33;
    if ((*a1)[0]) // branch-flip
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,v94,0xffffffff);
    else {
      (*a1)[0] = 1;
    }
    v56 = (char (*)[16])__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(&a1[2][8],a2);
    v72 = 0;
    v69 = (unsigned long)v56 >> 0x39;
    v86 = (char (*)[16])&(*a1)[8];
    v79 = *(char (**)[16])*v86;
    v55 = *(unsigned long *)a1[1];
    v82 = *(char (**)[16])*a2;
    v80 = *(char (**)[16])&(*a2)[8];
    v75 = (unsigned long)v56 & v55;
    v63 = &(*v79)[v75];
    v64 = *v63;
    v96 = v63[1];
    v73 = v63[2];
    v95 = v63[3];
    v97 = v63[4];
    v98 = v63[5];
    v99 = v63[6];
    v100 = v63[7];
    v87 = CONCAT17(-(v100 == v69),CONCAT16(-(v99 == v69),CONCAT15(-(v98 == v69),CONCAT14(-(v97 == v69),CONCAT13(-(v95 == v69),CONCAT12(-(v73 == v69),CONCAT11(-(v96 == v69),-(v64 == v69)))))))) & 0x8080808080808080;
    while( true ) {
      v90 = v54;
      if (!v87) {
        if (!(NEON_umaxv(CONCAT17(-(v100 == 0xff),CONCAT16(-(v99 == 0xff),CONCAT15(-(v98 == 0xff),CONCAT14(-(v97 == 0xff),CONCAT13(-(v95 == 0xff),CONCAT12(-(v73 == 0xff),CONCAT11(-(v96 == 0xff),-(v64 == 0xff)))))))),1) & 1)) {
          v72 += 8;
          v75 = v75 + v72 & v55;
          v63 = &(*v79)[v75];
          v64 = *v63;
          v96 = v63[1];
          v73 = v63[2];
          v95 = v63[3];
          v97 = v63[4];
          v98 = v63[5];
          v99 = v63[6];
          v100 = v63[7];
          v87 = CONCAT17(-(v100 == v69),CONCAT16(-(v99 == v69),CONCAT15(-(v98 == v69),CONCAT14(-(v97 == v69),CONCAT13(-(v95 == v69),CONCAT12(-(v73 == v69),CONCAT11(-(v96 == v69),-(v64 == v69)))))))) & 0x8080808080808080;
          continue;
        }
        if (!*(long *)&a1[1][8])
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtB1D_3vec3VecIB1z_ShEEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1y_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0EBU_(v86,1,&a1[2][8],1);
        __RINvNtNtCs3D23YHuNlAj_7deltadb7storage7backend18intern_history_keyNtNtB4_19rusqlite_connection18RusqliteConnectionEB6_(&v31,&a1[8][8],a2);
        if (v31 != -1) {
          *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
          ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
          *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
          ((char (**)[16])a0[2])[1] = (char (*)[16])CONCAT35(v153,v152);
          memcpy(&v19[5],&v154,3);
          memcpy(&v19,&v47,5);
          memcpy(&v19[8],&v155,5);
          memcpy(&v19[0xd],&v156,3);
          a0[3] = *(unsigned __int128 *)v19;
          *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
          *(int *)*a0 = v31;
          ((unsigned int *)*a0)[1] = v146;
          ((char (**)[16])*a0)[1] = v44;
          goto label_105e98ba0;
        }
        __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning4loadNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v31,&a1[8][8],v44);
        v49 = (char (*)[16])CONCAT35(v153,v152);
        v137 = (char (*)[16])CONCAT35(v154,v47);
        *(unsigned int *)&v22[8] = v157;
        *(unsigned long *)v22 = (unsigned long)(char (*)[16])CONCAT35(v156,v155);
        *(unsigned int *)&v22[0xc] = v158;
        v84 = (char (*)[16])CONCAT44(v146,v31);
        v138 = v40;
        v131 = (unsigned long)v44 >> 0x20;
        *(unsigned int *)v33 = SUB84(v44,0);
        *(unsigned int *)&v41[1] = SUB54((undefined5)v147 >> 8,0);
        v41[0] = (unsigned char)v147;
        v133 = v148;
        v132 = v46;
        v136 = v151;
        v135 = (int)((undefined5)v150 >> 8);
        ((char *)&v134)[3] = (char)v150;
        v134 = CONCAT13(((char *)&v134)[3],v149);
        if (!v84) {
          *(char (**)[16])a0[2] = v49;
          ((char (**)[16])a0[2])[1] = v137;
          *(char (**)[16])a0[3] = (char (*)[16])CONCAT35(v156,v155);
          ((unsigned long *)a0[3])[1] = *(unsigned long *)&v22[8];
          *(char (**)[16])a0[4] = v40;
          *(unsigned int *)&v8[1] = v148;
          v8[0] = ((char *)&v46)[3];
          *(unsigned int *)&v8[5] = v134;
          *(unsigned int *)&v8[9] = v135;
          memcpy(&v8[0xd],&v151,3);
          *(char (**)[16])*a0 = v44;
          ((char (**)[16])*a0)[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
          a0[1] = *(unsigned __int128 *)v8;
          goto label_105e98ba0;
        }
        v127._0_3_ = (undefined3)((unsigned long)v160 >> 0x28);
        v121 = SUB84((unsigned long)v160 >> 8,0);
        v119 = v160;
        v37._1_7_ = SUB87((unsigned long)v159 >> 8,0);
        v37[0] = (unsigned char)v159;
        v130 = v161;
        v129 = (undefined3)((unsigned long)v36 >> 0x28);
        v128 = (unsigned long)v36 >> 8;
        ((char *)&v127)[3] = (char)v36;
        *(unsigned long *)v42 = (unsigned long)v162;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v57 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
        v81 = a1;
        if (!v57) {
label_105e9913c:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
label_105e99148:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x310);
label_105e99154:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v81,v84,0x10993c200);
          v91 = a2;
          v108 = a4;
          goto label_105e99168;
        }
        *v57 = 1;
        v57[1] = 1;
        v57[5] = CONCAT35((undefined3)v134,CONCAT41(v133,((char *)&v132)[3]));
        v57[6] = CONCAT35(v136,CONCAT41(v135,((char *)&v134)[3]));
        v57[7] = (unsigned long)v49;
        v57[8] = (unsigned long)v137;
        v57[2] = (unsigned long)v84;
        *(char (*)[16])&v57[9] = *(unsigned __int128 *)v22;
        v57[0xb] = (unsigned long)v138;
        v57[3] = CONCAT44(v131,*(unsigned int *)v33);
        v57[4] = CONCAT35(SUB43(v132,0),CONCAT41(*(unsigned int *)&v41[1],v41[0]));
        v4[1] = v37[1];
        v4[2] = v37[2];
        v4[3] = v37[3];
        v4[4] = v37[4];
        v4[5] = v37[5];
        v4[6] = v37[6];
        v4[7] = v37[7];
        v4[0] = v37[0];
        v4[8] = v119;
        *(unsigned int *)&v4[9] = v121;
        memcpy(&v4[0xd],&(undefined3)v127,3);
        *(unsigned int *)&v5[1] = v128;
        v5[0] = ((char *)&v127)[3];
        memcpy(&v5[5],&v129,3);
        *(unsigned long *)&v5[8] = (unsigned long)v130;
        *(char (*)[16])&v57[0xc] = *(unsigned __int128 *)v4;
        *(char (*)[16])&v57[0xe] = *(unsigned __int128 *)v5;
        v57[0x10] = *(unsigned long *)v42;
        v146 = (unsigned long)v82 >> 0x20;
        v31 = (int)v82;
        v46._0_3_ = (undefined3)((unsigned long)v57 >> 0x28);
        v147 = SUB85(v57,0);
        v44 = v80;
        v74 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtNtBT_7storage7backend15InMemoryHistoryEEE14insert_no_growBT_(v86,v56,&v31);
label_105e988d4:
        v56 = (char (*)[16])(v74 + -8);
        v72 = **(long **)*v56;
        if (v72 == 1)
          **(long **)*v56 = CONCAT71(v93,v92);
        v84 = *(char (**)[16])*v56;
        if (v72 != 1) { // branch-flip
          v91 = (char (*)[16])__RNvMsk_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE17clone_from_ref_inBM_(&v84[1]);
          v72 = *(long *)*v84;
          *(long *)*v84 = v72 + -1;
          LORelease();
          if (v72 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(v56);
          }
          *(char (**)[16])*v56 = v91;
        }
        else if (*(long *)&(*v84)[8] != 1) { // branch-flip
          __RNvMs1m_NtCshxvaOLs88l5_5alloc4syncINtB6_15UniqueArcUninitNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningNtNtB8_5alloc6GlobalE3newB10_(&v31,&v84[1]);
          v91 = (char (*)[16])CONCAT35((undefined3)v46,v147);
          v79 = (char (*)[16])&(*v91)[CONCAT44(v146,v31) + 0xfU & -CONCAT44(v146,v31)];
          v94 = *(unsigned long *)&v84[3][8];
          v62 = *(unsigned long *)v84[4];
          v102 = *(unsigned long *)&v84[4][8];
          *(unsigned __int128 *)v12 = v84[1];
          v103 = *(unsigned long *)v84[2];
          v104 = *(unsigned long *)&v84[2][8];
          *(unsigned long *)v79[2] = *(unsigned long *)v84[3];
          *(unsigned long *)&v79[2][8] = v94;
          *(unsigned long *)v79[3] = v62;
          *(unsigned long *)&v79[3][8] = v102;
          *v79 = *(unsigned __int128 *)v12;
          *(unsigned long *)v79[1] = v103;
          *(unsigned long *)&v79[1][8] = v104;
          *(unsigned __int128 *)v15 = v84[6];
          *(unsigned __int128 *)v12 = v84[7];
          *(unsigned __int128 *)v18 = v84[5];
          *(unsigned long *)v79[7] = *(unsigned long *)v84[8];
          v79[5] = *(unsigned __int128 *)v15;
          v79[6] = *(unsigned __int128 *)v12;
          v79[4] = *(unsigned __int128 *)v18;
          v81 = a1;
          if (!(v46 & 0x1000000)) {
label_105e99130:
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109942630);
            a2 = v91;
            v90 = v54;
            goto label_105e9913c;
          }
          *(char (**)[16])*v56 = v91;
          if (v84 != (char (*)[16])0xffffffffffffffff) {
            v72 = *(long *)&(*v84)[8];
            *(long *)&(*v84)[8] = v72 + -1;
            LORelease();
            if (v72 == 1) {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,0x88,8);
            }
          }
        }
        else {
          ((char *)v84)[0] = 1;
          ((char *)v84)[1] = 0;
          ((char *)v84)[2] = 0;
          ((char *)v84)[3] = 0;
          ((char *)v84)[4] = 0;
          ((char *)v84)[5] = 0;
          ((char *)v84)[6] = 0;
          ((char *)v84)[7] = 0;
          v91 = v84;
        }
        v56 = v114;
        v88 = v113;
        v44 = *(char (**)[16])v91[7];
        v146 = 0;
        v31 = 1;
        *(unsigned __int128 *)v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&a1[8][8],0x1091e27a7,0x61,&v31,1);
        if (SUB168(*(unsigned __int128 *)v12,0) == 1) {
          *(int *)*a0 = 10;
          ((char (**)[16])*a0)[1] = SUB168(*(unsigned __int128 *)v12,8);
          v58 = &v31;
label_105e98b98:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(v58,1);
          goto label_105e98ba0;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,1);
        *(unsigned long *)&v16[8] = *(unsigned long *)v91[7];
        *(unsigned long *)v16 = 1;
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v31,&a1[8][8],0x1091e2808,0x1e3,v16,1,1);
        memcpy(&v12,&v42,0x10);
        if (CONCAT44(v146,v31) == -1) {
          *(int *)*a0 = 10;
          ((char (**)[16])*a0)[1] = v44;
label_105e98b94:
          v58 = (int *)v16;
          goto label_105e98b98;
        }
        *(unsigned int *)&v14[5] = v46;
        memcpy(&v14,&v147,5);
        *(unsigned int *)&v14[9] = v148;
        memcpy(&v14[0xd],&v149,3);
        v130 = SUB168(*(unsigned __int128 *)v14,8);
        v129 = (undefined3)v46;
        v128 = (unsigned int)((undefined5)v147 >> 8);
        memcpy(&v42[5],&v151,3);
        memcpy(&v42,&v150,5);
        *(unsigned long *)&v42[8] = SUB168(*(unsigned __int128 *)v12,8);
        v37._1_7_ = SUB87((unsigned long)CONCAT44(v146,v31) >> 8,0);
        v37[0] = (unsigned char)v31;
        v127._0_3_ = (undefined3)((unsigned long)v44 >> 0x28);
        v127 = CONCAT13((char)v147,(undefined3)v127);
        v121 = SUB84((unsigned long)v44 >> 8,0);
        v119 = (unsigned char)v44;
        __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(v39,v37);
        v86 = a0;
        v81 = a1;
        if ((char (*)[16])CONCAT71(v39._1_7_,v39[0]) != (char (*)[16])0xffffffffffffffff) {
          v139 = (char (*)[16])CONCAT35(SUB43(v141,0),CONCAT41(*(unsigned int *)&v39[9],v39[8]));
          v140 = (char (*)[16])CONCAT35(v143,CONCAT41(v142,((char *)&v141)[3]));
          v84 = (char (*)[16])&v38;
          *(unsigned long *)&v11[8] = v145;
          *(unsigned long *)v11 = v144;
          v38 = (char (*)[16])CONCAT71(v39._1_7_,v39[0]);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(v16,1);
          *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x10776b890,0x10);
          v80 = SUB168(*(unsigned __int128 *)v12,8);
          v54 = v80;
          if (!(SUB168(*(unsigned __int128 *)v12,0) & 1)) {
            v82 = &dat_1091e29eb;
            *(unsigned long *)&v16[8] = 0x24;
            *(unsigned long *)v16 = 0x1091e29eb;
            if ((long)v80 < 0) {
              v39._1_7_ = SUB87((unsigned long)v16 >> 8,0);
              v39[0] = (unsigned char)v16;
              v141 &= 0xff000000;
              v39[9] = 0xf8;
              v39[10] = 0x2f;
              v39[0xb] = 6;
              v39[0xc] = 1;
              v39[8] = 0x4c;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v44,0x109436771,v39);
              *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
              ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
              *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
              ((char (**)[16])a0[2])[1] = (char (*)[16])CONCAT35(v153,v152);
              memcpy(&v21[5],&v154,3);
              memcpy(&v21,&v47,5);
              memcpy(&v21[8],&v155,5);
              memcpy(&v21[0xd],&v156,3);
              a0[3] = *(unsigned __int128 *)v21;
              *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
              *(int *)*a0 = 2;
              ((unsigned int *)*a0)[1] = v146;
              ((char (**)[16])*a0)[1] = v44;
              goto label_105e98cb8;
            }
            *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2a0f,0x14);
            v54 = SUB168(*(unsigned __int128 *)v12,8);
            if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
            v90 = &dat_1091e2a23;
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2a23,0x28);
            if (v31 == -1) {
label_105e98d04:
              v89 = v44;
              *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2a4b,0x11);
              v54 = SUB168(*(unsigned __int128 *)v12,8);
              if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2a5c,0x25);
              a0 = v86;
              v85 = v90;
              v65 = v31;
              if (v31 == -1) goto label_105e98d88;
              goto label_105e98d4c;
            }
            *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
            ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
            *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
            ((char (**)[16])a0[2])[1] = (char (*)[16])CONCAT35(v153,v152);
            memcpy(&v20[5],&v154,3);
            memcpy(&v20,&v47,5);
            memcpy(&v20[8],&v155,5);
            memcpy(&v20[0xd],&v156,3);
            v65 = v31;
            goto label_105e98c2c;
          }
          goto label_105e98a30;
        }
label_105e98b54:
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v54 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b,1);
        if (v54) {
          *(unsigned long *)*v54 = dat_1091dee35;
          *(unsigned long *)&(*v54)[8] = dat_1091dee3d;
          *(unsigned long *)v54[1] = dat_1091dee45;
          *(unsigned long *)&v54[1][8] = CONCAT53(dat_1091dee50,dat_1091dee4d);
          memcpy(&v2[5],&dat_1091dee55,0xb);
          memcpy(&v2,&dat_1091dee50,5);
          *(char (*)[16])&v54[1][0xb] = *(unsigned __int128 *)v2;
          *(int *)*v86 = 8;
          ((char (**)[16])*v86)[1] = (char (*)[16])0x2b;
          *(char (**)[16])v86[1] = v54;
          ((char (**)[16])v86[1])[1] = (char (*)[16])0x2b;
          a1 = v81;
          goto label_105e98b94;
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2b);
label_105e993b8:
        *(int *)*v86 = 10;
        ((char (**)[16])*v86)[1] = v90;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,6);
        a1 = v81;
        goto label_105e98cb8;
      }
      v76 = (v87 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v87 >> 7 & 0xff00ff00ff00ff) << 8;
      v76 = (v76 & 0xffff0000ffff0000) >> 0x10 | (v76 & 0xffff0000ffff) << 0x10;
      v74 = (long)v79 + (v75 + ((unsigned long)LZCOUNT(v76 >> 0x20 | v76 << 0x20) >> 3) & v55) * -0x18;
      if (*(char (**)[16])(v74 + -0x10) == v80 && *(char (**)[16])(v74 + -0x18) == v82) goto label_105e988d4;
      v87 = v87 - 1 & v87;
    }
  }
  *(int *)*a0 = 10;
  ((char (**)[16])*a0)[1] = v80;
label_105e98af4:
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs9StoredRunENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_((long)&v46 + 3);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyENtNtNtB19_7storage10delta_runs10RunSummaryENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v47);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecNtNtNtB19_7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB19_(&v40);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdjENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&v36);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtB8_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEENtNtB26_4drop4Drop4dropB19_(&v48);
  v72 = *(long *)*v45;
  *(long *)*v45 = v72 + -1;
  LORelease();
  if (v72 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v45);
  }
  goto label_105e977fc;
label_105e98400:
  v79 = *(char (**)[16])(v72 + v76 * -0x30 + -0x10);
  if (v114 == v43)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&v43);
  v81 = &v106[2];
  *(unsigned __int128 *)v12 = v106[1];
  v89 = &v113[(long)v54 * 3];
  *v89 = *v106;
  v89[1] = *(unsigned __int128 *)v12;
  *(char (**)[16])v89[2] = (char (*)[16])0x1;
  ((char (**)[16])v89[2])[1] = v79;
  v114 = (char (*)[16])&(*v54)[1];
  v54 = a0;
  v106 = v81;
  if (v81 == &a3[(long)a4 * 2]) goto label_105e98424;
  goto label_105e98284;
label_105e980c8:
  v110 = (char (*)[16])&(*v81)[v72];
label_105e980d0:
  v80 = (char (*)[16])CONCAT35((undefined3)v46,v147);
  v91 = *(char (**)[16])*v54;
  v131 = (unsigned long)v91 >> 0x20;
  *(unsigned int *)v33 = SUB84(v91,0);
  v94 = *(unsigned long *)*(char (*)[16])&(*v54)[8];
  v132._0_3_ = SUB83((unsigned long)v94 >> 0x28,0);
  *(unsigned int *)&v41[1] = SUB84((unsigned long)v94 >> 8,0);
  v41[0] = (unsigned char)v94;
  v133 = (unsigned long)*(unsigned long *)v54[1] >> 8;
  ((char *)&v132)[3] = (char)*(unsigned long *)v54[1];
  v135 = (unsigned long)*(unsigned long *)&v54[1][5] >> 0x20;
  v134 = (unsigned int)*(unsigned long *)&v54[1][5];
  *(unsigned __int128 *)v12 = *(char (*)[16])&(*v54)[8];
  v121 = SUB164(*(unsigned __int128 *)v12,9);
  v119 = SUB161(*(unsigned __int128 *)v12,8);
  v37._1_7_ = SUB167(*(unsigned __int128 *)v12,1);
  v37[0] = SUB161(*(unsigned __int128 *)v12,0);
  v128 = (unsigned long)*(unsigned long *)&v54[1][5] >> 0x20;
  v127 = (unsigned int)*(unsigned long *)&v54[1][5];
  if (*(long *)&v80[1][8]) {
    v55 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v80[2],v41);
    v1 = v176;
    v72 = 0;
    v74 = *(long *)*v80;
    v75 = *(unsigned long *)&(*v80)[8];
    v73 = v55 >> 0x39;
    while( true ) {
      v55 &= v75;
      v94 = *(unsigned long *)(v74 + v55);
      v95 = (unsigned long)v94 >> 8;
      v97 = (unsigned long)v94 >> 0x10;
      v98 = (unsigned long)v94 >> 0x18;
      v99 = (unsigned long)v94 >> 0x20;
      v100 = (unsigned long)v94 >> 0x28;
      v69 = (unsigned long)v94 >> 0x30;
      v101 = (unsigned long)v94 >> 0x38;
      v76 = CONCAT17(-(v101 == v73),CONCAT16(-(v69 == v73),CONCAT15(-(v100 == v73),CONCAT14(-(v99 == v73),CONCAT13(-(v98 == v73),CONCAT12(-(v97 == v73),CONCAT11(-(v95 == v73),-((unsigned char)v94 == v73)))))))) & 0x8080808080808080;
      if (v76) {
        if (v37[0] & 1) { // branch-flip
          do {
            v77 = (v76 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v76 >> 7 & 0xff00ff00ff00ff) << 8;
            v77 = (v77 & 0xffff0000ffff0000) >> 0x10 | (v77 & 0xffff0000ffff) << 0x10;
            v77 = v55 + ((unsigned long)LZCOUNT(v77 >> 0x20 | v77 << 0x20) >> 3) & v75;
            v78 = v74 + v77 * -0x20;
            if ((*(unsigned char *)(v78 + -0x20) == v37[0]) && (CONCAT44(v127,v121) == *(long *)(v78 + -0x17) && CONCAT17(v119,v37._1_7_) == *(long *)(v78 + -0x1f))) goto label_105e97ae0;
            v76 = v76 - 1 & v76;
          } while (v76);
        }
        else {
          do {
            v77 = (v76 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v76 >> 7 & 0xff00ff00ff00ff) << 8;
            v77 = (v77 & 0xffff0000ffff0000) >> 0x10 | (v77 & 0xffff0000ffff) << 0x10;
            v77 = v55 + ((unsigned long)LZCOUNT(v77 >> 0x20 | v77 << 0x20) >> 3) & v75;
            v78 = v74 + v77 * -0x20;
            if ((*(unsigned char *)(v78 + -0x20) == v37[0]) && ((CONCAT17(v119,v37._1_7_) == *(long *)(v78 + -0x1f) && CONCAT44(v127,v121) == *(long *)(v78 + -0x17)) && v128 == *(unsigned int *)(v78 + -0xf))) goto label_105e97ae0;
            v76 = v76 - 1 & v76;
          } while (v76);
        }
      }
      v80 = v110;
      if (NEON_umaxv(CONCAT17(-(v101 == 0xff),CONCAT16(-(v69 == 0xff),CONCAT15(-(v100 == 0xff),CONCAT14(-(v99 == 0xff),CONCAT13(-(v98 == 0xff),CONCAT12(-(v97 == 0xff),CONCAT11(-(v95 == 0xff),-((unsigned char)v94 == 0xff)))))))),1) & 1) break;
      v72 += 8;
      v55 += v72;
    }
  }
  v86 = a3;
  v90 = v91;
  if (v84 <= v81) goto label_105e99154;
  __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v31,v35,0,v91);
label_105e98158:
  v81 = v110;
  if (v180 <= v110) goto label_105e984f4;
  goto label_105e98014;
label_105e97ae0:
  if (v81 < v110) {
    v105 = *(char (**)[16])(v74 + v77 * -0x20 + -8);
    v86 = (char (*)[16])(unsigned long)v176;
    do {
      v89 = (char (*)[16])v33;
      v56 = (char (*)[16])v35;
      v84 = (char (*)[16])&v31;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v72 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8);
      v80 = v110;
      if (!v72) goto label_105e99148;
      *(unsigned long *)&v16[8] = v72;
      *(unsigned long *)v16 = 0x62;
      v182 = NULL;
      if (v81 < v110) {
        v80 = NULL;
        do {
          while( true ) {
            v29 = *(unsigned int *)&v35[9];
            v27 = v35._1_7_;
            v54 = v90;
            if ((char (*)[16])0x62 <= v80) goto label_105e97cdc;
            if (v180 <= v81) {
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v81,v180,0x10993c1e8);
              v80 = v110;
              v91 = a2;
              goto label_105e99124;
            }
            v80 = *(char (**)[16])v90[(long)v81 * 2];
            v37[0] = v64;
            v127 = v24;
            v35[9] = (unsigned char)v30;
            v35[10] = SUB41(v30,1);
            v35[0xb] = SUB41(v30,2);
            v35[0xc] = SUB41(v30,3);
            v120 = v35[9];
            v122 = v35[10];
            v124 = v35[0xb];
            v126 = v35[0xc];
            v23 = v121;
            v119 = v96;
            v35[1] = (unsigned char)v28;
            v35[2] = SUB71(v28,1);
            v35[3] = SUB71(v28,2);
            v35[4] = SUB71(v28,3);
            v35[5] = SUB71(v28,4);
            v35[6] = SUB71(v28,5);
            v35[7] = SUB71(v28,6);
            v37[1] = v35[1];
            v37[2] = v35[2];
            v37[3] = v35[3];
            v37[4] = v35[4];
            v37[5] = v35[5];
            v37[6] = v35[6];
            v37[7] = v35[7];
            v128 = v1;
            v130 = v80;
            memcpy(&v35[1],&v27,7);
            *(unsigned int *)&v35[9] = v29;
            __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEyE5rangeB18_INtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusiveB18_EEB1d_(v33,&v36,v37);
            v85 = v182;
            v27 = v35._1_7_;
            v72 = CONCAT35(v136,CONCAT41(v135,((char *)&v134)[3]));
            if (CONCAT44(v131,*(unsigned int *)v33)) break;
            if (v72) goto label_105e97bd8;
label_105e97ca4:
            memcpy(&v35[1],&v27,7);
            if (v182 == (char (*)[16])*(unsigned long *)v16)
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecdE8grow_oneCslBJGJYIEZkg_4tiff(v16);
            *(char (**)[16])(*(unsigned long *)&v16[8] + (long)v85 * 8) = v80;
            v182 = (char (*)[16])&(*v85)[1];
            v81 = (char (*)[16])&(*v81)[1];
            v80 = v182;
            v82 = v85;
            if (v81 == v110) goto label_105e97cd4;
          }
          if (CONCAT44(v131,*(unsigned int *)v33) != v72) { // branch-flip
            if (!v72) goto label_105e98b48;
          }
          else if ((char (*)[16])CONCAT35((undefined3)v134,CONCAT41(v133,((char *)&v132)[3])) == v137) goto label_105e97ca4;
label_105e97bd8:
          if (v137) { // branch-flip
            v68 = v137;
            v91 = a2;
            if (!v72) goto label_105e98d64;
          }
          else {
            v74 = v72;
            do {
              v72 = *(long *)(v74 + 0x160);
              v91 = a2;
              if (!v72) goto label_105e98d64;
              v68 = (char (*)[16])(unsigned long)*(unsigned short *)(v74 + 0x1c0);
              v74 = v72;
            } while (!v68);
          }
          v91 = (char (*)[16])(v72 + (long)&v68[-1][0xf] * 0x20);
          *(unsigned __int128 *)v12 = *v91;
          *(unsigned int *)&v39[9] = SUB164(*(unsigned __int128 *)v12,9);
          v39[8] = SUB161(*(unsigned __int128 *)v12,8);
          v39._1_7_ = SUB167(*(unsigned __int128 *)v12,1);
          v39[0] = SUB161(*(unsigned __int128 *)v12,0);
          v94 = *(unsigned long *)&(*v91)[0xd];
          v142 = (unsigned long)v94 >> 0x20;
          v141 = v94;
          v119 = v96;
          v35[1] = (unsigned char)v28;
          v35[2] = SUB71(v28,1);
          v35[3] = SUB71(v28,2);
          v35[4] = SUB71(v28,3);
          v35[5] = SUB71(v28,4);
          v35[6] = SUB71(v28,5);
          v35[7] = SUB71(v28,6);
          v37[1] = v35[1];
          v37[2] = v35[2];
          v37[3] = v35[3];
          v37[4] = v35[4];
          v37[5] = v35[5];
          v37[6] = v35[6];
          v37[7] = v35[7];
          v128 = v1;
          v121 = v23;
          v127 = v24;
          if (v39[0] != v70) goto label_105e97ca4;
          if (!(v87 & 1)) {
            if ((SUB168(*(unsigned __int128 *)v12,1) == (char (*)[16])CONCAT17(v96,v28) && (char (*)[16])CONCAT44(v141,*(unsigned int *)&v39[9]) == v112) && v142 == v1) goto label_105e97c9c;
            goto label_105e97ca4;
          }
          if ((char (*)[16])CONCAT44(v141,*(unsigned int *)&v39[9]) != v112 || SUB168(*(unsigned __int128 *)v12,1) != v88) goto label_105e97ca4;
label_105e97c9c:
          if (*(char (**)[16])(v72 + (long)&v68[-1][0xf] * 8 + 0x168) < v80) goto label_105e97ca4;
          v81 = (char (*)[16])&(*v81)[1];
          v80 = v182;
          memcpy(&v35[1],&v27,7);
        } while (v81 != v110);
label_105e97cd4:
        v81 = v110;
        if (!v80) {
label_105e97fbc:
          if (*(unsigned long *)v16) {
            v74 = *(unsigned long *)v16 << 3;
            v72 = *(unsigned long *)&v16[8];
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v74,8); // crossjump-dupe
          }
          goto label_105e97b14;
        }
label_105e97cdc:
        __RNvNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17predecessor_pages(v33,CONCAT44(v146,v31),v44,*(unsigned long *)(CONCAT35((undefined3)v46,v147) + 0x60),v105,*(unsigned long *)&v16[8],v80);
        v80 = (char (*)[16])CONCAT35(SUB43(v132,0),CONCAT41(*(unsigned int *)&v41[1],v41[0]));
        if (CONCAT44(v131,*(unsigned int *)v33) != 1) {
          *(unsigned int *)&v6[5] = v134;
          v6._0_5_ = CONCAT41(v133,((char *)&v132)[3]);
          *(unsigned int *)&v6[9] = v135;
          memcpy(&v6[0xd],&v136,3);
          v140 = SUB168(*(unsigned __int128 *)v6,8);
          v139 = (char (*)[16])CONCAT35((undefined3)v134,CONCAT41(v133,((char *)&v132)[3]));
          v38 = v80;
          if (v182) {
            v89 = (char (*)[16])&((unsigned char *)*(unsigned long *)&v16[8])[(long)v182 * 8];
            v85 = (char (*)[16])*(unsigned long *)&v16[8];
            do {
              while( true ) {
                v91 = (char (*)[16])&(*v85)[8];
                v84 = *(char (**)[16])*v85;
                if ((long)v84 < 0) {
                  v94 = 2;
                  goto label_105e985ec;
                }
                __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapxINtNtBc_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEE5rangexINtNtNtCs8Mbv00yxnRz_4core3ops5range16RangeToInclusivexEEB1v_(v33,&v38,v84);
                v67 = (long *)CONCAT35(v136,CONCAT41(v135,((char *)&v134)[3]));
                v85 = v91;
                if ((long *)CONCAT44(v131,*(unsigned int *)v33)) break;
                if (v67) goto label_105e97d84;
label_105e97d2c:
                __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v31,v35,0,v84);
                if (v91 == v89) goto label_105e97e0c;
              }
              if ((long *)CONCAT44(v131,*(unsigned int *)v33) != v67) { // branch-flip
                if (!v67) goto label_105e98b48;
              }
              else if ((char (*)[16])CONCAT35((undefined3)v134,CONCAT41(v133,((char *)&v132)[3])) == v137) goto label_105e97d2c;
label_105e97d84:
              if (v137) { // branch-flip
                v68 = v137;
                if (!v67) goto label_105e98d64;
              }
              else {
                v71 = v67;
                do {
                  v67 = (long *)*v71;
                  if (!v67) goto label_105e98d64;
                  v68 = (char (*)[16])(unsigned long)*(unsigned short *)&v71[0x2d];
                  v71 = v67;
                } while (!v68);
              }
              if (!&v67[(long)v68]) goto label_105e97d2c;
              v72 = v67[(long)v68];
              if (v72 < 0) goto label_105e985e0;
              if (!v67[(long)v68 * 3 + 0xb]) {
                __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993c1d0);
                goto label_105e98d04;
              }
              v68 = *(char (**)[16])(v67[(long)v68 * 3 + 10] + v67[(long)v68 * 3 + 0xb] * 0x58 + -0x28);
              if (v68 <= v84)
                v68 = v84;
              __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader12add_coverage(&v31,v35,v72,v68);
            } while (v91 != v89);
          }
label_105e97e0c:
          v53 = v80 != NULL;
          if ((v80) && (v140)) {
            v54 = NULL;
            v91 = v140;
            v89 = (char (*)[16])v139;
            do {
              if (!v53) goto label_105e99124;
              v85 = v80; // branch-flip
              if (v54) {
                v56 = v89;
                v85 = v54;
                v68 = v54;
                if (v89 >= (char (*)[16])(unsigned long)*(unsigned short *)&v54[0x16][10]) {
label_105e97e80:
                  do {
                    v68 = *(char (**)[16])*v85;
                    if (!v68) goto label_105e98d70;
                    v80 = (char (*)[16])&(*v80)[1];
                    v54 = &v85[0x16];
                    v56 = (char (*)[16])(unsigned long)*(unsigned short *)&(*v54)[8];
                    v85 = v68;
                  } while (*(unsigned short *)&v68[0x16][10] <= *(unsigned short *)&(*v54)[8]);
                }
              }
              else {
                while (v89) {
                  v89 = (char (*)[16])&v89[-1][0xf];
                  v85 = *(char (**)[16])v85[0x17];
                }
                v80 = NULL;
                v89 = NULL;
                v56 = NULL;
                v68 = v85;
                if (!*(short *)&v85[0x16][10]) goto label_105e97e80;
              }
              if (v80) { // branch-flip
                v89 = (char (*)[16])&v68[0x17][(long)v56 * 8 + 8];
                do {
                  v54 = *(char (**)[16])*v89;
                  v89 = &v54[0x17];
                  v80 = (char (*)[16])&v80[-1][0xf];
                } while (v80);
                v89 = NULL;
                v72 = *(long *)&(*v68)[(long)v56 * 8 + 8];
              }
              else {
                v89 = (char (*)[16])&(*v56)[1];
                v72 = *(long *)&(*v68)[(long)v56 * 8 + 8];
                v54 = v68;
              }
              if (v72 < 0) goto label_105e985e0;
              v41[1] = v35[9];
              v41[2] = v35[10];
              v41[3] = v35[0xb];
              v41[4] = v35[0xc];
              v41[0] = v35[8];
              v131 = SUB74(v35._1_7_,3);
              *(unsigned int *)v33 = SUB84(CONCAT71(v35._1_7_,v35[0]),0);
              v133 = v176;
              v132 = v175;
              v136 = (undefined3)((unsigned long)v72 >> 0x28);
              v135 = (unsigned long)v72 >> 8;
              ((char *)&v134)[3] = (char)v72;
              __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBL_(v37,&((unsigned char *)v68)[(long)v56 * 0x18 + 0x60]);
              __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdyEINtNtBb_3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeyEEE6insertB1c_(v39,&v40,v33,v37);
              v72 = CONCAT71(v39._1_7_,v39[0]);
              if (v72 != -1) {
                v84 = (char (*)[16])CONCAT35(SUB43(v141,0),CONCAT41(*(unsigned int *)&v39[9],v39[8]));
                v74 = CONCAT35(v143,CONCAT41(v142,((char *)&v141)[3]));
                if (v74) {
                  v56 = &v84[2];
                  do {
                    if (*(long *)v56[-2])
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v56[-2][8],*(long *)v56[-2] << 4,8);
                    v78 = *(long *)&v56[-1][8];
                    if (v78 != -1 && v78)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v56,v78 << 4,8);
                    v56 = (char (*)[16])&v56[5][8];
                    v74 -= 1;
                  } while (v74);
                }
                v82 = NULL;
                if (v72)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v72 * 0x58,8);
              }
              v80 = NULL;
              v53 = 1;
              v91 = (char (*)[16])&v91[-1][0xf];
            } while (v91);
          }
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&v38);
          goto label_105e97fbc;
        }
        goto label_105e98624;
      }
      v74 = 0x310;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v74,8);
label_105e97b14:
      ;
    } while (v81 < v110);
  }
  goto label_105e98158;
label_105e98b48:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993fd40);
  goto label_105e98b54;
label_105e98d64:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1099401b0);
  v85 = v90;
label_105e98d70:
  v56 = (char (*)[16])v35;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930d18);
  goto label_105e98d7c;
label_105e99124:
  v56 = (char (*)[16])v35;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109930e80);
  goto label_105e99130;
label_105e985e0:
  v94 = 3;
  v90 = v54;
label_105e985ec:
  v80 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(v94);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapxINtNtB8_3vec3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage11run_headers17StoredBatchHeaderEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1r_(&v38);
label_105e98624:
  if (*(unsigned long *)v16)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v16[8],*(unsigned long *)v16 << 3,8);
  goto label_105e9863c;
label_105e98d7c:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993f7c8);
label_105e98d88:
  v112 = v44;
  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2a81,0x17);
  v54 = SUB168(*(unsigned __int128 *)v12,8);
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) {
label_105e98a30:
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
    a1 = v81;
    goto label_105e98cb8;
  }
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2a98,0x2b);
  a0 = v86;
  v65 = v31;
  if (v31 != -1) {
label_105e98d4c:
    *(char (**)[16])a0[1] = (char (*)[16])CONCAT35((undefined3)v46,v147);
    ((char (**)[16])a0[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
    *(char (**)[16])a0[2] = (char (*)[16])CONCAT35(v151,v150);
    ((char (**)[16])a0[2])[1] = (char (*)[16])CONCAT35(v153,v152);
    memcpy(&v20[5],&v154,3);
    memcpy(&v20,&v47,5);
    memcpy(&v20[8],&v155,5);
    memcpy(&v20[0xd],&v156,3);
label_105e98c2c:
    a0[3] = *(unsigned __int128 *)v20;
    *(char (**)[16])a0[4] = (char (*)[16])CONCAT44(v158,v157);
    *(int *)*a0 = v65;
    ((unsigned int *)*a0)[1] = v146;
    ((char (**)[16])*a0)[1] = v44;
    a1 = v81;
    goto label_105e98cb8;
  }
  v111 = v44;
  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2ac3,0x14);
  v54 = SUB168(*(unsigned __int128 *)v12,8);
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2ad7,0x2b);
  v65 = v31;
  if (v31 != -1) goto label_105e98d4c;
  v110 = v44;
  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2b02,0x16);
  v54 = SUB168(*(unsigned __int128 *)v12,8);
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2b18,0x2a);
  v65 = v31;
  if (v31 != -1) goto label_105e98d4c;
  v108 = v44;
  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2b42,0x1a);
  v54 = SUB168(*(unsigned __int128 *)v12,8);
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2b5c,0x2e);
  v65 = v31;
  if (v31 != -1) goto label_105e98d4c;
  v107 = v44;
  *(unsigned __int128 *)v12 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e2b8a,0x13);
  v54 = SUB168(*(unsigned __int128 *)v12,8);
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e98a30;
  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v31,v54,0x1091e2b9d,0x2a);
  v65 = v31;
  if (v31 != -1) goto label_105e98d4c;
  v105 = v44;
  if (v56) {
    if (0 <= (long)v89) {
      v54 = &v88[(long)v56 * 3];
      do {
        v79 = v88;
        if ((long)v80 < 0) goto label_105e99510;
        while( true ) {
          v88 = &v79[3];
          *(unsigned __int128 *)v12 = *v79;
          *(unsigned __int128 *)v15 = v79[1];
          v141._0_3_ = SUB163(*(unsigned __int128 *)v12,0xd);
          *(unsigned int *)&v39[9] = SUB164(*(unsigned __int128 *)v12,9);
          v39[8] = SUB161(*(unsigned __int128 *)v12,8);
          v39._1_7_ = SUB167(*(unsigned __int128 *)v12,1);
          v39[0] = SUB161(*(unsigned __int128 *)v12,0);
          v144 = SUB168(*(unsigned __int128 *)v15,8);
          v143 = SUB163(*(unsigned __int128 *)v15,5);
          v142 = SUB164(*(unsigned __int128 *)v15,1);
          ((char *)&v141)[3] = SUB161(*(unsigned __int128 *)v15,0);
          v56 = *(char (**)[16])v79[2];
          v79 = ((char (**)[16])v79[2])[1];
          __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_delta_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v31,&v91[1],&v81[8][8],v39);
          v65 = v31;
          if (v31 != -1) goto label_105e9953c;
          memcpy(&v16[0xd],&(undefined3)v46,3);
          memcpy(&v16[8],&v147,5);
          v169 = *(char (**)[16])v91[7];
          v52 = 1;
          v45 = (char (*)[16])0x1;
          v35[1] = 0;
          v35[2] = 0;
          v35[3] = 0;
          v35[4] = 0;
          v35[5] = 0;
          v35[6] = 0;
          v35[7] = 0;
          v35[0] = 1;
          v175._0_3_ = SUB83((unsigned long)v89 >> 0x28,0);
          *(unsigned int *)&v35[9] = SUB84((unsigned long)v89 >> 8,0);
          v35[8] = (unsigned char)v89;
          v34 = (char (*)[16])0x1;
          v179 = v44;
          *(unsigned long *)v16 = 1;
          v50 = 0x1091e2bed;
          v184 = 0x25;
          v172 = v80;
          if ((long)v79 < 0) goto label_105e99410;
          v146 = 0;
          v31 = 1;
          v46._0_3_ = (undefined3)((unsigned long)v170 >> 0x28);
          v147 = (undefined5)v170;
          v149 = (undefined3)((unsigned long)v171 >> 0x28);
          v148 = (unsigned long)v171 >> 8;
          ((char *)&v46)[3] = (char)v171;
          v151 = 0;
          v150 = 1;
          v153 = (undefined3)((unsigned long)v80 >> 0x28);
          v152 = SUB85(v80,0);
          v154 = (undefined3)((unsigned long)v173 >> 0x28);
          v47 = (undefined5)v173;
          v156 = (undefined3)((unsigned long)v174 >> 0x28);
          v155 = (undefined5)v174;
          v159 = CONCAT35(v177,CONCAT41(v176,((char *)&v175)[3]));
          v158 = 0;
          v157 = 1;
          v160 = v178;
          v36 = 1;
          v161 = v44;
          v162 = v180;
          v48 = v181;
          *(unsigned long *)&v164[8] = v183;
          *(unsigned long *)v164 = (unsigned long)v182;
          memcpy(&v163,&v16,0x10);
          *(unsigned long *)&v9[8] = (unsigned long)v79;
          *(unsigned long *)v9 = 1;
          v44 = v169;
          v40 = v89;
          *(unsigned __int128 *)v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&v81[8][8],0x1091e2c12,0x147,&v31,6);
          v90 = SUB168(*(unsigned __int128 *)v12,8);
          if (SUB168(*(unsigned __int128 *)v12,0) == 1) goto label_105e993b8;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,6);
          if (v90) break;
          v79 = v88;
          if (v88 == v54) goto label_105e99094;
        }
        v53 = (char (*)[16])0xffffffffffffffff <= v112;
        v112 = (char (*)[16])&(*v112)[1];
        if (v53) goto label_105e99468;
        v53 = CARRY8((unsigned long)v56,(unsigned long)v111);
        v111 = (char (*)[16])&(*v111)[(long)v56];
        if (v53) {
          v94 = 0x1091e2dfa;
label_105e996a8:
          v62 = 0x37;
          goto label_105e99484;
        }
        v53 = CARRY8((unsigned long)v56,(unsigned long)v108);
        v108 = (char (*)[16])((long)*v108 + (long)v56);
        if (v53) {
          v94 = 0x1091e2dc5;
label_105e996b8:
          v62 = 0x35;
          goto label_105e99484;
        }
        v53 = CARRY8((unsigned long)v79,(unsigned long)v110);
        v110 = (char (*)[16])&(*v110)[(long)v79];
        if (v53) {
          v94 = 0x1091e2d8e;
          goto label_105e996a8;
        }
        v53 = CARRY8((unsigned long)v79,(unsigned long)v105);
        v105 = (char (*)[16])&(*v105)[(long)v79];
        if (v53) {
          v94 = 0x1091e2d59;
          goto label_105e996b8;
        }
        v80 = (char (*)[16])&(*v80)[1];
      } while (v88 != v54);
      goto label_105e99094;
    }
    if ((long)v80 <= -1) {
label_105e99510:
      *(unsigned __int128 *)v12 = *v88;
      *(unsigned __int128 *)v15 = v88[1];
      v141._0_3_ = SUB163(*(unsigned __int128 *)v12,0xd);
      *(unsigned int *)&v39[9] = SUB164(*(unsigned __int128 *)v12,9);
      v39[8] = SUB161(*(unsigned __int128 *)v12,8);
      v39._1_7_ = SUB167(*(unsigned __int128 *)v12,1);
      v39[0] = SUB161(*(unsigned __int128 *)v12,0);
      v144 = SUB168(*(unsigned __int128 *)v15,8);
      v143 = SUB163(*(unsigned __int128 *)v15,5);
      v142 = SUB164(*(unsigned __int128 *)v15,1);
      ((char *)&v141)[3] = SUB161(*(unsigned __int128 *)v15,0);
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_delta_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v31,&v91[1],&v81[8][8],v39);
      v65 = v31;
      if (v31 != -1) goto label_105e9953c;
      v169 = *(char (**)[16])v91[7];
      v34 = &dat_1091e2bc7;
      v179 = (char (*)[16])0x26;
      *(unsigned long *)&v16[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(unsigned long *)v16 = (unsigned long)&v34;
      v63 = v16;
      goto label_105e995ac;
    }
    v54 = ((char (**)[16])*v88)[1];
    v39._1_7_ = SUB87((unsigned long)*(char (**)[16])*v88 >> 8,0);
    v39[0] = (unsigned char)*(char (**)[16])*v88;
    v141._0_3_ = SUB83((unsigned long)v54 >> 0x28,0);
    *(unsigned int *)&v39[9] = SUB84((unsigned long)v54 >> 8,0);
    v39[8] = (unsigned char)v54;
    *(unsigned __int128 *)v12 = v88[1];
    v144 = SUB168(*(unsigned __int128 *)v12,8);
    v143 = SUB163(*(unsigned __int128 *)v12,5);
    v142 = SUB164(*(unsigned __int128 *)v12,1);
    ((char *)&v141)[3] = SUB161(*(unsigned __int128 *)v12,0);
    __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_delta_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v31,&v91[1],&v81[8][8],v39);
    v65 = v31;
    if (v31 != -1) {
label_105e9953c:
      ((char (**)[16])v86[1])[1] = (char (*)[16])CONCAT35(v149,CONCAT41(v148,((char *)&v46)[3]));
      *(char (**)[16])v86[2] = (char (*)[16])CONCAT35(v151,v150);
      ((char (**)[16])v86[2])[1] = (char (*)[16])CONCAT35(v153,v152);
      *(char (**)[16])v86[3] = (char (*)[16])CONCAT35(v154,v47);
      ((char (**)[16])v86[3])[1] = (char (*)[16])CONCAT35(v156,v155);
      *(char (**)[16])v86[4] = (char (*)[16])CONCAT44(v158,v157);
      memcpy(&v13[8],&v147,5);
      *(unsigned long *)v13 = (unsigned long)v44;
      memcpy(&v13[0xd],&(undefined3)v46,3);
      *(int *)*v86 = v65;
      ((unsigned int *)*v86)[1] = v146;
      *(char (*)[16])((long)*v86 + 8) = *(unsigned __int128 *)v13;
      a1 = v81;
      goto label_105e98cb8;
    }
    v169 = *(char (**)[16])v91[7];
    v179 = (char (*)[16])0x28;
    *(unsigned long *)&v16[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(unsigned long *)v16 = (unsigned long)&v34;
    v63 = v16;
    v172 = v80;
    v34 = v85;
label_105e995dc:
    v45 = (char (*)[16])0x1;
    v52 = 1;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v63);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
label_105e99454:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v45);
label_105e9945c:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v52);
    a1 = v81;
    goto label_105e98cb8;
  }
label_105e99094:
  if (a6) {
    v56 = (char (*)[16])(a6 << 5);
    v89 = (char (*)[16])0x1;
    v90 = &dat_1091e2e62;
    do {
      __RINvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB6_16HistoryInterning15intern_delta_idNtNtB8_19rusqlite_connection18RusqliteConnectionEBa_(&v31,&v91[1],&v81[8][8],v109);
      v65 = v31;
      if (v31 != -1) goto label_105e9953c;
      v40 = (char (*)[16])CONCAT35((undefined3)v46,v147);
      v146 = (unsigned long)v89 >> 0x20;
      v31 = (int)v89;
      v151 = (undefined3)((unsigned long)v89 >> 0x28);
      v150 = SUB85(v89,0);
      v153 = (undefined3)((unsigned long)v44 >> 0x28);
      v152 = SUB85(v44,0);
      v44 = *(char (**)[16])v91[7];
      v157 = v31;
      v158 = v146;
      *(unsigned __int128 *)v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&v81[8][8],v90,0xb2,&v31,3);
      if (SUB168(*(unsigned __int128 *)v12,0) == 1) {
        *(int *)*v86 = 10;
        ((char (**)[16])*v86)[1] = SUB168(*(unsigned __int128 *)v12,8);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,3);
        a1 = v81;
        goto label_105e98cb8;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,3);
      if (SUB168(*(unsigned __int128 *)v12,8)) {
        v53 = (char (*)[16])0xffffffffffffffff <= v112;
        v112 = (char (*)[16])&(*v112)[1];
        if (v53) goto label_105e99468;
        if (v107 == (char (*)[16])0xffffffffffffffff) {
          v94 = 0x1091e2f14;
          v62 = 0x39;
          goto label_105e99484;
        }
        v107 = (char (*)[16])&(*v107)[1];
      }
label_105e99168:
      v109 += 0x20;
      v56 = &v56[-2];
    } while (v56);
  }
  *(unsigned long *)&v16[8] = 0x24;
  *(unsigned long *)v16 = (unsigned long)v82;
  if ((long)v80 < 0) {
    v39._1_7_ = SUB87((unsigned long)v16 >> 8,0);
    v39[0] = (unsigned char)v16;
    v141 = (unsigned int)((unsigned char *)&v141)[3] << 0x18;
    v39[9] = 0xf8;
    v39[10] = 0x2f;
    v39[0xb] = 6;
    v39[0xc] = 1;
    v39[8] = 0x4c;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v39);
    goto label_105e99488;
  }
  v52 = 1;
  *(unsigned long *)&v16[8] = 0x25;
  *(unsigned long *)v16 = 0x1091e2a5c;
  v169 = v80;
  if ((long)v112 <= -1) {
    v39._1_7_ = SUB87((unsigned long)v16 >> 8,0);
    v39[0] = (unsigned char)v16;
    v141 = (unsigned int)((unsigned char *)&v141)[3] << 0x18;
    v39[9] = 0xf8;
    v39[10] = 0x2f;
    v39[0xb] = 6;
    v39[0xc] = 1;
    v39[8] = 0x4c;
    v63 = v39;
label_105e995ac:
    v52 = 1;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v63);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
    goto label_105e9945c;
  }
  v172 = v112;
  v45 = (char (*)[16])0x1;
  *(unsigned long *)&v16[8] = 0x2b;
  *(unsigned long *)v16 = 0x1091e2a98;
  if ((long)v111 < 0) {
    v39._1_7_ = SUB87((unsigned long)v16 >> 8,0);
    v39[0] = (unsigned char)v16;
    v141 = (unsigned int)((unsigned char *)&v141)[3] << 0x18;
    v39[9] = 0xf8;
    v39[10] = 0x2f;
    v39[0xb] = 6;
    v39[0xc] = 1;
    v39[8] = 0x4c;
    v63 = v39;
    goto label_105e995dc;
  }
  v35[1] = 0;
  v35[2] = 0;
  v35[3] = 0;
  v35[4] = 0;
  v35[5] = 0;
  v35[6] = 0;
  v35[7] = 0;
  v35[0] = 1;
  v175._0_3_ = SUB83((unsigned long)v111 >> 0x28,0);
  *(unsigned int *)&v35[9] = SUB84((unsigned long)v111 >> 8,0);
  v35[8] = (unsigned char)v111;
  *(unsigned long *)&v16[8] = 0x2b;
  *(unsigned long *)v16 = 0x1091e2ad7;
  if ((long)v110 < 0) {
    v39._1_7_ = SUB87((unsigned long)v16 >> 8,0);
    v39[0] = (unsigned char)v16;
    v141 = (unsigned int)((unsigned char *)&v141)[3] << 0x18;
    v39[9] = 0xf8;
    v39[10] = 0x2f;
    v39[0xb] = 6;
    v39[0xc] = 1;
    v39[8] = 0x4c;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v39);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
label_105e9944c:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v35);
    goto label_105e99454;
  }
  v34 = (char (*)[16])0x1;
  v179 = v110;
  v51 = &dat_1091e2b18;
  v185 = (void *)0x2a;
  if ((long)v108 < 0) {
    v39._1_7_ = SUB87((unsigned long)&v51 >> 8,0);
    v39[0] = (unsigned char)&v51;
    v141 = (unsigned int)((unsigned char *)&v141)[3] << 0x18;
    v39[9] = 0xf8;
    v39[10] = 0x2f;
    v39[0xb] = 6;
    v39[0xc] = 1;
    v39[8] = 0x4c;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v39);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
label_105e99444:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v34);
    goto label_105e9944c;
  }
  *(unsigned long *)&v16[8] = (unsigned long)v108;
  *(unsigned long *)v16 = 1;
  v50 = 0x1091e2b5c;
  v184 = 0x2e;
  if ((long)v107 < 0) {
label_105e99410:
    v34 = (char (*)[16])0x1;
    v35[1] = 0;
    v35[2] = 0;
    v35[3] = 0;
    v35[4] = 0;
    v35[5] = 0;
    v35[6] = 0;
    v35[7] = 0;
    v35[0] = 1;
    v45 = (char (*)[16])0x1;
    v52 = 1;
    v51 = &v50;
    v185 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v51);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
label_105e9943c:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v16);
    goto label_105e99444;
  }
  v39[1] = 0;
  v39[2] = 0;
  v39[3] = 0;
  v39[4] = 0;
  v39[5] = 0;
  v39[6] = 0;
  v39[7] = 0;
  v39[0] = 1;
  v141._0_3_ = SUB83((unsigned long)v107 >> 0x28,0);
  *(unsigned int *)&v39[9] = SUB84((unsigned long)v107 >> 8,0);
  v39[8] = (unsigned char)v107;
  v50 = 0x1091e2b9d;
  v184 = 0x2a;
  if ((long)v105 <= -1) {
    v51 = &v50;
    v185 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v54 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v51);
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = v54;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v39);
    goto label_105e9943c;
  }
  v168 = *(unsigned long *)v91[7];
  v146 = 0;
  v31 = 1;
  v46._0_3_ = (undefined3)((unsigned long)v170 >> 0x28);
  v147 = (undefined5)v170;
  v149 = (undefined3)((unsigned long)v171 >> 0x28);
  v148 = (unsigned long)v171 >> 8;
  ((char *)&v46)[3] = (char)v171;
  v151 = 0;
  v150 = 1;
  v153 = (undefined3)((unsigned long)v112 >> 0x28);
  v152 = SUB85(v112,0);
  v154 = (undefined3)((unsigned long)v173 >> 0x28);
  v47 = (undefined5)v173;
  v156 = (undefined3)((unsigned long)v174 >> 0x28);
  v155 = (undefined5)v174;
  v40 = v111;
  v159 = CONCAT35(v177,CONCAT41(v176,((char *)&v175)[3]));
  v158 = 0;
  v157 = 1;
  v160 = v178;
  v36 = 1;
  v161 = v110;
  v162 = v180;
  v48 = v181;
  *(unsigned long *)&v163[8] = (unsigned long)v108;
  *(unsigned long *)v163 = 1;
  *(unsigned long *)&v164[8] = v183;
  *(unsigned long *)v164 = (unsigned long)v182;
  v9[8] = v39[8];
  *(unsigned long *)v9 = 1;
  v9[9] = v39[9];
  v9[10] = v39[10];
  v9[0xb] = v39[0xb];
  v9[0xc] = v39[0xc];
  memcpy(&v9[0xd],&v141,3);
  *(unsigned int *)&v10[1] = v142;
  v10[0] = ((unsigned char *)&v141)[3];
  memcpy(&v10[5],&v143,3);
  *(unsigned long *)&v10[8] = v144;
  v165 = 1;
  v166 = v105;
  v167 = 1;
  v44 = v80;
  *(unsigned __int128 *)v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(&v81[8][8],0x1091e2f4d,0x19a,&v31,8);
  a1 = v81;
  if (SUB168(*(unsigned __int128 *)v12,0) == 1) {
    *(int *)*v86 = 10;
    ((char (**)[16])*v86)[1] = SUB168(*(unsigned __int128 *)v12,8);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,8);
    goto label_105e98cb8;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v31,8);
  *(int *)*v86 = -1;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v38);
  goto label_105e98ba0;
label_105e99468:
  v94 = 0x1091e2e31;
  v62 = 0x31;
label_105e99484:
  v54 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(v94,v62);
label_105e99488:
  *(int *)*v86 = 10;
  ((char (**)[16])*v86)[1] = v54;
  a1 = v81;
label_105e98cb8:
  v72 = *(long *)*(unsigned long *)v11;
  *(long *)*(unsigned long *)v11 = v72 + -1;
  if (!(v72 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&((char (**)[16])v84[1])[1]);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v38);
  if (v38)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,(long)v38 << 5,8);
label_105e98ba0:
  if ((*a1)[0] != 1) // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
  else {
    (*a1)[0] = v92;
  }
label_105e977fc:
  if (v43) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v113,(long)v43 * 0x30,8);
    return;
  }
  return;
}
