// Generated c pseudocode; not original source.
// Address: 0x105ea1778; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend35read_history_replication_pack_chunkB9_(unsigned long *a0,char a1[16],undefined16 a2,char a3[16],unsigned long a4,void *a5,unsigned long *a6)
{
  unsigned long v1; // stack - 0x1b8 | stack - 0x388 | x21 | x8
  char v2; // stack - 0x38c | w8
  char (*v3)[16]; // stack - 0x268 | stack - 0x3f0 | stack - 0x410 | stack - 0x428 | x1 | x24 | x8
  char v4 [16]; // q0 | stack - 0x244 | stack - 0x248 | stack - 0x250 | stack - 0x2b8 | stack - 0x360 | x1:x0
  char v5 [16]; // q0 | stack - 0x238 | stack - 0x23c | stack - 0x244 | stack - 0x300
  char v6 [16]; // q1 | stack - 0x234 | stack - 0x238 | stack - 0x240 | stack - 0x350
  char v7 [8]; // d0 | q0 | stack - 0x1c0 | stack - 0x23c | stack - 0x240 | stack - 0x244 | stack - 0x248 | stack - 0x250 | stack - 0x3b8 | stack - 0xe0 | w24 | w8 | x26 | x8 | x9
  char v8 [8]; // q0 | q1 | stack - 0x120 | stack - 0x1b0 | stack - 0x234 | stack - 0x238 | x8
  char v9 [16]; // d0 | q0 | stack - 0x198 | stack - 0x230 | stack - 0x234 | stack - 0x238 | stack - 0x380 | stack - 0xc0
  char v10 [16]; // q0 | q1 | stack - 0x234 | stack - 0x238 | stack - 0x260 | x2
  char v11 [16]; // d1 | q0 | q1 | ram 0x10993c148 | stack - 0x150 | stack - 0x234 | stack - 0x238 | stack - 0x348
  char v12 [16]; // q0 | stack - 0x230 | stack - 0x234 | stack - 0x238 | stack - 0x380 | stack - 0xc0
  char v13 [16]; // q1 | q3 | stack - 0x220 | stack - 0x330
  char v14 [16]; // q0 | stack - 0xf8
  char v15 [16]; // stack - 0x288
  char *v16; // stack - 0x228 | stack - 0x420 | x11 | x8
  unsigned int v17; // stack - 0x250 | stack - 0x3b8 | stack - 0x420 | w14 | w19 | w24 | w8 | w9
  unsigned long v18; // d0 | stack - 0x250 | stack - 0x360 | x19 | x8
  long *v19; // stack - 0x298 | x8
  long v20; // stack - 0x2c0 | x24 | x8
  char v21 [8]; // d0 | q0 | stack - 0x1c0 | x26 | x8
  unsigned int v22; // stack - 0x248
  char v23 [16]; // q1 | stack - 0x260 | stack - 0x2a8 | x8
  long *v24; // stack - 0x2c8 | x24 | x8 | x9
  long *v25; // q0 | stack - 0x248 | stack - 0x358 | x8
  unsigned int v26; // stack - 0x240
  long *v27; // d1 | d2 | q1 | stack - 0x220 | stack - 0x368 | stack - 0xb0 | x8
  char v28 [16]; // q1 | stack - 0x1b0 | stack - 0x200 | x8
  long *v29; // stack - 0x1e0 | x8
  char *v30; // stack - 0x130 | x8
  char **v31; // stack - 0x108 | stack - 0x3e8 | x22 | x8 | x9
  char *v32; // stack - 0x90
  char **v33; // stack - 0x80 | x8
  char v34 [16]; // q0 | ram 0x10993c138 | stack - 0x158 | stack - 0x160 | stack - 0x228 | stack - 0x23c | stack - 0x240 | stack - 0x244 | stack - 0x248 | stack - 0x358 | stack - 0x398 | x27 | x8 | x9
  long v35; // d0 | stack - 0x270 | stack - 0x418 | x8
  long v36; // stack - 0x178
  unsigned long v37; // q0 | stack - 0x1b8 | stack - 0x3b8 | stack - 0xd0 | x20 | x24 | x25 | x8
  unsigned long v38; // d0 | stack - 0x24c | stack - 0x308
  unsigned long v39; // stack - 0x1a8 | x8
  long *v40; // q1 | stack - 0x238 | stack - 0x348 | x8
  char (*v41)[16]; // d1 | stack - 0x1a0 | stack - 0x240 | stack - 0x268 | stack - 0x288 | stack - 0x3b8 | stack - 0x3d8 | stack - 0x400 | stack - 0x428 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x10 | x11 | x24 | x25 | x26 | x28 | x8 | x9
  long *v42; // q1 | stack - 0x220 | stack - 0x368 | stack - 0xb0 | x8
  unsigned long v43; // stack - 0x234 | stack - 0x238 | stack - 0x23c | stack - 0x240 | stack - 0xd8 | x1 | x10 | x28 | x8 | x9
  char (*v44)[16]; // q2 | stack - 0x208 | stack - 0x3d8 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x25 | x28
  unsigned long *v45; // x0
  char *v46; // stack - 0x1e8 | stack - 0x3b0 | stack - 0xb8 | x10 | x8 | x9
  char (*v47)[16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x0 | x20 | x8 | x9
  long v48; // d0 | q0 | stack - 0x1b0 | stack - 0x248 | stack - 0x2b8 | stack - 0x410 | tmp_ldxn | x8 | x9
  char *v49; // stack - 0x288 | x8
  long *v50; // x28 | x8
  unsigned long v51; // stack - 0x360 | stack - 0x398 | x0 | x19 | x27 | x8 | x9
  char (*v52)[16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x3d8 | stack - 0x400 | stack - 0x420 | x1 | x14 | x24 | x26 | x8 | x9
  unsigned int v53; // stack - 0x24c | stack - 0x250 | w13 | w19
  unsigned long v54; // x21
  unsigned long *v55; // stack - 0x240 | x22
  unsigned int v56; // stack - 0x24c | w23
  char (*v57)[16]; // stack - 0x1b8 | stack - 0xd0 | x24 | x25
  long v58; // stack - 0x270 | stack - 0x2c0 | stack - 0x418 | x24 | x8
  unsigned long v59; // d2 | stack - 0x1a8 | stack - 0x228 | stack - 0x3d8 | x24 | x26 | x8
  char (*v60)[16]; // stack - 0x1b8 | stack - 0xd0 | x24 | x25
  undefined8 v61; // d0 | stack - 0x1c0 | stack - 0x250 | stack - 0xe0 | x26
  long *v62; // stack - 0x2c8 | x24 | x26 | x28
  unsigned long v63; // q0 | stack - 0x158 | stack - 0x228 | stack - 0x398 | x27 | x8 | x9
  unsigned long v64; // x24 | x27
  unsigned long *v65; // stack - 0x250 | x28
  long *v66; // x28
  unsigned long v67; // d1
  unsigned long v68; // q1
  char v69 [16]; // d2 | q1 | q2 | stack - 0x1a8 | stack - 0x220 | stack - 0x228 | stack - 0x370 | stack - 0x3d8 | stack - 0xb0 | x26
  char (*v70)[16]; // stack - 0x3b8 | stack - 0x420 | x24 | x8
  char (*v71)[16]; // stack - 0x1b0 | stack - 0x408 | stack - 0xc8 | x8
  char (*v72)[16]; // stack - 0x218 | stack - 0x3d8 | stack - 0x400 | stack - 0xa8 | x1 | x11 | x12 | x24 | x26 | x8 | x9
  char (*v73)[16]; // q1 | stack - 0x1a8 | stack - 0x238 | stack - 0x3f8 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x11 | x12 | x25 | x9
  char (*v74)[16]; // stack - 0x1c0 | stack - 0x3f0 | stack - 0x410 | stack - 0xa0 | stack - 0xd8 | x1 | x11 | x8 | x9
  char (*v75)[16]; // d1 | stack - 0x1a0 | stack - 0x240 | stack - 0x268 | stack - 0x3b8 | stack - 0x3d8 | stack - 0x400 | stack - 0x428 | stack - 0xd0 | stack - 0xd8 | x0 | x1 | x10 | x11 | x24 | x26 | x28 | x8 | x9
  char (*v76)[16]; // stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x10 | x8 | x9
  char (*v77)[16]; // stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | x10 | x13 | x8 | x9
  char (*v78)[16]; // stack - 0x1b8 | stack - 0x3a0 | stack - 0x3b8 | stack - 0x3c8 | stack - 0x3d0 | stack - 0x420 | x1 | x14 | x24 | x26 | x8 | x9
  char v79 [16]; // d1 | q1 | q2 | stack - 0x188 | stack - 0x190 | stack - 0x220 | stack - 0x368 | stack - 0x370 | stack - 0xb0
  unsigned long v80; // d1 | stack - 0x240 | stack - 0x350
  unsigned long v81; // stack - 0x340
  char *v82; // stack - 0x228 | stack - 0x338 | stack - 0xb8
  unsigned long v83; // d0 | stack - 0x320 | stack - 0xe0
  unsigned long v84; // q0 | stack - 0x318 | stack - 0xd8
  unsigned long v85; // q0 | stack - 0x244 | stack - 0x300
  unsigned long v86; // stack - 0x23c | stack - 0x2f8 | x8
  char v87 [16]; // d0 | q0 | stack - 0x2f0
  long *v88; // d1 | stack - 0x220 | stack - 0x2e0
  char (*v89)[16]; // q1 | stack - 0x218 | stack - 0x2d8
  unsigned long v90; // stack - 0x210 | stack - 0x2d0 | x8
  char v91 [16]; // d1 | q0 | stack - 0x240 | stack - 0x248 | stack - 0x270 | stack - 0x2b0 | stack - 0x2b8 | x8
  char (*v92)[16]; // stack - 0x290 | stack - 0xd8 | x28
  unsigned long v93; // stack - 0x278 | stack - 0xc0 | x9
  char (*v94)[16]; // q0 | stack - 0x268 | stack - 0x428 | x1 | x24 | x9
  unsigned int v95; // stack - 0x24c | stack - 0x3c8 | stack - 0x3d0 | w13 | w23 | w8 | w9
  unsigned int v96; // stack - 0x244
  unsigned int v97; // stack - 0x23c
  unsigned int v98; // stack - 0x238
  unsigned int v99; // stack - 0x234
  char (*v100)[16]; // d0 | d1 | stack - 0x230 | stack - 0x2f0 | x8 | x9
  char *v101; // d1 | q0 | q1 | stack - 0x228 | stack - 0x2e8 | stack - 0x338 | stack - 0x370 | stack - 0x420 | stack - 0xb8 | x1 | x11 | x8
  char (*v102)[16]; // q1 | q2 | stack - 0x218 | stack - 0xa8 | x12 | x8
  char v103 [16]; // q0 | stack - 0x1c0 | stack - 0x208 | stack - 0x210 | x1 | x11 | x8
  unsigned long v104; // stack - 0x1f0 | x8
  char *v105; // stack - 0x1e8 | stack - 0x3b0 | stack - 0xb8 | x1 | x10 | x8 | x9
  unsigned long v106; // stack - 0x1d8
  unsigned long v107; // stack - 0x1c8
  char (*v108)[16]; // stack - 0x110 | stack - 0x1a0 | stack - 0x230 | stack - 0x3b8 | stack - 0x3d8 | x1 | x8 | x9
  unsigned long v109; // stack - 0x198
  unsigned long v110; // d1 | stack - 0x190 | stack - 0x370 | x8
  unsigned long v111; // q1 | stack - 0x188 | stack - 0x368
  char (*v112)[16]; // stack - 0x170 | stack - 0xd8 | x8
  char (*v113)[16]; // stack - 0x168 | stack - 0xd0 | x10
  unsigned long v114; // stack - 0x140 | x0
  unsigned long v115; // stack - 0x138 | x1
  unsigned long v116; // stack - 0x128
  char v117 [16]; // q1 | stack - 0x120
  char (*v118)[16]; // stack - 0x110 | x8
  char (*v119)[16]; // stack - 0x100
  unsigned long v120; // stack - 0xc0 | stack - 0xe8 | x10
  char (*v121)[16]; // q1 | stack - 0x1a8 | stack - 0x230 | stack - 0x238 | stack - 0x280 | stack - 0x3f8 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x11 | x12 | x25 | x8 | x9
  unsigned long v122; // stack - 0x230 | stack - 0xc0 | x10 | x8 | x9
  char *v123; // d1 | stack - 0x1e8 | stack - 0x228 | stack - 0x370 | stack - 0x3b0 | stack - 0xb8 | x1 | x10 | x8 | x9
  char (*v124)[16]; // stack - 0x218 | stack - 0xa8 | x11 | x8
  char (*v125)[16]; // stack - 0xa0 | x8
  unsigned long v126; // stack - 0x88
  void *v127; // stack - 0x78
  
  v46 = *(char **)((long)a5 + 0x18);
  v2 = ((char *)a5)[0x50];
  v51 = ((unsigned long *)a5)[8];
  v1 = ((unsigned long *)a5)[9];
  v55 = &((unsigned long *)a5)[5];
  v47 = (char (*)[16])*v55;
  v54 = 0x18;
  v76 = v47;
  v77 = v47;
  v78 = v47;
  while( true ) {
    v59 = *a6;
    v64 = a6[1];
    *a6 = 5;
    v48 = v59 - 2;
    if (v59 <= 1)
      v48 = 1;
    if (v48 != 1) {
      if (v48 != 2) {
        if (v48 != 3) {
          *a6 = 0;
          a6[2] = 0xffffffffffffffff;
          __RNvNtCs3D23YHuNlAj_7deltadb19history_replication38encode_history_replication_pack_prefix(&v17,a5);
          if (CONCAT44(v95,v17) == 0xffffffffffffffff) {
            *(unsigned int *)a0 = 10;
            a0[1] = CONCAT44(v96,v22);
            return;
          }
          a0[1] = CONCAT44(v95,v17);
          a0[2] = CONCAT44(v96,v22);
          a0[3] = CONCAT44(v97,v26);
          *(unsigned int *)a0 = 0xffffffff;
          return;
        }
        a0[1] = 0xfffffffffffffffe;
        goto label_105ea2d68;
      }
      a6[0x11] = ((unsigned long *)a5)[6];
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v17,a4,a5);
      if (v17 != 0xffffffff) {
        v47 = (char (*)[16])CONCAT44(v96,v22);
        v55 = (unsigned long *)CONCAT44(v97,v26);
        v54 = CONCAT44(v99,v98);
        *(unsigned long *)&v87[8] = (unsigned long)v101;
        *(unsigned long *)v87 = (unsigned long)v100;
        v88 = v27;
        v89 = v102;
        v90 = *(unsigned long *)v103;
        v53 = v17;
        v56 = v95;
        goto label_105ea2b04;
      }
      v19 = (long *)CONCAT44(v96,v22);
      v30 = (char *)0x1091eb7b4;
      v116 = 0x21;
      if (0 <= (long)v46) { // branch-flip
        v43 = (char (*)[16])v19[0xe];
        *(unsigned long *)v7 = 1;
        v122 = 1;
        v123 = v46;
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v17,a4 + 0x88,(char *)0x1091ed79e,0x8e,v7,2,1);
        v47 = (char (*)[16])CONCAT44(v96,v22);
        if (CONCAT44(v95,v17) != -1) { // branch-flip
          v48 = CONCAT44(v97,v26);
          *(unsigned int *)&v8[8] = v98;
          *(unsigned long *)v8 = (char[8])v48;
          *(unsigned int *)&v8[0xc] = v99;
          v108 = v100;
          v37 = v47;
          *(unsigned long *)v21 = (char[8])CONCAT44(v95,v17);
          if (v48) { // branch-flip
            v51 = *(unsigned long *)*v47;
            *(unsigned __int128 *)v34 = *(char (*)[16])&(*v47)[8];
            *(unsigned __int128 *)v11 = *(char (*)[16])&v47[1][8];
            v52 = (char (*)[16])((long)v47 + (v48 + -1) * 0x28);
            *(unsigned __int128 *)v4 = *v52;
            v67 = *(unsigned long *)v52[1];
            v68 = *(unsigned long *)&v52[1][8];
            *(unsigned long *)v47[2] = *(unsigned long *)v52[2];
            *v47 = *(unsigned __int128 *)v4;
            *(unsigned long *)v47[1] = v67;
            *(unsigned long *)&v47[1][8] = v68;
            *(unsigned long *)v8 = (char[8])(v48 + -1);
            v48 = *(long *)*v39 + -1;
            *(long *)*v39 = v48;
          }
          else {
            v51 = 0xffffffffffffffff;
            v48 = *(long *)*v39 + -1;
            *(long *)*v39 = v48;
          }
          if (!v48)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v39);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(v21);
          if (*(unsigned long *)v21)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,(long)*(unsigned long *)v21 * 0x28,8);
          if (v51 != 0xffffffffffffffff) {
            v80 = SUB168(*(unsigned __int128 *)v34,8);
            v25 = SUB168(*(unsigned __int128 *)v34,0);
            v81 = SUB168(*(unsigned __int128 *)v11,8);
            v40 = SUB168(*(unsigned __int128 *)v11,0);
            v18 = v51;
            if (3 <= (unsigned long)*(unsigned long *)v7) {
              if ((*(unsigned long *)v7 != 3) && (v43 == (char (*)[16])0xffffffffffffffff)) {
                v48 = *(long *)*v41 + -1;
                *(long *)*v41 = v48;
                if (!v48)
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v41);
              }
              else if (v43)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v43,1);
            }
            if (3 <= v122) {
              if ((v122 != 3) && (v123 == (char *)0xffffffffffffffff)) {
                v48 = *v42;
                *v42 = v48 + -1;
                if (!(v48 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v42);
              }
              else if (v123)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v123,1);
            }
            v55 = &v18;
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtB6_7SqlBlobEBa_(&v17,&v18,(char *)0x1091ed82c,0x18);
            v51 = CONCAT44(v95,v17);
            v47 = (char (*)[16])CONCAT44(v96,v22);
            if (v51 != 0xfffffffffffffffe) {
              v1 = CONCAT44(v97,v26);
              v48 = *v40;
              *v40 = v48 + -1;
              if (!(v48 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v40);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v18);
              if (v18)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v18 << 5,8);
              v48 = *v19;
              *v19 = v48 + -1;
              LORelease();
              if (v48 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v19);
              }
              a0[1] = v51;
              a0[2] = (unsigned long)v47;
              a0[3] = v1;
              goto label_105ea2d68;
            }
            v48 = *v40;
            *v40 = v48 + -1;
            if (!(v48 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v40);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v18);
            if (v18)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v18 << 5,8);
            goto label_105ea315c;
          }
          v119 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v31 = (char **)((long)a5 + 0x18);
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109358f7c,&v31);
          a4 = v95;
          v47 = (char (*)[16])CONCAT44(v96,v22);
          v55 = (unsigned long *)CONCAT44(v97,v26);
          v54 = CONCAT44(v99,v98);
          *(unsigned long *)&v87[8] = (unsigned long)v101;
          *(unsigned long *)v87 = (unsigned long)v100;
          v88 = v27;
          v89 = v102;
          v90 = *(unsigned long *)v103;
          v53 = 8;
        }
        else {
          v53 = 10;
        }
        if (3 <= (unsigned long)*(unsigned long *)v7) {
          if ((*(unsigned long *)v7 != 3) && (v43 == (char (*)[16])0xffffffffffffffff)) {
            v48 = *(long *)*v41 + -1;
            *(long *)*v41 = v48;
            if (!v48)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v41);
          }
          else if (v43)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v43,1);
        }
        if (3 <= v122) {
          if ((v122 != 3) && (v123 == (char *)0xffffffffffffffff)) {
            v48 = *v42;
            *v42 = v48 + -1;
            if (!(v48 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v42);
          }
          else if (v123)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v123,1);
        }
      }
      else {
        v31 = &v30;
        v119 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v47 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v31);
