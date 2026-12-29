// Generated c pseudocode; not original source.
// Address: 0x105ec7414; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsj_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_22InMemoryStorageBackendNtB5_14StorageBackend33history_nearest_reachable_version(unsigned int *a0,char *a1,long *a2,unsigned long *a3,unsigned long *a4,unsigned long a5,unsigned long a6,unsigned long a7) // return-dupe
{
  unsigned int v1; // stack - 0xcd | stack - 0xed | w8 | w9
  unsigned long v2; // tmp
  char v3 [12]; // tmp
  void *v4; // stack - 0x160 | stack - 0x238 | x20 | x21 | x8 | x9
  char v5; // stack - 0xa4
  unsigned short v6; // stack - 0xa3
  char v7; // stack - 0xa1
  char v8; // stack - 0xa0
  undefined6 v9; // stack - 0x9f
  char v10; // stack - 0x99
  char v11; // stack - 0x98
  unsigned int v12; // stack - 0x97
  undefined3 v13; // stack - 0x93
  long v14; // stack - 0x230 | x8
  unsigned long *v15; // d0 | stack - 0x110 | stack - 0xb0 | stack - 0xd0 | x10 | x11 | x19 | x21 | x9
  unsigned long *v16; // stack - 0x1d8 | stack - 0x220 | stack - 0x240 | x21 | x28 | x8
  char v17 [16]; // q0 | ram 0x10993c138 | stack - 0x210 | x10 | x19 | x21 | x22 | x9
  char v18 [16]; // q0 | stack - 0x150 | stack - 0x190 | stack - 0xb0
  unsigned int v19; // stack - 0xa7 | stack - 0xc8
  unsigned long v20; // stack - 0x1c0 | x23 | x24
  unsigned long *v21; // stack - 0x100 | stack - 0x110 | stack - 0x288 | stack - 0x2c8 | stack - 0xb0 | x19 | x8 | x9
  long v22; // stack - 0x1a8 | x8
  long v23; // stack - 0x1f0 | x0 | x8
  long v24; // stack - 0x128 | x10 | x8
  unsigned long *v25; // stack - 0x218 | x0 | x8
  unsigned long *v26; // stack - 0xb0 | stack - 0xd0 | w9 | x17 | x21 | x8
  undefined7 v27; // stack - 0x107
  void *v28; // stack - 0x160 | stack - 0x238 | stack - 0xe8 | x20 | x21 | x8 | x9
  unsigned int v29; // stack - 0xa8 | w0 | w8
  int v30; // w0 | w8
  unsigned long v31; // d0 | stack - 0x1a0 | stack - 0x260 | stack - 0x2a0 | x0 | x14 | x15 | x16 | x19 | x23 | x4
  long *v32; // stack - 0x1d0 | x0 | x19 | x21 | x22
  unsigned char *v33; // stack - 0x2b0 | x0 | x11 | x27
  void *v34; // stack - 0x160 | stack - 0x238 | stack - 0xe0 | x0 | x20 | x21 | x24 | x28 | x8 | x9
  unsigned long v35; // stack - 0x2d8 | x0 | x15 | x25 | x27
  unsigned long *v36; // stack - 0x120 | stack - 0x2d0 | stack - 0x98 | x0 | x14 | x19 | x22 | x8 | x9
  unsigned long v37; // x1
  unsigned long *v38; // x1
  unsigned long *v39; // x1
  char v40; // w8
  long v41; // d0 | stack - 0x108 | stack - 0x170 | stack - 0x1b8 | stack - 0x1f8 | stack - 0x2a8 | x0 | x1 | x12 | x14 | x16 | x19 | x20 | x22 | x24 | x25 | x8
  unsigned long *v42; // stack - 0x260 | stack - 0x2d0 | x14 | x22 | x8 | x9
  unsigned long *v43; // stack - 0xa0 | x24 | x8
  long v44; // d0 | stack - 0x128 | x10 | x15 | x17 | x19 | x22 | x25 | x8 | x9
  long v45; // d0 | stack - 0x118 | stack - 0x1b8 | x10 | x12 | x16 | x21 | x22 | x8 | x9
  unsigned long *v46; // stack - 0x110 | stack - 0x198 | stack - 0x1c8 | stack - 0x228 | stack - 0x248 | stack - 0xb0 | x0 | x1 | x10 | x19 | x22 | x23 | x3 | x8 | x9
  void *v47; // stack - 0x160 | stack - 0x238 | x20 | x21 | x8 | x9
  unsigned long *v48; // stack - 0x110 | stack - 0x238 | stack - 0x248 | stack - 0x2c8 | x10 | x14 | x16 | x2 | x23 | x24 | x8 | x9
  unsigned long *v49; // x8
  unsigned long *v50; // x8
  unsigned long *v51; // x8
  unsigned long *v52; // x8
  unsigned long *v53; // stack - 0x100 | stack - 0x110 | stack - 0x220 | stack - 0x240 | stack - 0x270 | stack - 0x288 | x10 | x19 | x21 | x23 | x24 | x28 | x8 | x9
  unsigned long *v54; // x10 | x15 | x9
  unsigned long *v55; // x9
  unsigned long *v56; // x9
  unsigned long *v57; // x9
  void *v58; // x10
  unsigned long *v59; // x10
  unsigned long *v60; // x10
  void *v61; // x0 | x10 | x24 | x9
  long v62; // x10
  unsigned char v63; // b0 | d0 | h0 | s0 | stack - 0x108 | stack - 0xa8 | stack - 0xc8 | w11 | w21 | w28
  char (*v64)[16]; // x11 | x19
  unsigned char *v65; // x11 | x12
  unsigned char *v66; // stack - 0x2b0 | x0 | x11 | x12 | x27
  unsigned long v67; // x11
  unsigned long v68; // stack - 0x278 | x12
  long v69; // x12
  undefined8 v70; // d1 | q0 | stack - 0x208 | stack - 0xa8 | x0 | x1 | x13 | x19 | x24
  unsigned long v71; // stack - 0x280 | x13
  unsigned long v72; // x15
  unsigned long v73; // d0 | x0 | x14 | x15 | x19 | x27 | x9
  unsigned long *v74; // stack - 0x220 | stack - 0x240 | x20 | x21 | x28 | x8
  unsigned long *v75; // stack - 0x198 | stack - 0x228 | stack - 0x248 | stack - 0xa8 | stack - 0xb0 | stack - 0xd0 | x10 | x2 | x21 | x24 | x3 | x9
  long *v76; // stack - 0x258 | x10 | x14 | x21 | x8
  unsigned long v77; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x260 | stack - 0x2c0 | stack - 0x88 | x11 | x19 | x22 | x24 | x25 | x4 | x8 | x9
  unsigned long *v78; // stack - 0x198 | stack - 0x228 | stack - 0x260 | stack - 0xb0 | x10 | x19 | x23 | x8 | x9
  unsigned long *v79; // x24
  unsigned long v80; // d2 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x260 | stack - 0x88 | x10 | x11 | x13 | x15 | x16 | x17 | x19 | x23 | x25 | x4 | x9
  void *v81; // stack - 0x168 | stack - 0x2b8 | x19 | x25 | x26
  unsigned int *v82; // stack - 0x250 | x26 | x8
  long v83; // x10 | x26 | x8
  long *v84; // x0 | x11 | x22 | x27
  char (*v85)[16]; // x11 | x28
  char v86; // wzr
  char v87 [16]; // d0 | q0
  unsigned char v88; // s0
  unsigned char v89; // s0
  unsigned char v90; // d0
  unsigned char v91; // d0
  unsigned char v92; // d0
  unsigned char v93; // d0
  unsigned char v94; // q0
  unsigned char v95; // q0
  unsigned char v96; // q0
  unsigned char v97; // q0
  unsigned char v98; // q0
  unsigned char v99; // q0
  unsigned char v100; // q0
  unsigned char v101; // q0
  unsigned char v102; // b1
  unsigned char v103; // h1
  unsigned char v104; // s1
  unsigned char v105; // s1
  unsigned char v106; // d1
  unsigned char v107; // d1
  unsigned char v108; // d1
  unsigned char v109; // d1
  unsigned char v110; // q1
  unsigned char v111; // q1
  unsigned char v112; // q1
  unsigned char v113; // q1
  unsigned char v114; // q1
  unsigned char v115; // q1
  unsigned char v116; // q1
  unsigned char v117; // q1
  char v118 [16]; // b2 | d2 | h2 | q2 | s2
  char v119 [16]; // b2 | d2 | h2 | q2 | s2
  char v120 [16]; // d2 | q2 | x1:x0
  unsigned char v121; // b3
  unsigned char v122; // h3
  unsigned char v123; // s3
  unsigned char v124; // s3
  unsigned char v125; // d3
  unsigned char v126; // d3
  unsigned char v127; // d3
  unsigned char v128; // d3
  unsigned char v129; // q3
  unsigned char v130; // q3
  unsigned char v131; // q3
  unsigned char v132; // q3
  unsigned char v133; // q3
  unsigned char v134; // q3
  unsigned char v135; // q3
  unsigned char v136; // q3
  unsigned char v137; // h4
  unsigned char v138; // s4
  unsigned char v139; // s4
  unsigned char v140; // d4
  unsigned char v141; // d4
  unsigned char v142; // d4
  unsigned char v143; // d4
  unsigned char v144; // q4
  unsigned char v145; // q4
  unsigned char v146; // q4
  unsigned char v147; // q4
  unsigned char v148; // q4
  unsigned char v149; // q4
  unsigned char v150; // q4
  unsigned char v151; // q4
  unsigned char v152; // b5
  unsigned char v153; // h5
  unsigned char v154; // s5
  unsigned char v155; // s5
  unsigned char v156; // d5
  unsigned char v157; // d5
  unsigned char v158; // d5
  unsigned char v159; // d5
  unsigned char v160; // q5
  unsigned char v161; // q5
  unsigned char v162; // q5
  unsigned char v163; // q5
  unsigned char v164; // q5
  unsigned char v165; // q5
  unsigned char v166; // q5
  unsigned char v167; // q5
  unsigned char v168; // b7
  unsigned char v169; // h7
  unsigned char v170; // s7
  unsigned char v171; // s7
  unsigned char v172; // d7
  unsigned char v173; // d7
  unsigned char v174; // d7
  unsigned char v175; // d7
  unsigned char v176; // q7
  unsigned char v177; // q7
  unsigned char v178; // q7
  unsigned char v179; // q7
  unsigned char v180; // q7
  unsigned char v181; // q7
  unsigned char v182; // q7
  unsigned char v183; // q7
  unsigned long v184; // stack - 0x2d8 | x25 | x27 | x8
  unsigned long v185; // stack - 0x2a0 | x19 | x23 | x8
  char *v186; // stack - 0x298 | x0 | x22 | x25
  unsigned long v187; // stack - 0x290 | x27 | x6 | x8
  unsigned long v188; // stack - 0x288 | x10 | x20 | x8
  unsigned long v189; // stack - 0x280 | x13 | x9
  unsigned long v190; // stack - 0x278 | x12 | x8
  unsigned long *v191; // stack - 0x270 | x19 | x24
  unsigned long v192; // stack - 0x268 | stack - 0x88 | x28 | x5 | x8
  unsigned long *v193; // stack - 0x198 | stack - 0x248 | x10 | x2 | x24 | x3 | x9
  unsigned long *v194; // stack - 0x228 | x19 | x23 | x9
  unsigned long *v195; // stack - 0x220 | stack - 0x240 | x20 | x21 | x28 | x8
  char v196 [16]; // q1 | ram 0x10993c148 | stack - 0x200 | x20 | x8
  long v197; // stack - 0x1e8 | x1
  long *v198; // stack - 0x1d0 | x0 | x8
  unsigned long *v199; // stack - 0x1c8 | x1 | x22 | x8
  long v200; // stack - 0x1b8 | x20 | x22
  unsigned long v201; // stack - 0x1b0
  unsigned long v202; // stack - 0x1a0 | stack - 0x260 | x22 | x4
  unsigned long *v203; // stack - 0x198 | stack - 0x248 | x23 | x3
  char v204 [16]; // q1 | stack - 0x140 | stack - 0x180 | stack - 0xa0
  long v205; // stack - 0x170 | stack - 0x2a8 | x22 | x24
  void *v206; // stack - 0x168 | stack - 0x2b8 | x19 | x25
  void *v207; // stack - 0x160 | stack - 0x238 | x20 | x21 | x8 | x9
  unsigned int v208; // stack - 0x150 | stack - 0xa7 | w10 | w8
  unsigned int v209; // stack - 0x14c
  unsigned char v210; // stack - 0x148 | w12
  undefined7 v211; // stack - 0x147
  char v212; // stack - 0x140
  unsigned long *v213; // stack - 0x13f | x13 | x2
  unsigned int v214; // stack - 0x137
  undefined3 v215; // stack - 0x133
  unsigned long *v216; // stack - 0x120 | x0 | x14 | x8
  long v217; // stack - 0x118 | x21 | x8
  unsigned char v218; // stack - 0x108 | stack - 0xa8 | w21
  unsigned long *v219; // stack - 0x100 | stack - 0x110 | stack - 0x288 | stack - 0xa0 | x8 | x9
  char v220; // stack - 0xf8
  undefined7 v221; // stack - 0xf7
  unsigned int v222; // stack - 0xa7 | stack - 0xf0 | w10 | w8
  undefined3 v223; // stack - 0xec
  void *v224; // stack - 0xe0 | x0 | x8
  void *v225; // stack - 0x160 | stack - 0x238 | stack - 0xd8 | x20 | x21 | x8 | x9
  unsigned int v226; // stack - 0x14d | stack - 0xc4 | w8
  unsigned long **v227; // stack - 0xa0 | stack - 0xc0 | x8
  char v228; // stack - 0xa1 | stack - 0xb8
  undefined7 v229; // stack - 0xb7
  unsigned int v230; // stack - 0xa7 | stack - 0xa8 | stack - 0xd0 | w12 | w9
  char v231; // stack - 0x14d | stack - 0xa4 | stack - 0xc4 | stack - 0xed
  unsigned short v232; // stack - 0xa3
  char v233; // stack - 0xa1
  char v234; // stack - 0xa0
  undefined6 v235; // stack - 0x9f
  char v236; // stack - 0x99
  char v237; // stack - 0x98 | stack - 0xa1 | stack - 0xb8 | stack - 0xf8
  unsigned int v238; // stack - 0x97
  undefined3 v239; // stack - 0x93
  unsigned long *v240; // stack - 0x90 | x8
  unsigned long v241; // stack - 0x1c0 | stack - 0x268 | stack - 0x88 | x12 | x23 | x24 | x28 | x5 | x8
  unsigned long v242; // stack - 0x80
  unsigned long v243; // stack - 0x2a0 | stack - 0x2d8 | stack - 0x78 | x19 | x23 | x25 | x27 | x8
  
  __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB6_3VecIBU_NtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEEINtB4_18SpecFromIterNestedB13_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2y_5slice4iter4IterNtB19_14HistoryVersionENCNvXsj_NtNtB1b_7storage7backendNtB49_22InMemoryStorageBackendNtB49_14StorageBackend33history_nearest_reachable_version0EE9from_iterB1b_(&v14,a4,&a4[a5 * 5]);
  v41 = (long)v195 * 0x18;
  v75 = &v194[(long)v195 * 3];
  v233 = (char)((unsigned long)v75 >> 0x38);
  v232 = (unsigned short)((unsigned long)v75 >> 0x28);
  v231 = (char)((unsigned long)v75 >> 0x20);
  v230 = (unsigned int)v75;
  v240 = NULL;
  v75 = v194;
  do {
    v78 = v75;
    if (!v41) {
      v25 = NULL;
      v70 = v37;
      goto label_105ec74b8;
    }
    v41 -= 0x18;
    v75 = &v78[3];
  } while (!v78[2]);
  v42 = (unsigned long *)v78[1];
  v36 = &v42[v78[2] * 4];
  v43 = &v42[4];
  v236 = (char)((unsigned long)v43 >> 0x38);
  v235 = (undefined6)((unsigned long)v43 >> 8);
  v234 = SUB81(v43,0);
  v239 = (undefined3)((unsigned long)v36 >> 0x28);
  v238 = (unsigned long)v36 >> 8;
  v237 = SUB81(v36,0);
  v15 = &v78[3];
  *(unsigned __int128 *)v120 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_7flatten7FlattenINtNtNtBc_5slice4iter4IterINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEEENCNvXsd_NtNtB2m_7storage7backendINtB3f_20SqliteStorageBackendNtNtB3h_19rusqlite_connection18RusqliteConnectionENtB3f_14StorageBackend33history_nearest_reachable_versions_0ENtNtNtBa_6traits8iterator8Iterator4foldyNCINvNvB5T_6min_by4foldyNvYyNtNtBc_3cmp3Ord3cmpE0EB2m_(&v15,*v42);
  v70 = SUB168(*(unsigned __int128 *)v120,8);
  v25 = SUB168(*(unsigned __int128 *)v120,0);
label_105ec74b8:
  v77 = a3[1];
  v75 = (unsigned long *)*a3;
  if (a3[4] <= 1) {
    v77 = a3[4];
    v75 = a3;
  }
  if (*a1) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a1,v70,0xffffffff);
    v41 = *(long *)&a1[0x18];
    v44 = *(long *)(v41 + 0x28);
  }
  else {
    *a1 = '\x01';
    v41 = *(long *)&a1[0x18];
    v44 = *(long *)(v41 + 0x28);
  }
  if (v44) {
    v31 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEB1J_(v41 + 0x30,a2);
    v44 = 0;
    v45 = *(long *)(v41 + 0x10);
    v73 = *(unsigned long *)(v41 + 0x18);
    v63 = v31 >> 0x39;
    v31 &= v73;
    *(unsigned long *)v120 = *(unsigned long *)(v45 + v31);
    *(unsigned long *)&v120[8] = 0;
    v80 = CONCAT17(-((unsigned char)(*(unsigned long *)v120 >> 0x38) == v63),CONCAT16(-((unsigned char)(*(unsigned long *)v120 >> 0x30) == v63),CONCAT15(-((unsigned char)(*(unsigned long *)v120 >> 0x28) == v63),CONCAT14(-((unsigned char)(*(unsigned long *)v120 >> 0x20) == v63),CONCAT13(-((unsigned char)(*(unsigned long *)v120 >> 0x18) == v63),CONCAT12(-((unsigned char)(*(unsigned long *)v120 >> 0x10) == v63),CONCAT11(-((unsigned char)(*(unsigned long *)v120 >> 8) == v63),-((unsigned char)*(unsigned long *)v120 == v63)))))))) & 0x8080808080808080;
    while( true ) {
      if (!v80) {
        if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v120,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v120,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v120,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v120,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v120,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v120,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v120,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v120,0) == '\xff')))))))),1) & 1)) {
          v44 += 8;
          v31 = v31 + v44 & v73;
          *(unsigned long *)v120 = *(unsigned long *)(v45 + v31);
          *(unsigned long *)&v120[8] = 0;
          v80 = CONCAT17(-((unsigned char)(*(unsigned long *)v120 >> 0x38) == v63),CONCAT16(-((unsigned char)(*(unsigned long *)v120 >> 0x30) == v63),CONCAT15(-((unsigned char)(*(unsigned long *)v120 >> 0x28) == v63),CONCAT14(-((unsigned char)(*(unsigned long *)v120 >> 0x20) == v63),CONCAT13(-((unsigned char)(*(unsigned long *)v120 >> 0x18) == v63),CONCAT12(-((unsigned char)(*(unsigned long *)v120 >> 0x10) == v63),CONCAT11(-((unsigned char)(*(unsigned long *)v120 >> 8) == v63),-((unsigned char)*(unsigned long *)v120 == v63)))))))) & 0x8080808080808080;
          continue;
        }
        v41 = 0;
