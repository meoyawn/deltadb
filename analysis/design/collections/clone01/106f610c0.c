// Generated c pseudocode; not original source.
// Address: 0x106f610c0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(char (*a0)[16],long *a1,long a2,unsigned int a3,unsigned long a4)
{
  unsigned int v1; // s0 | stack - 0x1e0 | stack - 0x3c8 | w10 | w21 | w26 | w3 | w8
  char *v2; // stack - 0x400 | x11 | x12 | x14
  char (*v3)[16]; // stack - 0x240 | x28 | x9
  unsigned int v4; // stack - 0x1dc | stack - 0x3d8 | w10 | w8 | w9
  unsigned int v5; // stack - 0x2d8 | w26 | w9
  unsigned int v6; // stack - 0x244 | stack - 0x330 | w8
  unsigned int v7; // stack - 0x1dc | stack - 0x3d8 | w8 | w9
  char v8; // stack - 0x180 | stack - 0x200 | w12 | w22
  unsigned int v9; // w8
  undefined5 v10; // tmp
  char v11 [16]; // d0 | q0 | q1 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x2c4 | stack - 0x3b0 | x1:x0
  char v12 [16]; // q0 | stack - 0x1a1 | stack - 0x1b0
  char v13 [16]; // q0 | stack - 0x1a1 | stack - 0x1b0
  char v14 [16]; // d0 | q0 | stack - 0x17f | stack - 0x180 | stack - 0x2f8 | stack - 0x300 | stack - 0x3f0 | x10 | x14 | x27 | x8
  char v15 [16]; // q0 | q1 | stack - 0x1f8 | stack - 0x2d4 | stack - 0x3c0
  char v16 [15]; // stack - 0x1b0
  char v17; // stack - 0x1a1 | stack - 0x1f0
  undefined7 v18; // stack - 0x1a0 | stack - 0x1ff
  unsigned long v19; // stack - 0x198
  undefined7 v20; // stack - 0x17f | stack - 0x1f7
  unsigned int **v21; // stack - 0x178 | x9
  char v22; // stack - 0x170
  undefined7 v23; // stack - 0x16f | stack - 0x1ef
  char v24 [32]; // d0 | q0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x1f0 | stack - 0x1f7 | stack - 0x1f8 | stack - 0x1ff
  char (*v25)[16]; // d1 | stack - 0x188 | stack - 0x208 | stack - 0x3d0 | x10 | x11 | x8 | x9
  unsigned long v26; // d0 | stack - 0x198 | x28
  unsigned int *v27; // stack - 0x190
  char (*v28)[16]; // x0 | x19 | x21 | x25 | x26 | x27 | x28
  unsigned long v29; // stack - 0x180 | x0
  long *v30; // x1
  unsigned int v31; // stack - 0x1e0 | stack - 0x3c8 | w21 | w3 | w8
  int v32; // w4
  undefined8 v33; // d0 | stack - 0x1d0 | stack - 0x2e0 | stack - 0x310 | x8
  long *v34; // x11 | x8 | x9
  char (*v35)[16]; // stack - 0x188 | stack - 0x230 | x0 | x10 | x11 | x19 | x21 | x26 | x28 | x8
  unsigned long v36; // stack - 0x3e8 | x11 | x20 | x23 | x4 | x8
  unsigned int v37; // stack - 0x2d8 | stack - 0x3e8 | w26 | w8 | w9
  unsigned int *v38; // x26 | x9
  char *v39; // x10
  char *v40; // x10
  unsigned long v41; // d0 | stack - 0x198 | x10 | x11 | x28
  long v42; // q1 | stack - 0x1e8 | stack - 0x200 | stack - 0x2f8 | stack - 0x300 | stack - 0x3f0 | tmp_ldxn | x14 | x8
  long v43; // x14
  unsigned int v44; // stack - 0x3f0 | w19 | w8
  long v45; // q0 | stack - 0x200 | stack - 0x300 | stack - 0x3d0 | tmp_ldxn | x19 | x2 | x8 | x9
  unsigned long v46; // q1 | stack - 0x1e8 | stack - 0x200 | stack - 0x3d0 | x2 | x20 | x8
  unsigned long v47; // x22
  char (*v48)[16]; // stack - 0x230 | x19 | x23 | x25 | x26 | x27 | x28 | x8
  char (*v49)[16]; // stack - 0x178 | stack - 0x188 | stack - 0x3e0 | x0 | x19 | x20 | x23 | x25 | x26 | x8 | x9
  unsigned int *v50; // stack - 0x190 | x26
  char (*v51)[16]; // stack - 0x188 | stack - 0x58 | x0 | x1 | x27
  char (*v52)[16]; // x0 | x1 | x27
  char (*v53)[16]; // stack - 0x188 | x28
  long v54; // xzr
  undefined8 v55; // d0 | q0 | stack - 0x1c8 | stack - 0x2f0 | stack - 0x320
  unsigned long v56; // d0 | stack - 0x274 | stack - 0x360
  unsigned long v57; // d0 | stack - 0x254 | stack - 0x340
  unsigned long v58; // d0 | stack - 0x2b4 | stack - 0x3a0
  unsigned long v59; // d0 | stack - 0x294 | stack - 0x380
  char v60 [16]; // d0 | q0
  char v61 [16]; // d0 | q0
  char v62; // h0 | stack - 0x180
  char v63; // s0
  char v64; // s0
  unsigned long v65; // q0 | stack - 0x2e8 | stack - 0x318
  unsigned long v66; // q0 | stack - 0x26c | stack - 0x358
  unsigned long v67; // q0 | stack - 0x24c | stack - 0x338
  unsigned long v68; // q0 | stack - 0x2ac | stack - 0x398
  unsigned long v69; // q0 | stack - 0x28c | stack - 0x378
  unsigned long v70; // d1 | stack - 0x264 | stack - 0x350
  unsigned long v71; // d1 | stack - 0x2a4 | stack - 0x390
  unsigned long v72; // d1 | stack - 0x284 | stack - 0x370
  unsigned long v73; // q1 | stack - 0x25c | stack - 0x348
  unsigned long v74; // q1 | stack - 0x29c | stack - 0x388
  unsigned long v75; // q1 | stack - 0x27c | stack - 0x368
  char (*v76)[16]; // d1 | stack - 0x208 | stack - 0x3d0 | x10 | x11 | x8 | x9
  long v77; // stack - 0x1e8 | stack - 0x3c8 | stack - 0x3d0 | x10 | x2 | x8 | x9
  char (*v78)[16]; // stack - 0x178 | stack - 0x2f0 | x13 | x27 | x8
  unsigned long v79; // d0 | q0 | stack - 0x2e8 | stack - 0x318
  unsigned long v80; // q0 | stack - 0x2e0 | stack - 0x310 | x8
  unsigned int v81; // stack - 0x2d8 | w26 | w9
  unsigned int v82; // stack - 0x2d4
  unsigned int v83; // stack - 0x2d0 | stack - 0x2d8 | w26 | w9
  unsigned long v84; // d0 | stack - 0x2cc
  char v85 [16]; // q1 | stack - 0x2c4 | stack - 0x3b0
  unsigned long v86; // d0 | q0 | stack - 0x2b4 | stack - 0x3a0
  unsigned long v87; // d0 | q0 | stack - 0x2ac | stack - 0x398
  unsigned long v88; // d1 | q0 | stack - 0x2a4 | stack - 0x390
  unsigned long v89; // d0 | q1 | stack - 0x29c | stack - 0x388
  unsigned long v90; // d0 | q0 | stack - 0x294 | stack - 0x380
  unsigned long v91; // d0 | q0 | stack - 0x28c | stack - 0x378
  unsigned long v92; // d1 | q0 | stack - 0x284 | stack - 0x370
  unsigned long v93; // d0 | q1 | stack - 0x27c | stack - 0x368
  unsigned long v94; // d0 | q0 | stack - 0x274 | stack - 0x360
  unsigned long v95; // d0 | q0 | stack - 0x26c | stack - 0x358
  unsigned long v96; // d1 | q0 | stack - 0x264 | stack - 0x350
  unsigned long v97; // d0 | q1 | stack - 0x25c | stack - 0x348
  unsigned long v98; // d0 | q0 | stack - 0x254 | stack - 0x340
  unsigned long v99; // d0 | q0 | stack - 0x24c | stack - 0x338
  unsigned int v100; // stack - 0x244 | stack - 0x330 | w8
  unsigned int v101; // stack - 0x240
  unsigned int v102; // stack - 0x23c | w10
  char (*v103)[16]; // stack - 0x238 | x12 | x28 | x8
  char (*v104)[16]; // stack - 0x230 | x10 | x11 | x23 | x27 | x28
  char (*v105)[16]; // stack - 0x228 | x27 | x28 | x9
  long v106; // d0 | ram 0x106fe71f0 | stack - 0x220 | x8
  long v107; // q0 | ram 0x106fe71f8 | stack - 0x218 | x9
  long v108; // stack - 0x210 | x8
  char (*v109)[16]; // d1 | stack - 0x208 | x9
  long v110; // q1 | stack - 0x1ff | stack - 0x200 | w22
  char v111 [16]; // q0 | stack - 0x1ef | stack - 0x1f0 | stack - 0x1f7 | stack - 0x1f8
  long v112; // stack - 0x1e8 | stack - 0x3d0 | x2 | x8
  unsigned int v113; // stack - 0x1e0 | stack - 0x3c8 | w21 | w3 | w8
  unsigned int v114; // stack - 0x1dc | stack - 0x3d8 | w8
  char v115 [15]; // stack - 0x1b0
  char v116; // stack - 0x1a1
  undefined7 v117; // stack - 0x1a0
  char v118; // stack - 0x180
  undefined7 v119; // stack - 0x17f
  char (*v120)[16]; // stack - 0x178 | stack - 0x2f0 | x20 | x8
  char v121; // stack - 0x170 | stack - 0x1a1
  undefined7 v122; // stack - 0x16f | stack - 0x1a0
  
  if (*(long *)*a0 != 1) {
label_106f61964:
    v23 = v111._9_7_;
    v17 = v111[8];
    v20 = v111._1_7_;
    memcpy(&v18,(char *)&v110 + 1,7);
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x7d,0x109947a80);
    memcpy(&v15,&v111,0x10);
    v45 = v110;
label_106f6197c:
    v23 = v111._9_7_;
    v17 = v111[8];
    v20 = v111._1_7_;
    memcpy(&v18,(char *)&v110 + 1,7);
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable codecheckpoint scratch buffer text length overflowedseal range could not be resolvedseal range is not on UTF-8 boundariescheckpoint text length overflowedinternal nodes are nonemptynon-root leaves are nonemptyscratch buffer checkpoint text is not valid UTF-8internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x2b,&v25,0x1099475e0,0x109947a38);
    memcpy(&v15,&v111,0x10);
    v45 = v110;
    v23 = v111._9_7_; // return-dupe
    v17 = v111[8];
    v20 = v111._1_7_;
    memcpy(&v18,(char *)&v110 + 1,7);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109947a68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v28 = (char (*)[16])&(*a0)[8];
  v42 = *(long *)*v28;
  v35 = &a0[1];
  v52 = *(char (**)[16])*v35;
  v48 = (char (*)[16])v24;
  v55 = *(unsigned long *)&a0[1][8];
  v65 = *(unsigned long *)a0[2];
  v33 = *(unsigned long *)&a0[2][8];
  v5 = *(unsigned int *)a0[3];
  v56 = *(unsigned long *)&a0[9][4];
  v66 = *(unsigned long *)&a0[9][0xc];
  v70 = *(unsigned long *)&a0[10][4];
  v73 = *(unsigned long *)&a0[10][0xc];
  v57 = *(unsigned long *)&a0[0xb][4];
  v67 = *(unsigned long *)&a0[0xb][0xc];
  v6 = *(unsigned int *)&a0[0xc][4];
  v58 = *(unsigned long *)&a0[5][4];
  v68 = *(unsigned long *)&a0[5][0xc];
  v71 = *(unsigned long *)&a0[6][4];
  v74 = *(unsigned long *)&a0[6][0xc];
  v59 = *(unsigned long *)&a0[7][4];
  v69 = *(unsigned long *)&a0[7][0xc];
  v72 = *(unsigned long *)&a0[8][4];
  v75 = *(unsigned long *)&a0[8][0xc];
  *(unsigned __int128 *)v15 = *(char (*)[16])&a0[3][4];
  *(unsigned __int128 *)v11 = *(char (*)[16])&a0[4][4];
  v53 = *(char (**)[16])&a0[0xc][8];
  *(unsigned long *)&a0[0xc][8] = 0;
  v45 = a2;
  v49 = a0;
  if (a4 < 7) goto label_106f611b8;
  v48 = v52;
  if (v53 <= (char (*)[16])0x4)
    v48 = v53;
  if (!v48) {
    v23 = v111._9_7_;
    v17 = v111[8];
    v20 = v111._1_7_;
    memcpy(&v18,(char *)&v110 + 1,7);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109947a68);
  }
  v37 = v5;
  if ((char (*)[16])0x5 <= v53)
    v37 = *(unsigned int *)(v42 + 0x28);
  v49 = (char (*)[16])((long)*v48 + 1);
  v46 = (long)v49 * 0x30;
  if ((char (*)[16])0x2aaaaaaaaaaaaab <= v49) {
    v47 = 0;
label_106f611ac:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v47,v46);
    a1 = v30;
    v42 = v43;
