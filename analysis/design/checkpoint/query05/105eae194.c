// Generated c pseudocode; not original source.
// Address: 0x105eae194; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend44prune_next_archived_history_replication_packB9_(unsigned int *a0,long a1,unsigned long a2,unsigned long ****a3,unsigned long ****a4) // return-dupe x2
{
  char *v1; // stack - 0x308 | stack - 0x388 | x21 | x8
  long v2; // x8
  char v3 [16]; // q0 | stack - 0x360
  char v4 [16]; // q1 | stack - 0x1b8 | stack - 0x350 | x8
  char v5 [16]; // q0 | stack - 0x16c | stack - 0x170 | stack - 0x174 | stack - 0x178 | stack - 0x17b
  char *v6; // stack - 0x310 | stack - 0xd8 | x22
  char v7 [16]; // q0 | stack - 0x16c | stack - 0x170 | stack - 0x174 | stack - 0x178
  char v8 [16]; // q0 | stack - 0x16c | stack - 0x170 | stack - 0x174 | stack - 0x178
  char v9 [16]; // q0 | stack - 0x16c | stack - 0x170 | stack - 0x174 | stack - 0x178
  char v10 [16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x174 | stack - 0x2f8
  char v11 [16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x174 | stack - 0x240
  char v12 [16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x174 | stack - 0x210
  char v13 [16]; // q0 | stack - 0x168 | stack - 0x16c | stack - 0x174 | stack - 0x228
  long *v14; // stack - 0x390 | stack - 0x3f0 | x10 | x25 | x8
  char v15 [16]; // q0 | stack - 0x164 | stack - 0x168 | stack - 0x16c | stack - 0x170
  char v16 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150 | x1:x0
  char v17 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150 | x1:x0
  char v18 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150
  char v19 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150
  char v20 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150
  char v21 [16]; // q0 | stack - 0x143 | stack - 0x148 | stack - 0x14b | stack - 0x150
  char v22 [16]; // q1 | stack - 0x90 | stack - 0x98
  char v23 [16]; // q0 | stack - 0x80 | stack - 0x88
  char v24 [16]; // q0 | stack - 0x80 | stack - 0x88
  char v25 [16]; // stack - 0x330 | x9
  int v26; // stack - 0x174
  unsigned int v27; // stack - 0x170
  unsigned int v28; // stack - 0x170
  unsigned int v29; // stack - 0x16c
  unsigned int v30; // stack - 0x16c
  undefined5 v31; // stack - 0x158
  undefined5 v32; // stack - 0x158
  undefined3 v33; // stack - 0x153
  undefined3 v34; // stack - 0x153
  unsigned int v35; // stack - 0x180 | w8 | w9
  unsigned long *****v36; // d0 | stack - 0xb8 | w8 | w9 | x8 | x9
  unsigned long *****v37; // stack - 0x340 | stack - 0xb8 | x8 | x9
  long v38; // stack - 0x368 | x21 | x8
  unsigned long ****v39; // d0 | stack - 0x1d0 | stack - 0x200 | x8 | x9
  unsigned int v40; // stack - 0x178
  long *v41; // stack - 0x370 | x8
  unsigned int v42; // stack - 0x170
  undefined5 v43; // stack - 0x150
  long *v44; // d1 | stack - 0x130 | stack - 0x280 | x8
  char v45 [16]; // q0 | stack - 0x110 | stack - 0x260 | x8
  long *v46 [2]; // stack - 0x380 | stack - 0xf0 | x0 | x8
  unsigned long ****v47; // stack - 0x118 | stack - 0x138 | stack - 0x318 | stack - 0xf8 | x1 | x24
  long v48; // stack - 0x2e8 | x8
  unsigned long ****v49; // stack - 0x290
  long *v50; // stack - 0x1e8 | x8
  char *v51; // stack - 0x310 | stack - 0xd8 | x22
  char *v52; // stack - 0x308 | stack - 0x388 | x21 | x8
  char v53 [8]; // d0 | stack - 0x17c | stack - 0x300
  char v54 [8]; // d0 | stack - 0x17c | stack - 0x248
  unsigned long ****v55; // stack - 0x2b0 | x8
  unsigned long *****v56; // stack - 0x1a8 | stack - 0xb8 | x9
  char v57 [16]; // q0 | stack - 0x200 | x8 | x9
  char v58 [8]; // d0 | stack - 0x17c | stack - 0x218
  unsigned long ***v59; // d0 | stack - 0x1c8 | stack - 0x270
  unsigned long v60; // stack - 0x2d0
  char v61 [8]; // d0 | stack - 0x17c | stack - 0x230
  bool v62; // cy | tmpcy | tmpzr | zr
  long *v63; // stack - 0x380 | stack - 0xf0 | x0 | x8
  unsigned long v64; // d1 | stack - 0x3b0 | x0 | x26 | x8 | x9
  unsigned long ****v65; // stack - 0x118 | stack - 0x138 | stack - 0x318 | stack - 0xf8 | x1 | x24
  unsigned long ****v66; // stack - 0x3e0 | x1 | x25 | x27 | x8 | x9
  unsigned long ***v67; // stack - 0x398 | x1 | x8 | x9
  unsigned long *****v68; // x1
  unsigned long v69; // q1 | stack - 0x158 | stack - 0x3b8 | stack - 0xe8 | x1 | x25 | x27 | x8
  unsigned long ****v70; // stack - 0x118 | stack - 0x138 | stack - 0x178 | stack - 0x278 | stack - 0x318 | stack - 0x3e0 | stack - 0x408 | stack - 0xf8 | x1 | x11 | x21 | x24 | x26 | x8 | x9
  long *v71; // x8
  unsigned long *v72; // stack - 0x3a0 | x8
  long v73; // stack - 0x2d8 | stack - 0x330 | x20 | x21 | x25 | x9
  long v74; // stack - 0x3c0 | tmp_ldxn | x21 | x8 | x9
  unsigned long ***v75; // stack - 0x268 | x26 | x9
  char (*v76)[16]; // x10
  void *v77; // q0 | stack - 0x158 | stack - 0x2a8 | stack - 0x3f8 | x10
  unsigned long v78; // stack - 0x118 | x10 | x26
  unsigned long v79; // stack - 0x3c8 | x20
  unsigned long *v80; // stack - 0x2e0 | x20
  long v81; // stack - 0x368 | stack - 0x3a0 | x10 | x21 | x8 | x9
  long v82; // stack - 0x118 | x21 | x27
  char *v83; // stack - 0x308 | stack - 0x388 | stack - 0x3e8 | x2 | x20 | x21 | x8
  long *v84; // stack - 0x390 | stack - 0x3f0 | stack - 0x418 | x10 | x25 | x26 | x8 | x9
  unsigned long v85; // stack - 0x3c8 | stack - 0x400 | x20 | x8 | x9
  long *v86; // stack - 0x170 | stack - 0x390 | stack - 0x3f0 | stack - 0x418 | x10 | x25 | x26 | x8 | x9
  char *v87; // stack - 0x3e8 | x20 | x8 | x9
  unsigned long ****v88; // stack - 0x278 | stack - 0x3e0 | stack - 0x408 | x11 | x25 | x8 | x9
  long v89; // stack - 0x3d8 | x8 | x9
  unsigned long ****v90; // stack - 0x3d0 | x8 | x9
  unsigned long v91; // stack - 0x3c8 | stack - 0x400 | x20 | x8 | x9
  unsigned long ****v92; // q0 | stack - 0x288 | stack - 0x3a0 | stack - 0x3d0 | x10 | x11 | x8 | x9
  unsigned long v93; // stack - 0x398 | x8 | x9
  unsigned long ****v94; // stack - 0x378 | x1 | x8 | x9
  char (*v95)[16]; // stack - 0x338
  unsigned long v96; // stack - 0x320 | stack - 0x98 | x10
  unsigned long v97; // q0 | stack - 0x174 | stack - 0x2f8
  unsigned long v98; // stack - 0x16c | stack - 0x2f0 | x8
  unsigned long *v99; // stack - 0x2e0 | x20 | x8
  long v100; // stack - 0x2d8 | x21 | x8
  long v101; // q0 | stack - 0x178 | stack - 0x2c8 | x9
  unsigned long v102; // d1 | stack - 0x170 | stack - 0x2c0
  unsigned long v103; // q1 | stack - 0x168 | stack - 0x2b8
  void *v104; // q0 | stack - 0x158 | stack - 0x2a8 | stack - 0x3f8 | x10
  unsigned long v105; // d1 | stack - 0x150 | stack - 0x2a0
  unsigned long v106; // q1 | stack - 0x148 | stack - 0x298
  unsigned long ****v107; // q0 | stack - 0x278 | stack - 0x288 | stack - 0x3a0 | stack - 0x3d0 | stack - 0x3e0 | stack - 0x408 | x10 | x11 | x25 | x8 | x9
  long *v108; // d1 | stack - 0x280
  unsigned long ****v109; // q1 | stack - 0x278 | stack - 0x3e0 | stack - 0x408 | x11 | x8 | x9
  unsigned long ***v110; // q0 | stack - 0x1c0 | stack - 0x268 | x26 | x9
  char v111 [16]; // q0 | q1 | stack - 0x1b8 | stack - 0x260
  unsigned long v112; // q0 | stack - 0x174 | stack - 0x240
  unsigned long v113; // stack - 0x16c | stack - 0x238 | x8
  unsigned long v114; // q0 | stack - 0x174 | stack - 0x228
  unsigned long v115; // stack - 0x16c | stack - 0x220 | x8
  unsigned long v116; // q0 | stack - 0x174 | stack - 0x210
  unsigned long v117; // stack - 0x16c | stack - 0x208 | x8
  char v118 [8]; // q0 | q1 | stack - 0x1f0 | x10
  unsigned long v119; // stack - 0x1b0 | stack - 0x1e0 | x10 | x8
  unsigned long ***v120; // q0 | stack - 0x1c8 | stack - 0x1f8 | x8
  unsigned long ***v121; // d0 | q0 | stack - 0x1c0 | stack - 0x268
  unsigned long v122; // q0 | stack - 0x1b8
  unsigned long v123; // stack - 0x1b0 | x10 | x8
  char (*v124)[16]; // stack - 0x1a0
  unsigned long v125; // stack - 0x188 | stack - 0x98 | x10
  unsigned int v126; // stack - 0x17c | w8 | w9
  int v127; // stack - 0x174
  unsigned int v128; // stack - 0x16c
  unsigned int v129; // stack - 0x168
  unsigned int v130; // stack - 0x164
  undefined5 v131; // stack - 0x160
  undefined3 v132; // stack - 0x15b
  undefined5 v133; // stack - 0x158
  undefined3 v134; // stack - 0x153
  undefined3 v135; // stack - 0x14b
  undefined5 v136; // stack - 0x148
  undefined3 v137; // stack - 0x143
  unsigned int v138; // stack - 0x140
  unsigned int v139; // stack - 0x13c | w10
  unsigned long ****v140; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x158 | stack - 0x178 | stack - 0x288 | stack - 0x318 | stack - 0x3a0 | stack - 0x3a8 | stack - 0x3d0 | stack - 0xf8 | x1 | x10 | x11 | x2 | x21 | x24 | x25 | x26 | x8 | x9
  unsigned long ****v141; // q1 | stack - 0x128 | stack - 0x278
  char v142 [16]; // q1 | stack - 0x118 | stack - 0x120 | x1 | x10 | x21 | x26 | x8
  unsigned long v143; // stack - 0x100 | x8
  unsigned long ****v144; // stack - 0x118 | stack - 0x138 | stack - 0x318 | stack - 0x378 | stack - 0xf8 | x1 | x21 | x24 | x3 | x8 | x9
  unsigned long v145; // stack - 0xe0
  char *v146; // stack - 0x310 | stack - 0xd8 | x22
  char (*v147)[16]; // stack - 0xb0 | x10 | x8
  long v148; // d0 | stack - 0x330 | stack - 0xa8 | x9
  long *v149; // q0 | stack - 0x328 | stack - 0xa0 | x8
  unsigned long v150; // d1 | stack - 0x98 | x10
  unsigned long v151; // q1 | stack - 0x90
  unsigned long v152; // d0 | stack - 0x88
  unsigned long v153; // q0 | stack - 0x80
  unsigned long v154; // stack - 0x78 | x11 | x9
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v35,a1,a2);
  if (v35 != 0xffffffff) {
    *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
    *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
    *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
    *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
    *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
    *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
    *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
    *a0 = v35;
    a0[1] = v126;
    *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
    return;
  }
  v41 = (long *)CONCAT44(v127,v40);
  v70 = (unsigned long ****)v41[0xe];
  if ((long)v70 < 0) {
label_105eae814:
    a0[2] = 0;
    a0[3] = 0;
    *a0 = 0xffffffff;
    goto label_105eae820;
  }
  v36 = (unsigned long *****)0x1091ebf89;
  v147 = (void *)0x1e;
  if (0 <= (long)a3) {
    v36 = &dat_1091fa8a6;
    v147 = (void *)0x22;
    if (0 <= (long)a4) {
      v126 = 0;
      v35 = 1;
      v127 = (unsigned long)v70 >> 0x20;
      v40 = SUB84(v70,0);
      v132 = 0;
      v131 = 1;
      v134 = (undefined3)((unsigned long)a3 >> 0x28);
      v33 = v134;
      v133 = SUB85(a3,0);
      v31 = v133;
      v139 = 0;
      v138 = 1;
      *(unsigned long *)&v142[8] = (unsigned long)a3;
      *(unsigned long *)v142 = 1;
      v143 = 1;
      v140 = v70;
      v144 = a4;
      __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v36,a1 + 0x88,0x1091fa8c8,0x328,&v35,5,1);
      if (v36 == (unsigned long *****)0xffffffffffffffff) {
        *a0 = 10;
        *(void **)&a0[2] = v147;
        if (3 <= CONCAT44(v126,v35)) {
          if ((CONCAT44(v126,v35) != 3) && (CONCAT44(v127,v40) == -1)) {
            v74 = *(long *)CONCAT44(v128,v42) + -1;
            *(long *)CONCAT44(v128,v42) = v74;
            if (!v74)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v42);
          }
          else if (CONCAT44(v127,v40))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v128,v42),CONCAT44(v127,v40),1);
        }
        if (3 <= CONCAT35(v132,v131)) {
          if ((CONCAT35(v132,v131) != 3) && (CONCAT35(v134,v133) == -1)) {
            v74 = *(long *)CONCAT35(v135,v43) + -1;
            *(long *)CONCAT35(v135,v43) = v74;
            if (!v74)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v43);
          }
          else if (CONCAT35(v134,v133))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v135,v43),CONCAT35(v134,v133),1);
        }
        if (3 <= CONCAT44(v139,v138)) {
          if ((CONCAT44(v139,v138) != 3) && (v140 == (unsigned long ****)0xffffffffffffffff)) {
            v74 = *v44;
            *v44 = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v44);
          }
          else if (v140)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v140,1);
        }
        if (3 <= (unsigned long)*(unsigned long *)v142) {
          if ((*(unsigned long *)v142 != 3) && (*(unsigned long *)&v142[8] == -1)) {
            v74 = *(long *)*(unsigned long *)v45;
            *(long *)*(unsigned long *)v45 = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v45);
          }
          else if (*(unsigned long *)&v142[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v45,*(unsigned long *)&v142[8],1);
        }
        if (3 <= v143) {
          if ((v143 != 3) && (v144 == (unsigned long ****)0xffffffffffffffff)) {
            v74 = *v46[0];
            *v46[0] = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v46);
          }
          else if (v144)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[0],v144,1);
        }
        goto label_105eae820;
      }
      v96 = v150;
      v37 = v36;
      v95 = (char (*)[16])v147;
      if (v148) { // branch-flip
        v81 = *(long *)*(char (*)[16])v147;
        v39 = *(unsigned long *****)&(*(char (*)[16])v147)[8];
        v120 = *(void **)*(char (*)[16])((long)v147 + 0x10);
        v121 = *(unsigned long ****)&(*(char (*)[16])((long)v147 + 0x10))[8];
        v122 = *(unsigned long *)*(char (*)[16])((long)v147 + 0x20);
        v73 = v148 + -1;
        v76 = (char (*)[16])((long)v147 + v73 * 0x28);
        *(unsigned __int128 *)v17 = *v76;
        v64 = *(unsigned long *)v76[1];
        v69 = *(unsigned long *)&v76[1][8];
        *(unsigned long *)*(char (*)[16])((long)v147 + 0x20) = *(unsigned long *)v76[2];
        *(char (*)[16])v147 = *(unsigned __int128 *)v17;
        *(unsigned long *)*(char (*)[16])((long)v147 + 0x10) = v64;
        *(unsigned long *)&(*(char (*)[16])((long)v147 + 0x10))[8] = v69;
        v74 = *v149 + -1;
        *v149 = v74;
      }
      else {
        v81 = -1;
        v74 = *v149 + -1;
        *v149 = v74;
        v73 = 0;
      }
      *(unsigned long *)&v25[8] = (unsigned long)v149;
      *(unsigned long *)v25 = v73;
      if (!v74)
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v25[8]);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v37);
      if (v37)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,(long)v37 * 0x28,8);
      if (v81 == -1) {
        if (3 <= CONCAT44(v126,v35)) {
          if ((CONCAT44(v126,v35) != 3) && (CONCAT44(v127,v40) == -1)) {
            v74 = *(long *)CONCAT44(v128,v42) + -1;
            *(long *)CONCAT44(v128,v42) = v74;
            if (!v74)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v42);
          }
          else if (CONCAT44(v127,v40))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v128,v42),CONCAT44(v127,v40),1);
        }
        if (3 <= CONCAT35(v132,v131)) {
          if ((CONCAT35(v132,v131) != 3) && (CONCAT35(v134,v133) == -1)) {
            v74 = *(long *)CONCAT35(v135,v43) + -1;
            *(long *)CONCAT35(v135,v43) = v74;
            if (!v74)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v43);
          }
          else if (CONCAT35(v134,v133))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v135,v43),CONCAT35(v134,v133),1);
        }
        if (3 <= CONCAT44(v139,v138)) {
          if ((CONCAT44(v139,v138) != 3) && (v140 == (unsigned long ****)0xffffffffffffffff)) {
            v74 = *v44;
            *v44 = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v44);
          }
          else if (v140)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v140,1);
        }
        if (3 <= (unsigned long)*(unsigned long *)v142) {
          if ((*(unsigned long *)v142 != 3) && (*(unsigned long *)&v142[8] == -1)) {
            v74 = *(long *)*(unsigned long *)v45;
            *(long *)*(unsigned long *)v45 = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v45);
          }
          else if (*(unsigned long *)&v142[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v45,*(unsigned long *)&v142[8],1);
        }
        if (3 <= v143) {
          if ((v143 != 3) && (v144 == (unsigned long ****)0xffffffffffffffff)) {
            v74 = *v46[0];
            *v46[0] = v74 + -1;
            if (!(v74 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v46);
          }
          else if (v144)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[0],v144,1);
        }
        goto label_105eae814;
      }
      *(unsigned long *)&v3[8] = (unsigned long)v120;
      *(unsigned long *)v3 = (unsigned long)v39;
      *(unsigned long *)&v4[8] = v122;
      *(unsigned long *)v4 = (unsigned long)v121;
      v38 = v81;
      if (3 <= CONCAT44(v126,v35)) {
        if ((CONCAT44(v126,v35) != 3) && (CONCAT44(v127,v40) == -1)) {
          v74 = *(long *)CONCAT44(v128,v42) + -1;
          *(long *)CONCAT44(v128,v42) = v74;
          if (!v74)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v42);
        }
        else if (CONCAT44(v127,v40))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v128,v42),CONCAT44(v127,v40),1);
      }
      if (3 <= CONCAT35(v132,v131)) {
        if ((CONCAT35(v132,v131) != 3) && (CONCAT35(v134,v133) == -1)) {
          v74 = *(long *)CONCAT35(v135,v43) + -1;
          *(long *)CONCAT35(v135,v43) = v74;
          if (!v74)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v43);
        }
        else if (CONCAT35(v134,v133))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v135,v43),CONCAT35(v134,v133),1);
      }
      if (3 <= CONCAT44(v139,v138)) {
        if ((CONCAT44(v139,v138) != 3) && (v140 == (unsigned long ****)0xffffffffffffffff)) {
          v74 = *v44;
          *v44 = v74 + -1;
          if (!(v74 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v44);
        }
        else if (v140)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v140,1);
      }
      if (3 <= (unsigned long)*(unsigned long *)v142) {
        if ((*(unsigned long *)v142 != 3) && (*(unsigned long *)&v142[8] == -1)) {
          v74 = *(long *)*(unsigned long *)v45;
          *(long *)*(unsigned long *)v45 = v74 + -1;
          if (!(v74 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v45);
        }
        else if (*(unsigned long *)&v142[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v45,*(unsigned long *)&v142[8],1);
      }
      if (3 <= v143) {
        if ((v143 != 3) && (v144 == (unsigned long ****)0xffffffffffffffff)) {
          v74 = *v46[0];
          *v46[0] = v74 + -1;
          if (!(v74 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v46);
        }
        else if (v144)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46[0],v144,1);
      }
      *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,"sequencemessageslogin_idrevisionproducerworktreecommentsUntitledrecordedresolvedcapturedobservedThreadIdreadusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome",8);
      v65 = SUB168(*(unsigned __int128 *)v17,8);
      v70 = v65; // branch-flip
      if (SUB168(*(unsigned __int128 *)v17,0) & 1) {
label_105eae4e0:
        *a0 = 10;
        *(unsigned long *****)&a0[2] = v70;
      }
      else {
        v39 = (unsigned long ****)0x1091eb7b4;
        v120 = (void *)0x21;
        if ((long)v65 < 0) {
          v36 = &v39;
          v147 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,0x109436771,&v36);
          *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
          *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
          *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
          *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
          memcpy(&v17[5],&v135,3);
          memcpy(&v17,&v43,5);
          memcpy(&v17[8],&v136,5);
          memcpy(&v17[0xd],&v137,3);
          *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v17;
          *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
          *a0 = 2;
          a0[1] = v126;
          *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
          goto label_105eae5d4;
        }
        v47 = v65;
        *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091df145,0x11);
        v70 = SUB168(*(unsigned __int128 *)v17,8);
        if (SUB168(*(unsigned __int128 *)v17,0) == 1) goto label_105eae4e0;
        __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v35,v70,0x1091fabf0,0x25);
        if (v35 != 0xffffffff) { // branch-flip
label_105eae554:
          *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
          *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
          *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
          *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
          memcpy(&v16[5],&v135,3);
          memcpy(&v16,&v43,5);
          memcpy(&v16[8],&v136,5);
          memcpy(&v16[0xd],&v137,3);
          *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v16;
          *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
          *a0 = v35;
          a0[1] = v126;
          *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
        }
        else {
          v64 = CONCAT44(v127,v40);
          *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v38,0x1091e6f80,0x19);
          v70 = SUB168(*(unsigned __int128 *)v17,8);
          if (SUB168(*(unsigned __int128 *)v17,0) == 1) goto label_105eae4e0;
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v35,v70,0x1091fac15,0x27);
          v26 = v127;
          if (v35 != 0xffffffff) goto label_105eae554;
          v6 = (char *)CONCAT44(v127,v40);
          v51 = v6;
          __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEEBa_(&v35,&v38,0x1091e6f15,0xc);
          v94 = (unsigned long ****)CONCAT44(v126,v35);
          v63 = (long *)CONCAT44(v127,v40);
          if (v94 != (unsigned long ****)0xfffffffffffffffe) { // branch-flip
            if (v94 != (unsigned long ****)0xffffffffffffffff) // branch-flip
              v69 = CONCAT44(v128,v42);
            else {
              __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE51backfill_history_replication_archive_pruning_rangesB9_(&v35,a1,v41[0xe],a3,v65,v64);
              if (v35 != 0xffffffff) {
                *(unsigned int *)&v8[4] = v127;
                *(unsigned int *)v8 = v40;
                *(unsigned int *)&v8[8] = v42;
                *(unsigned int *)&v8[0xc] = v128;
                *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
                *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
                *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                *(char (*)[16])&a0[2] = *(unsigned __int128 *)v8;
                *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                *a0 = v35;
                a0[1] = v126;
                goto label_105eae5d4;
              }
              v94 = (unsigned long ****)CONCAT44(v127,v40);
              v63 = (long *)CONCAT44(v128,v42);
              v69 = CONCAT44(v130,v129);
            }
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend39decode_history_replication_delta_ranges(&v35,v63,v69);
            if (v35 != 0xffffffff) { // branch-flip
              *(unsigned int *)&v7[4] = v127;
              *(unsigned int *)v7 = v40;
              *(unsigned int *)&v7[8] = v42;
              *(unsigned int *)&v7[0xc] = v128;
              *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
              *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
              *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
              *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
              *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
              *(char (*)[16])&a0[2] = *(unsigned __int128 *)v7;
              *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
              *a0 = v35;
              a0[1] = v126;
            }
            else {
              v74 = CONCAT44(v127,v40);
              v14 = (long *)CONCAT44(v128,v42);
              v81 = CONCAT44(v130,v129);
              __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v35,a1,a2);
              if (v35 != 0xffffffff) { // branch-flip
                *(unsigned long *)((long)a0 + 0x15) = CONCAT17((char)v130,CONCAT43(v129,SUB43(v128,1)));
                *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v131,SUB43(v130,1));
                *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v133,v132);
                *(unsigned long *)((long)a0 + 0x2d) = CONCAT53(v43,v134);
                *(unsigned long *)((long)a0 + 0x35) = CONCAT53(v136,v135);
                *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v139,CONCAT43(v138,v137));
                a0[0x11] = v139;
                *(unsigned int *)&v5[3] = v40;
                memcpy(&v5,(char *)&v126 + 1,3);
                *(unsigned int *)&v5[7] = v127;
                *(unsigned int *)&v5[0xb] = v42;
                v5[0xf] = (char)v128;
                *(char (*)[16])((long)a0 + 5) = *(unsigned __int128 *)v5;
                *a0 = v35;
                *(char *)&a0[1] = (char)v126;
              }
              else if (v126 & 1) { // branch-flip
                if (v81) { // branch-flip
                  v73 = 0;
                  v84 = v14;
                  do {
                    v70 = (unsigned long ****)v84[1];
                    v82 = v84[2];
                    v126 = 0;
                    v35 = 1;
                    v127 = (unsigned long)v41[0xe] >> 0x20;
                    v40 = (unsigned int)v41[0xe];
                    v132 = 0;
                    v131 = 1;
                    v134 = (undefined3)((unsigned long)*v84 >> 0x28);
                    v34 = v134;
                    v133 = (undefined5)*v84;
                    v32 = v133;
                    v139 = 0;
                    v138 = 1;
                    *(unsigned long *)&v142[8] = v82;
                    *(unsigned long *)v142 = 1;
                    v143 = 1;
                    v140 = v70;
                    v144 = v65;
                    *(unsigned __int128 *)v17 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091faf2b,0x180,&v35,5);
                    if (SUB168(*(unsigned __int128 *)v17,0) & 1) {
                      *a0 = 10;
                      *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v17,8);
label_105eaeef8:
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,5);
                      goto label_105eaf470;
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,5);
                    v126 = 0;
                    v35 = 1;
                    v127 = (unsigned long)v41[0xe] >> 0x20;
                    v40 = (unsigned int)v41[0xe];
                    v132 = 0;
                    v131 = 1;
                    v139 = 0;
                    v138 = 1;
                    *(unsigned long *)v142 = 1;
                    v143 = 1;
                    v133 = v32;
                    v134 = v34;
                    v140 = v70;
                    v144 = v65;
                    *(unsigned __int128 *)v16 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091fb0ab,0xdb,&v35,5);
                    if (SUB168(*(unsigned __int128 *)v16,0) == 1) {
                      *a0 = 10;
                      *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v16,8);
                      goto label_105eaeef8;
                    }
                    v73 = v73 + SUB168(*(unsigned __int128 *)v17,8) + SUB168(*(unsigned __int128 *)v16,8);
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,5);
                    v84 = &v84[3];
                  } while (v84 != &v14[v81 * 3]);
                }
                else {
                  v73 = 0;
                }
                v126 = 0;
                v35 = 1;
                v127 = (unsigned long)v41[0xe] >> 0x20;
                v40 = (unsigned int)v41[0xe];
                v132 = 0;
                v131 = 1;
                v139 = 0;
                v138 = 1;
                v133 = v31;
                v134 = v33;
                v140 = v65;
                *(unsigned __int128 *)v17 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091fb186,0x90,&v35,3);
                if (SUB168(*(unsigned __int128 *)v17,0) & 1) { // branch-flip
                  *a0 = 10;
                  *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v17,8);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,3);
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,3);
                  a0[2] = 1;
                  a0[3] = 0;
                  *(unsigned long *****)&a0[4] = v65;
                  *(unsigned long *)&a0[6] = v64;
                  *(long *)&a0[8] = v73;
                  *a0 = 0xffffffff;
                }
              }
              else {
                v52 = NULL;
                if (v81) {
                  v62 = 0;
                  v79 = 0;
                  v73 = v81 * 0x18;
                  v84 = &v14[2];
                  v83 = NULL;
                  do {
                    v82 = v84[-1];
                    v2 = *v84 - v82;
                    if ((SBORROW8(*v84,v82)) || (SCARRY8(v2,1))) {
                      v39 = (unsigned long ****)&v47;
                      v120 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                      v64 = 0x109359806;
                      v68 = &v39;
label_105eaf43c:
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,v64,v68);
                      *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
                      *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                      *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                      *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                      memcpy(&v18[5],&v135,3);
                      memcpy(&v18,&v43,5);
                      memcpy(&v18[8],&v136,5);
                      memcpy(&v18[0xd],&v137,3);
                      *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v18;
                      *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                      *a0 = 2;
                      a0[1] = v126;
                      *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                      goto label_105eaf470;
                    }
                    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v36,v2 + 1,0x1091faf04,0x27);
                    if ((unsigned int)v36 != 0xffffffff) {
                      *(long *)&a0[4] = v148;
                      *(long **)&a0[6] = v149;
                      *(unsigned long *)&a0[8] = v150;
                      *(unsigned long *)&a0[10] = v151;
                      *(unsigned long *)&v23[8] = v153;
                      *(unsigned long *)v23 = v152;
                      *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v23;
                      *(unsigned long *)&a0[0x10] = v154;
                      *a0 = (unsigned int)v36;
                      a0[1] = ((unsigned int *)&v36)[1];
                      *(void **)&a0[2] = v147;
                      goto label_105eaf470;
                    }
                    v1 = &(*(char (*)[16])v147)[(long)v83];
                    if (CARRY8((unsigned long)v147,(unsigned long)v83)) {
                      v64 = 0x109359678;
label_105eaf434:
                      v36 = &v47;
                      v147 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                      v68 = (unsigned long *****)&v36;
                      goto label_105eaf43c;
                    }
                    if ((!v62) && (v6 < v1)) {
                      v2 = v6 - v83;
                      if (0 <= v2) { // branch-flip
                        v90 = (unsigned long ****)(v82 + v2);
                        if (!SCARRY8(v82,v2)) {
                          v62 = 1;
                          v91 = v79;
                          goto label_105eaedb8;
                        }
                        v64 = 0x1093596e5;
                      }
                      else {
                        v64 = 0x1093596ae;
                      }
                      goto label_105eaf434;
                    }
label_105eaedb8:
                    v84 = &v84[3];
                    v79 += 1;
                    v73 -= 0x18;
                    v83 = v1;
                    v52 = v1;
                  } while (v73);
                  if (v62) {
                    v85 = 0;
                    v89 = 0;
                    v48 = 0;
                    v99 = (unsigned long *)0x8;
                    v100 = 0;
                    v87 = NULL;
                    v86 = v14;
                    if (!v91) goto label_105eaefa4;
                    if (((unsigned long)((long)&v14[v81 * 3] - (long)v14) >> 3) * -0x5555555555555555 <= v91) { // branch-flip
label_105eaf688:
                      if (v100) { // branch-flip
                        v72 = &v99[v100 * 3];
                        v93 = 0;
                        v80 = v99;
                        do {
                          v69 = *v80;
                          v70 = (unsigned long ****)v80[1];
                          v78 = v80[2];
                          v126 = 0;
                          v35 = 1;
                          v127 = (unsigned long)v41[0xe] >> 0x20;
                          v40 = (unsigned int)v41[0xe];
                          v132 = 0;
                          v131 = 1;
                          v134 = (undefined3)((unsigned long)v69 >> 0x28);
                          v33 = v134;
                          v133 = (undefined5)v69;
                          v31 = v133;
                          v139 = 0;
                          v138 = 1;
                          *(unsigned long *)&v142[8] = v78;
                          *(unsigned long *)v142 = 1;
                          v140 = v70;
                          __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v36,a1 + 0x88,0x1091f96d5,0xcc,&v35,4,1);
                          if (v36 == (unsigned long *****)0xffffffffffffffff) {
                            *a0 = 10;
                            *(void **)&a0[2] = v147;
label_105eafa6c:
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,4);
                            goto label_105eafab0;
                          }
                          v125 = v150;
                          v56 = v36;
                          v124 = (char (*)[16])v147;
                          __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(&v39,&v56);
                          if (v39 == (unsigned long ****)0xffffffffffffffff) {
                            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x1091f97a1,0x3b,0x10993f868);
label_105eafd9c:
                            __RNCNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionENtB7_14StorageBackend44prune_next_archived_history_replication_packs8_0Bb_(&v35);
                            *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
                            *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                            *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                            *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                            *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
                            *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
                            *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                            *(unsigned long *)a0 = CONCAT44(v126,v35);
                            *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                            goto label_105eafab0;
                          }
                          *(unsigned long *)&v57[8] = (unsigned long)v120;
                          *(unsigned long *)v57 = (unsigned long)v39;
                          v50 = (long *)v122;
                          *(unsigned long *)v118 = (char[8])v121;
                          v119 = v123;
                          *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v57,(char *)0x1091eebe2,5);
                          if (SUB168(*(unsigned __int128 *)v17,0) & 1) {
                            *a0 = 10;
                            *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v17,8);
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v57);
                            goto label_105eafa6c;
                          }
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v57);
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,4);
                          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v35,SUB168(*(unsigned __int128 *)v17,8),0x1091f97dc,0x1f);
                          if (v35 != 0xffffffff) {
                            *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
                            *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                            *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                            *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                            memcpy(&v20[5],&v135,3);
                            memcpy(&v20,&v43,5);
                            memcpy(&v20[8],&v136,5);
                            memcpy(&v20[0xd],&v137,3);
                            *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v20;
                            *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                            *a0 = v35;
                            a0[1] = v126;
                            *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                            goto label_105eafab0;
                          }
                          v62 = CARRY8(CONCAT44(v127,v40),v93);
                          v93 = CONCAT44(v127,v40) + v93;
                          if (v62) goto label_105eafd9c;
                          __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE44release_packed_history_delta_values_in_rangeB9_(&v35,a1,v41[0xe],v69,v70,v78);
                          if (v35 != 0xffffffff) {
                            *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                            *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                            *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
                            *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
                            *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                            *(unsigned int *)&v15[4] = v128;
                            *(unsigned int *)v15 = v42;
                            *(unsigned int *)&v15[8] = v129;
                            *(unsigned int *)&v15[0xc] = v130;
                            *(unsigned long *)a0 = CONCAT44(v126,v35);
                            *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                            *(char (*)[16])&a0[4] = *(unsigned __int128 *)v15;
                            goto label_105eafab0;
                          }
                          v126 = 0;
                          v35 = 1;
                          v127 = (unsigned long)v41[0xe] >> 0x20;
                          v40 = (unsigned int)v41[0xe];
                          v132 = 0;
                          v131 = 1;
                          v139 = 0;
                          v138 = 1;
                          *(unsigned long *)v142 = 1;
                          v133 = v31;
                          v134 = v33;
                          v140 = v70;
                          *(unsigned __int128 *)v17 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f97fb,0xa8,&v35,4);
                          v69 = SUB168(*(unsigned __int128 *)v17,8);
                          if (SUB168(*(unsigned __int128 *)v17,0) & 1) {
label_105eaf978:
                            *a0 = 10;
                            *(unsigned long *)&a0[2] = v69;
                            goto label_105eafa6c;
                          }
                          *(unsigned __int128 *)v17 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f98a3,0x99,&v35,4);
                          v69 = SUB168(*(unsigned __int128 *)v17,8);
                          if (SUB168(*(unsigned __int128 *)v17,0) & 1) goto label_105eaf978;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,4);
                          v80 = &v80[3];
                        } while (v80 != v72);
                        v83 = &v87[(long)v6];
                        if (!CARRY8((unsigned long)v87,(unsigned long)v6)) {
                          if (v1 <= v83) // branch-flip
                            v69 = 0;
                          else {
                            if ((long)v83 <= -1) {
                              v36 = &v47;
                              v147 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,0x1093597ca,&v36);
                              *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                              *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                              *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                              *(unsigned long *)&a0[0xc] = CONCAT35(v135,v43);
                              *(unsigned long *)&a0[0xe] = CONCAT35(v137,v136);
                              *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                              *(unsigned int *)&v9[4] = v127;
                              *(unsigned int *)v9 = v40;
                              *(unsigned int *)&v9[8] = v42;
                              *(unsigned int *)&v9[0xc] = v128;
                              *a0 = 2;
                              a0[1] = v126;
                              *(char (*)[16])&a0[2] = *(unsigned __int128 *)v9;
                              goto label_105eafab0;
                            }
                            v69 = 1;
                          }
                          if (0 <= v26) {
                            v36 = NULL;
                            __RINvMNtCs8Mbv00yxnRz_4core6optionINtB3_6OptionxE6map_orNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueNcNtBR_7Integer0EBX_(&v35,v69,v83,&v36);
                            v132 = 0;
                            v131 = 1;
                            v134 = (undefined3)((unsigned long)v41[0xe] >> 0x28);
                            v133 = (undefined5)v41[0xe];
                            v139 = 0;
                            v138 = 1;
                            *(unsigned long *)&v142[8] = (unsigned long)v65;
                            *(unsigned long *)v142 = 1;
                            v144 = v94;
                            v143 = 3;
                            v145 = 1;
                            v140 = a3;
                            v46[0] = v63;
                            v146 = v6;
                            *(unsigned __int128 *)v17 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091fadf3,0x111,&v35,6);
                            if (SUB168(*(unsigned __int128 *)v17,0) & 1) { // branch-flip
                              *a0 = 10;
                              *(long *)&a0[2] = SUB168(*(unsigned __int128 *)v17,8);
                              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,6);
                            }
                            else {
                              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,6);
                              if (SUB168(*(unsigned __int128 *)v17,8) == 1) {
                                a0[2] = 1;
                                a0[3] = 0;
                                *(unsigned long *****)&a0[4] = v65;
                                *(unsigned long *)&a0[6] = v64;
                                *(unsigned long *)&a0[8] = v93;
                                *a0 = 0xffffffff;
                                if (v48)
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v48 * 0x18,8);
                                if (v74)
                                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v74 * 0x18,8);
                                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v38);
                                goto label_105eae820;
                              }
                              v126 = (unsigned long)&v47 >> 0x20;
                              v35 = (unsigned int)&v47;
                              v127 = 1;
                              v40 = 0x6d3c274;
                              v64 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935a24e,&v35);
                              *a0 = 10;
                              *(unsigned long *)&a0[2] = v64;
                            }
                            if (v48)
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v48 * 0x18,8);
                            if (v74)
                              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v74 * 0x18,8);
                            goto label_105eae5d4;
                          }
                        }
                        v36 = &v47;
                        v147 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,0x1093597ca,&v36);
                        *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
                        *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                        *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                        *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                        memcpy(&v21[5],&v135,3);
                        memcpy(&v21,&v43,5);
                        memcpy(&v21[8],&v136,5);
                        memcpy(&v21[0xd],&v137,3);
                        *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v21;
                        *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                        *a0 = 2;
                        a0[1] = v126;
                        *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                      }
                      else {
                        v126 = (unsigned long)&v47 >> 0x20;
                        v35 = (unsigned int)&v47;
                        v127 = 1;
                        v40 = 0x6d3c274;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v58,0x10935e7aa,&v35);
                        v40 = SUB84(*(unsigned long *)v58,4);
                        v126 = SUB84(*(unsigned long *)v58,0);
                        v42 = (unsigned int)((unsigned long)v116 >> 0x20);
                        v127 = v116;
                        v129 = (unsigned int)((unsigned long)v117 >> 0x20);
                        v128 = (unsigned int)v117;
                        *a0 = 2;
                        *(unsigned long *)&a0[1] = CONCAT44(v126,v35);
                        *(unsigned long *)&a0[3] = CONCAT44(v127,v40);
                        *(unsigned int *)&v12[8] = v128;
                        *(unsigned long *)v12 = v116;
                        *(unsigned int *)&v12[0xc] = v129;
                        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v12;
                      }
                    }
                    else {
                      v86 = &v14[v91 * 3];
                      v85 = v91;
                      v92 = v90;
                      while( true ) {
                        v101 = v41[0xe];
                        v60 = 1;
                        v77 = (void *)*v86;
                        v55 = (unsigned long ****)0x1;
                        v49 = (unsigned long ****)0x1;
                        v107 = v92;
                        v75 = (unsigned long ***)v86[2];
                        v59 = (unsigned long ***)0x1;
                        v104 = v77;
                        v110 = v75;
                        if (0x20U - v89 < 0) break;
                        v126 = 0;
                        v35 = 1;
                        v127 = (unsigned long)v101 >> 0x20;
                        v40 = (unsigned int)v101;
                        v128 = (unsigned int)((unsigned long)v102 >> 0x20);
                        v42 = (unsigned int)v102;
                        v130 = (unsigned int)((unsigned long)v103 >> 0x20);
                        v129 = (unsigned int)v103;
                        v132 = 0;
                        v131 = 1;
                        v134 = (undefined3)((unsigned long)v77 >> 0x28);
                        v133 = SUB85(v77,0);
                        v135 = (undefined3)((unsigned long)v105 >> 0x28);
                        v43 = (undefined5)v105;
                        v137 = (undefined3)((unsigned long)v106 >> 0x28);
                        v136 = (undefined5)v106;
                        v139 = 0;
                        v138 = 1;
                        v140 = v92;
                        v44 = v108;
                        v141 = v109;
                        *(unsigned long *)&v142[8] = (unsigned long)v75;
                        *(unsigned long *)v142 = 1;
                        memcpy(&v45,&v111,0x10);
                        v143 = 1;
                        v144 = (unsigned long ****)(0x20U - v89);
                        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v39,a1 + 0x88,0x1091fac3c,400,&v35,5,1);
                        if (v39 == (unsigned long ****)0xffffffffffffffff) {
                          *a0 = 10;
                          *(void **)&a0[2] = v120;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,5);
                          goto label_105eafab0;
                        }
                        v50 = (long *)v122;
                        *(unsigned long *)v118 = (char[8])v121;
                        v119 = v123;
                        *(unsigned long *)&v57[8] = (unsigned long)v120;
                        *(unsigned long *)v57 = (unsigned long)v39;
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v35,5);
                        v29 = v128;
                        v27 = v42;
                        v70 = (unsigned long ****)(*(unsigned long *)&v57[8] + (long)*(unsigned long *)v118 * 5 * 8);
                        v49 = (unsigned long ****)*(unsigned long *)&v57[8];
                        v107 = (unsigned long ****)*(unsigned long *)&v57[8];
                        v108 = (long *)*(unsigned long *)v57;
                        v42 = SUB84(v86,0);
                        v28 = v42;
                        v128 = (unsigned int)((unsigned long)v86 >> 0x20);
                        v30 = v128;
                        v109 = v70;
                        v42 = v27;
                        v128 = v29;
                        if (!*(unsigned long *)v118) {
                          __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
label_105eaf990:
                          v126 = (unsigned long)&v47 >> 0x20;
                          v35 = (unsigned int)&v47;
                          v127 = 1;
                          v40 = 0x6d3c274;
                          v130 = 1;
                          v129 = 0x6d3c348;
                          v132 = (undefined3)((unsigned long)&v86[1] >> 0x28);
                          v131 = SUB85(&v86[1],0);
                          v134 = 0;
                          v133 = 0x106d3c348;
                          v135 = (undefined3)((unsigned long)&v86[2] >> 0x28);
                          v43 = SUB85(&v86[2],0);
                          v137 = 0;
                          v136 = 0x106d3c348;
                          v42 = v28;
                          v128 = v30;
                          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v61,0x10935e75e,&v35);
                          v40 = SUB84(*(unsigned long *)v61,4);
                          v126 = SUB84(*(unsigned long *)v61,0);
                          v42 = (unsigned int)((unsigned long)v114 >> 0x20);
                          v127 = v114;
                          v129 = (unsigned int)((unsigned long)v115 >> 0x20);
                          v128 = (unsigned int)v115;
                          *a0 = 2;
                          *(unsigned long *)&a0[1] = CONCAT44(v126,v35);
                          *(unsigned long *)&a0[3] = CONCAT44(v127,v40);
                          *(unsigned int *)&v13[8] = v128;
                          *(unsigned long *)v13 = v114;
                          *(unsigned int *)&v13[0xc] = v129;
                          *(char (*)[16])&a0[4] = *(unsigned __int128 *)v13;
                          v81 = *v50 + -1;
                          *v50 = v81;