label_105ec759c:
        v76 = NULL;
        v78 = v194;
        v74 = v195;
        if (v41)
          v76 = (long *)(v41 + -8);
        goto label_105ec75ac;
      }
      v35 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
      v35 = (v35 & 0xffff0000ffff0000) >> 0x10 | (v35 & 0xffff0000ffff) << 0x10;
      v41 = v45 + (v31 + ((unsigned long)LZCOUNT(v35 >> 0x20 | v35 << 0x20) >> 3) & v73) * -0x18;
      if (a2[1] == *(long *)(v41 + -0x10) && *a2 == *(long *)(v41 + -0x18)) goto label_105ec759c;
      v80 = v80 - 1 & v80;
    }
  }
  v76 = NULL;
  v78 = v194;
  v74 = v195;
label_105ec75ac:
  v194 = v78;
  v195 = v74;
  if (v74) {
    v41 = 0;
    v53 = &v75[v77 * 4];
    v45 = (long)v74 * 0x18;
    v48 = &v78[(long)v74 * 3];
    v70 = 1;
    v46 = &v78[2];
    v44 = v45;
    do {
      v54 = &v46[3];
      if (!*v46) goto label_105ec7618;
      v41 += 1;
      v44 -= 0x18;
      v46 = v54;
    } while (v44);
    v70 = 0;
label_105ec7618:
    v46 = v78;
    do {
      if (!v45) {
        *(unsigned long *)&a0[2] = v70;
        *(long *)&a0[4] = v41;
        *a0 = 0xffffffff;
        if (*a1 != '\x01') goto label_105ec76ac;
        *a1 = v86;
        goto label_105ec76bc;
      }
      v54 = &v46[2];
      v46 = &v46[3];
      v45 -= 0x18;
    } while (!*v54);
    if ((a6 == 1) && (!a7)) goto label_105ec763c;
    v32 = (long *)(*dat_1099fcff8)();
    v189 = v71;
    v190 = v68;
    if (*(char *)&v32[2] != '\x01') { // branch-flip
      *(unsigned __int128 *)v120 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v197 = SUB168(*(unsigned __int128 *)v120,8);
      v23 = SUB168(*(unsigned __int128 *)v120,0);
      v32[1] = v197;
      *(char *)&v32[2] = 1;
    }
    else {
      v23 = *v32;
      v197 = v32[1];
    }
    v70 = 0;
    *v32 = v23 + 1;
    memcpy(&v17,&dat_10993c138,0x10);
    memcpy(&v196,&dat_10993c148,0x10);
    v80 = (long)v74 * 8;
    if (((unsigned long)v74 >> 0x3d) || (0x7ffffffffffffff9 <= v80)) {
label_105ec7790:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v70,v80);
label_105ec779c:
      v16 = NULL;
      v32 = (long *)0x8;
    }
    else {
      v186 = a1;
      v187 = a7;
      v191 = v53;
      v192 = a6;
      if (!v80) goto label_105ec779c;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v32);
      v70 = 8;
      v32 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v80,8);
      if (!v32) goto label_105ec7790;
      v16 = v74;
    }
    v41 = 0;
    v53 = (unsigned long *)((long)v74 + 0x3fUL >> 6);
    v199 = NULL;
    v198 = v32;
    do {
      v46 = v199;
      v80 = v78[2];
      if (v199 == v16)
        v32 = (long *)__RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v16);
      v198[(long)v46] = v80;
      v199 = (unsigned long *)((long)v46 + 1);
      if (v80) {
        v85 = (char (*)[16])v78[1];
        v64 = &v85[v80 * 2];
        do {
          *(unsigned __int128 *)v18 = *v85;
          *(unsigned __int128 *)v204 = v85[1];
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtCshxvaOLs88l5_5alloc3vec3VecjENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB13_(&v15,v17,v18);
          if ((char)v230 != '\x02') { // branch-flip
            v1 = CONCAT13(v233,CONCAT21(v232,v231));
            v26._0_7_ = CONCAT43(v1,SUB43(v230,1));
            v84 = (long *)*v240;
            v80 = v240[1];
            v73 = v80 & v241;
            v44 = *(long *)((long)v84 + v73);
            v31 = CONCAT17(-(v44 < 0),CONCAT16(-((char)((unsigned long)v44 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v44 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v44 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v44 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v44 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v44 >> 8) < '\0'),-((char)v44 < '\0'))))))));
            if (!v31) {
              v44 = 8;
              do {
                v73 = v73 + v44 & v80;
                v45 = *(long *)((long)v84 + v73);
                v31 = CONCAT17(-(v45 < 0),CONCAT16(-((char)((unsigned long)v45 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v45 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v45 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v45 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v45 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v45 >> 8) < '\0'),-((char)v45 < '\0'))))))));
                v44 += 8;
              } while (!v31);
            }
            v31 = (v31 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v31 & 0x5555555555555555) << 1;
            v31 = (v31 & 0xcccccccccccccccc) >> 2 | (v31 & 0x3333333333333333) << 2;
            v31 = (v31 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v31 & 0xf0f0f0f0f0f0f0f) << 4;
            v31 = (v31 & 0xff00ff00ff00ff00) >> 8 | (v31 & 0xff00ff00ff00ff) << 8;
            v31 = (v31 & 0xffff0000ffff0000) >> 0x10 | (v31 & 0xffff0000ffff) << 0x10;
            v31 = v73 + ((unsigned long)LZCOUNT(v31 >> 0x20 | v31 << 0x20) >> 3) & v80;
            v73 = ((char *)v84)[v31];
            if ('\0' <= ((char *)v84)[v31]) {
              v44 = *v84;
              v73 = CONCAT17(-(v44 < 0),CONCAT16(-((char)((unsigned long)v44 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v44 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v44 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v44 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v44 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v44 >> 8) < '\0'),-((char)v44 < '\0'))))))));
              v73 = (v73 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v73 & 0x5555555555555555) << 1;
              v73 = (v73 & 0xcccccccccccccccc) >> 2 | (v73 & 0x3333333333333333) << 2;
              v73 = (v73 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v73 & 0xf0f0f0f0f0f0f0f) << 4;
              v73 = (v73 & 0xff00ff00ff00ff00) >> 8 | (v73 & 0xff00ff00ff00ff) << 8;
              v73 = (v73 & 0xffff0000ffff0000) >> 0x10 | (v73 & 0xffff0000ffff) << 0x10;
              v31 = (unsigned long)LZCOUNT(v73 >> 0x20 | v73 << 0x20) >> 3;
              v73 = ((unsigned char *)v84)[v31];
            }
            v63 = v241 >> 0x38;
            ((unsigned char *)v84)[v31] = v63 >> 1;
            ((unsigned char *)v84)[(v31 - 8 & v80) + 8] = v63 >> 1;
            v84 = &v84[v31 * -7];
            v84[-7] = (long)v15;
            *(char *)&v84[-6] = v230;
            *(unsigned int *)((long)v84 + -0x2f) = (unsigned int)v26;
            ((unsigned int *)v84)[-0xb] = v1;
            v84[-5] = CONCAT17(v236,CONCAT61(v235,v234));
            v84[-4] = CONCAT35(v239,CONCAT41(v238,v237));
            v84[-3] = 0;
            v84[-2] = 8;
            v84[-1] = 0;
            *(long *)v87 = v240[2] - (v73 & 1);
            *(long *)&v87[8] = v240[3] + 1;
            *(char (*)[16])&v240[2] = *(unsigned __int128 *)v87;
            v32 = &v84[-3];
            v44 = v84[-1];
            if (v44 == *v32) {
label_105ec7824:
              v32 = (long *)__RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(v32);
            }
          }
          else {
            v84 = (long *)CONCAT17(v236,CONCAT61(v235,v234));
            v32 = &v84[-3];
            v44 = v84[-1];
            if (v44 == *v32) goto label_105ec7824;
          }
          v85 = &v85[2];
          *(long *)(v84[-2] + v44 * 8) = v41;
          v84[-1] = v44 + 1;
        } while (v85 != v64);
      }
      v78 = &v78[3];
      v41 += 1;
    } while (v78 != v48);
    v20 = 0;
    v201 = 0;
    v193 = v75;
    if (v77) {
      v78 = (unsigned long *)((long)v53 << 3);
label_105ec79ac:
      v48 = v75;
      while( true ) {
        v46 = &v75[4];
        v75 = (unsigned long *)*v75;
        if ((v25 <= v75) && (v63 = *(unsigned char *)&v48[1], v63 != 2)) break;
        v75 = v46;
        v48 = v46;
        if (v46 == v191) goto label_105ec7b80;
      }
      v15 = *(unsigned long **)*(char (*)[12])((long)v48 + 9U);
      v70 = *(unsigned long *)((long)v48 + 0x11);
      v3 = *(char (*)[12])((long)v48 + 9U);
      v235 = (undefined6)(v48[3] >> 0x10);
      v234 = (char)(v48[3] >> 8);
      v233 = (char)((unsigned long)v70 >> 0x38);
      v232 = (unsigned short)((unsigned long)v70 >> 0x28);
      v231 = (char)((unsigned long)v70 >> 0x20);
      v230 = (unsigned int)v70;
      v227 = (unsigned long **)CONCAT26(v232,CONCAT15(v231,SUB125(v3,7)));
      v226 = SUB124(v3,3);
      v229 = (undefined7)(CONCAT62(v235,CONCAT11(v234,v233)) >> 8);
      v228 = v233;
      v19 = CONCAT31(SUB123(v3,0),v63);
      v77 = v20;
      v26 = v75;
      v193 = v48;
      if (v20) {
        v80 = 0x10;
        v41 = v200;
        if (!(v63 & 1))
          v80 = 0x14;
        while( true ) {
          v31 = *(unsigned short *)(v77 + 0x272);
          v81 = (void *)(v77 + 9);
          v44 = v31 << 5;
          v73 = 0xffffffffffffffff;
          do {
            if (!v44) goto label_105ec7ac0;
            v46 = *(unsigned long **)((long)v81 + -9);
            v40 = v46 < v75;
            if (v75 < v46)
              v40 = '\xff';
            if ((v75 == v46) && (v40 = v63 - ((char *)v81)[-1], !v40)) {
              v29 = memcmp((void *)((long)&v19 + 1),v81,v80);
              v32 = (long *)(unsigned long)v29;
              v40 = 0 < (int)v29;
              if ((int)v29 <= -1)
                v40 = '\xff';
            }
            v81 = &((char *)v81)[0x20];
            v73 += 1;
            v44 -= 0x20;
          } while (v40 == '\x01');
          v31 = v73;
          if (v40 != '\xff') goto label_105ec7b70;
label_105ec7ac0:
          if (!v41) goto label_105ec7ae4;
          v41 -= 1;
          v77 = *(unsigned long *)(v77 + v31 * 8 + 0x278);
        }
      }
      goto label_105ec7aec;
    }