label_106f611b8:
    v79 = *(unsigned long *)&a0[1][8];
    v80 = *(unsigned long *)a0[2];
    v95 = *(unsigned long *)&a0[9][4];
    v96 = *(unsigned long *)&a0[9][0xc];
    v97 = *(unsigned long *)&a0[10][4];
    v98 = *(unsigned long *)&a0[10][0xc];
    v99 = *(unsigned long *)&a0[0xb][4];
    v101 = (unsigned int)((unsigned long)*(unsigned long *)&a0[0xb][0xc] >> 0x20);
    v100 = (unsigned int)*(unsigned long *)&a0[0xb][0xc];
    v87 = *(unsigned long *)&a0[5][4];
    v88 = *(unsigned long *)&a0[5][0xc];
    v89 = *(unsigned long *)&a0[6][4];
    v90 = *(unsigned long *)&a0[6][0xc];
    v91 = *(unsigned long *)&a0[7][4];
    v92 = *(unsigned long *)&a0[7][0xc];
    v93 = *(unsigned long *)&a0[8][4];
    v94 = *(unsigned long *)&a0[8][0xc];
    v84 = *(unsigned long *)&a0[3][4];
    *(unsigned __int128 *)v85 = *(char (*)[16])&a0[3][0xc];
    v86 = *(unsigned long *)&a0[4][0xc];
    v106 = dat_106fe71f0;
    v107 = dat_106fe71f8;
    v109 = (char (*)[16])*a1;
    v46 = a1[1];
    *(unsigned __int128 *)v15 = *(char (*)[16])&a1[2];
    v111._9_7_ = SUB167(*(unsigned __int128 *)v15,9);
    v111[8] = SUB161(*(unsigned __int128 *)v15,8);
    v111._1_7_ = SUB167(*(unsigned __int128 *)v15,1);
    *(unsigned long *)*v49 = 0;
    *(unsigned int *)&(*v49)[8] = 0;
    *(unsigned int *)v49[0x11] = 0;
    v103 = v53;
    v105 = v52;
    if (v53 <= (char (*)[16])0x4) {
      v103 = NULL;
      v105 = v53;
    }
    v78 = NULL;
    if (v53 <= (char (*)[16])0x4)
      v78 = v52;
    *(unsigned long *)&v14[8] = (char (*)[16])v42;
    *(unsigned long *)v14 = 1;
    v82 = (unsigned int)((unsigned long)*(unsigned long *)&a0[2][8] >> 0x20);
    v81 = (unsigned int)*(unsigned long *)&a0[2][8];
    v102 = *(unsigned int *)&a0[0xc][4];
    v83 = v5;
    v104 = NULL;
    v110._1_7_ = (undefined7)(v46 >> 8);
    v32 = a4;
    v108 = 1;
    v112 = v45;
    v45 = 1;
    while( true ) {
      v23 = v111._9_7_;
      v17 = v111[8];
      v20 = v111._1_7_;
      memcpy(&v18,(char *)&v110 + 1,7);
      if (v45 != 1) { // branch-flip
label_106f6137c:
        v23 = v111._9_7_;
        v17 = v111[8];
        v20 = v111._1_7_;
        memcpy(&v18,(char *)&v110 + 1,7);
        if (v106 != 1)
          return;
        if (v108 == v107)
          return;
        v107 = 1;
        memcpy(&v24[7],&v111,0x10);
        memcpy(&v24,&v18,7);
        v24[0xf] = v17;
        memcpy(&v24[8],&v20,7);
        *(unsigned long *)((long)*v48 + 0xf) = CONCAT71(v23,v17);
        if ((char)v110 == '\x02')
          return;
        v76 = v109;
        v77 = v112;
        v8 = v110;
        v31 = v113;
      }
      else {
        v35 = v104;
        if (v104 == v105) {
label_106f61320:
          v2 = PTRSUB(*(unsigned long *)&v14[8],0);
          if (v103 <= (char (*)[16])0x4)
            v2 = &v14[8];
          v39 = &v2[(long)v35 * 0x30 + 8];
          do {
            v35 = (char (*)[16])((long)*v35 + 1);
            if ((long)v35 - (long)v105 == 1) break;
            v104 = v35;
            v40 = &v39[0x30];
            v8 = *v39;
            v39 = v40;
          } while (v8 != '\x02');
          if ((char (*)[16])0x5 <= v103) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v14[8],(long)v103 * 0x30,8);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
          }
          v23 = v111._9_7_;
          v17 = v111[8];
          v20 = v111._1_7_;
          memcpy(&v18,(char *)&v110 + 1,7);
          *(unsigned long *)&v15[8] = 0;
          *(unsigned long *)v15 = (unsigned long)*(unsigned long *)&v14[8];
          *(unsigned __int128 *)v14 = *(unsigned __int128 *)v15 << 0x40;
          goto label_106f6137c;
        }
        v2 = PTRSUB(*(unsigned long *)&v14[8],0);
        if (v103 <= (char (*)[16])0x4)
          v2 = &v14[8];
        v34 = (long *)&v2[(long)v104 * 0x30];
        v35 = (char (*)[16])((long)*v104 + 1);
        v104 = v35;
        v8 = *(char *)&v34[1];
        if (v8 == '\x02') goto label_106f61320;
        v76 = (char (*)[16])*v34;
        v31 = *(unsigned int *)&v34[5];
        v4 = ((unsigned int *)v34)[0xb];
        *(unsigned long *)v24 = *(unsigned long *)((long)v34 + 9);
        *(unsigned long *)&v24[8] = *(unsigned long *)((long)v34 + 0x11);
        v77 = v34[4];
        *(long *)((long)*v48 + 0xf) = v34[3];
      }
      v23 = v111._9_7_;
      v17 = v111[8];
      v20 = v111._1_7_;
      memcpy(&v18,(char *)&v110 + 1,7);
      *(unsigned long *)&v11[8] = *(unsigned long *)&v24[8];
      *(unsigned long *)v11 = *(unsigned long *)v24;
      v116 = SUB81(*(unsigned long *)&v24[8],7);
      v115._0_15_ = SUB1615(*(unsigned __int128 *)v11,0);
      *(unsigned long *)((long)v48[2] + 0xf) = *(unsigned long *)((long)*v48 + 0xf);
      v36 = a4;
      v44 = v32 * 5;
      while( true ) {
        v23 = v111._9_7_;
        v17 = v111[8];
        v20 = v111._1_7_;
        memcpy(&v18,(char *)&v110 + 1,7);
        v50 = (unsigned int *)&(*v49)[8];
        if (*(long *)*v49) break;
        v9 = 1 << (unsigned long)(v31 >> (unsigned long)(v44 & 0x1f) & 0x1f);
        v7 = *(unsigned int *)v49[0x11];
        v1 = v7 & v9 - 1;
        v62 = POPCOUNT((char)(v1 >> 8));
        v63 = POPCOUNT((char)(v1 >> 0x10));
        v64 = POPCOUNT((char)(v1 >> 0x18));
        v10 = CONCAT41(CONCAT13(v64,CONCAT12(v63,CONCAT11(v62,POPCOUNT((char)v1)))) >> 8,POPCOUNT((char)v1) + v62 + v63 + v64);
        v41 = v10;
        if (!(v7 & v9)) {
          *(unsigned int *)v49[0x11] = v7 | v9;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          v51 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          if (v51) { // branch-flip
            *(unsigned long *)&v60[8] = 1;
            *(unsigned long *)v60 = 1;
            *v51 = *(unsigned __int128 *)v60;
            *(unsigned long *)v51[1] = 1;
            ((unsigned long *)v51[0xd])[1] = 0;
            v1 = *v50;
            v50 = (unsigned int *)(unsigned long)v1;
            if ((unsigned int)v10 <= v1) {
              if (v1 != 0x20) {
                memmove(&v49[1][v41 * 8 + 8],&v49[1][v41 * 8],((long)v50 - v41) * 8);
                *(char (**)[16])&v49[1][v41 * 8] = v51;
                *(unsigned int *)&(*v49)[8] = v1 + 1;
                v34 = *(long **)&v49[1][v41 * 8];
                v45 = *v34;
                if (v45 == 1)
                  *v34 = v54;
                v48 = *(char (**)[16])&v49[1][v41 * 8];
                goto label_106f614e4;
              }
              goto label_106f6197c;
            }
          }
          else {
label_106f6191c:
            v51 = v52;
            v23 = v111._9_7_;
            v17 = v111[8];
            v20 = v111._1_7_;
            memcpy(&v18,(char *)&v110 + 1,7);
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
          }
          v23 = v111._9_7_;
          v17 = v111[8];
          v20 = v111._1_7_;
          memcpy(&v18,(char *)&v110 + 1,7);
          v49 = (char (*)[16])&v26;
          v119 = 0x106d3c2;
          v118 = 't';
          v21 = &v27;
          v122 = 0x106d3c2;
          v121 = 0x74;
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10943603c,&v25,s_10993bc78);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          goto label_106f61964;
        }
        v34 = *(long **)&v49[1][v41 * 8];
        v45 = *v34;
        if (v45 == 1)
          *v34 = v54;
        v48 = *(char (**)[16])&v49[1][v41 * 8];
