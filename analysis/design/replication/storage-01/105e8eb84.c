// Generated c pseudocode; not original source.
// Address: 0x105e8eb84; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend29seal_history_replication_packB9_(char (*a0)[16],long a1,char (*a2)[16],unsigned long *a3,unsigned long a4,long a5) // return-dupe x2
{
  unsigned long v1; // stack - 0x468 | x25 | x28 | x8
  char v2 [16]; // q1
  char v3 [16]; // d0 | d1 | q1 | stack - 0x1b0 | stack - 0x1d0 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x3e0 | x10 | x9
  char v4 [16]; // q0 | stack - 0x27c | stack - 0x280 | stack - 0x284 | stack - 0x288 | stack - 0x28b | x1:x0
  char v5 [16]; // q0 | stack - 0x27c | stack - 0x280 | stack - 0x284 | stack - 0x288
  char v6 [16]; // q0 | stack - 0x278 | stack - 0x27c | stack - 0x284 | stack - 0x340
  char v7 [16]; // q0 | stack - 0x278 | stack - 0x27c | stack - 0x284 | stack - 0xa0
  char v8 [8]; // q0 | stack - 0x274 | stack - 0x278 | stack - 0x400
  char v9 [16]; // q0 | stack - 0x253 | stack - 0x258 | stack - 0x25b | stack - 0x260
  char v10 [16]; // q0 | stack - 0x253 | stack - 0x258 | stack - 0x25b | stack - 0x260
  char v11 [16]; // q0 | stack - 0x253 | stack - 0x258 | stack - 0x25b | stack - 0x260 | x1:x0
  char v12 [16]; // q0 | stack - 0x253 | stack - 0x258 | stack - 0x25b | stack - 0x260
  char v13 [16]; // q0 | stack - 0x24c | stack - 0x250 | stack - 0x253 | stack - 0x258
  int v14; // stack - 0x290 | w8 | w9
  char v15 [16]; // q0 | stack - 0x328 | stack - 0x330 | x1 | x8 | x9
  long *v16 [2]; // stack - 0x3f8 | x8
  long v17; // stack - 0x410 | x8 | x9
  long v18; // stack - 0x438 | x25 | x8
  char v19 [16]; // d0 | d1 | q0 | stack - 0x1d0 | stack - 0x290 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x3b0 | stack - 0x3e0 | x10 | x8 | x9
  unsigned int v20; // stack - 0x288
  char v21 [16]; // q0 | stack - 0x3b0 | stack - 0x420 | x8
  long *v22; // stack - 0x440 | x8
  unsigned long *v23; // q0 | stack - 0x120 | stack - 0x248 | stack - 0x320 | x0 | x2 | x21 | x8 | x9
  long v24; // stack - 0x330 | stack - 0x388 | x9
  char v25 [16]; // d0 | d1 | q0 | q1 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x2b0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x3b0 | stack - 0x3d8 | stack - 0x3e0 | x8 | x9
  char v26 [8]; // stack - 0x3e8
  unsigned long v27; // stack - 0x360 | x8
  long v28; // stack - 0x350 | x8
  long v29; // stack - 0x358 | stack - 0x460 | x8 | x9
  char v30 [8]; // d0 | stack - 0x28c | stack - 0x348
  long v31; // d0 | stack - 0x2f0 | stack - 0x450 | x9
  long v32; // stack - 0xe8 | x1 | x21
  char v33 [8]; // d0 | stack - 0x28c | stack - 0xa8
  unsigned long v34; // stack - 0x108
  unsigned long v35; // stack - 0x128
  unsigned long v36; // stack - 0x148
  unsigned long v37; // stack - 0x168
  unsigned long v38 [2]; // d0 | d1 | stack - 0x1d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x3e0 | x9
  unsigned long v39; // d0 | d1 | stack - 0x1d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x3e0 | x9
  char *v40; // stack - 0x90
  char **v41; // stack - 0x80 | x8
  unsigned long *v42; // stack - 0x430 | stack - 0xc8 | x27
  unsigned long *v43; // stack - 0x320 | stack - 0x430 | x0 | x8
  void *v44; // stack - 0x268 | stack - 0x3a8 | x1 | x26 | x8
  unsigned long v45; // x1
  unsigned long v46; // d1 | x0 | x1 | x2
  int v47; // stack - 0x290 | w8
  long v48; // stack - 0x268 | stack - 0x328 | stack - 0x400 | stack - 0x478 | tmp_ldxn | x1 | x10 | x8 | x9
  unsigned long v49; // stack - 0x308 | stack - 0x468 | x25 | x28 | x9
  char (*v50)[16]; // x0 | x10
  unsigned long v51; // x10
  unsigned long v52; // x10
  unsigned long v53; // q1 | stack - 0x2a8 | x10
  long v54; // stack - 0x2f8 | stack - 0x438 | stack - 0xe8 | x1 | x21 | x25 | x8
  void *v55; // q0 | stack - 0x140 | stack - 0x268 | stack - 0x318 | stack - 0x428 | x1 | x26
  unsigned long *v56; // stack - 0x430 | stack - 0xc8 | x27
  unsigned long v57; // q0 | stack - 0x1d8 | stack - 0x468 | stack - 0xb0 | x25 | x28
  unsigned long v58; // stack - 0x470 | x8
  long v59; // q1 | stack - 0x100 | stack - 0x468 | x25 | x28 | x8 | x9
  long v60; // q0 | stack - 0x358 | stack - 0x460 | stack - 0xe0 | x8 | x9
  long v61; // stack - 0x458 | x8
  long v62; // stack - 0x450 | x9
  char v63; // stack - 0x2e0 | stack - 0x444 | w8
  unsigned long *v64; // stack - 0x430 | x0 | x27
  void *v65; // stack - 0x428 | x26
  char (*v66)[16]; // stack - 0x408 | x8
  char v67 [16]; // d0 | d1 | q0 | q1 | stack - 0x2b8 | stack - 0x2c0 | stack - 0x3a0 | stack - 0x3c8 | stack - 0x3d0
  unsigned long v68; // stack - 0x390 | stack - 0x3c0 | x8
  char v69 [16]; // q0 | q1 | stack - 0x280 | stack - 0x2a0 | stack - 0x3a0
  unsigned long v70; // stack - 0x390 | x8
  unsigned long v71; // stack - 0x328 | stack - 0x380 | x8
  unsigned long v72; // stack - 0x310 | stack - 0x368 | x10
  unsigned long v73; // q0 | stack - 0x284 | stack - 0x340
  unsigned long v74; // stack - 0x27c | stack - 0x338 | x9
  void *v75; // q0 | stack - 0x140 | stack - 0x268 | stack - 0x318 | stack - 0x428 | x1 | x26
  unsigned long v76; // d0 | q1 | stack - 0x100 | stack - 0x310 | stack - 0x468 | x10 | x25 | x28 | x8 | x9
  unsigned long v77; // q0 | stack - 0x308 | stack - 0x468 | x25 | x28
  long v78; // d1 | q0 | stack - 0x300 | stack - 0x358 | stack - 0x460 | stack - 0xe0 | x8 | x9
  long v79; // q1 | stack - 0x2f8 | x8
  long v80; // q0 | stack - 0x2e8 | stack - 0x458 | x8
  char v81; // stack - 0x2e0 | stack - 0x444 | w8
  undefined7 v82; // stack - 0x2df
  unsigned long v83; // q0 | q1 | stack - 0x1c8 | stack - 0x2c8 | stack - 0x3d8 | x8
  unsigned long v84; // d0 | d1 | stack - 0x2c0 | stack - 0x3d0
  unsigned long v85; // q0 | q1 | stack - 0x2b8 | stack - 0x3c8
  char v86 [16]; // q0 | q1 | stack - 0x2a0
  unsigned int v87; // stack - 0x28c | w8 | w9
  unsigned int v88; // stack - 0x284
  unsigned int v89; // stack - 0x280
  unsigned int v90; // stack - 0x27c
  unsigned int v91; // stack - 0x278
  unsigned int v92; // stack - 0x274
  undefined5 v93; // stack - 0x270
  undefined3 v94; // stack - 0x26b
  undefined5 v95; // stack - 0x268
  undefined3 v96; // stack - 0x263
  undefined5 v97; // stack - 0x260
  undefined3 v98; // stack - 0x25b
  undefined5 v99; // stack - 0x258
  undefined3 v100; // stack - 0x253
  unsigned int v101; // stack - 0x250
  unsigned int v102; // stack - 0x24c | w10
  unsigned long *v103; // q0 | stack - 0x120 | stack - 0x248 | stack - 0x320 | x2 | x21 | x8
  unsigned long v104; // d1 | stack - 0x118 | stack - 0x240
  unsigned long v105; // q1 | stack - 0x110 | stack - 0x238
  unsigned long v106; // stack - 0x230
  unsigned long v107; // q1 | stack - 0x100 | stack - 0x228 | stack - 0x468 | x25 | x28 | x8 | x9
  unsigned long v108; // d0 | stack - 0x220 | stack - 0xf8
  unsigned long v109; // q0 | stack - 0x218 | stack - 0xf0
  unsigned long v110; // stack - 0x210
  long v111; // q0 | stack - 0x208 | stack - 0x358 | stack - 0x460 | stack - 0xe0 | x8 | x9
  unsigned long v112; // d1 | stack - 0x200 | stack - 0xd8
  unsigned long v113; // q1 | stack - 0x1f8 | stack - 0xd0
  unsigned long v114; // stack - 0x1f0
  long v115; // q1 | stack - 0x1e8 | stack - 0xc0 | x23 | x4
  unsigned long v116; // d0 | stack - 0x1e0 | stack - 0xb8 | x24 | x3
  unsigned long v117; // q0 | stack - 0x1d8 | stack - 0x468 | stack - 0xb0 | x25 | x28
  unsigned long v118; // d0 | d1 | stack - 0x1d0 | stack - 0x2b0 | stack - 0x2d0 | stack - 0x3e0 | x9
  unsigned long v119; // q0 | q1 | stack - 0x1c8 | stack - 0x2c8 | stack - 0x3d8 | x8
  unsigned long v120; // d0 | d1 | stack - 0x1c0 | stack - 0x2c0 | stack - 0x3d0
  unsigned long v121; // q0 | q1 | stack - 0x1b8 | stack - 0x2b8 | stack - 0x3c8
  char v122 [16]; // q0 | q1 | stack - 0x1a0 | stack - 0x2a0
  unsigned long v123; // stack - 0x190
  unsigned long v124; // stack - 0x188 | stack - 0x470 | x8
  long v125; // q0 | stack - 0x160 | stack - 0x288 | x8
  unsigned long v126; // d1 | stack - 0x158 | stack - 0x280
  unsigned long v127; // q1 | stack - 0x150 | stack - 0x278
  void *v128; // q0 | stack - 0x140 | stack - 0x268 | stack - 0x318 | stack - 0x428 | x1 | x26
  unsigned long v129; // d1 | stack - 0x138 | stack - 0x260
  unsigned long v130; // q1 | stack - 0x130 | stack - 0x258
  unsigned long *v131; // q0 | stack - 0x120 | stack - 0x248 | stack - 0x320 | x2 | x21
  unsigned long v132; // d1 | stack - 0x118
  unsigned long v133; // q1 | stack - 0x110
  unsigned long v134; // q1 | stack - 0x100 | stack - 0x468 | x25 | x28 | x8 | x9
  unsigned long v135; // d0 | stack - 0xf8
  unsigned long v136; // q0 | stack - 0xf0
  long v137; // q0 | stack - 0x358 | stack - 0x460 | stack - 0xe0 | x8 | x9
  unsigned long v138; // d1 | stack - 0xd8
  unsigned long v139; // q1 | stack - 0xd0
  long v140; // q1 | stack - 0x1e8 | stack - 0xc0 | x23 | x4
  unsigned long v141; // d0 | stack - 0x1e0 | stack - 0xb8 | x24 | x3
  unsigned long v142; // q0 | stack - 0x1d8 | stack - 0x468 | stack - 0xb0 | x25 | x28
  unsigned long v143; // q0 | stack - 0x284 | stack - 0xa0
  unsigned long v144; // stack - 0x27c | stack - 0x98 | x9
  unsigned long v145; // stack - 0x88
  void *v146; // stack - 0x78
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v14,a1,a2);
  if (v14 != -1) {
    *(unsigned long *)a0[1] = CONCAT44(v90,v89);
    *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
    *(unsigned long *)a0[2] = CONCAT35(v94,v93);
    *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
    *(unsigned long *)a0[3] = CONCAT35(v98,v97);
    *(unsigned long *)&a0[3][8] = CONCAT35(v100,v99);
    *(unsigned long *)a0[4] = CONCAT44(v102,v101);
    *(int *)*a0 = v14;
    ((unsigned int *)*a0)[1] = v87;
    ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
    a0[5][0] = 0xff;
    return;
  }
  v22 = (long *)CONCAT44(v88,v20);
  *(unsigned long *)&v15[8] = v22[0xe];
  *(unsigned long *)v15 = 1;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v14,a1 + 0x88,0x1091f6f07,0x160,v15,1,1);
  v17 = CONCAT44(v87,v14);
  v66 = (char (*)[16])CONCAT44(v88,v20);
  if (v17 != -1) { // branch-flip
    v48 = CONCAT44(v90,v89);
    *(unsigned int *)&v8[8] = v91;
    *(unsigned long *)v8 = (char[8])v48;
    *(unsigned int *)&v8[0xc] = v92;
    if (v48) { // branch-flip
      v54 = *(long *)*v66;
      v56 = *(unsigned long **)&(*v66)[8];
      v55 = *(void **)v66[1];
      *(unsigned __int128 *)v19 = *(char (*)[16])&v66[1][8];
      v50 = (char (*)[16])((long)v66 + (v48 + -1) * 0x28);
      *(unsigned __int128 *)v4 = *v50;
      v46 = *(unsigned long *)v50[1];
      v53 = *(unsigned long *)&v50[1][8];
      *(unsigned long *)v66[2] = *(unsigned long *)v50[2];
      *v66 = *(unsigned __int128 *)v4;
      *(unsigned long *)v66[1] = v46;
      *(unsigned long *)&v66[1][8] = v53;
      *(unsigned long *)v8 = (char[8])(v48 + -1);
      v48 = *v16[0] + -1;
      *v16[0] = v48;
    }
    else {
      v54 = -1;
      v48 = *v16[0] + -1;
      *v16[0] = v48;
    }
    if (!v48)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v16);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v17);
    if (v17)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v17 * 0x28,8);
    if (v54 != -1) {
      memcpy(&v21,&v19,0x10);
      v18 = v54;
      v64 = v56;
      v65 = v55;
      if (3 <= *(unsigned long *)v15) {
        if ((*(unsigned long *)v15 != 3) && (*(unsigned long *)&v15[8] == -1)) {
          v49 = *v23;
          *v23 = v49 - 1;
          if (!(v49 - 1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v23);
        }
        else if (*(unsigned long *)&v15[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,*(unsigned long *)&v15[8],1);
      }
      *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x1091e2a0f,0x14);
      v55 = SUB168(*(unsigned __int128 *)v4,8);
      v44 = v55;
      if (!(SUB168(*(unsigned __int128 *)v4,0) & 1)) {
        *(unsigned long *)&v19[8] = 0x28;
        *(unsigned long *)v19 = 0x1091e2a23;
        if ((long)v55 <= -1) {
          *(unsigned long *)&v15[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          *(unsigned long *)v15 = (unsigned long)v19;
          v46 = 0x109436771;
label_105e8eec4:
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v20,v46,v15);
          *(unsigned long *)a0[1] = CONCAT44(v90,v89);
          *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
          *(unsigned long *)a0[2] = CONCAT35(v94,v93);
          *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
          memcpy(&v10[5],&v98,3);
          memcpy(&v10,&v97,5);
          memcpy(&v10[8],&v99,5);
          memcpy(&v10[0xd],&v100,3);
          a0[3] = *(unsigned __int128 *)v10;
          *(unsigned long *)a0[4] = CONCAT44(v102,v101);
          *(unsigned int *)*a0 = 2;
          ((unsigned int *)*a0)[1] = v87;
          ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
          goto label_105e8eefc;
        }
        *(unsigned __int128 *)v11 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x1091e2b02,0x16);
        v44 = SUB168(*(unsigned __int128 *)v11,8);
        if (SUB168(*(unsigned __int128 *)v11,0) != 1) {
          __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,v44,0x1091e2b18,0x2a);
          v47 = v14;
          if (v14 != -1) goto label_105e8ee7c;
          v1 = CONCAT44(v88,v20);
          __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v14,a1,a2);
          if (v14 != -1) {
            *(unsigned long *)&a0[1][5] = CONCAT17((char)v92,CONCAT43(v91,SUB43(v90,1)));
            *(unsigned long *)&a0[1][0xd] = CONCAT53(v93,SUB43(v92,1));
            *(unsigned long *)&a0[2][5] = CONCAT53(v95,v94);
            *(unsigned long *)&a0[2][0xd] = CONCAT53(v97,v96);
            *(unsigned long *)&a0[3][5] = CONCAT53(v99,v98);
            *(unsigned long *)&a0[3][0xd] = CONCAT17((char)v102,CONCAT43(v101,v100));
            *(unsigned int *)&a0[4][4] = v102;
            *(unsigned int *)&v4[3] = v20;
            memcpy(&v4,(char *)&v87 + 1,3);
            *(unsigned int *)&v4[7] = v88;
            *(unsigned int *)&v4[0xb] = v89;
            v4[0xf] = (char)v90;
            *(char (*)[16])((long)*a0 + 5) = *(unsigned __int128 *)v4;
            *(int *)*a0 = v14;
            ((char *)*a0)[4] = (char)v87;
            goto label_105e8eefc;
          }
          v49 = v1;
          if (!(v87 & 1)) {
label_105e8f184:
            *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x10776b890,0x10);
            v44 = SUB168(*(unsigned __int128 *)v4,8);
            if (!(SUB168(*(unsigned __int128 *)v4,0) & 1)) {
              __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,v44,0x1091e29eb,0x24);
              v47 = v14;
              if (v14 == -1) {
                v27 = CONCAT44(v88,v20);
                if (v1) { // branch-flip
                  v62 = v27 - v49;
                  if (v27 < v49) {
                    *(unsigned long *)&v15[8] = (unsigned long)__RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                    *(unsigned long *)v15 = (unsigned long)v26;
                    v23 = &v27;
                    v75 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
                    v46 = 0x10935945e;
                    goto label_105e8eec4;
                  }
                  v63 = 0;
                  v61 = v27 - 1;
                }
                else {
                  v63 = 2;
                }
                *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x1091e2b42,0x1a);
                v44 = SUB168(*(unsigned __int128 *)v4,8);
                if (SUB168(*(unsigned __int128 *)v4,0) & 1) goto label_105e8ee10;
                __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,v44,0x1091e2b5c,0x2e);
                v47 = v14;
                if (v14 == -1) {
                  v60 = CONCAT44(v88,v20);
                  v29 = v60; // branch-flip
                  if (v60 || v1) {
                    *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x1091e2b8a,0x13);
                    v44 = SUB168(*(unsigned __int128 *)v4,8);
                    if (SUB168(*(unsigned __int128 *)v4,0) & 1) goto label_105e8ee10;
                    __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,v44,0x1091e2b9d,0x2a);
                    v47 = v14;
                    if (v14 != -1) goto label_105e8ee7c;
                    v58 = CONCAT44(v88,v20);
                    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE50encode_active_history_replication_timeline_updatesB9_(&v14,a1,a2,a4,a5);
                    if (v14 == -1) {
                      v28 = CONCAT44(v88,v20);
                      a5 = CONCAT44(v90,v89);
                      a4 = CONCAT44(v92,v91);
                      v57 = CONCAT35(v94,v93);
                      if (v28 != v60) { // branch-flip
                        v87 = (unsigned long)&v28 >> 0x20;
                        v14 = (int)&v28;
                        v88 = 1;
                        v20 = 0x6d3c274;
                        v90 = (unsigned int)((unsigned long)&v29 >> 0x20);
                        v89 = SUB84(&v29,0);
                        v92 = 1;
                        v91 = 0x6d3c274;
                        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v30,0x10935c14d,&v14);
                        v20 = SUB84(*(unsigned long *)v30,4);
                        v87 = SUB84(*(unsigned long *)v30,0);
                        v89 = (unsigned int)((unsigned long)v73 >> 0x20);
                        v88 = (unsigned int)v73;
                        v91 = (unsigned int)((unsigned long)v74 >> 0x20);
                        v90 = (unsigned int)v74;
                        *(unsigned int *)*a0 = 2;
                        *(unsigned long *)((long)*a0 + 4) = CONCAT44(v87,v14);
                        *(unsigned long *)((long)*a0 + 0xc) = CONCAT44(v88,v20);
                        *(unsigned int *)&v6[8] = v90;
                        *(unsigned long *)v6 = v73;
                        *(unsigned int *)&v6[0xc] = v91;
                        a0[1] = *(unsigned __int128 *)v6;
                        a0[5][0] = 0xff;
                      }
                      else {
                        *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v18,0x1091f7117,0x11);
                        v46 = SUB168(*(unsigned __int128 *)v4,8);
                        v59 = v1;
                        if (SUB168(*(unsigned __int128 *)v4,0) != 1) goto label_105e8f41c;
                        *(unsigned int *)*a0 = 10;
                        ((unsigned long *)*a0)[1] = v46;
                        a0[5][0] = 0xff;
                      }
                      goto label_105e8f884;
                    }
                    *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
                    *(unsigned long *)a0[3] = CONCAT35(v98,v97);
                    *(unsigned long *)&a0[3][8] = CONCAT35(v100,v99);
                    *(unsigned long *)a0[4] = CONCAT44(v102,v101);
                    *(unsigned int *)&v5[4] = v88;
                    *(unsigned int *)v5 = v20;
                    *(unsigned int *)&v5[8] = v89;
                    *(unsigned int *)&v5[0xc] = v90;
                    *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
                    *(unsigned long *)a0[2] = CONCAT35(v94,v93);
                    *(int *)*a0 = v14;
                    ((unsigned int *)*a0)[1] = v87;
                    *(char (*)[16])((long)*a0 + 8) = *(unsigned __int128 *)v5;
                  }
                  else {
                    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                    v50 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1);
                    if (!v50) {
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28);
                      goto label_105e8f8d0;
                    }
                    *v50 = dat_1091f70ef;
                    *(unsigned long *)v50[1] = dat_1091f70ff;
                    *(unsigned long *)&v50[1][8] = dat_1091f7107;
                    *(unsigned long *)v50[2] = dat_1091f710f;
                    *(unsigned int *)*a0 = 8;
                    ((unsigned long *)*a0)[1] = 0x28;
                    *(char (**)[16])a0[1] = v50;
                    *(unsigned long *)&a0[1][8] = 0x28;
                  }
                  goto label_105e8eefc;
                }
              }