label_105ec7b80:
    v15 = NULL;
    v233 = 0;
    v232 = 0;
    v231 = 0;
    v230 = 8;
    v236 = 0;
    v235 = 0;
    v234 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(__RINvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_elemINtB5_3VecjENtB3_12SpecFromElem9from_elemNtNtB7_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v22,&v15,v74));
    v33 = (unsigned char *)__RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v74,1);
    v75 = a4;
    v53 = v74;
    if (!v33) {
label_105ec8a8c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v53);
      v48 = v51;
label_105ec8a98:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v78,0x10993c468);
label_105ec8aac:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v74,0x10993c350);
      v74 = v53;
label_105ec8ac0:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v74,v74,0x10993c368);
      v46 = v56;
label_105ec8ad4:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v74,0x10993c498);
      v46 = v57;
label_105ec8ae8:
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v75,0x10993c4b0);
label_105ec8afc:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v78);
      v53 = v52;
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v193,0x10993c480); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(v18,&v20);
    if (v205 != -1) {
      v77 = 0;
label_105ec7be0:
      v4 = v207;
      v81 = v206;
      v41 = v205;
      v78 = (unsigned long *)0x8;
      v211 = SUB167(*(unsigned __int128 *)v18,9);
      v210 = SUB161(*(unsigned __int128 *)v18,8);
      v209 = SUB164(*(unsigned __int128 *)v18,4);
      v208 = SUB164(*(unsigned __int128 *)v18,0);
      v215 = SUB163(*(unsigned __int128 *)v204,0xd);
      v214 = SUB164(*(unsigned __int128 *)v204,9);
      v213 = SUB168(*(unsigned __int128 *)v204,1);
      v212 = SUB161(*(unsigned __int128 *)v204,0);
      if (*(unsigned long *)&v196[8]) {
        v73 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEB1J_(&v23,v18);
        v75 = v203;
        v31 = v202;
        v44 = 0;
        v63 = v73 >> 0x39;
        v73 &= *(unsigned long *)&v17[8];
        v70 = *(unsigned long *)(*(unsigned long *)v17 + v73);
        v80 = CONCAT17(-((unsigned char)((unsigned long)v70 >> 0x38) == v63),CONCAT16(-((unsigned char)((unsigned long)v70 >> 0x30) == v63),CONCAT15(-((unsigned char)((unsigned long)v70 >> 0x28) == v63),CONCAT14(-((unsigned char)((unsigned long)v70 >> 0x20) == v63),CONCAT13(-((unsigned char)((unsigned long)v70 >> 0x18) == v63),CONCAT12(-((unsigned char)((unsigned long)v70 >> 0x10) == v63),CONCAT11(-((unsigned char)((unsigned long)v70 >> 8) == v63),-((unsigned char)v70 == v63))))))));
        while( true ) {
          v80 &= 0x8080808080808080;
          if (v80) {
            if (v210 & 1) { // branch-flip
              do {
                v35 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
                v35 = (v35 & 0xffff0000ffff0000) >> 0x10 | (v35 & 0xffff0000ffff) << 0x10;
                v45 = *(unsigned long *)v17 + (v73 + ((unsigned long)LZCOUNT(v35 >> 0x20 | v35 << 0x20) >> 3) & *(unsigned long *)&v17[8]) * -0x38;
                if (((CONCAT44(v209,v208) == *(long *)(v45 + -0x38)) && (*(unsigned char *)(v45 + -0x30) == v210)) && (v34 = *(void **)(v45 + -0x2f), v213 == *(unsigned long **)(v45 + -0x27) && (void *)CONCAT17(v212,v211) == v34)) goto label_105ec7d7c;
                v80 = v80 - 1 & v80;
              } while (v80);
            }
            else {
              do {
                v35 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
                v35 = (v35 & 0xffff0000ffff0000) >> 0x10 | (v35 & 0xffff0000ffff) << 0x10;
                v45 = *(unsigned long *)v17 + (v73 + ((unsigned long)LZCOUNT(v35 >> 0x20 | v35 << 0x20) >> 3) & *(unsigned long *)&v17[8]) * -0x38;
                if ((CONCAT44(v209,v208) == *(long *)(v45 + -0x38)) && (*(unsigned char *)(v45 + -0x30) == v210)) {
                  v34 = (void *)CONCAT17(v212,v211);
                  a4 = *(unsigned long **)(v45 + -0x27);
                  a5 = v214;
                  if ((v34 == *(void **)(v45 + -0x2f) && v213 == a4) && a5 == *(unsigned int *)(v45 + -0x1f)) goto label_105ec7d7c;
                }
                v80 = v80 - 1 & v80;
              } while (v80);
            }
          }
          if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v70 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v70 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v70 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v70 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v70 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v70 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v70 >> 8) == '\xff'),-((char)v70 == '\xff')))))))),1) & 1) break;
          v44 += 8;
          v73 = v73 + v44 & *(unsigned long *)&v17[8];
          v70 = *(unsigned long *)(*(unsigned long *)v17 + v73);
          v80 = CONCAT17(-((unsigned char)((unsigned long)v70 >> 0x38) == v63),CONCAT16(-((unsigned char)((unsigned long)v70 >> 0x30) == v63),CONCAT15(-((unsigned char)((unsigned long)v70 >> 0x28) == v63),CONCAT14(-((unsigned char)((unsigned long)v70 >> 0x20) == v63),CONCAT13(-((unsigned char)((unsigned long)v70 >> 0x18) == v63),CONCAT12(-((unsigned char)((unsigned long)v70 >> 0x10) == v63),CONCAT11(-((unsigned char)((unsigned long)v70 >> 8) == v63),-((unsigned char)v70 == v63))))))));
        }
      }
      v24 = 0;
      v216 = (unsigned long *)0x8;
      v217 = 0;
      goto label_105ec7d48;
    }