label_105ea315c:
        v53 = 10;
      }
      v56 = a4;
      v48 = *v19;
      *v19 = v48 + -1;
      LORelease();
      if (v48 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v19);
      }
label_105ea2b04:
      *(unsigned int *)a0 = v53;
      ((unsigned int *)a0)[1] = v56;
      a0[1] = (unsigned long)v47;
      a0[2] = (unsigned long)v55;
      a0[3] = v54;
      a0[4] = *(unsigned long *)v87;
      a0[5] = *(unsigned long *)&v87[8];
      a0[6] = (unsigned long)v88;
      a0[7] = (unsigned long)v89;
      a0[8] = v90;
      return;
    }
    v18 = a6[2];
    v25 = (long *)a6[3];
    v80 = a6[4];
    v40 = (long *)a6[5];
    *(unsigned __int128 *)v13 = *(char (*)[16])&a6[8];
    v82 = SUB168(*(char (*)[16])&a6[6],8);
    v81 = SUB168(*(char (*)[16])&a6[6],0);
    if (v18 != 0xffffffffffffffff) {
      __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkB9_(&v17,a4,a5,&v18,&a6[10]);
      if (v17 != 0xffffffff) {
        *(unsigned int *)&v7[4] = v97;
        *(unsigned int *)v7 = v26;
        *(unsigned int *)&v43 = v98;
        ((unsigned int *)&v43)[1] = v99;
        a0[4] = (unsigned long)v100;
        a0[5] = (unsigned long)v101;
        a0[6] = (unsigned long)v27;
        a0[7] = (unsigned long)v102;
        a0[8] = *(unsigned long *)v103;
        *(char (*)[16])&a0[2] = *(unsigned __int128 *)v7;
        *(unsigned int *)a0 = v17;
        ((unsigned int *)a0)[1] = v95;
        a0[1] = CONCAT44(v96,v22);
        goto label_105ea3364;
      }
      v63 = CONCAT44(v96,v22);
      v83 = CONCAT44(v97,v26);
      v84 = CONCAT44(v99,v98);
      v43 = (char (*)[16])v84;
      *(unsigned long *)v7 = (char[8])v83;
      if (v63 != 0xfffffffffffffffe) {
        v95 = v18 >> 0x20;
        v17 = v18;
        v96 = (unsigned int)((unsigned long)v25 >> 0x20);
        v22 = SUB84(v25,0);
        v97 = (unsigned int)(v80 >> 0x20);
        v26 = (unsigned int)v80;
        v99 = (unsigned int)((unsigned long)v40 >> 0x20);
        v98 = SUB84(v40,0);
        v101 = v82;
        v100 = (char (*)[16])v81;
        v102 = SUB168(*(unsigned __int128 *)v13,8);
        v27 = SUB168(*(unsigned __int128 *)v13,0);
        if (((*a6 <= 1) && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
          v48 = *(long *)a6[3];
          *(long *)a6[3] = v48 + -1;
          LORelease();
          if (v48 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a6[3]);
          }
        }
        *a6 = v59;
        a6[1] = v64;
        a6[2] = CONCAT44(v95,v17);
        a6[3] = CONCAT44(v96,v22);
        a6[4] = CONCAT44(v97,v26);
        a6[5] = CONCAT44(v99,v98);
        a6[6] = (unsigned long)v100;
        a6[7] = (unsigned long)v101;
        a6[8] = (unsigned long)v27;
        a6[9] = (unsigned long)v102;
        a0[1] = v63;
        a0[2] = v83;
        a0[3] = v84;
        goto label_105ea2d68;
      }
    }
    if (v2 != '\x02') {
      v43 = (char (*)[16])0x2a;
      *(unsigned long *)v7 = 0x1091f1ed2;
      if (0 <= (long)v51) { // branch-flip
        v43 = (char (*)[16])0x29;
        *(unsigned long *)v7 = 0x1091f1efc;
        if ((long)v1 < 0) goto label_105ea3208;
        v63 = v51;
        if (v59 == 1) {
          v43 = (char (*)[16])0x26;
          *(unsigned long *)v7 = 0x1091e2bc7;
          if ((long)v64 < 0) goto label_105ea3208;
          v63 = v64 + 1;
          if (!SCARRY8(v64,1)) goto label_105ea18e4;
          v75 = (char (*)[16])__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091deed7,0x31);
          goto label_105ea322c;
        }
label_105ea18e4:
        if (v1 < v63) {
          v61 = 0xffffffffffffffff;
          goto label_105ea18f8;
        }
        __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v17,a4,a5);
        memcpy(&v4,&v91,0x10);
        v52 = (char (*)[16])(unsigned long)v17;
        if (v17 != 0xffffffff) { // branch-flip
          v75 = (char (*)[16])CONCAT44(v96,v22);
          v73 = (char (*)[16])CONCAT44(v97,v26);
          *(unsigned int *)&v12[4] = v99;
          *(unsigned int *)v12 = v98;
          *(unsigned long *)&v12[8] = (unsigned long)v100;
          *(unsigned long *)&v69[8] = (unsigned long)v27;
          *(unsigned long *)v69 = (unsigned long)v101;
          v76 = (char (*)[16])(unsigned long)(v95 >> 8);
          v74 = (char (*)[16])*(unsigned long *)v103;
          v72 = v102;
          v53 = v95;
        }
        else {
          v24 = (long *)CONCAT44(v96,v22);
          v48 = v24[0xe];
          v20 = 1;
          *(unsigned long *)v91 = v48;
          *(unsigned long *)&v34[8] = v63;
          *(unsigned long *)v34 = 1;
          v37 = (char (*)[16])v1;
          *(unsigned long *)v21 = 1;
          v32 = (char *)0x1091eb7b4;
          v126 = 0x21;
          if (0 <= (long)v46) {
            v95 = 0;
            v17 = 1;
            v96 = (unsigned int)((unsigned long)v48 >> 0x20);
            v22 = (unsigned int)v48;
            v97 = SUB164(*(unsigned __int128 *)v4,0xc);
            v26 = SUB164(*(unsigned __int128 *)v4,8);
            v99 = SUB164(*(unsigned __int128 *)v23,4);
            v98 = SUB164(*(unsigned __int128 *)v23,0);
            v100 = (char (*)[16])0x1;
            v27 = (long *)*(unsigned long *)v11;
            v102 = (char (*)[16])*(unsigned long *)&v11[8];
            memcpy(&v103,&v21,0x10);
            memcpy(&v28,&v8,0x10);
            v104 = 1;
            v101 = (char *)v63;
            v105 = v46;
            __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(v7,a4 + 0x88,(char *)0x1091eb7d5,299,&v17,4,1);
            v44 = v43;
            if (*(unsigned long *)v7 == 0xffffffffffffffff) {
              if (3 <= CONCAT44(v95,v17)) {
                if ((CONCAT44(v95,v17) != 3) && (CONCAT44(v96,v22) == -1)) {
                  v48 = *(long *)CONCAT44(v97,v26) + -1;
                  *(long *)CONCAT44(v97,v26) = v48;
                  if (!v48)
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v26);
                }
                else if (CONCAT44(v96,v22))
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
              }
              if ((char (*)[16])0x3 <= v100) {
                if ((v100 != (char (*)[16])0x3) && (v101 == (char *)0xffffffffffffffff)) {
                  v48 = *v27;
                  *v27 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v27);
                }
                else if (v101)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
              }
              if (3 <= (unsigned long)*(unsigned long *)v103) {
                if ((*(unsigned long *)v103 != 3) && (*(unsigned long *)&v103[8] == -1)) {
                  v48 = *(long *)*(unsigned long *)v28;
                  *(long *)*(unsigned long *)v28 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
                }
                else if (*(unsigned long *)&v103[8])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v28,*(unsigned long *)&v103[8],1);
              }
              if (3 <= v104) {
                if ((v104 != 3) && (v105 == (char *)0xffffffffffffffff)) {
                  v48 = *v29;
                  *v29 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v29);
                }
                else if (v105)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
              }
              goto label_105ea1f3c;
            }
            v93 = v122;
            v19 = (long *)*(unsigned long *)v7;
            v92 = v43;
            if (v41) { // branch-flip
              v58 = *(long *)*v43;
              v35 = *(long *)&(*v43)[8];
              v94 = *(char (**)[16])v43[1];
              *(unsigned __int128 *)v10 = *(char (*)[16])&v43[1][8];
              v49 = &v41[-1][0xf];
              v52 = (char (*)[16])((long)v43 + (long)v49 * 0x28);
              *(unsigned __int128 *)v4 = *v52;
              v67 = *(unsigned long *)v52[1];
              v68 = *(unsigned long *)&v52[1][8];
              *(unsigned long *)v43[2] = *(unsigned long *)v52[2];
              *v43 = *(unsigned __int128 *)v4;
              *(unsigned long *)v43[1] = v67;
              *(unsigned long *)&v43[1][8] = v68;
              v48 = *(long *)*v121 + -1;
              *(long *)*v121 = v48;
            }
            else {
              v58 = -1;
              v48 = *(long *)*v121 + -1;
              *(long *)*v121 = v48;
              v49 = NULL;
            }
            *(unsigned long *)&v15[8] = (unsigned long)v121;
            *(unsigned long *)v15 = (unsigned long)v49;
            if (!v48)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v15[8]);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v19);
            if (v19)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,(long)v19 * 0x28,8);
            if (v58 == -1) {
              if (3 <= CONCAT44(v95,v17)) {
                if ((CONCAT44(v95,v17) != 3) && (CONCAT44(v96,v22) == -1)) {
                  v48 = *(long *)CONCAT44(v97,v26) + -1;
                  *(long *)CONCAT44(v97,v26) = v48;
                  if (!v48)
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v26);
                }
                else if (CONCAT44(v96,v22))
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
              }
              if ((char (*)[16])0x3 <= v100) {
                if ((v100 != (char (*)[16])0x3) && (v101 == (char *)0xffffffffffffffff)) {
                  v48 = *v27;
                  *v27 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v27);
                }
                else if (v101)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
              }
              if (3 <= (unsigned long)*(unsigned long *)v103) {
                if ((*(unsigned long *)v103 != 3) && (*(unsigned long *)&v103[8] == -1)) {
                  v48 = *(long *)*(unsigned long *)v28;
                  *(long *)*(unsigned long *)v28 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
                }
                else if (*(unsigned long *)&v103[8])
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v28,*(unsigned long *)&v103[8],1);
              }
              if (3 <= v104) {
                if ((v104 != 3) && (v105 == (char *)0xffffffffffffffff)) {
                  v48 = *v29;
                  *v29 = v48 + -1;
                  if (!(v48 + -1))
                    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v29);
                }
                else if (v105)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
              }
              v61 = 0xffffffffffffffff;
              v48 = *v24;
              *v24 = v48 + -1;
              LORelease();
              v52 = v78;
              goto label_105ea20f4;
            }
            *(unsigned long *)&v91[8] = (unsigned long)v94;
            *(unsigned long *)v91 = v35;
            memcpy(&v23,&v10,0x10);
            v20 = v58;
            if (3 <= CONCAT44(v95,v17)) {
              if ((CONCAT44(v95,v17) != 3) && (CONCAT44(v96,v22) == -1)) {
                v48 = *(long *)CONCAT44(v97,v26) + -1;
                *(long *)CONCAT44(v97,v26) = v48;
                if (!v48)
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v26);
              }
              else if (CONCAT44(v96,v22))
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v97,v26),CONCAT44(v96,v22),1);
            }
            if ((char (*)[16])0x3 <= v100) {
              if ((v100 != (char (*)[16])0x3) && (v101 == (char *)0xffffffffffffffff)) {
                v48 = *v27;
                *v27 = v48 + -1;
                if (!(v48 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v27);
              }
              else if (v101)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v101,1);
            }
            if (3 <= (unsigned long)*(unsigned long *)v103) {
              if ((*(unsigned long *)v103 != 3) && (*(unsigned long *)&v103[8] == -1)) {
                v48 = *(long *)*(unsigned long *)v28;
                *(long *)*(unsigned long *)v28 = v48 + -1;
                if (!(v48 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v28);
              }
              else if (*(unsigned long *)&v103[8])
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v28,*(unsigned long *)&v103[8],1);
            }
            if (3 <= v104) {
              if ((v104 != 3) && (v105 == (char *)0xffffffffffffffff)) {
                v48 = *v29;
                *v29 = v48 + -1;
                if (!(v48 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v29);
              }
              else if (v105)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v105,1);
            }
            *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v20,(char *)0x1091eb900,0xb);
            v52 = SUB168(*(unsigned __int128 *)v4,8);
            memcpy(&v9,&v12,0x10);
            memcpy(&v79,&v69,0x10);
            if (SUB168(*(unsigned __int128 *)v4,0) & 1) {
              v75 = v52;
label_105ea1c14:
              v70 = (char (*)[16])0xa;
label_105ea1c84:
              v61 = 0xfffffffffffffffe;
              v78 = v70;
label_105ea1c88:
              v48 = *(long *)*(unsigned long *)v23;
              *(long *)*(unsigned long *)v23 = v48 + -1;
              if (!(v48 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v23);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v20);
              if (v20)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v91,v20 << 5,8);
              v48 = *v24;
              *v24 = v48 + -1;
              LORelease();
              memcpy(&v12,&v9,0x10);
              memcpy(&v69,&v79,0x10);
              v52 = v78;
              goto label_105ea20f4;
            }
            v37 = (char (*)[16])0x26;
            *(unsigned long *)v21 = 0x1091e2bc7;
            if ((long)v52 < 0) {
              v43 = (char (*)[16])__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              *(unsigned long *)v7 = (char[8])v21;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v22,0x109436771,v7);
              v77 = (char (*)[16])(unsigned long)v95;
              v75 = (char (*)[16])CONCAT44(v96,v22);
              v73 = (char (*)[16])CONCAT44(v97,v26);
              *(unsigned int *)&v9[4] = v99;
              *(unsigned int *)v9 = v98;
              *(unsigned long *)&v9[8] = (unsigned long)v100;
              *(unsigned long *)&v79[8] = (unsigned long)v27;
              *(unsigned long *)v79 = (unsigned long)v101;
              v72 = v102;
              v74 = (char (*)[16])*(unsigned long *)v103;
              v76 = (char (*)[16])(unsigned long)(v95 >> 8);
              v70 = (char (*)[16])0x2;
              goto label_105ea1c84;
            }
            __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v17,&v20,(char *)0x1091eb90b,0xb);
            if (CONCAT44(v95,v17) == 2) {
label_105ea1c0c:
              v75 = (char (*)[16])CONCAT44(v96,v22);
              goto label_105ea1c14;
            }
            if (CONCAT44(v95,v17) == 1) {
              v59 = CONCAT44(v96,v22);
              __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v17,&v20,(char *)0x1091eb916,0xf);
              if (CONCAT44(v95,v17) == 2) goto label_105ea1c0c;
              if (CONCAT44(v95,v17) != 1) { // branch-flip
                __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs0_0Bb_(&v17);
                v78 = (char (*)[16])(unsigned long)v17;
                v77 = (char (*)[16])(unsigned long)v95;
                v75 = (char (*)[16])CONCAT44(v96,v22);
                v73 = (char (*)[16])CONCAT44(v97,v26);
                *(unsigned int *)&v9[4] = v99;
                *(unsigned int *)v9 = v98;
                *(unsigned long *)&v9[8] = (unsigned long)v100;
                *(unsigned long *)&v79[8] = (unsigned long)v27;
                *(unsigned long *)v79 = (unsigned long)v101;
                v72 = v102;
                v74 = (char (*)[16])*(unsigned long *)v103;
                v76 = (char (*)[16])(unsigned long)(v95 >> 8);
                v61 = 0xfffffffffffffffe;
              }
              else {
                v44 = (char (*)[16])CONCAT44(v96,v22);
                __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend26history_run_format_enabledB9_(&v17,a4,a5);
                v78 = (char (*)[16])(unsigned long)v17;
                if (v17 != 0xffffffff) { // branch-flip
                  v76 = (char (*)[16])(unsigned long)SUB43(v95,1);
                  v75 = (char (*)[16])CONCAT44(v96,v22);
                  v73 = (char (*)[16])CONCAT44(v97,v26);
                  *(unsigned int *)&v9[4] = v99;
                  *(unsigned int *)v9 = v98;
                  *(unsigned long *)&v9[8] = (unsigned long)v100;
                  *(unsigned long *)&v79[8] = (unsigned long)v27;
                  *(unsigned long *)v79 = (unsigned long)v101;
                  v72 = v102;
                  v74 = (char (*)[16])*(unsigned long *)v103;
                  v61 = 0xfffffffffffffffe;
                  v77 = (char (*)[16])(unsigned long)(unsigned char)v95;
                }
                else {
                  if (!(v95 & 1)) {
                    v95 = 0;
                    v17 = 1;
                    v96 = (unsigned int)((unsigned long)v24[0xe] >> 0x20);
                    v22 = (unsigned int)v24[0xe];
                    v100 = (char (*)[16])0x1;
                    *(unsigned long *)&v103[8] = (unsigned long)v44;
                    *(unsigned long *)v103 = 1;
                    v101 = (char *)v59;
                    __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(v7,a4 + 0x88,(char *)0x1091eb925,0x1b1,&v17,3,1);
                    if (*(unsigned long *)v7 != 0xffffffffffffffff) { // branch-flip
                      *(unsigned long *)&v14[8] = (unsigned long)v121;
                      *(unsigned long *)v14 = (unsigned long)v41;
                      v120 = v122;
                      v31 = (char **)*(unsigned long *)v7;
                      v119 = (void *)v43;
                      __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(&v30,&v31);
                      if (v30 != (char *)0xffffffffffffffff) {
                        v37 = (char (*)[16])v116;
                        *(unsigned long *)v21 = (char[8])v30;
                        memcpy(&v8,&v117,0x10);
                        v108 = v118;
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v17,3);
                        *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v21,0x1091dee26,0xf);
                        v78 = SUB168(*(unsigned __int128 *)v4,8);
                        v75 = v78; // branch-flip
                        if (SUB168(*(unsigned __int128 *)v4,0) & 1) {
label_105ea2494:
                          v70 = (char (*)[16])0xa;
                        }
                        else {
                          *(unsigned __int128 *)v4 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v21,0x1091de144,0xd);
                          v75 = SUB168(*(unsigned __int128 *)v4,8);
                          if (SUB168(*(unsigned __int128 *)v4,0) & 1) goto label_105ea2494;
                          if (v44 != v75) { // branch-flip
                            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                            v73 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x41,1);
                            if (!v73) {
                              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x41); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                            }
                            v73[4][0] = 0x79;
                            *(unsigned long *)*v73 = *(unsigned long *)&s_1091eab8f[0xf61];
                            *(unsigned long *)&(*v73)[8] = *(unsigned long *)&s_1091eab8f[0xf69];
                            *(unsigned long *)v73[1] = *(unsigned long *)&s_1091eab8f[0xf71];
                            *(unsigned long *)&v73[1][8] = *(unsigned long *)&s_1091eab8f[0xf79];
                            *(unsigned long *)v73[2] = *(unsigned long *)&s_1091eab8f[0xf81];
                            *(unsigned long *)&v73[2][8] = *(unsigned long *)&s_1091eab8f[0xf89];
                            *(unsigned long *)v73[3] = *(unsigned long *)&s_1091eab8f[0xf91];
                            *(unsigned long *)&v73[3][8] = *(unsigned long *)&s_1091eab8f[0xf99];
                            *(unsigned long *)&v9[8] = SUB168(*(unsigned __int128 *)v12,8);
                            *(unsigned long *)v9 = 0x41;
                            v70 = (char (*)[16])0x2;
                            v75 = (char (*)[16])0x41;
                          }
                          else {
                            v48 = (long)v44 + (1U - (long)v78);
                            if (0 <= v48) { // branch-flip
                              __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&v17,&v24[2],v59,v44);
                              v62 = v24;
                              if (v17 == 0xffffffff) {
                                *(unsigned int *)&v34[4] = v96;
                                *(unsigned int *)v34 = v22;
                                *(unsigned int *)&v34[0xc] = v97;
                                *(unsigned int *)&v34[8] = v26;
                                *(unsigned int *)&v11[4] = v99;
                                *(unsigned int *)v11 = v98;
                                *(unsigned long *)&v11[8] = (unsigned long)v100;
                                __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getNtNtCshxvaOLs88l5_5alloc6string6StringEBa_(&v35,v21,(char *)0x1091ebad6,0x1a);
                                v58 = v35;
                                if (v35 != -1) { // branch-flip
                                  v3 = v94;
                                  __RNvNtNtCs3D23YHuNlAj_7deltadb7storage7backend19decode_version_text(&v17,&v62[2],v94,*(unsigned long *)v10);
                                  v16 = v101;
                                  v70 = (char (*)[16])(unsigned long)v17;
                                  if (v17 != 0xffffffff) {
                                    v77 = (char (*)[16])(unsigned long)v95;
                                    v75 = (char (*)[16])CONCAT44(v96,v22);
                                    v73 = (char (*)[16])CONCAT44(v97,v26);
                                    *(unsigned long *)&v79[8] = (unsigned long)v27;
                                    *(unsigned long *)v79 = (unsigned long)v101;
                                    *(unsigned int *)&v9[4] = v99;
                                    *(unsigned int *)v9 = v98;
                                    *(unsigned long *)&v9[8] = (unsigned long)v100;
                                    v72 = v102;
                                    v74 = (char (*)[16])*(unsigned long *)v103;
                                    v76 = (char (*)[16])(unsigned long)(v95 >> 8);
                                    if (v58)
                                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v58,1);
                                    goto label_105ea249c;
                                  }
                                  *(unsigned int *)&v7[4] = v96;
                                  *(unsigned int *)v7 = v22;
                                  ((unsigned int *)&v43)[1] = v97;
                                  *(unsigned int *)&v43 = v26;
                                  v41 = (char (*)[16])CONCAT44(v99,v98);
                                  v121 = v100;
                                  v122 = (unsigned long)v101;
                                  if (v58)
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v58,1);
                                  __RNvNtCs3D23YHuNlAj_7deltadb7history33encode_history_delta_batch_prefix(&v17,v34,v7,v48);
                                  v3 = (char (*)[16])CONCAT44(v95,v17);
                                  v57 = (char (*)[16])CONCAT44(v96,v22);
                                  if (v3 != (char (*)[16])0xffffffffffffffff) {
                                    v71 = (char (*)[16])CONCAT44(v97,v26);
                                    if (2 <= v16)
                                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,(long)v16 << 5,8);
                                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v21);
                                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v20);
                                    v48 = *v24;
                                    *v24 = v48 + -1;
                                    LORelease();
                                    if (v48 == 1) {
                                      DataMemoryBarrier(2,1);
                                      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v24);
                                    }
                                    v77 = (char (*)[16])((unsigned long)v78 >> 0x20);
                                    v76 = (char (*)[16])((unsigned long)v78 >> 0x28);
                                    *(unsigned long *)&v69[8] = (unsigned long)v44;
                                    *(unsigned long *)v69 = v59;
                                    v61 = 1;
                                    v75 = NULL;
                                    v72 = v52;
                                    v74 = v3;
                                    goto label_105ea1880;
                                  }
                                  v75 = v57;
                                  if (2 <= v16)
                                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,(long)v16 << 5,8);
                                }
                                else {
                                  v75 = v94;
                                }
                                v70 = (char (*)[16])0xa;
                                goto label_105ea249c;
                              }
                            }
                            else {
                              __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs4_0Bb_(&v17);
                            }
                            v70 = (char (*)[16])(unsigned long)v17;
                            v77 = (char (*)[16])(unsigned long)v95;
                            v75 = (char (*)[16])CONCAT44(v96,v22);
                            v73 = (char (*)[16])CONCAT44(v97,v26);
                            *(unsigned int *)&v9[4] = v99;
                            *(unsigned int *)v9 = v98;
                            *(unsigned long *)&v9[8] = (unsigned long)v100;
                            *(unsigned long *)&v79[8] = (unsigned long)v27;
                            *(unsigned long *)v79 = (unsigned long)v101;
                            v72 = v102;
                            v74 = (char (*)[16])*(unsigned long *)v103;
                            v76 = (char (*)[16])(unsigned long)(v95 >> 8);
                          }
                        }