label_105eaf630:
                          if (!v81)
                            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v50);
                          goto label_105eafab0;
                        }
                        v84 = &v86[3];
                        v85 += 1;
                        v62 = 1;
                        v66 = (unsigned long ****)*(unsigned long *)&v57[8];
                        do {
                          v88 = &v66[5];
                          v59 = v66[1];
                          v110 = v66[2];
                          *(unsigned __int128 *)v111 = *(char (*)[16])&v66[3];
                          if ((unsigned long ****)*v66 == (unsigned long ****)0xffffffffffffffff) goto label_105eaf308;
                          v123 = SUB168(*(unsigned __int128 *)v111,8);
                          v122 = SUB168(*(unsigned __int128 *)v111,0);
                          v39 = (unsigned long ****)*v66;
                          v120 = (void *)v59;
                          v121 = v110;
                          *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v39,0x1091dee26,0xf);
                          v66 = SUB168(*(unsigned __int128 *)v17,8);
                          if (SUB168(*(unsigned __int128 *)v17,0) & 1) {
                            v107 = v88;
                            *a0 = 10;
                            *(unsigned long *****)&a0[2] = v66;
label_105eaf610:
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v39);
                            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
                            v81 = *v50 + -1;
                            *v50 = v81;
                            goto label_105eaf630;
                          }
                          *(unsigned __int128 *)v17 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v39,0x1091de144,0xd);
                          v67 = SUB168(*(unsigned __int128 *)v17,8);
                          if (SUB168(*(unsigned __int128 *)v17,0) == 1) {
                            v107 = v88;
                            *a0 = 10;
                            *(unsigned long ****)&a0[2] = v67;
                            goto label_105eaf610;
                          }
                          __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v35,&v39,0x1091e6e6a,0x21);
                          if (CONCAT44(v126,v35) == 2) {
                            v107 = v88;
                            *a0 = 10;
                            *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                            goto label_105eaf610;
                          }
                          if ((((!v62) || (v92 != v66)) || ((long)v67 < (long)v66)) || ((((long)v75 < (long)v67 || (!(v35 & 1))) || ((unsigned long ****)CONCAT44(v127,v40) != v65)))) {
                            v107 = v88;
                            v126 = (unsigned long)&v47 >> 0x20;
                            v35 = (unsigned int)&v47;
                            v127 = 1;
                            v40 = 0x6d3c274;
                            v130 = 1;
                            v129 = 0x6d3c348;
                            v132 = (undefined3)((unsigned long)&v86[1] >> 0x28);
                            v131 = SUB85(&v86[1],0);
                            v134 = 0;
                            v133 = 0x106d3c348;
                            v135 = (undefined3)((unsigned long)&v86[2] >> 0x28);
                            v43 = SUB85(&v86[2],0);
                            v137 = 0;
                            v136 = 0x106d3c348;
                            v42 = v28;
                            v128 = v30;
                            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v54,0x10935e7e0,&v35);
                            v40 = SUB84(*(unsigned long *)v54,4);
                            v126 = SUB84(*(unsigned long *)v54,0);
                            v42 = (unsigned int)((unsigned long)v112 >> 0x20);
                            v127 = v112;
                            v129 = (unsigned int)((unsigned long)v113 >> 0x20);
                            v128 = (unsigned int)v113;
                            *a0 = 2;
                            *(unsigned long *)&a0[1] = CONCAT44(v126,v35);
                            *(unsigned long *)&a0[3] = CONCAT44(v127,v40);
                            *(unsigned int *)&v11[8] = v128;
                            *(unsigned long *)v11 = v112;
                            *(unsigned int *)&v11[0xc] = v129;
                            *(char (*)[16])&a0[4] = *(unsigned __int128 *)v11;
                            goto label_105eaf610;
                          }
                          if ((SBORROW8((long)v67,(long)v92)) || (SCARRY8((long)v67 - (long)v92,1))) {
                            v55 = (unsigned long ****)&v47;
                            v104 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                            v64 = 0x10935971f;
                            v68 = &v55;
label_105eaf5a8:
                            v107 = v88;
                            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v40,v64,v68);
                            *(unsigned long *)&a0[4] = CONCAT44(v128,v42);
                            *(unsigned long *)&a0[6] = CONCAT44(v130,v129);
                            *(unsigned long *)&a0[8] = CONCAT35(v132,v131);
                            *(unsigned long *)&a0[10] = CONCAT35(v134,v133);
                            memcpy(&v19[5],&v135,3);
                            memcpy(&v19,&v43,5);
                            memcpy(&v19[8],&v136,5);
                            memcpy(&v19[0xd],&v137,3);
                            *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v19;
                            *(unsigned long *)&a0[0x10] = CONCAT44(v139,v138);
                            *a0 = 2;
                            a0[1] = v126;
                            *(unsigned long *)&a0[2] = CONCAT44(v127,v40);
                            goto label_105eaf610;
                          }
                          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v36,((long)v67 - (long)v92) + 1,0x1091fadcc,0x27);
                          if ((unsigned int)v36 != 0xffffffff) {
                            v107 = v88;
                            *(long *)&a0[4] = v148;
                            *(long **)&a0[6] = v149;
                            *(unsigned long *)&a0[8] = v150;
                            *(unsigned long *)&a0[10] = v151;
                            *(unsigned long *)&v24[8] = v153;
                            *(unsigned long *)v24 = v152;
                            *(char (*)[16])&a0[0xc] = *(unsigned __int128 *)v24;
                            *(unsigned long *)&a0[0x10] = v154;
                            *a0 = (unsigned int)v36;
                            a0[1] = ((unsigned int *)&v36)[1];
                            *(void **)&a0[2] = v147;
                            goto label_105eaf610;
                          }
                          v73 = v100;
                          v83 = &(*(char (*)[16])v147)[(long)v87];
                          if (CARRY8((unsigned long)v147,(unsigned long)v87)) {
                            v64 = 0x109359754;
label_105eafd78:
                            v36 = &v47;
                            v147 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                            v68 = (unsigned long *****)&v36;
                            goto label_105eaf5a8;
                          }
                          if ((v89) && ((char *)0x400 < v83)) {
label_105eaf650:
                            v107 = v88;
                            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v39);
                            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
                            v81 = *v50;
                            *v50 = v81 + -1;
                            if (!(v81 + -1))
                              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v50);
                            goto label_105eaf688;
                          }
                          if ((!v100) || ((((void *)v99[v100 * 3 + -3] != v77 || (SCARRY8(v99[v100 * 3 + -1],1))) || ((unsigned long ****)(v99[v100 * 3 + -1] + 1) != v92)))) {
                            if (v100 == v48)
                              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&v48);
                            v71 = &v99[v73 * 3];
                            *v71 = (long)v77;
                            v71[1] = (long)v92;
                            v71[2] = (long)v67;
                            v100 = v73 + 1;
                          }
                          else {
                            v99[v100 * 3 + -1] = (unsigned long)v67;
                          }
                          if (v75 != v67) { // branch-flip
                            v92 = (unsigned long ****)((long)v67 + 1);
                            if (SCARRY8((long)v67,1)) {
                              v64 = 0x109359792;
                              goto label_105eafd78;
                            }
                            v62 = 1;
                          }
                          else {
                            v62 = 0;
                          }
                          v87 = v83;
                          if ((v89 == 0x1f) || ((char *)0x3ff < v83)) goto label_105eaf650;
                          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v39);
                          v89 += 1;
                          v66 = v88;
                        } while (v88 != v70);
                        v88 = v70;