label_105e8ee7c:
              *(unsigned long *)a0[1] = CONCAT44(v90,v89);
              *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
              *(unsigned long *)a0[2] = CONCAT35(v94,v93);
              *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
              memcpy(&v9[5],&v98,3);
              memcpy(&v9,&v97,5);
              memcpy(&v9[8],&v99,5);
              memcpy(&v9[0xd],&v100,3);
              a0[3] = *(unsigned __int128 *)v9;
              *(unsigned long *)a0[4] = CONCAT44(v102,v101);
              *(int *)*a0 = v47;
              ((unsigned int *)*a0)[1] = v87;
              ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
              goto label_105e8eefc;
            }
            goto label_105e8ee10;
          }
          v87 = 0;
          v14 = 1;
          v88 = (unsigned int)((unsigned long)v22[0xe] >> 0x20);
          v20 = (unsigned int)v22[0xe];
          v94 = 0;
          v93 = 1;
          v96 = SUB163(*(unsigned __int128 *)v4,0xd);
          v95 = SUB165(*(unsigned __int128 *)v4,8);
          __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(v15,a1 + 0x88,0x1091f7067,0x79,&v14,2,1);
          if (*(unsigned long *)v15 == -1) {
            *(unsigned int *)*a0 = 10;
            ((unsigned long *)*a0)[1] = *(unsigned long *)&v15[8];
            a0[5][0] = 0xff;
            v46 = 2;
            goto label_105e8f10c;
          }
          v72 = v76;
          v24 = *(unsigned long *)v15;
          v71 = *(unsigned long *)&v15[8];
          __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(v19,&v24);
          if (*(unsigned long *)v19 == -1) {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10993f770);
            v46 = v45;
            v57 = v1;