label_105ea249c:
                        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(v21);
                        goto label_105ea1c84;
                      }
                      __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs3_0Bb_(v7);
                      v70 = (char (*)[16])ZEXT48(*(unsigned int *)v7);
                      v77 = (char (*)[16])(unsigned long)(unsigned int)*(unsigned int *)&v7[4];
                      *(unsigned long *)&v9[8] = v122;
                      *(unsigned long *)v9 = (unsigned long)v121;
                      *(unsigned long *)&v79[8] = (unsigned long)v42;
                      *(unsigned long *)v79 = (unsigned long)v123;
                      v72 = v124;
                      v73 = v41;
                      v74 = v125;
                      v76 = (char (*)[16])(unsigned long)((unsigned int)*(unsigned int *)&v7[4] >> 8);
                      v75 = v43;
                    }
                    else {
                      v70 = (char (*)[16])0xa;
                      v75 = v43;
                    }
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBI_(&v17,3);
                    goto label_105ea1c84;
                  }
                  __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb7storage7backendNtB5_16HistoryInterning15decode_delta_id(&v17,&v24[2],v59,v44);
                  v78 = (char (*)[16])(unsigned long)v17;
                  if (v17 != 0xffffffff) { // branch-flip
                    v77 = (char (*)[16])(unsigned long)v95;
                    v75 = (char (*)[16])CONCAT44(v96,v22);
                    v73 = (char (*)[16])CONCAT44(v97,v26);
                    *(unsigned int *)&v9[4] = v99;
                    *(unsigned int *)v9 = v98;
                    *(unsigned long *)&v9[8] = (unsigned long)v100;
                    *(unsigned long *)&v79[8] = (unsigned long)v27;
                    *(unsigned long *)v79 = (unsigned long)v101;
                    v72 = v102;
                    v74 = (char (*)[16])*(unsigned long *)v103;
                    v76 = (char (*)[16])(unsigned long)(v95 >> 8);
                    v61 = 0xfffffffffffffffe;
                  }
                  else {
                    v35 = CONCAT44(v96,v22);
                    v94 = (char (*)[16])CONCAT44(v97,v26);
                    *(unsigned int *)&v10[4] = v99;
                    *(unsigned int *)v10 = v98;
                    *(unsigned long *)&v10[8] = (unsigned long)v100;
                    v95 = a4 + 0x88 >> 0x20;
                    v17 = a4 + 0x88;
                    v96 = 1;
                    v22 = 0x993e048;
                    v97 = (unsigned int)((unsigned long)&v24[2] >> 0x20);
                    v26 = SUB84(&v24[2],0);
                    v99 = 0;
                    v98 = 0;
                    v107 = 0;
                    v101 = NULL;
                    v27 = NULL;
                    *(unsigned __int128 *)v103 = ZEXT816(0);
                    *(unsigned long *)&v28[8] = 0;
                    v104 = 0;
                    v29 = NULL;
                    v106 = 0;
                    *(unsigned __int128 *)v4 = __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB4_9RunReader10owning_run(&v17,&v35);
                    v44 = SUB168(*(unsigned __int128 *)v4,8);
                    if (SUB168(*(unsigned __int128 *)v4,0) != 1) { // branch-flip
                      if (v44) { // branch-flip
                        *(unsigned __int128 *)v4 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runsNtB2_9StoredRun5start(v44);
                        v75 = SUB168(*(unsigned __int128 *)v4,8);
                        if (SUB168(*(unsigned __int128 *)v4,0) & 1) { // branch-flip
                          v78 = (char (*)[16])0xa;
                          v61 = (char[8])-2;
                        }
                        else {
                          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7history9delta_runNtB4_21HistoryDeltaRunHeader14batch_prefixes(v7,&v44[1]);
                          if (*(unsigned long *)v7 != 0xffffffffffffffff) {
                            v36 = (long)*(unsigned long *)v7;
                            v112 = v43;
                            v113 = v41;
                            *(unsigned __int128 *)v4 = __RNvXs1c_NtCshxvaOLs88l5_5alloc4syncINtB6_3ArcSTyINtNtB8_3vec3VechEEEINtNtCs8Mbv00yxnRz_4core7convert4FromIBL_BI_EE4fromCs3D23YHuNlAj_7deltadb(&v36);
                            v110 = 0;
                            if ((*(long *)v44[2]) && (v48 = *(long *)&v44[1][8] + *(long *)v44[2] * 0x70, v48 != 0x70))
                              v110 = *(unsigned long *)(v48 + -0x30);
                            v39 = (char (*)[16])v59;
                            *(unsigned long *)v8 = (char[8])SUB168(*(unsigned __int128 *)v4,8);
                            v109 = 0;
                            v37 = (char (*)[16])SUB168(*(unsigned __int128 *)v4,0);
                            *(unsigned long *)v21 = 2;
                            v108 = v75;
                            *(unsigned __int128 *)v4 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECs3D23YHuNlAj_7deltadb(0x10993c130);
                            v115 = SUB168(*(unsigned __int128 *)v4,8);
                            v114 = SUB168(*(unsigned __int128 *)v4,0);
                            memcpy(&v34,&dat_10993c138,0x10);
                            memcpy(&v11,&dat_10993c148,0x10);
                            __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE42next_history_replication_delta_batch_chunkB9_(v7,a4,a5,v21,v34);
                            if (*(unsigned int *)v7 == 0xffffffff) {
                              v44 = v41;
                              v74 = v43;
                              if (v43 != (char (*)[16])0xfffffffffffffffe) {
                                v71 = v121;
                                __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxINtNtCshxvaOLs88l5_5alloc4sync3ArcShEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v34);
                                v78 = v37;
                                v77 = (char (*)[16])((unsigned long)v37 >> 0x20);
                                v76 = (char (*)[16])((unsigned long)v37 >> 0x28);
                                v75 = (char (*)[16])*(unsigned long *)v8;
                                v73 = v39;
                                *(unsigned long *)&v9[8] = v109;
                                *(unsigned long *)v9 = (unsigned long)v108;
                                *(unsigned long *)&v79[8] = v111;
                                *(unsigned long *)v79 = v110;
                                v60 = v44;
                                v61 = *(unsigned long *)v21;
                                v72 = v52;
                                goto label_105ea267c;
                              }
                              __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs2_0Bb_(v7);
                            }
                            v78 = (char (*)[16])(unsigned long)*(unsigned int *)v7;
                            v77 = (char (*)[16])(unsigned long)(unsigned int)*(unsigned int *)&v7[4];
                            *(unsigned long *)&v79[8] = (unsigned long)v42;
                            *(unsigned long *)v79 = (unsigned long)v123;
                            *(unsigned long *)&v9[8] = v122;
                            *(unsigned long *)v9 = (unsigned long)v121;
                            v72 = v124;
                            v73 = v41;
                            v74 = v125;
                            v76 = (char (*)[16])(unsigned long)((unsigned int)*(unsigned int *)&v7[4] >> 8);
                            v75 = v43;
                            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTxINtNtCshxvaOLs88l5_5alloc4sync3ArcShEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs3D23YHuNlAj_7deltadb(v34);
                            if (*(unsigned long *)v21 == 2) {
                              v48 = *(long *)*v37;
                              *(long *)*v37 = v48 + -1;
                              LORelease();
                              if (v48 == 1) {
                                DataMemoryBarrier(2,1);
                                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v37);
                              }
                            }
                            goto label_105ea2678;
                          }
                          v61 = 0xfffffffffffffffe;
                          v78 = (char (*)[16])0xa;
                          v75 = v43;
                        }
                      }
                      else {
                        __RNCNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB7_20SqliteStorageBackendNtNtB9_19rusqlite_connection18RusqliteConnectionE36next_history_replication_delta_batchs1_0Bb_(v7);
                        v78 = (char (*)[16])ZEXT48(*(unsigned int *)v7);
                        v77 = (char (*)[16])(unsigned long)(unsigned int)*(unsigned int *)&v7[4];
                        *(unsigned long *)&v9[8] = v122;
                        *(unsigned long *)v9 = (unsigned long)v121;
                        *(unsigned long *)&v79[8] = (unsigned long)v42;
                        *(unsigned long *)v79 = (unsigned long)v123;
                        v72 = v124;
                        v73 = v41;
                        v74 = v125;
                        v76 = (char (*)[16])(unsigned long)((unsigned int)*(unsigned int *)&v7[4] >> 8);
                        v75 = v43;
label_105ea2678:
                        v61 = (char[8])-2;
                      }
                    }
                    else {
                      v78 = (char (*)[16])0xa;
                      v61 = (char[8])-2;
                      v75 = v44;
                    }