label_105ec8624:
    v46 = NULL;
    v66 = v33;
    do {
      v65 = &v66[1];
      if (*v66 & 1) {
        v75 = a4;
        v78 = v203;
        if (v46 < v203) {
          v48 = NULL;
          v41 = v202 + (long)v46 * 0x18;
          v54 = (unsigned long *)(v202 + 0x10);
          while( true ) {
            if (v46 != v48) {
              if (v74 <= v48) goto label_105ec8a44;
              if (((v33[(long)v48] == 1) && ((unsigned long)v48 >> 6 < *(unsigned long *)(v41 + 0x10))) && (*(unsigned long *)(*(long *)(v41 + 8) + ((unsigned long)v48 >> 6) * 8) >> ((unsigned long)v48 & 0x3f) & 1)) {
                v53 = v74;
                if (v203 <= v48) goto label_105ec8a98;
                if ((*v54 <= (unsigned long)v46 >> 6) || (!(*(unsigned long *)(v54[-1] + ((unsigned long)v46 >> 6) * 8) >> ((unsigned long)v46 & 0x3f) & 1))) goto label_105ec8640;
              }
            }
            v48 = (unsigned long *)((long)v48 + 1);
            v54 = &v54[3];
            if (v74 == v48) goto label_105ec884c;
          }
        }
        v48 = NULL;
        goto label_105ec8824;
      }
label_105ec8640:
      v46 = (unsigned long *)((long)v46 + 1);
      v66 = v65;
    } while (v65 != &v33[(long)v74]);
    *(unsigned long *)&a0[2] = v189;
    *(unsigned long *)&a0[4] = v190;
    *a0 = 0xffffffff;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v74,1);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecIBw_jEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(&v22);
    if (v22)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v202,v22 * 0x18,8);
    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtB8_3vec3VecyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&v20);
    if (v16)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,(long)v16 << 3,8);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtCshxvaOLs88l5_5alloc3vec3VecjEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v17);
    goto label_105ec89f4;
  }