label_105e8f41c:
            v56 = &dat_1091f7128;
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,v46,0x1091f7128,0x25);
            if (v14 == -1) goto label_105e8f498;
            *(unsigned long *)a0[1] = CONCAT44(v90,v89);
            *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
            *(unsigned long *)a0[2] = CONCAT35(v94,v93);
            *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
            memcpy(&v12[5],&v98,3);
            memcpy(&v12,&v97,5);
            memcpy(&v12[8],&v99,5);
            memcpy(&v12[0xd],&v100,3);
            a0[3] = *(unsigned __int128 *)v12;
            *(unsigned long *)a0[4] = CONCAT44(v102,v101);
            *(int *)*a0 = v14;
            ((unsigned int *)*a0)[1] = v87;
            ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
            a0[5][0] = 0xff;
            goto label_105e8f884;
          }
          memcpy(&v25,&v19,0x10);
          memcpy(&v67,&v69,0x10);
          v68 = v70;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v14,2);
          *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v25,(char *)0x1091eebe2,5);
          if (SUB168(*(unsigned __int128 *)v4,0) & 1) { // branch-flip
            *(unsigned int *)*a0 = 10;
            ((unsigned long *)*a0)[1] = SUB168(*(unsigned __int128 *)v4,8);
          }
          else {
            __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend23history_replication_u64(&v14,SUB168(*(unsigned __int128 *)v4,8),0x1091f70e0,0xf);
            if (v14 == -1) {
              v49 = CONCAT44(v88,v20);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v25);
              goto label_105e8f184;
            }
            *(unsigned long *)a0[1] = CONCAT44(v90,v89);
            *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
            *(unsigned long *)a0[2] = CONCAT35(v94,v93);
            *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
            memcpy(&v11[5],&v98,3);
            memcpy(&v11,&v97,5);
            memcpy(&v11[8],&v99,5);
            memcpy(&v11[0xd],&v100,3);
            a0[3] = *(unsigned __int128 *)v11;
            *(unsigned long *)a0[4] = CONCAT44(v102,v101);
            *(int *)*a0 = v14;
            ((unsigned int *)*a0)[1] = v87;
            ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
          }
          a0[5][0] = 0xff;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v25);
          goto label_105e8ef04;
        }
      }