label_105ea267c:
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage10delta_runs9RunReaderEBH_(&v17);
                  }
                }
              }
              goto label_105ea1c88;
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v73 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2c,1);
            if (v73) {
              *(unsigned long *)*v73 = dat_1091defd4;
              *(unsigned long *)&(*v73)[8] = dat_1091defdc;
              *(unsigned long *)v73[1] = dat_1091defe4;
              *(unsigned long *)&v73[1][8] = CONCAT44(dat_1091deff0,dat_1091defec);
              *(unsigned long *)&v73[1][0xc] = CONCAT44(dat_1091deff4,dat_1091deff0);
              *(unsigned long *)&v73[2][4] = dat_1091deff8;
              *(unsigned __int128 *)v9 = ZEXT816(0x2c);
              v61 = 0xfffffffffffffffe;
              v78 = (char (*)[16])0x2;
              v76 = NULL;
              v77 = (char (*)[16])0x2;
              v75 = (char (*)[16])0x2c;
              goto label_105ea1c88;
            }
            goto label_105ea33f4;
          }
          v33 = &v32;
          v127 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          v44 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v33);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v21);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(v34);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v20);
label_105ea1f3c:
          v61 = 0xfffffffffffffffe;
          v78 = (char (*)[16])0xa;
          v48 = *v24;
          *v24 = v48 + -1;
          LORelease();
          v75 = v44;
          v52 = v78;