label_105ec763c:
  *(unsigned long *)&a0[2] = 0;
  *a0 = 0xffffffff;
  if (*a1 == '\x01') {
    *a1 = v86;
    goto label_105ec76bc;
  }
  goto label_105ec76ac;
label_105ec7ae4:
  v185 = v31;
label_105ec7aec:
  v209._0_3_ = (undefined3)((unsigned int)v226 >> 8);
  v208 = CONCAT13((char)v226,SUB43(v19,1));
  v230 = CONCAT31(SUB43(v19,1),v63);
  v233 = (char)((unsigned int)v226 >> 0x18);
  v232 = (unsigned short)((unsigned int)v226 >> 8);
  v231 = (char)v226;
  v236 = (char)((unsigned long)v227 >> 0x38);
  v235 = (undefined6)((unsigned long)v227 >> 8);
  v234 = SUB81(v227,0);
  v239 = (undefined3)((undefined7)v229 >> 0x20);
  v238 = (unsigned int)v229;
  v237 = v228;
  v240 = &v20;
  v242 = 0;
  v243 = v185;
  v15 = v75;
  v241 = v77;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v32);
  v41 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v78,8);
  if (!v41) goto label_105ec8afc;
  v27 = (undefined7)((unsigned long)v41 >> 8);
  v218 = v41;
  v21 = v53;
  v219 = v53;
  v32 = (long *)__RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBd_3vec3VecyEE12insert_entryB1n_(v18,&v15,&v21);
label_105ec7b70:
  v75 = &v48[4];
  if (v75 == v191) goto label_105ec7b80;
  goto label_105ec79ac;
label_105ec7d7c:
  if (*(long *)(v45 + -8)) {
    v44 = *(long *)(v45 + -8) << 3;
    v53 = *(unsigned long **)(v45 + -0x10);
    do {
      v48 = &v53[1];
      v34 = (void *)(*v53 >> 6);
      if (v4 <= v34) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v34,v4,0x10993c2f0);
        v75 = a4;
        v48 = v50;
        goto label_105ec8a44;
      }
      *(unsigned long *)((long)v81 + (long)v34 * 8) = *(unsigned long *)((long)v81 + (long)v34 * 8) | 1L << (*v53 & 0x3f);
      v44 -= 8;
      v53 = v48;
    } while (v44);
  }
  v24 = 0;
  v216 = (unsigned long *)0x8;
  v217 = 0;
  v44 = *(long *)(v45 + -8);
  if (v44) {
    v188 = 8;
    v48 = *(unsigned long **)(v45 + -0x10);
    v82 = (unsigned int *)((long)v4 * 8);
    v193 = v203;
    v53 = v48;
    do {
      v78 = &v53[1];
      v53 = (unsigned long *)*v53;
      if (v75 <= v53) goto label_105ec8a58;
      v32 = (long *)(v31 + (long)v53 * 0x18);
      v47 = (void *)v32[2];
      if (v47) { // branch-flip
        if (v4 <= v47)
          v47 = v4;
        v46 = v199;
        v45 = v217;
        if (v4) {
          v61 = (void *)v32[1];
          if ((8 <= v47) && ((void *)((long)v81 + (long)v47 * 8) <= v61 || (void *)((long)v61 + (long)v47 * 8) <= v81)) {
            v58 = (void *)((unsigned long)v47 & 0xffffffffffffff8);
            v80 = (unsigned long)v47 & 0xffffffffffffff8;
            v85 = (char (*)[16])((long)v61 + 0x20);
            v66 = &((unsigned char *)v81)[0x20];
            do {
              v63 = v66[-0x1f];
              v88 = v66[-0x1e];
              v89 = v66[-0x1d];
              v90 = v66[-0x1c];
              v91 = v66[-0x1b];
              v92 = v66[-0x1a];
              v93 = v66[-0x19];
              v94 = v66[-0x18];
              v95 = v66[-0x17];
              v96 = v66[-0x16];
              v97 = v66[-0x15];
              v98 = v66[-0x14];
              v99 = v66[-0x13];
              v100 = v66[-0x12];
              v101 = v66[-0x11];
              v102 = v66[-0x10];
              v103 = v66[-0xf];
              v104 = v66[-0xe];
              v105 = v66[-0xd];
              v106 = v66[-0xc];
              v107 = v66[-0xb];
              v108 = v66[-10];
              v109 = v66[-9];
              v110 = v66[-8];
              v111 = v66[-7];
              v112 = v66[-6];
              v113 = v66[-5];
              v114 = v66[-4];
              v115 = v66[-3];
              v116 = v66[-2];
              v117 = v66[-1];
              v65 = &v66[0x40];
              v121 = v66[0x10];
              v122 = v66[0x11];
              v123 = v66[0x12];
              v124 = v66[0x13];
              v125 = v66[0x14];
              v126 = v66[0x15];
              v127 = v66[0x16];
              v128 = v66[0x17];
              v129 = v66[0x18];
              v130 = v66[0x19];
              v131 = v66[0x1a];
              v132 = v66[0x1b];
              v133 = v66[0x1c];
              v134 = v66[0x1d];
              v135 = v66[0x1e];
              v136 = v66[0x1f];
              v137 = v85[-2][1];
              v138 = v85[-2][2];
              v139 = v85[-2][3];
              v140 = v85[-2][4];
              v141 = v85[-2][5];
              v142 = v85[-2][6];
              v143 = v85[-2][7];
              v144 = v85[-2][8];
              v145 = v85[-2][9];
              v146 = v85[-2][10];
              v147 = v85[-2][0xb];
              v148 = v85[-2][0xc];
              v149 = v85[-2][0xd];
              v150 = v85[-2][0xe];
              v151 = v85[-2][0xf];
              v152 = v85[-1][0];
              v153 = v85[-1][1];
              v154 = v85[-1][2];
              v155 = v85[-1][3];
              v156 = v85[-1][4];
              v157 = v85[-1][5];
              v158 = v85[-1][6];
              v159 = v85[-1][7];
              v160 = v85[-1][8];
              v161 = v85[-1][9];
              v162 = v85[-1][10];
              v163 = v85[-1][0xb];
              v164 = v85[-1][0xc];
              v165 = v85[-1][0xd];
              v166 = v85[-1][0xe];
              v167 = v85[-1][0xf];
              v168 = v85[1][0];
              v169 = v85[1][1];
              v170 = v85[1][2];
              v171 = v85[1][3];
              v172 = v85[1][4];
              v173 = v85[1][5];
              v174 = v85[1][6];
              v175 = v85[1][7];
              v176 = v85[1][8];
              v177 = v85[1][9];
              v178 = v85[1][10];
              v179 = v85[1][0xb];
              v180 = v85[1][0xc];
              v181 = v85[1][0xd];
              v182 = v85[1][0xe];
              v183 = v85[1][0xf];
              v118[0] = (*v85)[0] & *v66;
              v118[1] = (*v85)[1] & v66[1];
              v118[2] = (*v85)[2] & v66[2];
              v118[3] = (*v85)[3] & v66[3];
              v118[4] = (*v85)[4] & v66[4];
              v118[5] = (*v85)[5] & v66[5];
              v118[6] = (*v85)[6] & v66[6];
              v118[7] = (*v85)[7] & v66[7];
              v118[8] = (*v85)[8] & v66[8];
              v118[9] = (*v85)[9] & v66[9];
              v118[10] = (*v85)[10] & v66[10];
              v118[0xb] = (*v85)[0xb] & v66[0xb];
              v118[0xc] = (*v85)[0xc] & v66[0xc];
              v118[0xd] = (*v85)[0xd] & v66[0xd];
              v118[0xe] = (*v85)[0xe] & v66[0xe];
              v118[0xf] = (*v85)[0xf] & v66[0xf];
              v85[-2][0] = v85[-2][0] & v66[-0x20];
              v85[-2][1] = v137 & v63;
              v85[-2][2] = v138 & v88;
              v85[-2][3] = v139 & v89;
              v85[-2][4] = v140 & v90;
              v85[-2][5] = v141 & v91;
              v85[-2][6] = v142 & v92;
              v85[-2][7] = v143 & v93;
              v85[-2][8] = v144 & v94;
              v85[-2][9] = v145 & v95;
              v85[-2][10] = v146 & v96;
              v85[-2][0xb] = v147 & v97;
              v85[-2][0xc] = v148 & v98;
              v85[-2][0xd] = v149 & v99;
              v85[-2][0xe] = v150 & v100;
              v85[-2][0xf] = v151 & v101;
              v85[-1][0] = v152 & v102;
              v85[-1][1] = v153 & v103;
              v85[-1][2] = v154 & v104;
              v85[-1][3] = v155 & v105;
              v85[-1][4] = v156 & v106;
              v85[-1][5] = v157 & v107;
              v85[-1][6] = v158 & v108;
              v85[-1][7] = v159 & v109;
              v85[-1][8] = v160 & v110;
              v85[-1][9] = v161 & v111;
              v85[-1][10] = v162 & v112;
              v85[-1][0xb] = v163 & v113;
              v85[-1][0xc] = v164 & v114;
              v85[-1][0xd] = v165 & v115;
              v85[-1][0xe] = v166 & v116;
              v85[-1][0xf] = v167 & v117;
              v64 = &v85[4];
              *v85 = *(unsigned __int128 *)v118;
              v85[1][0] = v168 & v121;
              v85[1][1] = v169 & v122;
              v85[1][2] = v170 & v123;
              v85[1][3] = v171 & v124;
              v85[1][4] = v172 & v125;
              v85[1][5] = v173 & v126;
              v85[1][6] = v174 & v127;
              v85[1][7] = v175 & v128;
              v85[1][8] = v176 & v129;
              v85[1][9] = v177 & v130;
              v85[1][10] = v178 & v131;
              v85[1][0xb] = v179 & v132;
              v85[1][0xc] = v180 & v133;
              v85[1][0xd] = v181 & v134;
              v85[1][0xe] = v182 & v135;
              v85[1][0xf] = v183 & v136;
              v80 -= 8;
              v85 = v64;
              v66 = v65;
            } while (v80);
            if (v47 == v58) goto label_105ec81b4;
          }
          else {
            v58 = NULL;
          }
          v83 = (long)v47 - (long)v58;
          v54 = (unsigned long *)((long)v61 + (long)v58 * 8);
          v59 = (unsigned long *)((long)v81 + (long)v58 * 8);
          do {
            v60 = &v59[1];
            v55 = &v54[1];
            *v54 = *v54 & *v59;
            v83 -= 1;
            v54 = v55;
            v59 = v60;
          } while (v83);
        }
      }
      else {
        v46 = v75;
        v80 = v31;
        if ((unsigned long)v4 & 0xe000000000000000 || (unsigned int *)0x7ffffffffffffff8 < v82) {
          v188 = 0;
label_105ec86ec:
          v31 = v80;
          v75 = v46;
          v70 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v188,v82);
          goto label_105ec86f8;
        }
        if (v82) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(v34);
          v34 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v82,8);
          if (!v34) goto label_105ec86ec;
          v47 = v4;
          v61 = v34;
        }
        else {
          v47 = NULL;
          v61 = (void *)0x8;
        }
        if (v4)
          v34 = memcpy(v61,v81,(unsigned long)v82);
        if (*v32)
          v34 = (void *)__RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32[1],*v32 << 3,8);
        *v32 = (long)v47;
        v32[1] = (long)v61;
        v32[2] = (long)v4;
        v46 = v199;
        v45 = v217;
      }