label_105e8ee10:
      *(unsigned int *)*a0 = 10;
      ((void **)*a0)[1] = v44;
      goto label_105e8eefc;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v50 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x23,1);
    if (v50) {
      *(unsigned int *)&v50[1][0xf] = 0x7974706d;
      *v50 = dat_1091e24b6;
      *(unsigned long *)v50[1] = dat_1091e24c6;
      *(unsigned long *)&v50[1][8] = dat_1091e24ce;
      *(unsigned int *)*a0 = 8;
      ((unsigned long *)*a0)[1] = 0x23;
      *(char (**)[16])a0[1] = v50;
      *(unsigned long *)&a0[1][8] = 0x23;
      a0[5][0] = 0xff;
      v43 = v23;
      goto label_105e8ed34;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x23);
    v49 = 0xffffffffffffffff;
label_105e8f498:
    v48 = CONCAT44(v88,v20) + 1;
    if (0xffffffffffffffff <= CONCAT44(v88,v20)) { // branch-flip
label_105e8f8d0:
      v46 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091e24d9,0x30);
label_105e8f8e0:
      *(unsigned int *)*a0 = 10;
      ((unsigned long *)*a0)[1] = v46;
      a0[5][0] = 0xff;
label_105e8f884:
      if (a5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a4,a5,1);
    }
    else {
      *(unsigned __int128 *)v15 = *a2;
      v76 = v59;
      v78 = v60;
      v79 = 0;
      v31 = v62;
      v80 = v61;
      v23 = a3;
      v75 = v55;
      v77 = v49;
      v81 = v63;
      __RNvNtCs3D23YHuNlAj_7deltadb19history_replication38encode_history_replication_pack_prefix(&v14,v15);
      v54 = CONCAT44(v87,v14);
      v46 = CONCAT44(v88,v20);
      if (v54 == -1) goto label_105e8f8e0;
      v49 = CONCAT44(v90,v89);
      v53 = v51;
      if (v54) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v54,1);
        v53 = v52;
      }
      v1 = v49 + v58;
      if ((CARRY8(v49,v58)) || (v54 = v1 + v57, CARRY8(v1,v57))) {
        v46 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091df1eb,0x37);
        *(unsigned int *)*a0 = 10;
        ((unsigned long *)*a0)[1] = v46;
        a0[5][0] = 0xff;
        goto label_105e8f884;
      }
      v79 = v54; // branch-flip
      if (v59) {
        __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend38history_replication_entry_range_bounds(&v14,&v31);
        if (v14 != -1) {
          *(unsigned long *)&a0[1][8] = CONCAT44(v92,v91);
          *(unsigned long *)a0[2] = CONCAT35(v94,v93);
          *(unsigned long *)&a0[2][8] = CONCAT35(v96,v95);
          *(unsigned long *)a0[3] = CONCAT35(v98,v97);
          memcpy(&v13[5],&v100,3);
          memcpy(&v13,&v99,5);
          *(unsigned int *)&v13[8] = v101;
          *(unsigned int *)&v13[0xc] = v102;
          *(char (*)[16])&a0[3][8] = *(unsigned __int128 *)v13;
          *(int *)*a0 = v14;
          ((unsigned int *)*a0)[1] = v87;
          ((unsigned long *)*a0)[1] = CONCAT44(v88,v20);
          *(unsigned long *)a0[1] = CONCAT44(v90,v89);
          a0[5][0] = 0xff;
          goto label_105e8f884;
        }
        v83 = CONCAT44(v88,v20);
        v53 = CONCAT44(v90,v89);
        v39 = 1;
      }
      else {
        v39 = 0;
        v83 = 0;
      }
      v125 = v22[0xe];
      v37 = 1;
      v36 = 1;
      *(unsigned long *)&v25[8] = 0x1e;
      *(unsigned long *)v25 = 0x1091ebf89;
      v38[0] = v39;
      v128 = v55;
      if ((long)a3 < 0) {
        *(unsigned long *)&v19[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long *)v19 = (unsigned long)v25;
        v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v19);
        *(unsigned int *)*a0 = 10;
        ((unsigned long *)*a0)[1] = v46;
        a0[5][0] = 0xff;