label_105ea20f4:
          if (v48 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v24);
          }
          v78 = v52;
          if (v61 != 0xfffffffffffffffe) goto label_105ea1cf4;
          v53 = (unsigned int)v77;
        }
      }
      else {
label_105ea3208:
        v95 = (unsigned long)v7 >> 0x20;
        v17 = (unsigned int)v7;
        v96 = 1;
        v22 = 0x62ff84c;
        v75 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v17);
label_105ea322c:
        v52 = (char (*)[16])0xa;
        v53 = (unsigned int)v77;
      }
      *a0 = (unsigned long)(v53 & 0xff) << 0x20 | (long)v76 << 0x28 | (unsigned long)v52 & 0xffffffff;
      a0[1] = (unsigned long)v75;
      a0[2] = (unsigned long)v73;
      *(char (*)[16])&a0[3] = *(unsigned __int128 *)v12;
      *(char (*)[16])&a0[5] = *(unsigned __int128 *)v69;
      a0[7] = (unsigned long)v72;
      a0[8] = (unsigned long)v74;
      goto label_105ea3364;
    }
    v61 = 0xffffffffffffffff;
    v57 = v60;
label_105ea1880:
    v60 = v57;
label_105ea18f8:
label_105ea1cf4:
    v65 = &a6[0x10];
    if (v61 != 0xffffffffffffffff) {
      v51 = (unsigned long)((unsigned int)v77 & 0xff) << 0x20 | (long)v76 << 0x28;
      v43 = (char (*)[16])(v51 | (unsigned long)v78 & 0xffffffff);
      *(unsigned long *)v7 = v61;
      v41 = v75;
      v121 = v73;
      v123 = SUB168(*(unsigned __int128 *)v12,8);
      v122 = SUB168(*(unsigned __int128 *)v12,0);
      v124 = SUB168(*(unsigned __int128 *)v69,8);
      v42 = SUB168(*(unsigned __int128 *)v69,0);
      v37 = v60;
      *(unsigned long *)v21 = (char[8])v74;
      *(unsigned long *)v8 = (char[8])v71;
      v52 = (char (*)[16])*v65;
      if (v52 != (char (*)[16])0xffffffffffffffff) { // branch-flip
        *v65 = (unsigned long)&(*v52)[1];
        if (v52 < v47) {
          v95 = (unsigned long)v61 >> 0x20;
          v17 = (unsigned int)v61;
          v96 = (unsigned int)(v51 >> 0x20);
          v22 = SUB84(v78,0);
          v97 = (unsigned int)((unsigned long)v75 >> 0x20);
          v26 = SUB84(v75,0);
          v99 = (unsigned int)((unsigned long)v73 >> 0x20);
          v98 = SUB84(v73,0);
          v100 = (char (*)[16])v122;
          v101 = v123;
          v27 = v42;
          v102 = v124;
          if ((v18 != 0xffffffffffffffff) && (v18 == 2)) {
            v48 = *v25;
            *v25 = v48 + -1;
            LORelease();
            if (v48 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
            }
          }
          v18 = CONCAT44(v95,v17);
          *(unsigned int *)&v4[8] = v22;
          *(unsigned long *)v4 = v18;
          *(unsigned int *)&v4[0xc] = v96;
          v80 = CONCAT44(v97,v26);
          *(unsigned int *)&v6[8] = v98;
          *(unsigned long *)v6 = v80;
          *(unsigned int *)&v6[0xc] = v99;
          v25 = SUB168(*(unsigned __int128 *)v4,8);
          v40 = SUB168(*(unsigned __int128 *)v6,8);
          *(unsigned long *)&v13[8] = (unsigned long)v102;
          *(unsigned long *)v13 = (unsigned long)v27;
          v82 = v101;
          v81 = (unsigned long)v100;
          if (((*a6 <= 1) && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
            v48 = *(long *)a6[3];
            *(long *)a6[3] = v48 + -1;
            LORelease();
            if (v48 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a6[3]);
            }
          }
          *a6 = 1;
          a6[1] = (unsigned long)v72;
          a6[2] = CONCAT44(v95,v17);
          a6[3] = CONCAT44(v96,v22);
          a6[4] = CONCAT44(v97,v26);
          a6[5] = CONCAT44(v99,v98);
          a6[6] = (unsigned long)v100;
          a6[7] = (unsigned long)v101;
          a6[8] = (unsigned long)v27;
          a6[9] = (unsigned long)v102;
          a0[1] = (unsigned long)*(unsigned long *)v21;
          a0[2] = (unsigned long)v37;
          a0[3] = (unsigned long)*(unsigned long *)v8;
label_105ea2d68:
          *(unsigned int *)a0 = 0xffffffff;
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v45 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x42,1);
        if (!v45) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x42);
label_105ea33f4:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2c);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x41);
        }
        *(unsigned short *)&v45[8] = 0x6465;
        *v45 = dat_1091f8d57;
        v45[1] = dat_1091f8d5f;
        v45[2] = dat_1091f8d67;
        v45[3] = dat_1091f8d6f;
        *(char (*)[16])&v45[4] = dat_1091f8d77;
        v45[6] = dat_1091f8d87;
        v45[7] = dat_1091f8d8f;
        *(unsigned int *)a0 = 2;
        a0[1] = 0x42;
        a0[2] = (unsigned long)v45;
        a0[3] = 0x42;
        if (v74 == (char (*)[16])0xffffffffffffffff) goto label_105ea3318;