label_105ec81b4:
      v199 = v46;
      v217 = v45;
      if (v46 <= v53) goto label_105ec8a6c;
      v198[(long)v53] = v198[(long)v53] + -1;
      if (v46 <= v53) goto label_105ec8a7c;
      if (!v198[(long)v53]) {
        if (v74 <= v53) goto label_105ec8aac;
        v33[(long)v53] = 1;
        if (v45 == v24)
          v34 = (void *)__RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime2io12scheduled_io11ScheduledIoEE8grow_oneB1b_(&v24);
        v216[v45] = (unsigned long)v53;
        v217 = v45 + 1;
      }
      v53 = v78;
    } while (v78 != &v48[v44]);
    v78 = (unsigned long *)0x8;
    if (v217) {
      v36 = v216;
label_105ec8574:
      v42 = &v36[1];
      v53 = (unsigned long *)*v36;
      v36 = v216;
      v44 = v24;
      if (v53 < v75) {
        v46 = NULL;
        v80 = (unsigned long)v53 >> 6;
        v73 = (unsigned long)v53 & 0x3f;
        v45 = v31 + (long)v53 * 0x18;
        v48 = (unsigned long *)(v31 + 0x10);
        while( true ) {
          if (((v53 != v46) && ((unsigned long)v46 >> 6 < *(unsigned long *)(v45 + 0x10))) && (*(unsigned long *)(*(long *)(v45 + 8) + ((unsigned long)v46 >> 6) * 8) >> ((unsigned long)v46 & 0x3f) & 1)) {
            if (v74 <= v46) goto label_105ec8ad4;
            if (v33[(long)v46] != 1) goto label_105ec8608;
            if (v75 <= v46) goto label_105ec8ae8;
            if ((*v48 <= v80) || (!(*(unsigned long *)(v48[-1] + v80 * 8) >> v73 & 1))) goto label_105ec8608;
          }
          v46 = (unsigned long *)((long)v46 + 1);
          v48 = &v48[3];
          if (v74 == v46) goto label_105ec8700;
        }
      }
      if (!(!v53 && (unsigned long *)((long)v53 + 1) == v74)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v193,0x10993c480);
      }
      goto label_105ec88b0;
    }
label_105ec8610:
    a4 = v75;
    a5 = v31;
    if (v24) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v216,v24 << 3,8);
      a4 = v75;
      a5 = v31;
    }
  }
label_105ec7d48:
  v13 = v239;
  v12 = v238;
  v11 = v237;
  v10 = v236;
  v9 = v235;
  v8 = v234;
  v7 = v233;
  v6 = v232;
  v5 = v231;
  v29 = v230;
  v75 = v15;
  v77 += 1;
  v231 = SUB161(*(unsigned __int128 *)v18,0xc); // branch-flip
  v233 = SUB161(*(unsigned __int128 *)v18,0xf);
  v232 = SUB162(*(unsigned __int128 *)v18,0xd);
  v230 = SUB164(*(unsigned __int128 *)v18,8);
  v15 = SUB168(*(unsigned __int128 *)v18,0);
  v234 = SUB161(*(unsigned __int128 *)v204,0);
  v236 = SUB161(*(unsigned __int128 *)v204,7);
  v237 = SUB161(*(unsigned __int128 *)v204,8);
  v239 = SUB163(*(unsigned __int128 *)v204,0xd);
  v238 = SUB164(*(unsigned __int128 *)v204,9);
  v235 = SUB166(*(unsigned __int128 *)v204,1);
  if (v192 & 1) {
    if (v187 < v77 || !(v187 - v77)) {
      *(unsigned long *)&a0[2] = 0;
      *a0 = 0xffffffff;
      v15 = v75;
      v230 = v29;
      v231 = v5;
      v232 = v6;
      v233 = v7;
      v234 = v8;
      v235 = v9;
      v236 = v10;
      goto label_105ec88d8;
    }
    v240 = (unsigned long *)0x1;
    v241 = v187 - v77;
  }
  else {
    v240 = NULL;
    v241 = v192;
  }
  if (v76) {
    v44 = *v76;
    if (*(long *)(v44 + 0x168)) {
      v35 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdEB1J_(v44 + 0x170,&v15);
      v45 = 0;
      v83 = *(long *)(v44 + 0x150);
      v73 = *(unsigned long *)(v44 + 0x158);
      v63 = v35 >> 0x39;
      v35 &= v73;
      v70 = *(unsigned long *)(v83 + v35);
      v80 = CONCAT17(-((unsigned char)((unsigned long)v70 >> 0x38) == v63),CONCAT16(-((unsigned char)((unsigned long)v70 >> 0x30) == v63),CONCAT15(-((unsigned char)((unsigned long)v70 >> 0x28) == v63),CONCAT14(-((unsigned char)((unsigned long)v70 >> 0x20) == v63),CONCAT13(-((unsigned char)((unsigned long)v70 >> 0x18) == v63),CONCAT12(-((unsigned char)((unsigned long)v70 >> 0x10) == v63),CONCAT11(-((unsigned char)((unsigned long)v70 >> 8) == v63),-((unsigned char)v70 == v63))))))));
      v75 = a4;
      v31 = a5;
      while( true ) {
        v80 &= 0x8080808080808080;
        if (v80) {
          if (v230 & 1) { // branch-flip
            do {
              v2 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
              v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
              v44 = v83 + (v35 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v73) * -200;
              if (((v15 == *(unsigned long **)(v44 + -200)) && (*(char *)(v44 + -0xc0) == (char)v230)) && (CONCAT17(v237,CONCAT16(v236,v235)) == *(long *)(v44 + -0xb7) && CONCAT17(v234,CONCAT16(v233,CONCAT24(v232,CONCAT13(v231,SUB43(v230,1))))) == *(long *)(v44 + -0xbf))) goto label_105ec81bc;
              v80 = v80 - 1 & v80;
            } while (v80);
          }
          else {
            do {
              v2 = (v80 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v80 >> 7 & 0xff00ff00ff00ff) << 8;
              v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
              v44 = v83 + (v35 + ((unsigned long)LZCOUNT(v2 >> 0x20 | v2 << 0x20) >> 3) & v73) * -200;
              if ((v15 == *(unsigned long **)(v44 + -200)) && ((unsigned int)*(unsigned char *)(v44 + -0xc0) == (v230 & 0xff))) {
                v75 = *(unsigned long **)(v44 + -0xb7);
                v31 = v238;
                if ((CONCAT17(v234,CONCAT16(v233,CONCAT24(v232,CONCAT13(v231,SUB43(v230,1))))) == *(long *)(v44 + -0xbf) && (unsigned long *)CONCAT17(v237,CONCAT16(v236,v235)) == v75) && v31 == *(unsigned int *)(v44 + -0xaf)) goto label_105ec81bc;
              }
              v80 = v80 - 1 & v80;
            } while (v80);
          }
        }
        a4 = v75;
        a5 = v31;
        if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v70 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v70 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v70 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v70 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v70 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v70 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v70 >> 8) == '\xff'),-((char)v70 == '\xff')))))))),1) & 1) break;
        v45 += 8;
        v35 = v35 + v45 & v73;
        v70 = *(unsigned long *)(v83 + v35);
        v80 = CONCAT17(-((unsigned char)((unsigned long)v70 >> 0x38) == v63),CONCAT16(-((unsigned char)((unsigned long)v70 >> 0x30) == v63),CONCAT15(-((unsigned char)((unsigned long)v70 >> 0x28) == v63),CONCAT14(-((unsigned char)((unsigned long)v70 >> 0x20) == v63),CONCAT13(-((unsigned char)((unsigned long)v70 >> 0x18) == v63),CONCAT12(-((unsigned char)((unsigned long)v70 >> 0x10) == v63),CONCAT11(-((unsigned char)((unsigned long)v70 >> 8) == v63),-((unsigned char)v70 == v63))))))));
      }
    }
  }