label_105e8f9b0:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v36);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v37);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v38);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v39);
        goto label_105e8f884;
      }
      v35 = 1;
      *(unsigned long *)&v25[8] = 0x2a;
      *(unsigned long *)v25 = 0x1091ef4be;
      v131 = a3;
      if (v59 < 0) {
        *(unsigned long *)&v19[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long *)v19 = (unsigned long)v25;
        v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v19);
        *(unsigned int *)*a0 = 10;
        ((unsigned long *)*a0)[1] = v46;
        a0[5][0] = 0xff;
label_105e8f9a8:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v35);
        goto label_105e8f9b0;
      }
      v34 = 1;
      v134 = v59;
      *(unsigned long *)&v25[8] = 0x2e;
      *(unsigned long *)v25 = 0x1091ef4e8;
      if (v60 <= -1) {
        *(unsigned long *)&v19[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long *)v19 = (unsigned long)v25;
        v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v19);
        *(unsigned int *)*a0 = 10;
        ((unsigned long *)*a0)[1] = v46;
        a0[5][0] = 0xff;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v34);
        goto label_105e8f9a8;
      }
      v32 = 1;
      v137 = v60;
      v42 = (unsigned long *)0x4;
      *(unsigned long *)&v25[8] = v83;
      *(unsigned long *)v25 = v39;
      *(unsigned long *)&v67[8] = v85;
      *(unsigned long *)v67 = v84;
      *(unsigned long *)&v19[8] = v53;
      *(unsigned long *)v19 = v39;
      memcpy(&v69,&v86,0x10);
      v40 = (char *)0x1091efc4c;
      v145 = 0x2a;
      v140 = a5; // branch-flip
      v141 = a4;
      v142 = v57;
      if (0 <= (long)v58) {
        v87 = 0;
        v14 = 1;
        v88 = (unsigned int)((unsigned long)v125 >> 0x20);
        v20 = (unsigned int)v125;
        v90 = (unsigned int)((unsigned long)v126 >> 0x20);
        v89 = (unsigned int)v126;
        v92 = (unsigned int)((unsigned long)v127 >> 0x20);
        v91 = (unsigned int)v127;
        v94 = 0;
        v93 = 1;
        v96 = (undefined3)((unsigned long)v55 >> 0x28);
        v95 = SUB85(v55,0);
        v98 = (undefined3)((unsigned long)v129 >> 0x28);
        v97 = (undefined5)v129;
        v100 = (undefined3)((unsigned long)v130 >> 0x28);
        v99 = (undefined5)v130;
        v102 = 0;
        v101 = 1;
        v104 = v132;
        v105 = v133;
        v106 = 1;
        v107 = v59;
        v108 = v135;
        v109 = v136;
        v110 = 1;
        v111 = v60;
        v112 = v138;
        v113 = v139;
        v114 = 4;
        v120 = v84;
        v121 = v85;
        *(unsigned long *)&v3[8] = v53;
        *(unsigned long *)v3 = v39;
        memcpy(&v122,&v86,0x10);
        v123 = 1;
        v124 = v58;
        v103 = a3;
        v115 = a5;
        v116 = a4;
        v117 = v57;
        v118 = v39;
        v119 = v83;
        *(unsigned __int128 *)v4 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f714d,0x12e,&v14,9);
        if (SUB168(*(unsigned __int128 *)v4,0) != 1) { // branch-flip
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v14,9);
          v87 = 0;
          v14 = 1;
          v88 = (unsigned int)((unsigned long)v22[0xe] >> 0x20);
          v20 = (unsigned int)v22[0xe];
          *(unsigned __int128 *)v4 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f727b,0x5a,&v14,1);
          v54 = SUB168(*(unsigned __int128 *)v4,8);
          if (SUB168(*(unsigned __int128 *)v4,0) != 1) {
            v32 = v54;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v14,1);
            if (v60 != v54) { // branch-flip
              v87 = (unsigned long)&v32 >> 0x20;
              v14 = (int)&v32;
              v88 = 1;
              v20 = 0x6d3c274;
              v90 = (unsigned int)((unsigned long)&v29 >> 0x20);
              v89 = SUB84(&v29,0);
              v92 = 1;
              v91 = 0x6d3c274;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v33,0x10935c10b,&v14);
              v20 = SUB84(*(unsigned long *)v33,4);
              v87 = SUB84(*(unsigned long *)v33,0);
              v89 = (unsigned int)((unsigned long)v143 >> 0x20);
              v88 = (unsigned int)v143;
              v91 = (unsigned int)((unsigned long)v144 >> 0x20);
              v90 = (unsigned int)v144;
              *(unsigned int *)*a0 = 2;
              *(unsigned long *)((long)*a0 + 4) = CONCAT44(v87,v14);
              *(unsigned long *)((long)*a0 + 0xc) = CONCAT44(v88,v20);
              *(unsigned int *)&v7[8] = v90;
              *(unsigned long *)v7 = v143;
              *(unsigned int *)&v7[0xc] = v91;
              a0[1] = *(unsigned __int128 *)v7;
            }
            else {
              v44 = &v55[1];
              v42 = &dat_1091e2a23;
              v140 = 0x28;
              if (0 <= (long)v44) {
                *(unsigned long *)&v19[8] = (unsigned long)v44;
                *(unsigned long *)v19 = 1;
                v140 = 0x25;
                v42 = v56;
                if (v48 < 0) {
                  *(unsigned long *)&v25[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                  *(unsigned long *)v25 = (unsigned long)&v42;
                  v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v25);
                  *(unsigned int *)*a0 = 10;
                  ((unsigned long *)*a0)[1] = v46;
                  a0[5][0] = 0xff;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v19);
                  goto label_105e8ef04;
                }
                v103 = (unsigned long *)v22[0xe];
                v88 = (unsigned int)((unsigned long)v44 >> 0x20);
                v20 = SUB84(v44,0);
                v87 = 0;
                v14 = 1;
                v92 = SUB164(*(unsigned __int128 *)v69,0xc);
                v91 = SUB164(*(unsigned __int128 *)v69,8);
                v90 = SUB164(*(unsigned __int128 *)v69,4);
                v89 = SUB164(*(unsigned __int128 *)v69,0);
                v94 = 0;
                v93 = 1;
                v96 = (undefined3)((unsigned long)v48 >> 0x28);
                v95 = (undefined5)v48;
                v102 = 0;
                v101 = 1;
                *(unsigned __int128 *)v4 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f72d5,0x125,&v14,3);
                if (SUB168(*(unsigned __int128 *)v4,0) != 1) {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v14,3);
                  *(unsigned long *)a0[2] = v76;
                  *(unsigned long *)&a0[2][8] = v77;
                  *(long *)a0[3] = v78;
                  *(long *)&a0[3][8] = v79;
                  *(long *)a0[4] = v31;
                  *(long *)&a0[4][8] = v80;
                  *(unsigned long *)a0[5] = CONCAT71(v82,v81);
                  *(unsigned long *)&v2[8] = (unsigned long)v75;
                  *(unsigned long *)v2 = (unsigned long)v23;
                  *a0 = *(unsigned __int128 *)v15;
                  a0[1] = *(unsigned __int128 *)v2;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v18);
                  goto label_105e8ef44;
                }
                *(unsigned int *)*a0 = 10;
                ((unsigned long *)*a0)[1] = SUB168(*(unsigned __int128 *)v4,8);
                a0[5][0] = 0xff;
                v46 = 3;
                goto label_105e8f10c;
              }
              *(unsigned long *)&v25[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              *(unsigned long *)v25 = (unsigned long)&v42;
              v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,v25);
              *(unsigned int *)*a0 = 10;
              ((unsigned long *)*a0)[1] = v46;
            }