label_105ea2dd0:
        if (v74)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v74,1);
      }
      else {
        v51 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091e347c,0x35);
        *(unsigned int *)a0 = 10;
        a0[1] = v51;
        if (v74 != (char (*)[16])0xffffffffffffffff) goto label_105ea2dd0;
label_105ea3318:
        v48 = *(long *)*v60 + -1;
        *(long *)*v60 = v48;
        if (!v48)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v37);
      }
      if (*(unsigned long *)v7 == 2) {
        v48 = *(long *)*v43;
        *(long *)*v43 = v48 + -1;
        LORelease();
        if (v48 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v43);
        }
      }
      goto label_105ea3364;
    }
    if ((char (*)[16])*v65 != v47) {
      v95 = (unsigned long)v65 >> 0x20;
      v17 = (unsigned int)v65;
      v96 = 1;
      v22 = 0x6d3c274;
      v97 = (unsigned int)((unsigned long)v55 >> 0x20);
      v26 = SUB84(v55,0);
      v99 = 1;
      v98 = 0x6d3c274;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v38,0x10935cb91,&v17);
      v22 = (unsigned int)((unsigned long)v38 >> 0x20);
      v95 = v38;
      v26 = (unsigned int)((unsigned long)v85 >> 0x20);
      v96 = (unsigned int)v85;
      v98 = (unsigned int)((unsigned long)v86 >> 0x20);
      v97 = (unsigned int)v86;
      *(unsigned int *)a0 = 2;
      *(unsigned long *)((long)a0 + 4) = CONCAT44(v95,v17);
      *(unsigned long *)((long)a0 + 0xc) = CONCAT44(v96,v22);
      *(unsigned int *)&v5[8] = v97;
      *(unsigned long *)v5 = v85;
      *(unsigned int *)&v5[0xc] = v98;
      *(char (*)[16])&a0[2] = *(unsigned __int128 *)v5;