label_105ec8548:
  if (v41)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v41 << 3,8);
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBb_3vec3VecyEE8pop_lastB1b_(v18,&v20);
  if (v205 == -1) goto label_105ec8624;
  goto label_105ec7be0;
label_105ec8608:
  v36 = v42;
  if (v42 == &v216[v217]) goto label_105ec8610;
  goto label_105ec8574;
label_105ec81bc:
  v80 = *(unsigned long *)(v44 + -0x20);
  v26 = *(unsigned long **)(unsigned long *)(v44 + -0x28);
  if (*(unsigned long *)(v44 + -8) <= 1) {
    v80 = *(unsigned long *)(v44 + -8);
    v26 = (unsigned long *)(v44 + -0x28);
  }
  v226 = (unsigned int)((unsigned long)&v26[v80 * 4] >> 0x20);
  v19 = SUB84(&v26[v80 * 4],0);
  v227 = &v25;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2n_6copied6CopiedINtNtNtB2r_5slice4iter4IterB11_EENCNCNCNvXsj_NtNtB15_7storage7backendNtB4i_22InMemoryStorageBackendNtB4i_14StorageBackend33history_nearest_reachable_versions1_0s_00EE9from_iterB15_(&v21,&v26);
  v48 = v21;
  v36 = (unsigned long *)CONCAT71(v27,v218);
  if (v219) {
    v44 = (long)v219 * 4;
    v188 = (long)v4 * 8;
    v42 = v36;
    do {
      v63 = *(unsigned char *)&v42[1];
      if (v63 == 2) break;
      v46 = (unsigned long *)*v42;
      v219 = SUB168(*(char (*)[16])((long)v42 + 9),7);
      v27 = SUB167(*(char (*)[16])((long)v42 + 9),0);
      v221 = (undefined7)((unsigned long)v42[3] >> 8);
      v220 = (char)v42[3];
      v80 = v20;
      v21 = v46;
      v218 = v63;
      if (v20) {
        v193 = (unsigned long *)0x10;
        v45 = v200;
        if (!(v63 & 1))
          v193 = (unsigned long *)0x14;
label_105ec82b8:
        v35 = *(unsigned short *)(v80 + 0x272);
        v34 = (void *)(v80 + 9);
        v83 = v35 << 5;
        v73 = 0xffffffffffffffff;
        v43 = (unsigned long *)(v80 + 0x160);
        do {
          v79 = v43;
          if (!v83) goto label_105ec8354;
          v78 = *(unsigned long **)((long)v34 + -9);
          v40 = v78 < v46;
          if (v46 < v78)
            v40 = '\xff';
          if ((v46 == v78) && (v40 = v63 - ((char *)v34)[-1], !v40)) {
            v30 = memcmp(&v27,v34,(unsigned long)v193);
            v40 = 0 < v30;
            if (v30 <= -1)
              v40 = '\xff';
          }
          v34 = &((char *)v34)[0x20];
          v43 = &v79[3];
          v73 += 1;
          v83 -= 0x20;
        } while (v40 == '\x01');
        v35 = v73;
        if (!v40) {
          v47 = (void *)*v43;
          v34 = v4;
          if (v47 <= v4)
            v34 = v47;
          if (v34) {
            v47 = (void *)v79[2];
            if (8 <= v34) { // branch-flip
              if ((void *)((long)v81 + (long)v34 * 8) <= v47 || (void *)((long)v47 + (long)v34 * 8) <= v81) { // branch-flip
                v61 = (void *)((unsigned long)v34 & 0xfffffffffffffff8);
                v80 = (unsigned long)v34 & 0xfffffffffffffff8;
                v85 = (char (*)[16])((long)v47 + 0x20);
                v66 = &((unsigned char *)v81)[0x20];
                do {
                  v63 = v66[-0x1f];
                  v88 = v66[-0x1e];
                  v89 = v66[-0x1d];
                  v90 = v66[-0x1c];
                  v91 = v66[-0x1b];
                  v92 = v66[-0x1a];
                  v93 = v66[-0x19];
                  v94 = v66[-0x18];
                  v95 = v66[-0x17];
                  v96 = v66[-0x16];
                  v97 = v66[-0x15];
                  v98 = v66[-0x14];
                  v99 = v66[-0x13];
                  v100 = v66[-0x12];
                  v101 = v66[-0x11];
                  v102 = v66[-0x10];
                  v103 = v66[-0xf];
                  v104 = v66[-0xe];
                  v105 = v66[-0xd];
                  v106 = v66[-0xc];
                  v107 = v66[-0xb];
                  v108 = v66[-10];
                  v109 = v66[-9];
                  v110 = v66[-8];
                  v111 = v66[-7];
                  v112 = v66[-6];
                  v113 = v66[-5];
                  v114 = v66[-4];
                  v115 = v66[-3];
                  v116 = v66[-2];
                  v117 = v66[-1];
                  v65 = &v66[0x40];
                  v121 = v66[0x10];
                  v122 = v66[0x11];
                  v123 = v66[0x12];
                  v124 = v66[0x13];
                  v125 = v66[0x14];
                  v126 = v66[0x15];
                  v127 = v66[0x16];
                  v128 = v66[0x17];
                  v129 = v66[0x18];
                  v130 = v66[0x19];
                  v131 = v66[0x1a];
                  v132 = v66[0x1b];
                  v133 = v66[0x1c];
                  v134 = v66[0x1d];
                  v135 = v66[0x1e];
                  v136 = v66[0x1f];
                  v137 = v85[-2][1];
                  v138 = v85[-2][2];
                  v139 = v85[-2][3];
                  v140 = v85[-2][4];
                  v141 = v85[-2][5];
                  v142 = v85[-2][6];
                  v143 = v85[-2][7];
                  v144 = v85[-2][8];
                  v145 = v85[-2][9];
                  v146 = v85[-2][10];
                  v147 = v85[-2][0xb];
                  v148 = v85[-2][0xc];
                  v149 = v85[-2][0xd];
                  v150 = v85[-2][0xe];
                  v151 = v85[-2][0xf];
                  v152 = v85[-1][0];
                  v153 = v85[-1][1];
                  v154 = v85[-1][2];
                  v155 = v85[-1][3];
                  v156 = v85[-1][4];
                  v157 = v85[-1][5];
                  v158 = v85[-1][6];
                  v159 = v85[-1][7];
                  v160 = v85[-1][8];
                  v161 = v85[-1][9];
                  v162 = v85[-1][10];
                  v163 = v85[-1][0xb];
                  v164 = v85[-1][0xc];
                  v165 = v85[-1][0xd];
                  v166 = v85[-1][0xe];
                  v167 = v85[-1][0xf];
                  v168 = v85[1][0];
                  v169 = v85[1][1];
                  v170 = v85[1][2];
                  v171 = v85[1][3];
                  v172 = v85[1][4];
                  v173 = v85[1][5];
                  v174 = v85[1][6];
                  v175 = v85[1][7];
                  v176 = v85[1][8];
                  v177 = v85[1][9];
                  v178 = v85[1][10];
                  v179 = v85[1][0xb];
                  v180 = v85[1][0xc];
                  v181 = v85[1][0xd];
                  v182 = v85[1][0xe];
                  v183 = v85[1][0xf];
                  v119[0] = (*v85)[0] | *v66;
                  v119[1] = (*v85)[1] | v66[1];
                  v119[2] = (*v85)[2] | v66[2];
                  v119[3] = (*v85)[3] | v66[3];
                  v119[4] = (*v85)[4] | v66[4];
                  v119[5] = (*v85)[5] | v66[5];
                  v119[6] = (*v85)[6] | v66[6];
                  v119[7] = (*v85)[7] | v66[7];
                  v119[8] = (*v85)[8] | v66[8];
                  v119[9] = (*v85)[9] | v66[9];
                  v119[10] = (*v85)[10] | v66[10];
                  v119[0xb] = (*v85)[0xb] | v66[0xb];
                  v119[0xc] = (*v85)[0xc] | v66[0xc];
                  v119[0xd] = (*v85)[0xd] | v66[0xd];
                  v119[0xe] = (*v85)[0xe] | v66[0xe];
                  v119[0xf] = (*v85)[0xf] | v66[0xf];
                  v85[-2][0] = v85[-2][0] | v66[-0x20];
                  v85[-2][1] = v137 | v63;
                  v85[-2][2] = v138 | v88;
                  v85[-2][3] = v139 | v89;
                  v85[-2][4] = v140 | v90;
                  v85[-2][5] = v141 | v91;
                  v85[-2][6] = v142 | v92;
                  v85[-2][7] = v143 | v93;
                  v85[-2][8] = v144 | v94;
                  v85[-2][9] = v145 | v95;
                  v85[-2][10] = v146 | v96;
                  v85[-2][0xb] = v147 | v97;
                  v85[-2][0xc] = v148 | v98;
                  v85[-2][0xd] = v149 | v99;
                  v85[-2][0xe] = v150 | v100;
                  v85[-2][0xf] = v151 | v101;
                  v85[-1][0] = v152 | v102;
                  v85[-1][1] = v153 | v103;
                  v85[-1][2] = v154 | v104;
                  v85[-1][3] = v155 | v105;
                  v85[-1][4] = v156 | v106;
                  v85[-1][5] = v157 | v107;
                  v85[-1][6] = v158 | v108;
                  v85[-1][7] = v159 | v109;
                  v85[-1][8] = v160 | v110;
                  v85[-1][9] = v161 | v111;
                  v85[-1][10] = v162 | v112;
                  v85[-1][0xb] = v163 | v113;
                  v85[-1][0xc] = v164 | v114;
                  v85[-1][0xd] = v165 | v115;
                  v85[-1][0xe] = v166 | v116;
                  v85[-1][0xf] = v167 | v117;
                  v64 = &v85[4];
                  *v85 = *(unsigned __int128 *)v119;
                  v85[1][0] = v168 | v121;
                  v85[1][1] = v169 | v122;
                  v85[1][2] = v170 | v123;
                  v85[1][3] = v171 | v124;
                  v85[1][4] = v172 | v125;
                  v85[1][5] = v173 | v126;
                  v85[1][6] = v174 | v127;
                  v85[1][7] = v175 | v128;
                  v85[1][8] = v176 | v129;
                  v85[1][9] = v177 | v130;
                  v85[1][10] = v178 | v131;
                  v85[1][0xb] = v179 | v132;
                  v85[1][0xc] = v180 | v133;
                  v85[1][0xd] = v181 | v134;
                  v85[1][0xe] = v182 | v135;
                  v85[1][0xf] = v183 | v136;
                  v80 -= 8;
                  v85 = v64;
                  v66 = v65;
                } while (v80);
                if (v34 == v61) goto label_105ec8254;
              }
              else {
                v61 = NULL;
              }
            }
            else {
              v61 = NULL;
            }
            v45 = (long)v34 - (long)v61;
            v78 = (unsigned long *)((long)v47 + (long)v61 * 8);
            v53 = (unsigned long *)((long)v81 + (long)v61 * 8);
            do {
              v54 = &v53[1];
              v46 = &v78[1];
              *v78 = *v78 | *v53;
              v45 -= 1;
              v78 = v46;
              v53 = v54;
            } while (v45);
          }
          goto label_105ec8254;
        }
label_105ec8354:
        if (v45) goto label_105ec8358;
        v184 = v35;
      }
      v70 = 0;
      v1 = ((unsigned int *)v42)[3];
      v223 = (undefined3)((unsigned int)v1 >> 8);
      v222 = *(unsigned int *)((long)v42 + 9);
      v230._1_3_ = (undefined3)v222;
      v230 = CONCAT31(SUB43(v230,1),v63);
      ((char *)&v222)[3] = (char)((unsigned int)v222 >> 0x18);
      v233 = (char)((unsigned int)v1 >> 0x18);
      v232 = (unsigned short)((unsigned int)v1 >> 8);
      v231 = ((char *)&v222)[3];
      v236 = (char)((unsigned long)v219 >> 0x38);
      v235 = (undefined6)((unsigned long)v219 >> 8);
      v234 = SUB81(v219,0);
      v239 = (undefined3)((undefined7)v221 >> 0x20);
      v238 = (unsigned int)v221;
      v237 = v220;
      v240 = &v20;
      v242 = 0;
      v243 = v184;
      v78 = (unsigned long *)0x8;
      v82 = a0;
      v53 = v74;
      v15 = v46;
      v241 = v80;
      if ((unsigned long)v4 & 0xe000000000000000 || 0x7ffffffffffffff8 < v188) goto label_105ec86f8;
      if (v188) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
        v34 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v188,8);
        v70 = 8;
        if (!v34) goto label_105ec86f8;
        v28 = v4;
      }
      else {
        v28 = NULL;
        v34 = (void *)0x8;
      }
      v225 = NULL;
      v224 = v34;
      if (v4) {
        memcpy(v34,v81,v188);
        v225 = v4;
      }
      __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtBd_3vec3VecyEE12insert_entryB1n_(&v26,&v15,&v28);
