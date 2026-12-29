// Generated c pseudocode; not original source.
// Address: 0x105c5b3f0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13resolve_cycleB7_(void *a0,long *a1) // return-dupe
{
  unsigned long *v1; // x28 | x8
  long v2; // stack - 0x150 | x1
  char (*v3)[16]; // stack - 0x3c8 | x19 | x8
  char v4; // stack - 0x1a8 | w9
  char v5; // w22
  unsigned long *v6; // x0 | x9
  char v7 [16]; // q0 | stack - 0x170 | stack - 0x328 | stack - 0x329 | stack - 0x330 | stack - 0x331
  char v8 [16]; // q0 | stack - 0x180 | stack - 0x1a7 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1e0
  char v9 [16]; // q1 | stack - 0x170 | stack - 0x197 | stack - 0x198 | stack - 0x19f | stack - 0x1a0 | stack - 0x1d0
  char v10 [16]; // d0 | d1 | q0 | q1 | stack - 0x110 | stack - 0x118 | stack - 0x131 | stack - 0x138 | stack - 0x139 | stack - 0x140 | stack - 0x197 | stack - 0x198 | stack - 0x19f | stack - 0x1a0 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x350 | x23
  char v11 [16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x128 | stack - 0x141 | stack - 0x143 | stack - 0x144 | stack - 0x148 | stack - 0x150 | stack - 0x1a7 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x360 | x22 | x25
  char v12 [16]; // q0 | stack - 0x141 | stack - 0x143 | stack - 0x144 | stack - 0x148 | stack - 0x150 | stack - 0x1d0 | stack - 0x220
  unsigned int v13; // stack - 0x148 | stack - 0x17d | w8 | w9
  char v14 [16]; // q0 | q1 | stack - 0x138 | stack - 0x139 | stack - 0x140 | stack - 0x150 | stack - 0x198 | stack - 0x1e0 | stack - 0x230 | stack - 0x2e8
  char v15 [16]; // q0 | q1 | q2 | ram 0x1099311b0 | stack - 0x119 | stack - 0x120 | stack - 0x121 | stack - 0x128 | stack - 0x230 | stack - 0x3a0 | stack - 0x3e0
  char v16 [16]; // q0 | q1 | q3 | ram 0x1099311c0 | stack - 0x110 | stack - 0x111 | stack - 0x118 | stack - 0x220 | stack - 0x390 | stack - 0x3f0
  char v17; // stack - 0x141 | stack - 0x198 | stack - 0x331
  undefined7 v18; // stack - 0x140 | stack - 0x197 | stack - 0x338
  undefined7 v19; // stack - 0x330
  unsigned char v20; // stack - 0x329
  undefined7 v21; // stack - 0x328
  long v22; // d0 | stack - 0x1c0 | stack - 0x2e0
  unsigned long v23; // q0 | stack - 0x258 | stack - 0x2d8 | stack - 0xa8
  unsigned long v24; // d0 | q1 | stack - 0x248 | stack - 0x2d0 | stack - 0x98
  unsigned long v25; // q0 | stack - 0x240 | stack - 0x2c8 | stack - 0x90 | x8
  unsigned long v26; // d0 | stack - 0x1b0 | stack - 0x2c0
  long v27; // q0 | stack - 0x190 | stack - 0x2b8
  unsigned long v28; // stack - 0x110 | stack - 0x2b0
  unsigned long v29; // stack - 0x100 | stack - 0x2a8
  unsigned long v30; // stack - 0x2a0 | stack - 0xf8
  unsigned long v31; // stack - 0x298 | stack - 0xf0
  unsigned long v32; // stack - 0x290 | stack - 0xe8
  unsigned long v33; // stack - 0x288 | stack - 0xe0
  unsigned long v34; // stack - 0x280 | stack - 0xd8
  unsigned long v35; // stack - 0x278 | stack - 0xd0
  unsigned long v36; // stack - 0x270 | stack - 0xc8
  unsigned long v37; // stack - 0x260 | stack - 0xc0
  unsigned long v38; // stack - 0x258 | stack - 0xb0
  long *v39; // stack - 0x250 | stack - 0xa0
  unsigned long v40; // stack - 0x248 | stack - 0xa8
  unsigned long v41; // stack - 0x240 | stack - 0x98
  long v42; // stack - 0x160 | stack - 0x210
  long v43; // stack - 0x150 | stack - 0x1c0
  unsigned long v44; // stack - 0x1b0 | stack - 0x90
  undefined7 v45; // stack - 0x1a7
  char v46; // stack - 0x1a0
  undefined7 v47; // stack - 0x19f
  char v48; // stack - 0x198
  undefined7 v49; // stack - 0x197
  long v50; // stack - 0x108 | stack - 0x190 | x8
  long v51; // stack - 0x160 | stack - 0x88
  char v52; // stack - 0x144
  unsigned short v53; // stack - 0x143
  char v54; // stack - 0x141
  undefined7 v55; // stack - 0x140
  char v56; // stack - 0x139
  undefined7 v57; // stack - 0x138
  char v58; // stack - 0x131
  undefined7 v59; // stack - 0x130
  char v60; // stack - 0x129
  undefined7 v61; // stack - 0x128
  char v62; // stack - 0x121
  undefined7 v63; // stack - 0x120
  unsigned char v64; // stack - 0x119
  undefined7 v65; // stack - 0x118
  char v66; // stack - 0x111
  long v67; // d0 | d1 | stack - 0x150 | stack - 0x1a7 | stack - 0x300 | x10
  char v68 [16]; // d0 | d1 | q0 | q1 | q2 | ram 0x1099311b0 | stack - 0x1a7 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1e0 | stack - 0x300 | stack - 0x3a0 | stack - 0x3e0 | w8 | w9 | x10
  long v69; // d0 | stack - 0x300 | stack - 0x3c0 | x9
  unsigned long v70; // d0 | stack - 0x1b0 | stack - 0x300 | x10
  char v71 [16]; // q1 | q2 | ram 0x1099311b0 | stack - 0x3a0 | stack - 0x3e0
  char v72 [16]; // q0 | stack - 0x147 | stack - 0x178 | stack - 0x17d | stack - 0x180 | stack - 0x230 | stack - 0x368 | w8 | w9 | x24
  unsigned long v73; // stack - 0x378 | x8
  char v74 [16]; // q1 | q2 | ram 0x1099311b0 | stack - 0x320 | stack - 0x3a0 | stack - 0x3e0 | x9
  char v75 [40]; // stack - 0x208
  char v76 [16]; // q0 | stack - 0x1b0 | stack - 0x230
  unsigned long v77; // d0 | stack - 0x100
  char v78 [16]; // d0 | q0 | stack - 0x1e0
  undefined7 v79; // stack - 0x128
  long *v80; // d0 | stack - 0xa0 | x8
  long *v81; // q0 | stack - 0xb8 | x8
  long v82; // d0 | stack - 0x130 | stack - 0x190 | stack - 0x2e0 | x8
  long v83; // d0 | q0 | stack - 0x108 | stack - 0x128 | stack - 0x150 | stack - 0x1a7 | stack - 0x338 | stack - 0x340 | tmp_ldxn | x0 | x1 | x10 | x15 | x20 | x22 | x27 | x8
  unsigned int v84; // w0
  unsigned long *v85; // x0 | x21 | x22 | x28 | x8 | x9
  long *v86; // stack - 0x268 | stack - 0xb8 | x0 | x8
  long v87; // d0 | stack - 0x130 | stack - 0x1c0 | stack - 0x2e0 | stack - 0x338 | stack - 0x370 | stack - 0x88 | tmp_ldxn | x0 | x20 | x22 | x8 | x9
  unsigned long *v88; // x8
  char (*v89)[16]; // stack - 0x3c8 | x19 | x8 | x9
  long *v90; // q0 | stack - 0x268 | stack - 0xb8 | x20 | x8
  unsigned long v91; // d0 | d1 | q0 | q1 | q2 | stack - 0x110 | stack - 0x1b0 | stack - 0x2c0 | stack - 0x300 | stack - 0xa8 | x10
  undefined8 v92; // d0 | d1 | q0 | stack - 0x128 | stack - 0x148 | stack - 0x2d8 | stack - 0x360 | stack - 0x408 | stack - 0x428 | stack - 0x90 | x10 | x12 | x25
  unsigned long v93; // d0 | stack - 0x368 | stack - 0x80 | x14 | x8
  unsigned long v94; // d0 | stack - 0x368 | stack - 0x78 | x15 | x16 | x26 | x27
  char (*v95)[16]; // stack - 0x3c8 | x19 | x8
  unsigned long v96; // stack - 0x178 | stack - 0x368 | stack - 0x80 | x10 | x19 | x24 | x8
  char (*v97)[16]; // x25
  unsigned long v98; // stack - 0x368 | stack - 0x78 | x13 | x26 | x27
  long *v99; // d0 | d1 | stack - 0x250 | stack - 0xa0 | x0 | x11 | x26
  undefined8 v100; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0x2d0 | stack - 0x358 | stack - 0x400 | stack - 0x420 | stack - 0xc0 | x10 | x11 | x22 | x9
  unsigned long v101; // d0 | d3 | q0 | stack - 0x100 | stack - 0x2a8 | stack - 0xf8
  unsigned long v102; // d0 | q0 | stack - 0x298 | stack - 0xe8 | stack - 0xf0
  unsigned long v103; // d0 | q1 | stack - 0x288 | stack - 0xd8 | stack - 0xe0
  unsigned long v104; // d0 | q1 | stack - 0x278 | stack - 0xc8 | stack - 0xd0
  unsigned long v105; // d0 | stack - 0x110 | stack - 0x260 | stack - 0xb0
  char v106 [16]; // d0 | q0 | stack - 0x180
  long v107; // d0 | stack - 0x150 | stack - 0x210 | stack - 0x370 | stack - 0x88 | x20 | x8
  undefined8 v108; // d0 | d1 | d2 | q0 | q1 | stack - 0x118 | stack - 0x148 | stack - 0x19f | stack - 0x2c8 | stack - 0x2e8 | stack - 0x350 | stack - 0xb0 | x23
  unsigned long v109; // d0 | q0 | q2 | stack - 0x100 | stack - 0x148 | stack - 0x2b0 | stack - 0x98
  unsigned long v110; // d0 | q0 | q3 | stack - 0x2a0 | stack - 0xf0 | stack - 0xf8
  unsigned long v111; // d1 | q0 | stack - 0x290 | stack - 0xe0 | stack - 0xe8
  unsigned long v112; // d1 | q0 | stack - 0x280 | stack - 0xd0 | stack - 0xd8
  unsigned long v113; // d0 | q0 | stack - 0x270 | stack - 0xc0 | stack - 0xc8
  unsigned long v114; // stack - 0x408 | stack - 0x428 | x10 | x11 | x12
  unsigned long v115; // stack - 0x400 | stack - 0x420 | x10 | x11 | x9
  unsigned long v116; // stack - 0x418 | x10 | x9
  long *v117; // stack - 0x410 | x10
  long v118; // q0 | stack - 0x2f8 | stack - 0x3b8 | x9
  unsigned long v119; // d1 | stack - 0x2f0 | stack - 0x3b0
  unsigned long v120; // q1 | stack - 0x2e8 | stack - 0x3a8
  char v121 [16]; // q0 | q3 | ram 0x1099311c0 | stack - 0x390 | stack - 0x3f0
  long v122; // stack - 0x370 | stack - 0x88 | x20 | x8
  unsigned long v123; // stack - 0x178 | stack - 0x368 | stack - 0x78 | stack - 0x80 | x19 | x24 | x27 | x8
  long v124; // d0 | d1 | q1 | stack - 0x108 | stack - 0x190 | stack - 0x210 | stack - 0x2b8 | stack - 0x340 | x8
  undefined7 v125; // stack - 0x128 | stack - 0x338
  char v126; // stack - 0x121 | stack - 0x331
  undefined7 v127; // stack - 0x120 | stack - 0x330
  unsigned char v128; // stack - 0x119 | stack - 0x329
  undefined7 v129; // stack - 0x118 | stack - 0x328
  char v130 [16]; // q0 | q3 | ram 0x1099311c0 | stack - 0x310 | stack - 0x390 | stack - 0x3f0
  char v131 [16]; // d0 | d1 | q0 | q1 | q3 | ram 0x1099311c0 | stack - 0x19f | stack - 0x1a0 | stack - 0x1d0 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x390 | stack - 0x3f0
  unsigned long v132; // d0 | q0 | stack - 0x128 | stack - 0x1e0 | stack - 0x2d8
  unsigned long v133; // d0 | d1 | q0 | stack - 0x120 | stack - 0x1d8 | stack - 0x2d0
  unsigned long v134; // d1 | q0 | q1 | stack - 0x118 | stack - 0x1d0 | stack - 0x2c8
  unsigned long v135; // d0 | d1 | q1 | stack - 0x110 | stack - 0x1c8 | stack - 0x2c0
  long v136; // q0 | q1 | stack - 0x108 | stack - 0x1c0 | stack - 0x2b8 | stack - 0x340 | x8
  unsigned long v137; // stack - 0x2b0
  unsigned long v138; // stack - 0x2a8
  unsigned long v139; // stack - 0x2a0
  unsigned long v140; // stack - 0x298
  unsigned long v141; // stack - 0x290
  unsigned long v142; // stack - 0x288
  unsigned long v143; // stack - 0x280
  unsigned long v144; // stack - 0x278
  unsigned long v145; // stack - 0x270
  long *v146; // stack - 0x268
  unsigned long v147; // stack - 0x260
  unsigned long v148; // stack - 0x258
  long *v149; // stack - 0x250
  unsigned long v150; // stack - 0x248
  unsigned long v151; // stack - 0x240
  char v152 [16]; // q1 | stack - 0x1a0 | stack - 0x220
  long v153; // stack - 0x108 | stack - 0x190 | stack - 0x210 | x8
  char v154 [16]; // d1 | q1 | stack - 0x1d0
  long v155; // stack - 0x1c0 | x8
  char v156; // stack - 0x1a8 | w9
  undefined7 v157; // stack - 0x1a7
  char v158; // stack - 0x1a0
  undefined7 v159; // stack - 0x19f
  char v160; // stack - 0x141 | stack - 0x198
  undefined7 v161; // stack - 0x140 | stack - 0x197
  long v162; // stack - 0x190 | stack - 0x210 | x8
  char v163 [16]; // q1 | stack - 0x170 | stack - 0x220
  long v164; // stack - 0x160 | stack - 0x190 | stack - 0x210 | x8
  unsigned int v165; // stack - 0x148 | stack - 0x180 | w9
  char v166; // stack - 0x144
  unsigned short v167; // stack - 0x143
  char v168; // stack - 0x141
  undefined7 v169; // stack - 0x140
  char v170; // stack - 0x139
  undefined7 v171; // stack - 0x138
  char v172; // stack - 0x131
  undefined7 v173; // stack - 0x130
  char v174; // stack - 0x129
  char v175; // stack - 0x121
  undefined7 v176; // stack - 0x120
  unsigned char v177; // stack - 0x119
  undefined7 v178; // stack - 0x118
  char v179; // stack - 0x111
  unsigned long v180; // d0 | stack - 0x110
  long v181; // q0 | stack - 0x108 | x8
  unsigned long v182; // q0 | stack - 0xf8 | w8
  unsigned long v183; // d0 | stack - 0xf0
  unsigned long v184; // q0 | stack - 0xe8
  unsigned long v185; // d0 | stack - 0xe0
  unsigned long v186; // q0 | stack - 0xd8
  unsigned long v187; // d0 | stack - 0xd0
  unsigned long v188; // q0 | stack - 0xc8
  unsigned long v189; // d0 | stack - 0xc0
  unsigned long v190; // d0 | stack - 0xb0
  unsigned long v191; // q0 | stack - 0xa8
  unsigned long v192; // q0 | stack - 0x98
  unsigned long v193; // stack - 0x90 | x10 | x9
  long v194; // stack - 0x370 | stack - 0x88 | x20 | x8
  unsigned long v195; // stack - 0x368 | stack - 0x80 | x8
  unsigned long v196; // stack - 0x368 | stack - 0x78 | x26 | x27
  
  memcpy(&v16,&dat_1099311c0,0x10);
  memcpy(&v15,&dat_1099311b0,0x10);
  v3 = (char (*)[16])a1[1];
  v83 = a1[2];
  memcpy(&v68,&dat_1099311b0,0x10);
  memcpy(&v131,&dat_1099311c0,0x10);
  if (v83) {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v68,v83,&v82,1);
    v95 = v3;
    v87 = v83;
    do {
      v107 = *(long *)*v95;
      v92 = *(unsigned long *)&(*v95)[8];
      v168 = (char)((unsigned long)v92 >> 0x38);
      v167 = (unsigned short)((unsigned long)v92 >> 0x28);
      v166 = (char)((unsigned long)v92 >> 0x20);
      v165 = (unsigned int)v92;
      *(unsigned __int128 *)v14 = v95[1];
      v172 = SUB161(*(unsigned __int128 *)v14,0xf);
      v171 = SUB167(*(unsigned __int128 *)v14,8);
      v170 = SUB161(*(unsigned __int128 *)v14,7);
      v169 = SUB167(*(unsigned __int128 *)v14,0);
      v174 = (char)((unsigned long)*(unsigned long *)v95[2] >> 0x38);
      v173 = (undefined7)*(unsigned long *)v95[2];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v68,&v67);
      v95 = (char (*)[16])&v95[2][8];
      v87 -= 1;
    } while (v87);
  }
  v69 = *(unsigned long *)v68;
  v118 = *(unsigned long *)&v68[8];
  v119 = *(unsigned long *)v131;
  v120 = *(unsigned long *)&v131[8];
  v73 = 0;
  v122 = 8;
  v123 = 0;
  memcpy(&v71,&v15,0x10);
  memcpy(&v121,&v16,0x10);
  if (v83) {
    v97 = (char (*)[16])((long)v3 + v83 * 0x28);
    v95 = v3;
    do {
      v83 = ((long *)a0)[5] + 0x10;
      v89 = v95;
      while( true ) {
        v95 = (char (*)[16])&v89[2][8];
        *(unsigned __int128 *)v68 = *v89;
        *(unsigned __int128 *)v131 = v89[1];
        v87 = *(long *)v89[2];
        v175 = (char)((unsigned long)v83 >> 0x38);
        v79 = (undefined7)v83;
        v177 = 0;
        v176 = 0;
        v165 = CONCAT31(SUB43(v165,1),2);
        v85 = (unsigned long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v67,v68);
        if (v85) break;
        v89 = v95;
        if (v95 == v97) goto label_105c5ba2c;
      }
      v96 = v85[1];
      v6 = (unsigned long *)*v85;
      if ((unsigned long)v85[0xc] <= 1) {
        v96 = v85[0xc];
        v6 = v85;
      }
      if (v96) {
        v85 = v6;
        do {
          while( true ) {
            v1 = &v85[0xc];
            v4 = *(char *)&v85[1];
            if (v4 == '\x02') break;
            v90 = (long *)v85[9];
            v83 = *v90;
            *v90 = v83 + 1;
            if (v83 < 0) {
              (*(void *)SoftwareBreakpoint(1,0x105c5be6c))(); // jump-as-call, return-dupe
              return;
            }
            v92 = v85[10];
            v100 = v85[0xb];
            v176 = (undefined7)((unsigned long)v85[7] >> 8);
            v175 = (char)v85[7];
            v178 = (undefined7)((unsigned long)v85[8] >> 8);
            v177 = (unsigned char)v85[8];
            v173 = (undefined7)((unsigned long)v85[5] >> 8);
            v172 = (char)v85[5];
            v79 = (undefined7)((unsigned long)v85[6] >> 8);
            v174 = (char)v85[6];
            v91 = *v85;
            v83 = *(long *)((long)v85 + 9);
            v108 = *(unsigned long *)((long)v85 + 0x11);
            v169 = (undefined7)((unsigned long)v85[3] >> 8);
            v171 = (undefined7)((unsigned long)v85[4] >> 8);
            v170 = (char)v85[4];
            v168 = (char)((unsigned long)v108 >> 0x38);
            v167 = (unsigned short)((unsigned long)v108 >> 0x28);
            v166 = (char)((unsigned long)v108 >> 0x20);
            v165 = (unsigned int)v108;
            v158 = (char)((unsigned long)v83 >> 0x38);
            v157 = (undefined7)v83;
            v159 = (undefined7)v108;
            v108 = CONCAT71(v169,v168);
            v14[8] = v170;
            *(unsigned long *)v14 = v108;
            memcpy(&v14[9],&v171,7);
            v162 = SUB168(*(unsigned __int128 *)v14,8);
            v18 = v169;
            v17 = v168;
            v5 = *(char *)&v85[1];
            if (v5 != '\x02') {
              v117 = (long *)v85[9];
              v87 = *v117;
              *v117 = v87 + 1;
              if (v87 < 0) {
                (*(void *)SoftwareBreakpoint(1,0x105c5be6c))();
                return;
              }
              v176 = (undefined7)((unsigned long)v85[7] >> 8);
              v175 = (char)v85[7];
              v178 = (undefined7)((unsigned long)v85[8] >> 8);
              v177 = (unsigned char)v85[8];
              v173 = (undefined7)((unsigned long)v85[5] >> 8);
              v172 = (char)v85[5];
              v79 = (undefined7)((unsigned long)v85[6] >> 8);
              v174 = (char)v85[6];
              v116 = *v85;
              v83 = *(long *)((long)v85 + 9);
              v109 = *(unsigned long *)((long)v85 + 0x11);
              v169 = (undefined7)((unsigned long)v85[3] >> 8);
              v171 = (undefined7)((unsigned long)v85[4] >> 8);
              v170 = (char)v85[4];
              v168 = (char)((unsigned long)v109 >> 0x38);
              v167 = (unsigned short)((unsigned long)v109 >> 0x28);
              v166 = (char)((unsigned long)v109 >> 0x20);
              v165 = (unsigned int)v109;
              v114 = v92;
              v115 = v100;
            }
            memcpy(&v68[9],&v157,7);
            v68[8] = v4;
            memcpy(&v131[1],&v159,7);
            v131[0] = v158;
            *(unsigned long *)v68 = v91;
            *(unsigned long *)&v131[8] = v108;
            v82 = v162;
            v132 = *(unsigned long *)v78;
            v133 = *(unsigned long *)&v78[8];
            v134 = *(unsigned long *)v154;
            v135 = *(unsigned long *)&v154[8];
            v136 = v155;
            v127 = v176;
            v129 = v178;
            v128 = v177;
            v10[7] = v170;
            memcpy(&v10,&v169,7);
            memcpy(&v10[8],&v171,7);
            v10[0xf] = v172;
            v124 = CONCAT17(v174,v173);
            v126 = v175;
            v125 = v79;
            *(unsigned int *)&v11[8] = v165;
            *(unsigned long *)v11 = v67;
            v11[0xc] = v166;
            *(unsigned short *)&v11[0xd] = v167;
            v11[0xf] = v168;
            if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(&v69,&v70) & 1) { // branch-flip
              v8[8] = v156;
              *(unsigned long *)v8 = v70;
              memcpy(&v8[9],&v157,7);
              memcpy(&v9[1],&v159,7);
              v9[0] = v158;
              v9[8] = v160;
              memcpy(&v9[9],&v161,7);
              v164 = v162;
              __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc3vec3VecNtB11_9CycleEdgeEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB13_(&v67,v71,v72);
              if ((char)v165 != '\x02') { // branch-flip
                v13 = CONCAT13(v168,CONCAT21(v167,v166));
                *(unsigned int *)&v72[3] = v13;
                memcpy(&v72,(char *)&v165 + 1,3);
                v86 = (long *)CONCAT17(v175,v79);
                v99 = (long *)*v86;
                v98 = v86[1];
                v93 = v98 & CONCAT17(v177,v176);
                v83 = *(long *)((long)v99 + v93);
                v94 = CONCAT17(-(v83 < 0),CONCAT16(-((char)((unsigned long)v83 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v83 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v83 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v83 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v83 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v83 >> 8) < '\0'),-((char)v83 < '\0'))))))));
                if (!v94) {
                  v83 = 8;
                  do {
                    v93 = v93 + v83 & v98;
                    v87 = *(long *)((long)v99 + v93);
                    v94 = CONCAT17(-(v87 < 0),CONCAT16(-((char)((unsigned long)v87 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v87 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v87 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v87 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v87 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v87 >> 8) < '\0'),-((char)v87 < '\0'))))))));
                    v83 += 8;
                  } while (!v94);
                }
                v94 = (v94 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v94 & 0x5555555555555555) << 1;
                v94 = (v94 & 0xcccccccccccccccc) >> 2 | (v94 & 0x3333333333333333) << 2;
                v94 = (v94 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v94 & 0xf0f0f0f0f0f0f0f) << 4;
                v94 = (v94 & 0xff00ff00ff00ff00) >> 8 | (v94 & 0xff00ff00ff00ff) << 8;
                v94 = (v94 & 0xffff0000ffff0000) >> 0x10 | (v94 & 0xffff0000ffff) << 0x10;
                v94 = v93 + ((unsigned long)LZCOUNT(v94 >> 0x20 | v94 << 0x20) >> 3) & v98;
                v93 = ((char *)v99)[v94];
                if ('\0' <= ((char *)v99)[v94]) {
                  v83 = *v99;
                  v93 = CONCAT17(-(v83 < 0),CONCAT16(-((char)((unsigned long)v83 >> 0x30) < '\0'),CONCAT15(-((char)((unsigned long)v83 >> 0x28) < '\0'),CONCAT14(-((char)((unsigned long)v83 >> 0x20) < '\0'),CONCAT13(-((char)((unsigned long)v83 >> 0x18) < '\0'),CONCAT12(-((char)((unsigned long)v83 >> 0x10) < '\0'),CONCAT11(-((char)((unsigned long)v83 >> 8) < '\0'),-((char)v83 < '\0'))))))));
                  v93 = (v93 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v93 & 0x5555555555555555) << 1;
                  v93 = (v93 & 0xcccccccccccccccc) >> 2 | (v93 & 0x3333333333333333) << 2;
                  v93 = (v93 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v93 & 0xf0f0f0f0f0f0f0f) << 4;
                  v93 = (v93 & 0xff00ff00ff00ff00) >> 8 | (v93 & 0xff00ff00ff00ff) << 8;
                  v93 = (v93 & 0xffff0000ffff0000) >> 0x10 | (v93 & 0xffff0000ffff) << 0x10;
                  v94 = (unsigned long)LZCOUNT(v93 >> 0x20 | v93 << 0x20) >> 3;
                  v93 = ((unsigned char *)v99)[v94];
                }
                ((unsigned char *)v99)[v94] = v177 >> 1;
                ((unsigned char *)v99)[(v94 - 8 & v98) + 8] = v177 >> 1;
                v99 = &v99[v94 * -8];
                v99[-8] = v67;
                *(char *)&v99[-7] = v165;
                *(unsigned int *)((long)v99 + -0x37) = *(unsigned int *)v72;
                ((unsigned int *)v99)[-0xd] = v13;
                v99[-6] = CONCAT17(v170,v169);
                v99[-5] = CONCAT17(v172,v171);
                v99[-4] = CONCAT17(v174,v173);
                v99[-3] = 0;
                v99[-2] = 8;
                v99[-1] = 0;
                *(long *)v106 = v86[2] - (v93 & 1);
                *(long *)&v106[8] = v86[3] + 1;
                *(char (*)[16])&v86[2] = *(unsigned __int128 *)v106;
                v86 = &v99[-3];
                v83 = v99[-1];
                if (v83 == *v86) goto label_105c5b8c4;
              }
              else {
                v99 = (long *)CONCAT17(v170,v169);
                v86 = &v99[-3];
                v83 = v99[-1];
                if (v83 == *v86) {
label_105c5b8c4:
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9CycleEdgeE8grow_oneBQ_(v86);
                }
              }
              v85 = (unsigned long *)(v99[-2] + v83 * 200);
              v85[2] = *(unsigned long *)v131;
              v85[3] = *(unsigned long *)&v131[8];
              v85[4] = v82;
              v85[5] = v132;
              v85[6] = v133;
              v85[7] = v134;
              v85[8] = v135;
              v85[9] = v136;
              *v85 = *(unsigned long *)v68;
              v85[1] = *(unsigned long *)&v68[8];
              v85[10] = v116;
              *(char *)&v85[0xb] = v5;
              *(unsigned long *)((long)v85 + 0x59) = *(unsigned long *)v11;
              *(unsigned long *)((long)v85 + 0x61) = *(unsigned long *)&v11[8];
              *(unsigned long *)((long)v85 + 0x69) = *(unsigned long *)v10;
              *(unsigned long *)((long)v85 + 0x71) = *(unsigned long *)&v10[8];
              *(long *)((long)v85 + 0x79) = v124;
              *(unsigned long *)((long)v85 + 0x81) = CONCAT17(v126,v125);
              memcpy(&v7[1],&v127,7);
              v7[0] = v126;
              v7[8] = v128;
              memcpy(&v7[9],&v129,7);
              *(char (*)[16])&v85[0x11] = *(unsigned __int128 *)v7;
              v85[0x13] = (unsigned long)v117;
              v85[0x14] = v114;
              v85[0x15] = v115;
              v85[0x16] = (unsigned long)v90;
              v85[0x17] = v92;
              v85[0x18] = v100;
              v99[-1] = v83 + 1;
            }
            else {
              v98 = v123;
              if (v123 == v73)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9CycleEdgeE8grow_oneBQ_(&v73);
              v87 = v122;
              v85 = (unsigned long *)(v122 + v98 * 200);
              v85[2] = *(unsigned long *)v131;
              v85[3] = *(unsigned long *)&v131[8];
              v85[4] = v82;
              v85[5] = v132;
              v85[6] = v133;
              v85[7] = v134;
              v85[8] = v135;
              v85[9] = v136;
              *v85 = *(unsigned long *)v68;
              v85[1] = *(unsigned long *)&v68[8];
              v85[10] = v116;
              *(char *)&v85[0xb] = v5;
              v85[0x11] = CONCAT71(v127,v126);
              v85[0x12] = CONCAT71(v129,v128);
              *(long *)((long)v85 + 0x79) = v124;
              *(unsigned long *)((long)v85 + 0x81) = CONCAT17(v126,v125);
              *(unsigned long *)((long)v85 + 0x69) = *(unsigned long *)v10;
              *(unsigned long *)((long)v85 + 0x71) = *(unsigned long *)&v10[8];
              *(unsigned long *)((long)v85 + 0x59) = *(unsigned long *)v11;
              *(unsigned long *)((long)v85 + 0x61) = *(unsigned long *)&v11[8];
              v85[0x13] = (unsigned long)v117;
              v85[0x14] = v114;
              v85[0x15] = v115;
              v85[0x16] = (unsigned long)v90;
              v85[0x17] = v92;
              v85[0x18] = v100;
              v123 = v98 + 1;
              v89 = (char (*)[16])(v122 + v98 * 200);
              v100 = *(unsigned long *)v89[9];
              v90 = *(long **)&v89[9][8];
              v108 = *(unsigned long *)v89[10];
              v91 = *(unsigned long *)&v89[10][8];
              v99 = *(long **)v89[0xb];
              v109 = *(unsigned long *)&v89[0xb][8];
              v92 = *(unsigned long *)v89[0xc];
              v101 = *(unsigned long *)v89[5];
              v110 = *(unsigned long *)&v89[5][8];
              v102 = *(unsigned long *)v89[6];
              v111 = *(unsigned long *)&v89[6][8];
              v103 = *(unsigned long *)v89[7];
              v112 = *(unsigned long *)&v89[7][8];
              v104 = *(unsigned long *)v89[8];
              v113 = *(unsigned long *)&v89[8][8];
              v170 = (char)((unsigned long)*(unsigned long *)v89[1] >> 0x38);
              v169 = (undefined7)*(unsigned long *)v89[1];
              v172 = (char)((unsigned long)*(unsigned long *)&v89[1][8] >> 0x38);
              v171 = (undefined7)*(unsigned long *)&v89[1][8];
              v174 = (char)((unsigned long)*(unsigned long *)v89[2] >> 0x38);
              v173 = (undefined7)*(unsigned long *)v89[2];
              v175 = (char)((unsigned long)*(unsigned long *)&v89[2][8] >> 0x38);
              v79 = (undefined7)*(unsigned long *)&v89[2][8];
              v177 = (unsigned long)*(unsigned long *)v89[3] >> 0x38;
              v176 = (undefined7)*(unsigned long *)v89[3];
              v179 = (char)((unsigned long)*(unsigned long *)&v89[3][8] >> 0x38);
              v178 = (undefined7)*(unsigned long *)&v89[3][8];
              v105 = *(unsigned long *)v89[4];
              v83 = *(long *)&v89[4][8];
              *(unsigned __int128 *)v14 = *v89;
              v168 = SUB161(*(unsigned __int128 *)v14,0xf);
              v167 = SUB162(*(unsigned __int128 *)v14,0xd);
              v166 = SUB161(*(unsigned __int128 *)v14,0xc);
              v165 = SUB164(*(unsigned __int128 *)v14,8);
              v67 = SUB168(*(unsigned __int128 *)v14,0);
              while (v94) {
                v98 = v94 - 1 >> 1;
                v85 = (unsigned long *)(v87 + v98 * 200);
                if ((char)__RNvXsc_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_9CycleEdgeNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(&v67,v85) < '\x01') break;
                v88 = (unsigned long *)(v87 + v94 * 200);
                v92 = v85[1];
                *v88 = *v85;
                v88[1] = v92;
                v92 = v85[2];
                v100 = v85[3];
                v108 = v85[4];
                v91 = v85[5];
                v109 = v85[7];
                v101 = v85[8];
                v110 = v85[9];
                v88[6] = v85[6];
                v88[7] = v109;
                v88[8] = v101;
                v88[9] = v110;
                v88[2] = v92;
                v88[3] = v100;
                v88[4] = v108;
                v88[5] = v91;
                v92 = v85[10];
                v100 = v85[0xb];
                v108 = v85[0xc];
                v91 = v85[0xd];
                v109 = v85[0xf];
                v101 = v85[0x10];
                v110 = v85[0x11];
                v88[0xe] = v85[0xe];
                v88[0xf] = v109;
                v88[0x10] = v101;
                v88[0x11] = v110;
                v88[10] = v92;
                v88[0xb] = v100;
                v88[0xc] = v108;
                v88[0xd] = v91;
                *(unsigned __int128 *)v14 = *(char (*)[16])&v85[0x12];
                v92 = v85[0x14];
                v100 = v85[0x15];
                v108 = v85[0x16];
                v91 = v85[0x17];
                v88[0x18] = v85[0x18];
                v88[0x14] = v92;
                v88[0x15] = v100;
                v88[0x16] = v108;
                v88[0x17] = v91;
                *(char (*)[16])&v88[0x12] = *(unsigned __int128 *)v14;
              }
              v89 = (char (*)[16])(v87 + v94 * 200);
              *(unsigned long *)v89[9] = v189;
              *(long **)&v89[9][8] = v81;
              *(unsigned long *)v89[10] = v190;
              *(unsigned long *)&v89[10][8] = v191;
              *(long **)v89[0xb] = v80;
              *(unsigned long *)&v89[0xb][8] = v192;
              *(unsigned long *)v89[0xc] = v193;
              *(unsigned long *)v89[5] = v77;
              *(unsigned long *)&v89[5][8] = v182;
              *(unsigned long *)v89[6] = v183;
              *(unsigned long *)&v89[6][8] = v184;
              *(unsigned long *)v89[7] = v185;
              *(unsigned long *)&v89[7][8] = v186;
              *(unsigned long *)v89[8] = v187;
              *(unsigned long *)&v89[8][8] = v188;
              *(unsigned long *)v89[1] = CONCAT17(v170,v169);
              *(unsigned long *)&v89[1][8] = CONCAT17(v172,v171);
              *(unsigned long *)v89[2] = CONCAT17(v174,v173);
              *(unsigned long *)&v89[2][8] = CONCAT17(v175,v79);
              *(unsigned long *)v89[3] = CONCAT17(v177,v176);
              *(unsigned long *)&v89[3][8] = CONCAT17(v179,v178);
              *(unsigned long *)v89[4] = v180;
              *(long *)&v89[4][8] = v181;
              *(unsigned int *)&v12[8] = v165;
              *(unsigned long *)v12 = v67;
              v12[0xc] = v166;
              *(unsigned short *)&v12[0xd] = v167;
              v12[0xf] = v168;
              *v89 = *(unsigned __int128 *)v12;
            }
            if (v1 == &v6[v96 * 0xc]) goto label_105c5ba24;
            v85 = v1;
          }
          v85 = v1;
        } while (v1 != &v6[v96 * 0xc]);
      }