label_105ea3364:
      if ((v18 != 0xffffffffffffffff) && (v18 == 2)) {
        v48 = *v25;
        *v25 = v48 + -1;
        LORelease();
        if (v48 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
        }
      }
      return;
    }
    v59 = a6[0xd];
    if (v59) {
      v62 = (long *)a6[10];
      v66 = &v62[1];
      v48 = *v62;
      v64 = CONCAT17(-(0 <= v48),CONCAT16(-('\0' <= (char)((unsigned long)v48 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v48 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v48 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v48 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v48 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v48 >> 8)),-('\0' <= (char)v48)))))))) & 0x8080808080808080;
      do {
        while (!v64) {
          v50 = &v66[1];
          v48 = *v66;
          v62 = &v62[-0x18];
          v64 = CONCAT17(-(0 <= v48),CONCAT16(-('\0' <= (char)((unsigned long)v48 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v48 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v48 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v48 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v48 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v48 >> 8)),-('\0' <= (char)v48)))))))) & 0x8080808080808080;
          v66 = v50;
        }
        v63 = (v64 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v64 >> 7 & 0xff00ff00ff00ff) << 8;
        v63 = (v63 & 0xffff0000ffff0000) >> 0x10 | (v63 & 0xffff0000ffff) << 0x10;
        v50 = (long *)v62[-(int)((unsigned long)LZCOUNT(v63 >> 0x20 | v63 << 0x20) >> 3) * 3L + -2];
        v48 = *v50;
        *v50 = v48 + -1;
        LORelease();
        if (v48 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v62[-(int)((unsigned long)LZCOUNT(v63 >> 0x20 | v63 << 0x20) >> 3) * 3L + -2]);
        }
        v64 = v64 - 1 & v64;
        v59 -= 1;
      } while (v59);
      v59 = a6[0xb];
      if (v59) { // branch-flip
        _quirks_memset.memset(a6[10],0xff,v59 + 9);
        if (8 <= v59)
          v59 = (v59 + 1 >> 3) * 7;
      }
      else {
        v59 = 0;
      }
      a6[0xc] = v59;
      a6[0xd] = 0;
    }
    if (((*a6 <= 1) && (a6[2] != 0xffffffffffffffff)) && (a6[2] == 2)) {
      v48 = *(long *)a6[3];
      *(long *)a6[3] = v48 + -1;
      LORelease();
      if (v48 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a6[3]);
      }
    }
    *a6 = 4;
    if ((v18 != 0xffffffffffffffff) && (v18 == 2)) {
      v48 = *v25;
      *v25 = v48 + -1;
      LORelease();
      if (v48 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSTyINtNtB7_3vec3VechEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v25);
      }
    }
  }
}