label_105ec8254:
      v42 = &v42[4];
    } while (v42 != &v36[v44]);
  }
  a4 = v75;
  a5 = v31;
  if (v48) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,(long)v48 << 5,8);
    a4 = v75;
    a5 = v31;
  }
  goto label_105ec8548;
label_105ec8358:
  v45 -= 1;
  v80 = *(unsigned long *)(v80 + v35 * 8 + 0x278);
  goto label_105ec82b8;
label_105ec86f8:
  v36 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v70,v188);
  v53 = v49;
  v44 = v62;
  v80 = v67;
  v45 = v69;
  v73 = v72;
  a0 = v82;
  v74 = v53;
label_105ec8700:
  if (!v53) {
label_105ec88b0:
    v53 = NULL;
    goto label_105ec88b8;
  }
  v46 = NULL;
  v48 = (unsigned long *)(v31 + 0x10);
  goto label_105ec8728;
  while( true ) {
    v46 = (unsigned long *)((long)v46 + 1);
    v48 = &v48[3];
    if (v53 == v46) break;
label_105ec8728:
    if (v74 == v46) goto label_105ec8ac0;
    if (((v33[(long)v46] == 1) && ((unsigned long)v46 >> 6 < *(unsigned long *)(v45 + 0x10))) && ((*(unsigned long *)(*(long *)(v45 + 8) + ((unsigned long)v46 >> 6) * 8) >> ((unsigned long)v46 & 0x3f) & 1 && ((v80 < *v48 && (*(unsigned long *)(v48[-1] + v80 * 8) & 1L << (v73 & 0x3f))))))) {
      v53 = v46;
      break;
    }
  }
label_105ec88b8:
  *(unsigned long *)&a0[2] = 1;
  *(unsigned long **)&a0[4] = v53;
  *a0 = 0xffffffff;
  v11 = v237;
  v12 = v238;
  v13 = v239;
  if (v44) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v44 << 3,8);
    v11 = v237;
    v12 = v238;
    v13 = v239;
  }
label_105ec88d8:
  v239 = v13;
  v238 = v12;
  v237 = v11;
  if (v41)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v41 << 3,8);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v74,1);
  v77 = v202;
  goto label_105ec8904;
label_105ec8a44:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v48,v74,0x10993c438);
  v53 = v74;
label_105ec8a58:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v75,0x10993c308);
  v46 = v38;
label_105ec8a6c:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v46,0x10993c320);
  v46 = v39;
label_105ec8a7c:
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v53,v46,0x10993c338);
  goto label_105ec8a8c;
label_105ec8824:
  do {
    if (v46 != v48) {
      if (v74 <= v48) goto label_105ec8a44;
      if (v33[(long)v48] & 1) {
        v46 = (unsigned long *)__RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v203,0x10993c450);
        break;
      }
    }
    v48 = (unsigned long *)((long)v48 + 1);
  } while (v74 != v48);
label_105ec884c:
  *(unsigned long *)&a0[2] = 1;
  *(unsigned long **)&a0[4] = v46;
  *a0 = 0xffffffff;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v74,1);
  v77 = v202;
label_105ec8904:
  if (v203) {
    v36 = (unsigned long *)(v77 + 8);
    do {
      if (v36[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v36,v36[-1] << 3,8);
      v36 = &v36[3];
      v203 = (unsigned long *)((long)v203 + -1);
    } while (v203);
  }
  if (v22)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,v22 * 0x18,8);
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdINtNtB8_3vec3VecyEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB18_(&v20);
  if (v16)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,(long)v16 << 3,8);
  v70 = *(unsigned long *)&v17[8];
  if (*(unsigned long *)&v17[8]) {
    if (*(unsigned long *)&v196[8]) {
      v32 = (long *)(*(unsigned long *)v17 + 8);
      v41 = *(long *)*(unsigned long *)v17;
      v77 = CONCAT17(-(0 <= v41),CONCAT16(-('\0' <= (char)((unsigned long)v41 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v41 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v41 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v41 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v41 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v41 >> 8)),-('\0' <= (char)v41)))))))) & 0x8080808080808080;
      v76 = (long *)*(unsigned long *)v17;
      v41 = *(unsigned long *)&v196[8];
      do {
        while (!v77) {
          v84 = &v32[1];
          v44 = *v32;
          v76 = &v76[-0x38];
          v77 = CONCAT17(-(0 <= v44),CONCAT16(-('\0' <= (char)((unsigned long)v44 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v44 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v44 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v44 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v44 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v44 >> 8)),-('\0' <= (char)v44)))))))) & 0x8080808080808080;
          v32 = v84;
        }
        v80 = (v77 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v77 >> 7 & 0xff00ff00ff00ff) << 8;
        v80 = (v80 & 0xffff0000ffff0000) >> 0x10 | (v80 & 0xffff0000ffff) << 0x10;
        v30 = (unsigned long)LZCOUNT(v80 >> 0x20 | v80 << 0x20) >> 3;
        if (v76[-v30 * 7L + -3])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76[-v30 * 7L + -2],v76[-v30 * 7L + -3] << 3,8);
        v77 = v77 - 1 & v77;
        v41 -= 1;
      } while (v41);
    }
    v41 = v70 * 0x39 + 0x41;
    if (v41)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v17 + v70 * -0x38 + -0x38,v41,8);
  }
label_105ec89f4:
  a1 = v186; // branch-flip
  if (*v186 != '\x01') {
label_105ec76ac:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a1,0);
    v78 = v194;
    v74 = v195;
  }
  else {
    *v186 = v86;
    v78 = v194;
    v74 = v195;
  }
label_105ec76bc:
  if (v74) {
    v75 = &v78[1];
    do {
      if (v75[-1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v75,v75[-1] << 5,8);
      v75 = &v75[3];
      v74 = (unsigned long *)((long)v74 + -1);
    } while (v74);
  }
  if (!v14)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v14 * 0x18,8);
  return;
}