label_105c5ba24:
      ;
    } while (v95 != v97);
  }
label_105c5ba2c:
  memcpy(&v74,&v15,0x10);
  memcpy(&v130,&v16,0x10);
  __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9CycleEdgeE3popB1f_(v68,&v73);
  while( true ) {
    if (v68[8] == '\x02') {
      if ((*(unsigned long *)&v74[8]) && (v2 = *(unsigned long *)&v74[8] * 0x29 + 0x31, v2))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v74 + *(unsigned long *)&v74[8] * -0x28 + -0x28,v2,8);
      if (v123) {
        v85 = (unsigned long *)(v122 + 0xb0);
        v96 = v123;
        do {
          v83 = *(long *)*v85;
          *(long *)*v85 = v83 + -1;
          LORelease();
          if (v83 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v85);
          }
          if (*(char *)&v85[-0xb] != '\x02') {
            v90 = (long *)v85[-3];
            v83 = *v90;
            *v90 = v83 + -1;
            LORelease();
            if (v83 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v85[-3]);
            }
          }
          v85 = &v85[0x19];
          v96 -= 1;
        } while (v96);
      }
      if (v73)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v122,v73 * 200,8);
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc3vec3VecNtBR_9CycleEdgeEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v71);
      if ((v118) && (v83 = v118 * 0x29 + 0x31, v83))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69 + v118 * -0x28 + -0x28,v83,8);
      if (*a1) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,*a1 * 0x28,8);
        return;
      }
      return;
    }
    v174 = (char)((unsigned long)v87 >> 0x38);
    v173 = (undefined7)v87;
    v175 = (char)((unsigned long)v92 >> 0x38);
    v79 = (undefined7)v92;
    v177 = (unsigned long)v100 >> 0x38;
    v176 = (undefined7)v100;
    v179 = (char)((unsigned long)v108 >> 0x38);
    v178 = (undefined7)v108;
    v67 = *(unsigned long *)v68;
    v168 = SUB161(*(unsigned __int128 *)v68,0xf);
    v167 = SUB162(*(unsigned __int128 *)v68,0xd);
    v166 = SUB161(*(unsigned __int128 *)v68,0xc);
    v165 = SUB164(*(unsigned __int128 *)v68,8);
    v170 = SUB161(*(unsigned __int128 *)v131,7);
    v169 = SUB167(*(unsigned __int128 *)v131,0);
    v172 = SUB161(*(unsigned __int128 *)v131,0xf);
    v171 = SUB167(*(unsigned __int128 *)v131,8);
    *(unsigned long *)&v11[8] = v100;
    *(unsigned long *)v11 = v92;
    *(unsigned long *)&v10[8] = v91;
    *(unsigned long *)v10 = v108;
    if (!(__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v74,v11) & 1)) {
      v15[7] = v175;
      memcpy(&v15,&v79,7);
      memcpy(&v15[8],&v176,7);
      v15[0xf] = v177;
      v16[7] = v179;
      memcpy(&v16,&v178,7);
      *(unsigned long *)&v16[8] = v180;
      v153 = v181;
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v75,a0,v76);
      v83 = ((long *)a0)[0xf] + 0x10;
      v126 = (char)((unsigned long)v83 >> 0x38);
      v125 = (undefined7)v83;
      v128 = 0;
      v127 = 0;
      v11[8] = 2;
      v83 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v11,v76);
      if (__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E13resolve_cycle0EB12_((long)a0 + 0x28,v76,&v77)) {
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v78,a0,v76);
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a0,v76,v75,v78);
        memcpy(&v72,&v76,0x10);
        memcpy(&v163,&v152,0x10);
        v164 = v153;
        v87 = ((long *)a0)[5] + 0x10;
        v126 = (char)((unsigned long)v87 >> 0x38);
        v125 = (undefined7)v87;
        v128 = 0;
        v127 = 0;
        v11[8] = 2;
        v87 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v11,v72);
        if (v87) { // branch-flip
          v84 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v87);
          v157 = SUB167(*(unsigned __int128 *)v76,9);
          v156 = SUB161(*(unsigned __int128 *)v76,8);
          v70 = SUB168(*(unsigned __int128 *)v76,0);
          v161 = SUB167(*(unsigned __int128 *)v152,9);
          v160 = SUB161(*(unsigned __int128 *)v152,8);
          v159 = SUB167(*(unsigned __int128 *)v152,1);
          v158 = SUB161(*(unsigned __int128 *)v152,0);
          v162 = v153;
          if ((v83 != 0) != v84) {
            if (!(v84 & 1)) goto label_105c5bd0c;
            __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v11,(long)a0 + 0x78,&v70);
          }
        }
        else {
          v157 = SUB167(*(unsigned __int128 *)v76,9);
          v156 = SUB161(*(unsigned __int128 *)v76,8);
          v70 = SUB168(*(unsigned __int128 *)v76,0);
          v159 = SUB167(*(unsigned __int128 *)v152,1);
          v158 = SUB161(*(unsigned __int128 *)v152,0);
          v161 = SUB167(*(unsigned __int128 *)v152,9);
          v160 = SUB161(*(unsigned __int128 *)v152,8);
          v162 = v153;
          if (v83) {
label_105c5bd0c:
            v11[8] = v156;
            *(unsigned long *)v11 = v70;
            memcpy(&v11[9],&v157,7);
            memcpy(&v10[1],&v159,7);
            v10[0] = v158;
            v10[8] = v160;
            memcpy(&v10[9],&v161,7);
            v124 = v153;
            __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v72,(long)a0 + 0x78,v11);
          }
        }
      }
      __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdINtNtCshxvaOLs88l5_5alloc3vec3VecNtBQ_9CycleEdgeEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EBS_(v11,v71,&v79);
      v92 = *(unsigned long *)v11;
      if (*(unsigned long *)v11 != -1) {
        v100 = *(unsigned long *)&v11[8];
        v108 = *(unsigned long *)v10;
        *(unsigned long *)&v72[8] = v123;
        *(unsigned long *)v72 = (unsigned long)&v73;
        if ((unsigned long)*(unsigned long *)v10 <= v73 - v123) { // branch-flip
          v96 = v123;
          if (*(unsigned long *)v10) goto label_105c5bd70;
        }
        else {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v73,v123,*(unsigned long *)v10,8,200);
label_105c5bd70:
          v96 = v123;
          memcpy((void *)(v122 + v123 * 200),(void *)v100,v108 * 200);
        }
        v123 = v96 + v108;
        if (v92)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,v92 * 200,8);
        __RNvXs6_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_13RebuildOnDropNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9CycleEdgeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1i_(v72);
      }
    }
    v83 = *v80;
    *v80 = v83 + -1;
    LORelease();
    if (v83 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v80);
    }
    if ((char)v182 != '\x02') {
      v83 = *v81;
      *v81 = v83 + -1;
      LORelease();
      if (v83 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v81);
      }
    }
    __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9CycleEdgeE3popB1f_(v68,&v73);
  }
}