label_105eaf308:
                        v107 = v88;
                        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB12_(&v49);
                        if (v62) goto label_105eaf990;
                        v73 = *v50;
                        *v50 = v73 + -1;
                        if (!(v73 + -1))
                          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v50);
                        v86 = v84;
label_105eaefa4:
                        if (v86 == &v14[v81 * 3]) goto label_105eaf688;
                        v92 = v90;
                        if (v85 != v91)
                          v92 = (unsigned long ****)v86[1];
                      }
                      __RNCNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionENtB7_14StorageBackend44prune_next_archived_history_replication_packs3_0Bb_(&v36);
                      *(unsigned long *)&v22[8] = v151;
                      *(unsigned long *)v22 = v150;
                      *(long *)&a0[4] = v148;
                      *(long **)&a0[6] = v149;
                      *(char (*)[16])&a0[8] = *(unsigned __int128 *)v22;
                      *(unsigned long *)&a0[0xc] = v152;
                      *(unsigned long *)&a0[0xe] = v153;
                      *(unsigned long *)&a0[0x10] = v154;
                      *(unsigned long ******)a0 = v36;
                      *(void **)&a0[2] = v147;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v59);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v49);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v55);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v60);
                    }
label_105eafab0:
                    if (v48)
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v99,v48 * 0x18,8);
                    goto label_105eaf470;
                  }
                }
                v126 = (unsigned long)&v47 >> 0x20;
                v35 = (unsigned int)&v47;
                v127 = 1;
                v40 = 0x6d3c274;
                v128 = (unsigned int)((unsigned long)&v51 >> 0x20);
                v42 = SUB84(&v51,0);
                v130 = 1;
                v129 = 0x6d3c274;
                v132 = (undefined3)((unsigned long)&v52 >> 0x28);
                v131 = SUB85(&v52,0);
                v134 = 0;
                v133 = 0x106d3c274;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v53,0x10935e828,&v35);
                v40 = SUB84(*(unsigned long *)v53,4);
                v126 = SUB84(*(unsigned long *)v53,0);
                v42 = (unsigned int)((unsigned long)v97 >> 0x20);
                v127 = v97;
                v129 = (unsigned int)((unsigned long)v98 >> 0x20);
                v128 = (unsigned int)v98;
                *a0 = 2;
                *(unsigned long *)&a0[1] = CONCAT44(v126,v35);
                *(unsigned long *)&a0[3] = CONCAT44(v127,v40);
                *(unsigned int *)&v10[8] = v128;
                *(unsigned long *)v10 = v97;
                *(unsigned int *)&v10[0xc] = v129;
                *(char (*)[16])&a0[4] = *(unsigned __int128 *)v10;
              }
label_105eaf470:
              if (v74)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v74 * 0x18,8);
            }
            if (v94)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,v94,1);
          }
          else {
            *a0 = 10;
            *(long **)&a0[2] = v63;
          }
        }
      }
label_105eae5d4:
      v74 = *(long *)*(unsigned long *)v4;
      *(long *)*(unsigned long *)v4 = v74 + -1;
      if (!(v74 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v4);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v38);
      if (v38)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v3,v38 << 5,8);
      goto label_105eae820;
    }
  }
  v126 = (unsigned long)&v36 >> 0x20;
  v35 = (unsigned int)&v36;
  v127 = 1;
  v40 = 0x62ff84c;
  v64 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v35);
  *a0 = 10;
  *(unsigned long *)&a0[2] = v64;
label_105eae820:
  v74 = *v41;
  *v41 = v74 + -1;
  LORelease();
  if (v74 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v41);
  return;
}