label_106f614e4:
        v110._1_7_ = (undefined7)((unsigned long)v42 >> 8);
        v111[8] = SUB161(*(unsigned __int128 *)v15,8);
        v111._1_7_ = SUB167(*(unsigned __int128 *)v15,1);
        v111._9_7_ = SUB167(*(unsigned __int128 *)v15,9);
        if (v45 != 1) { // branch-flip
          *(unsigned __int128 *)v11 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x118);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          v52 = SUB168(*(unsigned __int128 *)v11,8);
          v35 = SUB168(*(unsigned __int128 *)v11,0);
          if (v52) {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            memcpy(&v15,&v111,0x10);
            v45 = v110;
            v28 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,v35);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
          }
          if (!v28) {
label_106f61910:
            v23 = v111._9_7_;
            v17 = v111[8];
            v20 = v111._1_7_;
            memcpy(&v18,(char *)&v110 + 1,7);
            v50 = NULL;
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v35,v52);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
            goto label_106f6191c;
          }
          *(unsigned long *)&v61[8] = 1;
          *(unsigned long *)v61 = 1;
          v52 = &v28[1];
          *v28 = *(unsigned __int128 *)v61;
          __RNvXs6_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB1i_(&v25,&v48[1]);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          memcpy(v52,&v25,0x118);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          v42 = *(long *)*v48;
          *(long *)*v48 = v42 + -1;
          LORelease();
          if (v42 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(&v49[1][v41 * 8]);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
          }
          v23 = v111._9_7_;
          v17 = v111[8];
          v20 = v111._1_7_;
          memcpy(&v18,(char *)&v110 + 1,7);
          *(char (**)[16])&v49[1][v41 * 8] = v28;
        }
        else if (*(long *)&(*v48)[8] != 1) { // branch-flip
          *(unsigned __int128 *)v11 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x118);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          v52 = SUB168(*(unsigned __int128 *)v11,8);
          v35 = SUB168(*(unsigned __int128 *)v11,0);
          if (v52) {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            memcpy(&v15,&v111,0x10);
            v45 = v110;
            v28 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,v35);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
          }
          if (!v28) goto label_106f61910;
          *(unsigned long *)*v28 = 1;
          *(unsigned long *)&(*v28)[8] = 1;
          memcpy(&v28[1],&v48[1],0x118);
          memcpy(&v15,&v111,0x10);
          v45 = v110;
          *(char (**)[16])&v49[1][v41 * 8] = v28;
          if (v48 != (char (*)[16])0xffffffffffffffff) {
            v42 = *(long *)&(*v48)[8];
            *(long *)&(*v48)[8] = v42 + -1;
            LORelease();
            if (v42 == 1) {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,0x128,8);
              memcpy(&v15,&v111,0x10);
              v45 = v110;
            }
          }
        }
        else {
          *(unsigned long *)*v48 = 1;
          v28 = v48;
        }
        v23 = v111._9_7_;
        v17 = v111[8];
        v20 = v111._1_7_;
        memcpy(&v18,(char *)&v110 + 1,7);
        v49 = &v28[1];
        v36 += 1;
        v44 += 5;
      }
      if (*(long *)*v49 != 1) { // branch-flip
        v45 = *(long *)&v49[1][8];
        if (v45 == *(long *)&(*v49)[8]) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(v50);
          memcpy(&v15,&v111,0x10);
          v42 = v110;
        }
        v23 = v111._9_7_;
        v17 = v111[8];
        v20 = v111._1_7_;
        memcpy(&v18,(char *)&v110 + 1,7);
        v34 = (long *)(*(long *)v49[1] + v45 * 0x30);
        *v34 = (long)v76;
        *(char *)&v34[1] = v8;
        v12[0xf] = v116;
        memcpy(&v12,&v115,0xf);
        *(char (*)[16])((long)v34 + 9) = *(unsigned __int128 *)v12;
        v48 = (char (*)[16])v24;
        v34[3] = CONCAT71(v117,v116);
        v34[4] = v77;
        *(unsigned int *)&v34[5] = v31;
        ((unsigned int *)v34)[0xb] = v4;
        *(long *)&v49[1][8] = v45 + 1;
        v45 = *(unsigned long *)v14;
        v49 = a0;
      }
      else {
        v35 = (char (*)[16])&v49[0xc][8];
        v41 = *(unsigned long *)*v35;
        v48 = &v49[1];
        if ((5 <= v41) && (0x20 <= *(unsigned long *)*v48)) {
          v25 = v76;
          v120 = SUB158(v115._0_15_,7);
          v119 = SUB157(v115._0_15_,0);
          v122 = v117;
          v121 = v116;
          v48 = (char (*)[16])v24;
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1e_(v49,&v25,v77,v31,v36);
          memcpy(&v15,&v111,0x10);
          v42 = v110;
          v45 = *(unsigned long *)v14;
          v49 = a0;
        }
        else {
          if (5 <= v41) { // branch-flip
            v36 = v41;
            v35 = v48;
            v41 = *(unsigned long *)*v48;
            v38 = *(unsigned int **)v50;
          }
          else {
            v36 = 4;
            v38 = v50;
          }
          if (v41 == v36) {
            __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBL_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtB1Q_7storage16StorageAllocatorEEj4_E21reserve_one_uncheckedB1Q_(v50);
            memcpy(&v15,&v111,0x10);
            v45 = v110;
            v38 = *(unsigned int **)v50;
            v41 = *(unsigned long *)*v48;
            v35 = v48;
          }
          v23 = v111._9_7_;
          v17 = v111[8];
          v20 = v111._1_7_;
          memcpy(&v18,(char *)&v110 + 1,7);
          v48 = (char (*)[16])v24;
          v38 = &v38[v41 * 0xc];
          *(char (**)[16])v38 = v76;
          *(char *)&v38[2] = v8;
          v13[0xf] = v116;
          memcpy(&v13,&v115,0xf);
          *(long *)&v38[6] = CONCAT71(v117,v116);
          *(char (*)[16])((long)v38 + 9) = *(unsigned __int128 *)v13;
          *(long *)&v38[8] = v77;
          v38[10] = v31;
          v38[0xb] = v4;
          *(long *)*v35 = *(long *)*v35 + 1;
          v45 = *(unsigned long *)v14;
          v49 = a0;
        }
      }
    }
  }
  if (v46) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v47 = 8;
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v46,8);
    if (!v29) goto label_106f611ac;
  }
  else {
    v49 = NULL;
    v29 = 8;
  }
  v84 = SUB168(*(unsigned __int128 *)v15,8);
  v83 = SUB164(*(unsigned __int128 *)v15,4);
  v82 = SUB164(*(unsigned __int128 *)v15,0);
  v119 = (undefined7)(v29 >> 8);
  v118 = v29;
  v120 = NULL;
  v3 = v53;
  if (v53 <= (char (*)[16])0x4)
    v3 = NULL;
  *(char (**)[16])&v14[8] = NULL;
  if (v53 <= (char (*)[16])0x4)
    *(char (**)[16])&v14[8] = v52;
  *(unsigned long *)v14 = v42;
  v102 = (unsigned int)((unsigned long)v3 >> 0x20);
  v101 = SUB84(v3,0);
  v103 = NULL;
  v78 = (char (*)[16])v55;
  v79 = v65;
  v80 = v33;
  v81 = v5;
  memcpy(&v85,&v11,0x10);
  v86 = v58;
  v87 = v68;
  v88 = v71;
  v89 = v74;
  v90 = v59;
  v91 = v69;
  v92 = v72;
  v93 = v75;
  v94 = v56;
  v95 = v66;
  v96 = v70;
  v97 = v73;
  v98 = v57;
  v99 = v67;
  v100 = v6;
  v104 = v48;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB4_3VecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBW_5btree11BTreeNodeIdEEINtB2_10SpecExtendBR_INtCsbBzRLphz2l6_8smallvec8IntoIterABR_j4_EE11spec_extendB1Z_(&v25,v14);
  v49 = v120;
  if (v120 == v25)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&v25);
  v34 = (long *)(CONCAT71(v119,v118) + (long)v49 * 0x30);
  v45 = a1[1];
  *(unsigned __int128 *)v15 = *(char (*)[16])&a1[2];
  *v34 = *a1;
  v34[1] = v45;
  *(char (*)[16])&v34[2] = *(unsigned __int128 *)v15;
  v34[4] = a2;
  *(unsigned int *)&v34[5] = a3;
  v78 = (char *)&(*v49)[1];
  v14[8] = v118;
  *(unsigned long *)v14 = (unsigned long)v25;
  memcpy(&v14[9],&v119,7);
  if (*(long *)*a0) { // branch-flip
    if (*(long *)*a0 != 1) { // branch-flip
      v36 = *(unsigned long *)*v28;
      if (!v36) goto label_106f618d0;
    }
    else {
      v36 = *(unsigned long *)&a0[0xc][8];
      v35 = v28;
      if (v36 <= 4) goto label_106f618d0;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v35,v36 * 0x30,8);
  }
  else {
    v36 = *(unsigned int *)*v28;
    if (*(unsigned int *)*v28) {
      *(unsigned int *)*v28 = 0;
      do {
        v45 = **(long **)*v35;
        **(long **)*v35 = v45 + -1;
        LORelease();
        if (v45 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(v35);
        }
        v35 = (char (*)[16])&(*v35)[8];
        v36 -= 1;
      } while (v36);
    }
  }
label_106f618d0:
  *(unsigned long *)*a0 = 2;
  *(unsigned long *)*v28 = *(unsigned long *)v14;
  *(char (**)[16])a0[1] = *(unsigned long *)&v14[8];
  *(char (**)[16])&a0[1][8] = v78;
  *(unsigned int *)a0[2] = v37;
  return;
}