label_105e8eefc:
            a0[5][0] = 0xff;
            goto label_105e8ef04;
          }
          *(unsigned int *)*a0 = 10;
          ((long *)*a0)[1] = v54;
          a0[5][0] = 0xff;
          v46 = 1;
        }
        else {
          *(unsigned int *)*a0 = 10;
          ((unsigned long *)*a0)[1] = SUB168(*(unsigned __int128 *)v4,8);
          a0[5][0] = 0xff;
          v46 = 9;
        }
label_105e8f10c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v14,v46);
      }
      else {
        v41 = &v40;
        v146 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v46 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v41);
        *(unsigned int *)*a0 = 10;
        ((unsigned long *)*a0)[1] = v46;
        a0[5][0] = 0xff;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v19);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v25);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v42);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v32);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v34);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v35);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v36);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v37);
      }
    }
label_105e8ef04:
    v48 = *(long *)*(unsigned long *)v21;
    *(long *)*(unsigned long *)v21 = v48 + -1;
    if (!(v48 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v21);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v18);
    if (!v18) goto label_105e8ef44;
    v46 = 8;
    v43 = v64;
    v48 = v18 << 5;
  }
  else {
    *(unsigned int *)*a0 = 10;
    ((char (**)[16])*a0)[1] = v66;
    a0[5][0] = 0xff;
    v43 = v23;
label_105e8ed34:
    v23 = v43;
    if (*(unsigned long *)v15 <= 2) goto label_105e8ef44;
    if ((*(unsigned long *)v15 != 3) && (*(unsigned long *)&v15[8] == -1)) {
      v49 = *v43;
      *v43 = v49 - 1;
      if (!(v49 - 1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v23);
      goto label_105e8ef44;
    }
    if (!*(unsigned long *)&v15[8]) goto label_105e8ef44;
    v46 = 1;
    v48 = *(unsigned long *)&v15[8];
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v48,v46);
label_105e8ef44:
  v48 = *v22;
  *v22 = v48 + -1;
  LORelease();
  if (v48 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v22);
  return;
}
