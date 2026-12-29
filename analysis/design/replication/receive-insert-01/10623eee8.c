// Generated c pseudocode; not original source.
// Address: 0x10623eee8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client31fetch_and_insert_history_deltas0B9_(char *a0,char (*a1)[16],unsigned long *a2)
{
  char *v1; // x0 | x22
  unsigned long v2; // stack - 0x528 | x12 | x2 | x20
  bool v3; // tmp
  unsigned long v4; // x12 | x9
  unsigned int v5; // stack - 0xc8 | w10
  char v6; // tmp_ldwn | w8 | w9
  unsigned long v7; // tmp
  char v8 [16]; // q0 | q1 | stack - 0x208 | stack - 0x210 | stack - 0x220 | stack - 0x284 | stack - 0x288 | stack - 0x290 | stack - 0x4e0 | x1:x0
  char v9 [16]; // q1 | stack - 0x217 | stack - 0x218 | stack - 0x21c | stack - 0x220
  char v10 [16]; // d0 | q0 | q1 | ram 0x106fe7060 | ram 0x106fe7068 | stack - 0x207 | stack - 0x208 | stack - 0x4c8 | stack - 0x4d0 | x22 | x8 | x9
  char v11 [16]; // q0 | stack - 0x207 | stack - 0x208
  char v12 [16]; // q1 | stack - 0x207 | stack - 0x208
  char v13 [16]; // q1 | stack - 0x207 | stack - 0x208
  char v14 [16]; // q1 | stack - 0x1e4 | stack - 0x1e8
  char v15 [16]; // stack - 0x4d8
  char v16 [16]; // stack - 0x4d8
  char v17 [16]; // tmp
  int v18; // stack - 0xc8 | w21
  unsigned long v19; // stack - 0x4a8
  char v20 [16]; // q0 | q1 | ram 0x106fed490 | stack - 0x217 | stack - 0x218 | stack - 0x21c | stack - 0x220 | stack - 0x4d8 | stack - 0x4e0 | x10 | x20 | x21 | x22 | x28
  unsigned long v21; // d0 | stack - 0x2c0 | stack - 0x510 | stack - 0x520 | x22
  unsigned int v22; // stack - 0x21c | stack - 0x220 | w8
  char v23 [16]; // q0 | q1 | stack - 0x100 | stack - 0x160 | w1:x0 | x8
  char v24 [16]; // q0 | stack - 0x100 | stack - 0x120 | stack - 0x160
  char v25 [16]; // q0 | stack - 0x100 | stack - 0x160 | stack - 0xb0
  char v26 [16]; // d0 | q0 | stack - 0x120 | stack - 0x160 | x22 | x8
  char (*v27)[16]; // stack - 0x1a0 | x0 | x23 | x8
  char (*v28)[16]; // stack - 0x168 | stack - 0xe0 | x0 | x23 | x8
  char v29 [17]; // stack - 0x71
  char v30 [16]; // q0 | stack - 0x100 | stack - 0x160 | stack - 0x90
  long v31; // stack - 0x4d0 | tmp_ldxn | x0 | x10 | x20 | x21 | x22 | x24 | x8 | x9
  unsigned long *v32; // stack - 0x220 | stack - 0x2b0 | stack - 0x4f0 | stack - 0x4f8 | stack - 0x518 | x0 | x20 | x22 | x23 | x24 | x27 | x8 | x9
  unsigned long v33; // stack - 0x2c0 | stack - 0x520 | stack - 0x540 | x0 | x10 | x20 | x22 | x25 | x28 | x9
  unsigned long v34; // x1
  unsigned long v35; // x1
  unsigned long v36; // x1
  unsigned long v37; // x1
  unsigned long v38; // x1
  unsigned long v39; // x1
  unsigned long v40; // x1
  unsigned long v41; // x1
  unsigned long v42; // x1
  unsigned long v43; // x1
  unsigned long v44; // x1
  unsigned char v45; // stack - 0x218 | w23 | w25 | w8
  char v46; // w22 | w8
  long *v47; // stack - 0x100 | x21 | x22 | x26 | x8 | x9
  long v48; // x24 | x25 | x8 | x9
  void *v49; // pc | x8
  long v50; // x20 | x23 | x27 | x8 | x9
  unsigned long v51; // x11
  unsigned long v52; // x11 | x9
  unsigned char v53; // b0 | d0 | h0 | s0 | w12
  char v54; // w20
  char (*v55)[16]; // stack - 0x508 | x20
  char (*v56)[16]; // stack - 0x4d8 | x21
  undefined8 v57; // d1 | q0 | stack - 0x120 | stack - 0x220 | stack - 0x4e0 | x0 | x1 | x20 | x21 | x22 | x8 | x9
  long v58; // x13 | x21 | x24
  char v59; // w22
  unsigned int v60; // stack - 0x288 | stack - 0x500 | stack - 0x508 | w21 | w22 | w23 | w25
  unsigned long v61; // x22
  undefined8 v62; // d1 | q0 | q1 | stack - 0x220 | stack - 0x4d0 | stack - 0x4d8 | stack - 0x4f0 | x2 | x22 | x23 | x25 | x8 | x9
  char (*v63)[16]; // stack - 0x120 | stack - 0x218 | stack - 0x4b0 | stack - 0xf8 | x0 | x21 | x22 | x8
  unsigned long v64; // stack - 0x2c0 | stack - 0x510 | x22 | x26
  unsigned long v65; // q1 | stack - 0x220 | x10 | x22 | x24
  char (*v66)[16]; // stack - 0x120 | stack - 0xe0 | x0 | x23
  char (*v67)[16]; // x23
  unsigned int v68; // stack - 0x288 | w23 | w24
  unsigned long *v69; // stack - 0x2b0 | stack - 0x510 | x10 | x24
  unsigned long v70; // x25 | x28
  unsigned long *v71; // stack - 0x2b0 | stack - 0x4f8 | stack - 0x518 | x27 | x8 | x9
  long v72; // x10 | x27 | x28
  unsigned long v73; // stack - 0x218 | stack - 0x2b8 | stack - 0x4d8 | stack - 0x500 | stack - 0x540 | x0 | x1 | x10 | x20 | x28
  char v74; // wzr
  char v75 [16]; // d0 | q0 | q1 | stack - 0x208 | stack - 0x210 | stack - 0x220
  char v76 [16]; // d0 | q0
  char v77 [16]; // d0 | q0
  char v78 [16]; // d0 | q0
  char v79 [16]; // d1 | q1
  char v80 [16]; // d1 | q1
  char v81 [12]; // stack - 0x100 | w1:x0
  unsigned long v82; // stack - 0x540 | x10 | x28
  long v83; // stack - 0x530 | x9
  unsigned long v84; // stack - 0x528 | x2 | x20
  unsigned long v85; // stack - 0x2c0 | stack - 0x520 | x22
  unsigned long *v86; // stack - 0x518 | x27 | x8 | x9
  unsigned long *v87; // stack - 0x510 | x10 | x24
  unsigned int v88; // stack - 0x508 | w23
  unsigned long *v89; // stack - 0x2b0 | stack - 0x4f8 | stack - 0x518 | x24 | x27 | x8 | x9
  unsigned long *v90; // stack - 0x4f0 | x22 | x8
  char v91 [16]; // d0 | q2 | ram 0x106fe70d0 | stack - 0x4b8 | stack - 0x4c0
  char (*v92)[16]; // q0 | ram 0x106fe70d8 | stack - 0x1f0 | stack - 0x4b0 | x8
  unsigned long v93; // stack - 0x4a0
  unsigned long v94; // d0 | ram 0x1092199a0 | ram 0x1092199a8 | stack - 0x498
  unsigned long v95; // stack - 0x490
  unsigned int *v96; // stack - 0x488 | x10
  unsigned long *v97; // stack - 0x480 | x8
  unsigned long v98; // stack - 0x478
  unsigned long v99; // d0 | stack - 0x2c0 | stack - 0x430
  unsigned long v100; // q0 | stack - 0x428
  char v101; // stack - 0x3b0
  char v102; // stack - 0x3a0
  unsigned long v103; // d0 | stack - 0x180 | stack - 0x300
  unsigned long v104; // q0 | stack - 0x178 | stack - 0x2f8
  unsigned long v105; // stack - 0x170 | stack - 0x2f0 | x8
  char v106 [16]; // q0 | stack - 0x180 | stack - 0x2e0
  unsigned long v107; // stack - 0x170 | stack - 0x2d0 | stack - 0x2f0 | x8
  undefined7 v108; // stack - 0x2b8
  char v109; // stack - 0x208 | stack - 0x2b1
  undefined7 v110; // stack - 0x207 | stack - 0x2b0
  char v111; // stack - 0x2a9
  unsigned long v112; // q1 | stack - 0x2a8
  unsigned long v113; // d0 | stack - 0x2a0
  unsigned long v114; // q0 | stack - 0x298
  unsigned long v115; // stack - 0x290
  unsigned int v116; // stack - 0x288 | w21 | w23
  unsigned int v117; // stack - 0x284
  unsigned long v118; // d0 | stack - 0x280
  unsigned long v119; // q0 | stack - 0x278
  unsigned long v120; // d1 | stack - 0x270
  unsigned long v121; // q1 | stack - 0x268
  unsigned long v122; // d0 | stack - 0x260
  unsigned long v123; // q0 | stack - 0x258
  unsigned long v124; // stack - 0x250 | x9
  char v125 [16]; // d0 | q0 | stack - 0x120 | stack - 0x160 | stack - 0x240
  unsigned long v126; // stack - 0x110 | stack - 0x150 | stack - 0x230 | x8 | x9
  unsigned char v127; // stack - 0x218 | w23 | w25
  undefined7 v128; // stack - 0x217
  char (*v129)[16]; // d1 | stack - 0x210 | x10 | x11 | x9
  char v130; // stack - 0x208 | stack - 0x2b1
  undefined7 v131; // stack - 0x207 | stack - 0x2b0
  char (*v132)[16]; // d0 | stack - 0x120 | stack - 0x200 | stack - 0x4c0 | x0 | x10 | x22 | x23
  void *v133; // d0 | q0 | stack - 0x1f8 | stack - 0x4b8 | x8
  char (*v134)[16]; // d1 | q0 | stack - 0x1f0 | x10 | x12 | x8 | x9
  unsigned int v135; // stack - 0x1e8 | w10 | w11
  unsigned int v136; // stack - 0x1e4
  char (*v137)[16]; // d0 | q0 | stack - 0x1e0 | x10 | x11 | x8
  void *v138; // d0 | q0 | stack - 0x1d8
  char *v139; // d1 | q0 | stack - 0x1d0 | x8 | x9
  void *v140; // q1 | stack - 0x1c8
  char *v141; // d0 | stack - 0x1c0 | x13
  void *v142; // q0 | stack - 0x1b8
  unsigned long v143; // stack - 0x1b0 | x8
  unsigned long v144; // q0 | stack - 0x118 | stack - 0x198
  unsigned long v145; // stack - 0x110 | stack - 0x190 | x8
  char v146 [16]; // d0 | q0 | stack - 0x118 | stack - 0x180 | stack - 0x198 | stack - 0x240 | stack - 0x2f8 | stack - 0x300
  unsigned long v147; // stack - 0x110 | stack - 0x170 | stack - 0x190 | stack - 0x230 | stack - 0x2f0 | x8 | x9
  unsigned long v148; // stack - 0x110 | stack - 0x150 | stack - 0xf0 | x8
  int v149; // stack - 0x128 | w21
  unsigned long v150; // stack - 0x110 | stack - 0x150 | stack - 0x190 | x8
  char v151 [16]; // q0 | q1 | stack - 0xf0 | x8
  char v152 [16]; // d0 | q0 | stack - 0xd8 | stack - 0xe0 | x8
  unsigned long v153; // d1 | stack - 0xd0 | x8 | x9
  unsigned long v154; // d0 | q1 | stack - 0xc8 | w21
  unsigned long v155; // q0 | stack - 0xc0 | x8
  unsigned long v156; // stack - 0x150 | stack - 0xa0 | stack - 0xf0 | x8
  unsigned long v157; // stack - 0x150 | stack - 0x80 | stack - 0xf0 | x8
  
  v82 = 0;
  v45 = a1[0x15][8];
  if (4 <= v45) {
    if (v45 != 4) {
      if (v45 == 5) goto label_1062405a4;
      v6 = a1[0x2a][0];
      if (v6) goto label_106240714;
      goto label_10623f090;
    }
label_10623fa64:
    if (a1[0x2a][0]) { // branch-flip
      if (a1[0x2a][0] != '\x03') {
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949710); // return-dupe
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949230); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v45 = a1[0x29][10];
      if (!v45) goto label_10623fadc;
label_10623fa80:
      if (v45 != 3)
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949230);
      v66 = *(char (**)[16])a1[0x29];
      v6 = v66[6][0];
label_10623fc24:
      if (!v6) {
        *(unsigned __int128 *)v8 = (*(void *)**(unsigned long **)(unsigned long *)*a2)(((unsigned long *)*a2)[1]);
        LOAcquire();
        v6 = v66[4][0];
        v66[4][0] = 1;
        LORelease();
        if (v6) {
          (**(void **)(SUB168(*(unsigned __int128 *)v8,0) + 0x18))(SUB168(*(unsigned __int128 *)v8,8));
          goto label_10623fca8;
        }
        if (*(long *)v66[3])
          (**(void **)(*(long *)v66[3] + 0x18))(*(unsigned long *)&v66[3][8]);
        *(long *)v66[3] = SUB168(*(unsigned __int128 *)v8,0);
        *(long *)&v66[3][8] = SUB168(*(unsigned __int128 *)v8,8);
        v66[4][0] = v74;
        if (v66[6][0]) goto label_10623fca8;
        a1[0x29][10] = 3;
label_10623fddc:
        a1[0x2a][0] = 3;
        *a0 = 2;
        v46 = 4;
        goto label_10624055c;
      }
label_10623fca8:
      v55 = (char (*)[16])&a1[0x20][8];
      v56 = &a1[0x29];
      LOAcquire();
      v6 = v66[2][8];
      v66[2][8] = '\x01';
      LORelease();
      if (v6) { // branch-flip
        v60 = 1;
        v66 = *(char (**)[16])*v56;
        v66[6][0] = 1;
        LOAcquire();
        v6 = v66[4][0];
        v66[4][0] = 1;
        LORelease();
      }
      else {
        v31 = *(long *)v66[1];
        *(unsigned long *)v66[1] = 0;
        if (v31 == 1) {
          v69 = *(unsigned long **)&v66[1][8];
          v73 = *(unsigned long *)v66[2];
        }
        v60 = (unsigned int)v31 ^ 1;
        v66[2][8] = v74;
        v66 = *(char (**)[16])*v56;
        v66[6][0] = 1;
        LOAcquire();
        v6 = v66[4][0];
        v66[4][0] = 1;
        LORelease();
      }
      if (!v6) {
        v31 = *(long *)v66[3];
        v57 = *(unsigned long *)&v66[3][8];
        *(unsigned long *)v66[3] = 0;
        v66[4][0] = v74;
        if (v31)
          (**(void **)(v31 + 0x18))(v57);
      }
      LOAcquire();
      v6 = v66[5][8];
      v66[5][8] = '\x01';
      LORelease();
      if (!v6) {
        v31 = *(long *)&v66[4][8];
        v57 = *(unsigned long *)v66[5];
        *(unsigned long *)&v66[4][8] = 0;
        v66[5][8] = v74;
        if (v31)
          (**(void **)(v31 + 8))(v57);
      }
      v31 = **(long **)*v56;
      **(long **)*v56 = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x29]);
      }
      if (v60 & 1) goto label_106240238;
      if (!v69) {
        a1[0x29][0xb] = 0;
        goto label_10623fdfc;
      }
      v33 = *v69;
      v73 = v69[1];
      v87 = (unsigned long *)v69[2];
      v88 = *(unsigned char *)&v69[3];
      *(unsigned __int128 *)v23 = *(char (*)[16])&v69[4];
      v86 = (unsigned long *)v69[7];
      *(unsigned long *)v151 = v69[6];
      v90 = (unsigned long *)v69[8];
      v55 = (char (*)[16])v69[9];
      v89 = (unsigned long *)CONCAT44(((unsigned int *)&v89)[1],(unsigned int)((unsigned char *)v69)[0x19]);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x50,8);
      a1[0x29][0xb] = 0;
      v148 = *(unsigned long *)v151;
      a1[0x29][10] = 1;
      if (v33 == 0xfffffffffffffffe) goto label_10623fddc;
    }
    else {
      v57 = *(unsigned long *)&a1[0x1d][8];
      v62 = *(unsigned long *)a1[0x1e];
      v65 = *(unsigned long *)&a1[0x1e][8];
      *(unsigned long *)&a1[0x26][8] = *(unsigned long *)a1[0x1d];
      *(unsigned long *)a1[0x27] = v57;
      *(unsigned long *)&a1[0x27][8] = v62;
      *(unsigned long *)a1[0x28] = v65;
      v57 = *(unsigned long *)&a1[0x1f][8];
      *(unsigned long *)&a1[0x28][8] = *(unsigned long *)a1[0x1f];
      *(unsigned long *)a1[0x29] = v57;
      v33 = *(unsigned long *)a1[0x20];
      *(unsigned long *)&a1[0x29][8] = v33;
      v57 = *(unsigned long *)&a1[0x19][8];
      v62 = *(unsigned long *)a1[0x1a];
      v65 = *(unsigned long *)&a1[0x1a][8];
      *(unsigned long *)&a1[0x22][8] = *(unsigned long *)a1[0x19];
      *(unsigned long *)a1[0x23] = v57;
      *(unsigned long *)&a1[0x23][8] = v62;
      *(unsigned long *)a1[0x24] = v65;
      v57 = *(unsigned long *)&a1[0x1b][8];
      v62 = *(unsigned long *)a1[0x1c];
      v65 = *(unsigned long *)&a1[0x1c][8];
      *(unsigned long *)&a1[0x24][8] = *(unsigned long *)a1[0x1b];
      *(unsigned long *)a1[0x25] = v57;
      *(unsigned long *)&a1[0x25][8] = v62;
      *(unsigned long *)a1[0x26] = v65;
      v57 = *(unsigned long *)&a1[0x17][8];
      *(unsigned __int128 *)v8 = a1[0x18];
      *(unsigned long *)&a1[0x20][8] = *(unsigned long *)a1[0x17];
      *(unsigned long *)a1[0x21] = v57;
      *(char (*)[16])&a1[0x21][8] = *(unsigned __int128 *)v8;
      v45 = v33 >> 0x10;
      if (v33 >> 0x10 & 0xff) goto label_10623fa80;
label_10623fadc:
      v55 = (char (*)[16])&a1[0x20][8];
      *(int *)&a1[0x29][0xb] = (int)dat_106fed210;
      if (a1[0x29][8] & 1) goto label_106240480;
      if (!(a1[0x29][9] & 1)) {
        *(unsigned int *)&v22 = 6;
        goto label_10624048c;
      }
      if (*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) goto label_106241530;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v66 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
      if (!v66) goto label_106241518;
      *(unsigned long *)&v77[8] = 1;
      *(unsigned long *)v77 = 1;
      *v66 = *(unsigned __int128 *)v77;
      *(unsigned long *)v66[1] = 0;
      v66[2][8] = 0;
      *(unsigned long *)v66[3] = 0;
      v66[4][0] = 0;
      *(unsigned long *)&v66[4][8] = 0;
      v66[5][8] = 0;
      v66[6][0] = 0;
      v31 = *(long *)*v66;
      *(long *)*v66 = v31 + 1;
      if (v31 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1062415b0))(); // jump-as-call, return-dupe
        return;
      }
      a1[0x29][0xb] = 1;
      *(unsigned long *)v26 = (unsigned long)v66;
      a1[0x29][0xe] = 0;
      v132 = *(char (**)[16])&a1[0x22][8];
      v133 = *(void **)a1[0x23];
      v134 = *(char (**)[16])&a1[0x23][8];
      v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[0x24] >> 0x20);
      v135 = (unsigned int)*(unsigned long *)a1[0x24];
      v137 = *(char (**)[16])&a1[0x24][8];
      v138 = *(void **)a1[0x25];
      v139 = *(char **)&a1[0x25][8];
      *(unsigned __int128 *)v8 = *v55;
      *(unsigned __int128 *)v75 = *(char (*)[16])&a1[0x21][8];
      v128 = SUB167(*(unsigned __int128 *)v8,9);
      v127 = SUB161(*(unsigned __int128 *)v8,8);
      ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v8,4);
      *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v8,0);
      v131 = SUB167(*(unsigned __int128 *)v75,9);
      v130 = SUB161(*(unsigned __int128 *)v75,8);
      v129 = SUB168(*(unsigned __int128 *)v75,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v32 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8);
      if (!v32) goto label_106241524;
      v32[4] = (unsigned long)v132;
      v32[5] = (unsigned long)v133;
      v32[6] = (unsigned long)v134;
      v32[7] = CONCAT44(v136,v135);
      v32[8] = (unsigned long)v137;
      v32[9] = (unsigned long)v138;
      v32[10] = (unsigned long)v139;
      v12[8] = v130;
      *(unsigned long *)v12 = (unsigned long)v129;
      memcpy(&v12[9],&v131,7);
      *v32 = CONCAT44(((unsigned int *)&v22)[1],(unsigned int)v22);
      v32[1] = CONCAT71(v128,v127);
      *(char (*)[16])&v32[2] = *(unsigned __int128 *)v12;
      *(unsigned short *)&a1[0x29][0xc] = 0;
      v133 = *(void **)a1[0x27];
      v134 = *(char (**)[16])a1[0x26];
      v135 = *(unsigned int *)&a1[0x26][8];
      ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)v32 >> 0x20);
      *(unsigned int *)&v22 = SUB84(v32,0);
      v128 = 0x1099494;
      v127 = 0x28;
      *(unsigned __int128 *)v8 = a1[0x28];
      v131 = SUB167(*(unsigned __int128 *)v8,9);
      v130 = SUB161(*(unsigned __int128 *)v8,8);
      v129 = SUB168(*(unsigned __int128 *)v8,0);
      v132 = v66;
      __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(&v21,*(unsigned long *)&a1[0x27][8],&v22);
      v60 = v116;
      v56 = (char (*)[16])(unsigned long)v116;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(&v21);
      if (v60 == 0xfffffffe) {
        a1[0x29][0xb] = 0;
        *(char (**)[16])a1[0x29] = v66;
        v6 = v66[6][0];
        goto label_10623fc24;
      }
label_106240238:
      v55 = (char (*)[16])&a1[0x20][8];
      *(unsigned int *)&v22 = 6;
      v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
      if (a1[0x29][0xb] & 1) {
        __RNvXsa_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtNtB1G_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB14_3ops4drop4Drop4dropB2c_(v26);
        v31 = *(long *)*(unsigned long *)v26;
        *(long *)*(unsigned long *)v26 = v31 + -1;
        LORelease();
        if (v31 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(v26);
        }
      }
      a1[0x29][0xb] = 0;
      v45 = a1[0x29][0xe];
label_1062404a0:
      if (v45 & 1) {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&a1[0x20][8]);
        if (*(long *)*v55)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x21],*(long *)*v55 * 0x60,8);
      }
      if ((a1[0x29][0xd] & 1) && (v66 = *(char (**)[16])a1[0x28], v66)) {
        v55 = *(char (**)[16])&a1[0x28][8];
        if (*(void **)*v55)
          (**(void **)*v55)(v66);
        if (*(long *)&(*v55)[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,*(long *)&(*v55)[8],*(unsigned long *)v55[1]);
      }
      if (a1[0x29][0xc] & 1) {
        __RNvXs2_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb19merge_base_resolver19LocalBaseResolutionNtCs6SvTSpOxgPN_6anyhow5ErrorEENtNtNtB12_3ops4drop4Drop4dropB1D_(&a1[0x27][8]);
        v31 = **(long **)&a1[0x27][8];
        **(long **)&a1[0x27][8] = v31 + -1;
        LORelease();
        if (v31 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x27][8]);
        }
      }
label_10623fdfc:
      v148 = *(unsigned long *)v151;
      a1[0x29][10] = 1;
      v33 = 0xffffffffffffffff;
    }
    v60 = (unsigned int)v66;
    memcpy(&v25,&v23,0x10);
    v156 = v148;
    memcpy(&v24,&v23,0x10);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage13enqueue_writeTTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtBM_6client9timelines15HistoryTimelineEbEIB20_NtNtBM_7history9HistoryIdEIB20_NtBK_32HistoryCheckpointBoundaryInstallEENCINvMsY_B2A_NtB2A_6Client5writeB1X_NCNCNvB4A_31fetch_and_insert_history_deltas0s0_0E0E0EBM_(&a1[0x20][8]);
    if (v33 != 0xffffffffffffffff) { // branch-flip
      __RINvMs1_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySharingState11mark_sharedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB8_7history9HistoryIdEEB8_(*(long *)a1[0x16] + 0x10,v25);
      if (v55) {
        v71 = &v22;
        v57 = v34;
        v32 = v90;
label_10623fe78:
        v45 = *(unsigned char *)&v32[1];
        v70 = v45;
        if (v45 != 2) {
          v62 = *v32;
          v64 = v32[5];
          v2 = v32[6];
          v108 = SUB167(*(char (*)[16])((long)v32 + 9),8);
          v21 = SUB168(*(char (*)[16])((long)v32 + 9),0);
          v31 = v32[4];
          v110 = (undefined7)((unsigned long)v32[3] >> 8);
          v109 = (char)v32[3];
          v50 = *(long *)&a1[0x16][8];
          if (*(char *)(v50 + 0x10)) { // branch-flip
            __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v50 + 0x10,v57,0xffffffff);
            v48 = *(long *)(v50 + 0x30);
            v57 = v35;
            v84 = v2;
          }
          else {
            *(char *)(v50 + 0x10) = '\x01';
            v48 = *(long *)(v50 + 0x30);
          }
          if (v48) {
            v48 = 0;
            v51 = (v64 ^ ((unsigned long)(v31 * 0x517cc1b727220a95) >> 0x3b | v31 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v72 = *(long *)(v50 + 0x18);
            v52 = *(unsigned long *)(v50 + 0x20);
            v53 = v51 >> 0x39;
            v51 &= v52;
            *(unsigned long *)v79 = *(unsigned long *)(v72 + v51);
            *(unsigned long *)&v79[8] = 0;
            v4 = CONCAT17(-((unsigned char)(*(unsigned long *)v79 >> 0x38) == v53),CONCAT16(-((unsigned char)(*(unsigned long *)v79 >> 0x30) == v53),CONCAT15(-((unsigned char)(*(unsigned long *)v79 >> 0x28) == v53),CONCAT14(-((unsigned char)(*(unsigned long *)v79 >> 0x20) == v53),CONCAT13(-((unsigned char)(*(unsigned long *)v79 >> 0x18) == v53),CONCAT12(-((unsigned char)(*(unsigned long *)v79 >> 0x10) == v53),CONCAT11(-((unsigned char)(*(unsigned long *)v79 >> 8) == v53),-((unsigned char)*(unsigned long *)v79 == v53)))))))) & 0x8080808080808080;
label_10623ff00:
            if (!v4) {
              if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v79,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v79,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v79,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v79,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v79,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v79,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v79,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v79,0) == '\xff')))))))),1) & 1)) {
                v48 += 8;
                v51 = v51 + v48 & v52;
                *(unsigned long *)v79 = *(unsigned long *)(v72 + v51);
                *(unsigned long *)&v79[8] = 0;
                v4 = CONCAT17(-((unsigned char)(*(unsigned long *)v79 >> 0x38) == v53),CONCAT16(-((unsigned char)(*(unsigned long *)v79 >> 0x30) == v53),CONCAT15(-((unsigned char)(*(unsigned long *)v79 >> 0x28) == v53),CONCAT14(-((unsigned char)(*(unsigned long *)v79 >> 0x20) == v53),CONCAT13(-((unsigned char)(*(unsigned long *)v79 >> 0x18) == v53),CONCAT12(-((unsigned char)(*(unsigned long *)v79 >> 0x10) == v53),CONCAT11(-((unsigned char)(*(unsigned long *)v79 >> 8) == v53),-((unsigned char)*(unsigned long *)v79 == v53)))))))) & 0x8080808080808080;
                goto label_10623ff00;
              }
              goto label_10623ffc4;
            }
            v7 = (v4 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v4 >> 7 & 0xff00ff00ff00ff) << 8;
            v7 = (v7 & 0xffff0000ffff0000) >> 0x10 | (v7 & 0xffff0000ffff) << 0x10;
            v58 = v72 + (v51 + ((unsigned long)LZCOUNT(v7 >> 0x20 | v7 << 0x20) >> 3) & v52) * -0x18;
            if (v64 != *(unsigned long *)(v58 + -0x10) || v31 != *(long *)(v58 + -0x18)) {
              v4 = v4 - 1 & v4;
              goto label_10623ff00;
            }
            v47 = *(long **)(v58 + -8);
            if (v47 != (long *)0xffffffffffffffff) {
              v31 = *v47;
              goto label_10623ff84;
            }
          }
label_10623ffc4:
          v47 = NULL;
          goto label_10623ffc8;
        }
        goto label_106240048;
      }
label_106240048:
      if (v86)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v90,(long)v86 * 0x38,8);
      v31 = **(long **)a1[0x16];
      **(long **)a1[0x16] = v31 + -1;
      LORelease();
      v56 = (char (*)[16])((unsigned long)v89 & 0xffffffff);
      if (v31 != 1) { // branch-flip
        v31 = **(long **)&a1[0x16][8];
        **(long **)&a1[0x16][8] = v31 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySharingStateE9drop_slowBK_(&a1[0x16]);
        v31 = **(long **)&a1[0x16][8];
        **(long **)&a1[0x16][8] = v31 + -1;
        LORelease();
      }
      v69 = v87;
      v85 = v33;
      if (v31 != 1) { // branch-flip
        a1[0x2a][0] = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
      }
      else {
        v60 = v88;
label_106240118:
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtB5_4WeakNtNtB37_6client19HistorySyncChannelsEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB37_(&a1[0x16][8]);
        a1[0x2a][0] = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
        v88 = v60;
      }
      if (v33 != 0xffffffffffffffff) {
        v55 = (char (*)[16])0xffffffffffffffff;
        v109 = (char)(v73 >> 0x38);
        v108 = (undefined7)v73;
        v111 = (char)((unsigned long)v69 >> 0x38);
        v110 = SUB87(v69,0);
        a1[0x15][9] = a1[0x15][9] | (unsigned char)v88 & 1;
        *(unsigned __int128 *)v20 = a1[7];
        v21 = v33;
        __RNvMs_NtNtCs3D23YHuNlAj_7deltadb6client9timelinesNtB4_19TimelineSubscribers24notify_timelines_created(*(long *)(**(long **)&a1[6][8] + 0x560) + 0x10,v20,&v21);
        if (v88 & 1) {
          *(unsigned __int128 *)v20 = a1[8];
          ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)*(unsigned long *)a1[7] >> 0x20);
          *(unsigned int *)&v22 = (unsigned int)*(unsigned long *)a1[7];
          v128 = (undefined7)((unsigned long)*(unsigned long *)&a1[7][8] >> 8);
          v127 = (unsigned char)*(unsigned long *)&a1[7][8];
          *(unsigned __int128 *)v10 = a1[9];
          __RNvMs_NtNtCs3D23YHuNlAj_7deltadb6client9timelinesNtB4_19TimelineSubscribers19notify_head_changed(*(long *)(**(long **)&a1[6][8] + 0x560) + 0x10,&v22,v20);
        }
        if ((unsigned long)v56 & 1) {
          *(unsigned __int128 *)v23 = a1[7];
          *(unsigned __int128 *)v75 = a1[8];
          *(unsigned __int128 *)v8 = a1[9];
          v128 = SUB167(*(unsigned __int128 *)v75,9);
          v127 = SUB161(*(unsigned __int128 *)v75,8);
          ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v75,4);
          *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v75,0);
          v131 = SUB167(*(unsigned __int128 *)v8,9);
          v130 = SUB161(*(unsigned __int128 *)v8,8);
          v129 = SUB168(*(unsigned __int128 *)v8,0);
          *(unsigned long *)&v15[8] = 0;
          *(unsigned long *)v15 = *(unsigned long *)&v20[8];
          *(unsigned __int128 *)v20 = *(unsigned __int128 *)v15 << 0x40;
          v19 = CONCAT62(SUB86(v19,2),0x100);
          __RNvNtCs3D23YHuNlAj_7deltadb6client27enqueue_snapshot_cache_plan(*(unsigned long *)&a1[6][8],v23,&v22,v20);
        }
        goto label_1062401dc;
      }
    }
    else {
      v31 = **(long **)a1[0x16];
      **(long **)a1[0x16] = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySharingStateE9drop_slowBK_(&a1[0x16]);
      }
      v31 = **(long **)&a1[0x16][8];
      **(long **)&a1[0x16][8] = v31 + -1;
      LORelease();
      if (v31 == 1) goto label_106240118;
      a1[0x2a][0] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
    }
    v54 = 1;
    goto label_106241408;
  }
  if (!v45) {
    *(unsigned short *)&a1[0x15][10] = 0x100;
    v57 = *(unsigned long *)a1[4];
    *(unsigned long *)&a1[6][8] = *(unsigned long *)&a1[3][8];
    v62 = *(unsigned long *)&a1[5][8];
    *(unsigned __int128 *)v8 = *(char (*)[16])&a1[1][8];
    *(unsigned long *)a1[7] = *(unsigned long *)a1[5];
    *(unsigned long *)&a1[7][8] = v62;
    a1[8] = *(unsigned __int128 *)v8;
    *(unsigned long *)a1[9] = *(unsigned long *)&a1[2][8];
    *(unsigned long *)&a1[9][8] = *(unsigned long *)a1[3];
    v62 = *(unsigned long *)&a1[4][8];
    *(unsigned long *)a1[10] = v57;
    *(unsigned long *)&a1[10][8] = v62;
    a1[0xb] = *a1;
    v31 = *(long *)a1[1];
    *(long *)a1[0xc] = v31;
    *(unsigned long *)&a1[0xc][8] = *(unsigned long *)a1[6];
    if (v31) {
      v81 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      *(long *)a1[0xd] = SUB128(v81,0);
      *(int *)&a1[0xd][8] = SUB124(v81,8);
      *(unsigned long *)a1[0xe] = *(unsigned long *)a1[0xc];
      v31 = **(long **)&a1[6][8];
      v21 = *(unsigned long *)a1[7];
      *(unsigned __int128 *)v8 = a1[8];
      v109 = (char)((unsigned long)*(unsigned long *)&a1[7][8] >> 0x38);
      v108 = (undefined7)*(unsigned long *)&a1[7][8];
      a1[0x15][0xb] = 0;
      v132 = SUB168(*(unsigned __int128 *)v8,8);
      v131 = SUB167(*(unsigned __int128 *)v8,1);
      v130 = SUB161(*(unsigned __int128 *)v8,0);
      v133 = *(void **)a1[9];
      v134 = *(char (**)[16])&a1[9][8];
      *(unsigned __int128 *)v8 = a1[0xb];
      v129 = *(char (**)[16])a1[0xc];
      v128 = SUB167(*(unsigned __int128 *)v8,9);
      v127 = SUB161(*(unsigned __int128 *)v8,8);
      ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v8,4);
      *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v8,0);
      __RNvXs1n_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorageNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v19,v31 + 0x568);
      v100 = CONCAT17(v109,v108);
      v99 = v21;
      *(unsigned int *)&v20[4] = ((unsigned int *)&v22)[1];
      *(unsigned int *)v20 = (unsigned int)v22;
      memcpy(&v20[9],&v128,7);
      v20[8] = v127;
      v10[8] = v130;
      *(unsigned long *)v10 = (unsigned long)v129;
      memcpy(&v10[9],&v131,7);
      *(unsigned long *)&v91[8] = (unsigned long)v133;
      *(unsigned long *)v91 = (unsigned long)v132;
      v92 = v134;
      v101 = 0;
      memcpy(&a1[0x16],v20,0x1e0);
      v45 = a1[0x29][0];
      if (v45 > 3) goto label_10623f064;
label_10623ef54:
      if (v45) {
        if (v45 == 3) {
          v45 = a1[0x30][9];
          if (v45) goto label_10623ef6c;
          goto label_10623f140;
        }
        goto label_10624053c;
      }
      a1[0x29][1] = 0;
      v137 = *(char (**)[16])&a1[0x21][8];
      v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[0x21] >> 0x20);
      v135 = (unsigned int)*(unsigned long *)a1[0x21];
      *(unsigned __int128 *)v8 = a1[0x17];
      ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)*(unsigned long *)a1[0x16] >> 0x20);
      *(unsigned int *)&v22 = (unsigned int)*(unsigned long *)a1[0x16];
      v128 = (undefined7)((unsigned long)*(unsigned long *)&a1[0x16][8] >> 8);
      v127 = (unsigned char)*(unsigned long *)&a1[0x16][8];
      v131 = SUB167(*(unsigned __int128 *)v8,9);
      v130 = SUB161(*(unsigned __int128 *)v8,8);
      v129 = SUB168(*(unsigned __int128 *)v8,0);
      v133 = SUB168(a1[0x18],8);
      v132 = SUB168(a1[0x18],0);
      v134 = *(char (**)[16])a1[0x19];
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage4readTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB8_5delta10TimelineIdIB1a_NtNtB8_6client22HistoryUploadPlanEntryEEEIB1a_NtB2d_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB1H_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCINvMsY_B2d_NtB2d_6Client12read_historyB18_NCNCNvB5Q_49push_outgoing_history_deltas_with_remote_versions0s_0E0s_0EB8_(&v21,&a1[0x19][8],&v22,0x109949680);
      *(unsigned long *)&a1[0x2d][8] = v118;
      *(unsigned long *)a1[0x2e] = v119;
      *(unsigned long *)&a1[0x2e][8] = v120;
      *(unsigned long *)a1[0x2f] = v121;
      *(unsigned long *)&a1[0x2f][8] = v122;
      *(unsigned long *)a1[0x30] = v123;
      *(unsigned long *)&a1[0x30][8] = v124;
      *(unsigned long *)&a1[0x29][8] = v21;
      *(unsigned long *)a1[0x2a] = CONCAT17(v109,v108);
      *(unsigned long *)&a1[0x2a][8] = CONCAT17(v111,v110);
      *(unsigned long *)a1[0x2b] = v112;
      *(unsigned int *)&v8[8] = v116;
      *(unsigned long *)v8 = v115;
      *(unsigned int *)&v8[0xc] = v117;
      *(unsigned long *)&a1[0x2b][8] = v113;
      *(unsigned long *)a1[0x2c] = v114;
      *(char (*)[16])&a1[0x2c][8] = *(unsigned __int128 *)v8;
      v45 = v124 >> 8;
      if (v124 >> 8 & 0xff) {
label_10623ef6c:
        v55 = (char (*)[16])&a1[0x29][8];
        if (v45 != 3) goto label_106240530;
        v66 = *(char (**)[16])a1[0x30];
        if (v66[6][0]) { // branch-flip
label_10623f2f0:
          v63 = &a1[0x30];
          LOAcquire();
          v6 = v66[2][8];
          v66[2][8] = '\x01';
          LORelease();
          if (v6) { // branch-flip
            v61 = 1;
            v66 = *(char (**)[16])*v63;
            v66[6][0] = 1;
            LOAcquire();
            v6 = v66[4][0];
            v66[4][0] = 1;
            LORelease();
          }
          else {
            v31 = *(long *)v66[1];
            *(unsigned long *)v66[1] = 0;
            if (v31 == 1) {
              v69 = *(unsigned long **)&v66[1][8];
              v73 = *(unsigned long *)v66[2];
            }
            v61 = (unsigned int)v31 ^ 1;
            v66[2][8] = v74;
            v66 = *(char (**)[16])*v63;
            v66[6][0] = 1;
            LOAcquire();
            v6 = v66[4][0];
            v66[4][0] = 1;
            LORelease();
          }
          if (!v6) {
            v31 = *(long *)v66[3];
            v57 = *(unsigned long *)&v66[3][8];
            *(unsigned long *)v66[3] = 0;
            v66[4][0] = v74;
            if (v31)
              (**(void **)(v31 + 0x18))(v57);
          }
          LOAcquire();
          v6 = v66[5][8];
          v66[5][8] = '\x01';
          LORelease();
          if (!v6) {
            v31 = *(long *)&v66[4][8];
            v57 = *(unsigned long *)v66[5];
            *(unsigned long *)&v66[4][8] = 0;
            v66[5][8] = v74;
            if (v31)
              (**(void **)(v31 + 8))(v57);
          }
          v31 = **(long **)*v63;
          **(long **)*v63 = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x30]);
          }
          if (v61 & 1) {
label_106240324:
            *(unsigned int *)&v22 = 6;
            v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
            if (a1[0x30][10] & 1) {
              __RNvXsa_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtNtB1G_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB14_3ops4drop4Drop4dropB2c_(&v27);
              v31 = *(long *)*v27;
              *(long *)*v27 = v31 + -1;
              LORelease();
              if (v31 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v27);
              }
            }
            a1[0x30][10] = 0;
            v45 = a1[0x30][0xc];
            goto label_1062404c0;
          }
          if (!v69) {
            a1[0x30][10] = 0;
            goto label_10623f414;
          }
          v56 = (char (*)[16])*v69;
          v73 = v69[1];
          v61 = v69[2];
          v66 = (char (*)[16])v69[3];
          *(unsigned __int128 *)v24 = *(char (*)[16])&v69[4];
          v148 = v69[6];
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x38,8);
          a1[0x30][10] = 0;
          a1[0x30][9] = 1;
          if (v56 != (char (*)[16])0xfffffffffffffffd) goto label_10623f430;
        }
        else {
label_10623f26c:
          *(unsigned __int128 *)v8 = (*(void *)**(unsigned long **)(unsigned long *)*a2)(((unsigned long *)*a2)[1]);
          LOAcquire();
          v6 = v66[4][0];
          v66[4][0] = 1;
          LORelease();
          if (v6) {
            (**(void **)(SUB168(*(unsigned __int128 *)v8,0) + 0x18))(SUB168(*(unsigned __int128 *)v8,8));
            goto label_10623f2f0;
          }
          if (*(long *)v66[3])
            (**(void **)(*(long *)v66[3] + 0x18))(*(unsigned long *)&v66[3][8]);
          *(long *)v66[3] = SUB168(*(unsigned __int128 *)v8,0);
          *(long *)&v66[3][8] = SUB168(*(unsigned __int128 *)v8,8);
          v66[4][0] = v74;
          if (v66[6][0]) goto label_10623f2f0;
          a1[0x30][9] = 3;
        }
        v46 = 3;
        goto label_10623f898;
      }
label_10623f140:
      v55 = (char (*)[16])&a1[0x29][8];
      *(unsigned short *)&a1[0x30][10] = 0x100;
      a1[0x30][0xc] = 1;
      if (!(a1[0x30][8] & 1)) {
        *(unsigned int *)&v22 = 6;
        v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
        v45 = a1[0x30][0xc];
label_1062404c0:
        if (v45 & 1) {
          if (*(long *)&a1[0x29][8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x2a],*(long *)&a1[0x29][8] << 5,8);
        }
        if (a1[0x30][0xb] & 1) {
          __RNvXs2_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb19merge_base_resolver19LocalBaseResolutionNtCs6SvTSpOxgPN_6anyhow5ErrorEENtNtNtB12_3ops4drop4Drop4dropB1D_(&a1[0x2f][8]);
          v31 = **(long **)&a1[0x2f][8];
          **(long **)&a1[0x2f][8] = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x2f][8]);
          }
        }
label_10623f414:
        a1[0x30][9] = 1;
        v56 = (char (*)[16])0xfffffffffffffffe;
label_10623f430:
        memcpy(&v125,&v24,0x10);
        v126 = v148;
        memcpy(&v26,&v24,0x10);
        v150 = v148;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage12enqueue_readINtNtBM_6client18HistoryReadAttemptTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBM_7history12DeltaBatchIdEIB2w_NtB34_17HistoryDeltaBatchEENCNCNvMsY_B1Y_NtB1Y_6Client31fetch_and_insert_history_deltas00ENCNCINvB48_12read_historyB2u_B42_E00E0EBM_(&a1[0x29][8]);
        if (v56 != (char (*)[16])0xfffffffffffffffe) { // branch-flip
          *(char (**)[16])&a1[0x25][8] = v56;
          *(unsigned long *)a1[0x26] = v73;
          *(unsigned long *)&a1[0x26][8] = v61;
          *(char (**)[16])a1[0x27] = v66;
          *(unsigned long *)&a1[0x27][8] = *(unsigned long *)v125;
          *(unsigned long *)a1[0x28] = *(unsigned long *)&v125[8];
          *(unsigned long *)&a1[0x28][8] = v126;
          v57 = *(unsigned long *)&a1[0x26][8];
          v62 = *(unsigned long *)a1[0x27];
          *(unsigned long *)a1[0x22] = *(unsigned long *)&a1[0x25][8];
          *(unsigned long *)&a1[0x22][8] = *(unsigned long *)a1[0x26];
          *(unsigned long *)a1[0x23] = v57;
          *(unsigned long *)&a1[0x23][8] = v62;
          *(unsigned long *)a1[0x24] = *(unsigned long *)&a1[0x27][8];
          *(unsigned long *)&a1[0x24][8] = *(unsigned long *)a1[0x28];
          *(unsigned long *)a1[0x25] = *(unsigned long *)&a1[0x28][8];
          if (*(long *)a1[0x22] != -1) {
            a1[0x29][1] = 1;
            v57 = *(unsigned long *)a1[0x26];
            *(unsigned __int128 *)v8 = *(char (*)[16])&a1[0x26][8];
            *(unsigned long *)&a1[0x29][8] = *(unsigned long *)&a1[0x25][8];
            *(unsigned long *)a1[0x2a] = v57;
            *(char (*)[16])&a1[0x2a][8] = *(unsigned __int128 *)v8;
            v57 = *(unsigned long *)a1[0x28];
            *(unsigned long *)&a1[0x2b][8] = *(unsigned long *)&a1[0x27][8];
            *(unsigned long *)a1[0x2c] = v57;
            *(unsigned long *)&a1[0x2c][8] = *(unsigned long *)&a1[0x28][8];
            *(char **)a1[0x2d] = &a1[0x19][8];
            *(char (*)[16])&a1[0x2d][8] = a1[0x21];
            a1[0x33][8] = 0;
            *(unsigned __int128 *)v8 = __RNCNvNtCs3D23YHuNlAj_7deltadb6client24prepare_history_for_read0B5_(&a1[0x2d],a2);
            v73 = SUB168(*(unsigned __int128 *)v8,8);
            v31 = SUB168(*(unsigned __int128 *)v8,0);
            goto label_10623f07c;
          }
          v55 = *(char (**)[16])&a1[0x22][8];
          v73 = *(unsigned long *)a1[0x23];
          memcpy(&v146,&v125,0x10);
          v147 = v126;
        }
        else {
          *(unsigned long *)a1[0x26] = v73;
          *(unsigned long *)&a1[0x25][8] = 0xfffffffffffffffe;
          v55 = (char (*)[16])0xffffffffffffffff;
        }
        goto label_10623f8dc;
      }
      if (*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) goto label_106241530;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v66 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
      if (!v66) goto label_106241518;
      *(unsigned long *)&v75[8] = 1;
      *(unsigned long *)v75 = 1;
      *v66 = *(unsigned __int128 *)v75;
      *(unsigned long *)v66[1] = 0;
      v66[2][8] = 0;
      *(unsigned long *)v66[3] = 0;
      v66[4][0] = 0;
      *(unsigned long *)&v66[4][8] = 0;
      v66[5][8] = 0;
      v66[6][0] = 0;
      v31 = *(long *)*v66;
      *(long *)*v66 = v31 + 1;
      if (v31 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
        return;
      }
      a1[0x30][10] = 1;
      v27 = v66;
      a1[0x30][0xc] = 0;
      v132 = *(char (**)[16])&a1[0x2b][8];
      v133 = *(void **)a1[0x2c];
      v134 = *(char (**)[16])&a1[0x2c][8];
      v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[0x2d] >> 0x20);
      v135 = (unsigned int)*(unsigned long *)a1[0x2d];
      v137 = *(char (**)[16])&a1[0x2d][8];
      *(unsigned __int128 *)v75 = *v55;
      *(unsigned __int128 *)v8 = *(char (*)[16])&a1[0x2a][8];
      v128 = SUB167(*(unsigned __int128 *)v75,9);
      v127 = SUB161(*(unsigned __int128 *)v75,8);
      ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v75,4);
      *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v75,0);
      v131 = SUB167(*(unsigned __int128 *)v8,9);
      v130 = SUB161(*(unsigned __int128 *)v8,8);
      v129 = SUB168(*(unsigned __int128 *)v8,0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
      if (v63) {
        *(char (**)[16])v63[2] = v132;
        *(void **)&v63[2][8] = v133;
        *(char (**)[16])v63[3] = v134;
        *(unsigned long *)&v63[3][8] = CONCAT44(v136,v135);
        *(char (**)[16])v63[4] = v137;
        *(unsigned int *)&v9[4] = ((unsigned int *)&v22)[1];
        *(unsigned int *)v9 = (unsigned int)v22;
        v9[8] = v127;
        memcpy(&v9[9],&v128,7);
        v11[8] = v130;
        *(unsigned long *)v11 = (unsigned long)v129;
        memcpy(&v11[9],&v131,7);
        *v63 = *(unsigned __int128 *)v9;
        v63[1] = *(unsigned __int128 *)v11;
        v133 = *(void **)a1[0x2f];
        v134 = *(char (**)[16])a1[0x2e];
        v135 = *(unsigned int *)&a1[0x2e][8];
        a1[0x30][0xb] = 0;
        ((unsigned int *)&v22)[1] = 0;
        *(unsigned int *)&v22 = 0;
        v128 = (undefined7)((unsigned long)v63 >> 8);
        v127 = (unsigned char)v63;
        v129 = (char (*)[16])0x109948c50;
        v132 = v66;
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(v23,*(unsigned long *)&a1[0x2f][8],&v22);
        v18 = v154;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(v23);
        if (v18 == -2) {
          a1[0x30][10] = 0;
          *(char (**)[16])a1[0x30] = v66;
          if (!v66[6][0]) goto label_10623f26c;
          goto label_10623f2f0;
        }
        goto label_106240324;
      }
label_106240474:
      v55 = (char (*)[16])&a1[0x29][8];
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
label_106240480:
      *(unsigned int *)&v22 = 5;
label_10624048c:
      v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
      v45 = a1[0x29][0xe];
      goto label_1062404a0;
    }
    v54 = 0;
    v46 = 0;
    v45 = a1[0x15][0xb];
    v59 = 0;
    goto label_10623f2ac;
  }
  if (v45 == 3) {
    v45 = a1[0x29][0];
    if (4 > v45) goto label_10623ef54;
label_10623f064:
    if (v45 == 4) {
      *(unsigned __int128 *)v8 = __RNCNvNtCs3D23YHuNlAj_7deltadb6client24prepare_history_for_read0B5_(&a1[0x2d],a2);
      v73 = SUB168(*(unsigned __int128 *)v8,8);
      v31 = SUB168(*(unsigned __int128 *)v8,0);
label_10623f07c:
      if (v31 == 1) {
        v46 = 4;
        goto label_10623f898;
      }
      if (a1[0x33][8] == '\x03')
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage13enqueue_writeTuINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBM_7history9HistoryIdEIB1Z_NtBK_32HistoryCheckpointBoundaryInstallEENCINvMsY_NtBM_6clientNtB3O_6Client5writeuNCNCNvB3K_22persist_history_shared00E0E0EBM_(&a1[0x2e][8]);
      if (v73) {
        if (*(long *)&a1[0x29][8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x2a],*(long *)&a1[0x29][8] << 5,8);
        a1[0x29][1] = 0;
        v55 = (char (*)[16])0xffffffffffffffff;
        goto label_10623f8dc;
      }
      a1[0x29][1] = 0;
      v154 = *(unsigned long *)a1[0x21];
      v155 = *(unsigned long *)&a1[0x21][8];
      *(unsigned __int128 *)v23 = *(char (*)[16])&a1[0x29][8];
      *(unsigned __int128 *)v151 = *(char (*)[16])&a1[0x2a][8];
      *(unsigned __int128 *)v152 = *(char (*)[16])&a1[0x2b][8];
      v153 = *(unsigned long *)&a1[0x2c][8];
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage4readTINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtB8_5delta10TimelineIdIB1a_NtNtB8_6client22HistoryUploadPlanEntryEEEIB1a_NtB2d_20OutgoingHistoryDeltaEINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetB1H_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEENCNCINvMsY_B2d_NtB2d_6Client12read_historyB18_NCNCNvB5Q_49push_outgoing_history_deltas_with_remote_versions0s_0E0s_0EB8_(&v22,&a1[0x19][8],v23,0x1099496b0);
      *(char (**)[16])&a1[0x2d][8] = v137;
      *(void **)a1[0x2e] = v138;
      *(char **)&a1[0x2e][8] = v139;
      *(void **)a1[0x2f] = v140;
      *(char **)&a1[0x2f][8] = v141;
      *(void **)a1[0x30] = v142;
      *(unsigned long *)&a1[0x30][8] = v143;
      *(unsigned long *)*(char (*)[16])&a1[0x29][8] = CONCAT44(((unsigned int *)&v22)[1],(unsigned int)v22);
      *(unsigned long *)a1[0x2a] = CONCAT71(v128,v127);
      *(char (**)[16])&a1[0x2a][8] = v129;
      *(unsigned long *)a1[0x2b] = CONCAT71(v131,v130);
      *(unsigned int *)&v14[8] = v135;
      *(unsigned long *)v14 = (unsigned long)v134;
      *(unsigned int *)&v14[0xc] = v136;
      *(char (**)[16])&a1[0x2b][8] = v132;
      *(void **)a1[0x2c] = v133;
      *(char (*)[16])&a1[0x2c][8] = *(unsigned __int128 *)v14;
    }
    v55 = (char (*)[16])&a1[0x29][8];
    if (a1[0x30][9]) { // branch-flip
      if (a1[0x30][9] != '\x03') goto label_106240530;
      v66 = *(char (**)[16])a1[0x30];
      v6 = v66[6][0];
label_10623f6ec:
      if (v6) { // branch-flip
label_10623f77c:
        v63 = &a1[0x30];
        LOAcquire();
        v6 = v66[2][8];
        v66[2][8] = '\x01';
        LORelease();
        if (v6) { // branch-flip
          v61 = 1;
          v66 = *(char (**)[16])*v63;
          v66[6][0] = 1;
          LOAcquire();
          v6 = v66[4][0];
          v66[4][0] = 1;
          LORelease();
        }
        else {
          v31 = *(long *)v66[1];
          *(unsigned long *)v66[1] = 0;
          if (v31 == 1) {
            v69 = *(unsigned long **)&v66[1][8];
            v73 = *(unsigned long *)v66[2];
          }
          v61 = (unsigned int)v31 ^ 1;
          v66[2][8] = v74;
          v66 = *(char (**)[16])*v63;
          v66[6][0] = 1;
          LOAcquire();
          v6 = v66[4][0];
          v66[4][0] = 1;
          LORelease();
        }
        if (!v6) {
          v31 = *(long *)v66[3];
          v57 = *(unsigned long *)&v66[3][8];
          *(unsigned long *)v66[3] = 0;
          v66[4][0] = v74;
          if (v31)
            (**(void **)(v31 + 0x18))(v57);
        }
        LOAcquire();
        v6 = v66[5][8];
        v66[5][8] = '\x01';
        LORelease();
        if (!v6) {
          v31 = *(long *)&v66[4][8];
          v57 = *(unsigned long *)v66[5];
          *(unsigned long *)&v66[4][8] = 0;
          v66[5][8] = v74;
          if (v31)
            (**(void **)(v31 + 8))(v57);
        }
        v31 = **(long **)*v63;
        **(long **)*v63 = v31 + -1;
        LORelease();
        if (v31 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x30]);
        }
        if (v61 & 1) goto label_1062403cc;
        if (!v69) {
          a1[0x30][10] = 0;
          goto label_10623f8a4;
        }
        v55 = (char (*)[16])*v69;
        v73 = v69[1];
        v66 = (char (*)[16])v69[2];
        *(unsigned __int128 *)v26 = *(char (*)[16])&v69[3];
        v150 = v69[5];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,0x30,8);
        a1[0x30][10] = 0;
        v27 = (char (*)[16])*(unsigned long *)v26;
        v144 = *(unsigned long *)&v26[8];
        a1[0x30][9] = 1;
        if (v55 != (char (*)[16])0xfffffffffffffffe) goto label_10623f8c0;
      }
      else {
        *(unsigned __int128 *)v8 = (*(void *)**(unsigned long **)(unsigned long *)*a2)(((unsigned long *)*a2)[1]);
        LOAcquire();
        v6 = v66[4][0];
        v66[4][0] = 1;
        LORelease();
        if (v6) {
          (**(void **)(SUB168(*(unsigned __int128 *)v8,0) + 0x18))(SUB168(*(unsigned __int128 *)v8,8));
          goto label_10623f77c;
        }
        if (*(long *)v66[3])
          (**(void **)(*(long *)v66[3] + 0x18))(*(unsigned long *)&v66[3][8]);
        *(long *)v66[3] = SUB168(*(unsigned __int128 *)v8,0);
        *(long *)&v66[3][8] = SUB168(*(unsigned __int128 *)v8,8);
        v66[4][0] = v74;
        if (v66[6][0]) goto label_10623f77c;
        a1[0x30][9] = 3;
      }
      v46 = 5;
label_10623f898:
      a1[0x29][0] = v46;
    }
    else {
      *(unsigned short *)&a1[0x30][10] = 0x100;
      a1[0x30][0xc] = 1;
      if (a1[0x30][8] & 1) { // branch-flip
        if (*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) goto label_106241530;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v66 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
        if (!v66) goto label_106241518;
        *(unsigned long *)&v76[8] = 1;
        *(unsigned long *)v76 = 1;
        *v66 = *(unsigned __int128 *)v76;
        *(unsigned long *)v66[1] = 0;
        v66[2][8] = 0;
        *(unsigned long *)v66[3] = 0;
        v66[4][0] = 0;
        *(unsigned long *)&v66[4][8] = 0;
        v66[5][8] = 0;
        v66[6][0] = 0;
        v31 = *(long *)*v66;
        *(long *)*v66 = v31 + 1;
        if (v31 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
          return;
        }
        a1[0x30][10] = 1;
        v28 = v66;
        a1[0x30][0xc] = 0;
        *(unsigned __int128 *)v152 = *(char (*)[16])&a1[0x2b][8];
        v153 = *(unsigned long *)&a1[0x2c][8];
        v154 = *(unsigned long *)a1[0x2d];
        v155 = *(unsigned long *)&a1[0x2d][8];
        *(unsigned __int128 *)v23 = *v55;
        *(unsigned __int128 *)v151 = *(char (*)[16])&a1[0x2a][8];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v63 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
        if (!v63) goto label_106240474;
        *(unsigned long *)v63[2] = *(unsigned long *)v152;
        *(unsigned long *)&v63[2][8] = *(unsigned long *)&v152[8];
        *(unsigned long *)v63[3] = v153;
        *(unsigned long *)&v63[3][8] = v154;
        *(unsigned long *)v63[4] = v155;
        *v63 = *(unsigned __int128 *)v23;
        v63[1] = *(unsigned __int128 *)v151;
        *(unsigned long *)&v152[8] = *(unsigned long *)a1[0x2f];
        v153 = *(unsigned long *)a1[0x2e];
        v5 = *(unsigned int *)&a1[0x2e][8];
        a1[0x30][0xb] = 0;
        *(unsigned long *)&v17[8] = 0;
        *(unsigned long *)v17 = (unsigned long)v63;
        *(unsigned __int128 *)v23 = *(unsigned __int128 *)v17 << 0x40;
        *(unsigned long *)v151 = 0x1099490d0;
        *(unsigned long *)v152 = (unsigned long)v66;
        v154 = CONCAT44(((unsigned int *)&v154)[1],v5);
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(v24,*(unsigned long *)&a1[0x2f][8],v23);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(v24);
        if (v149 == -2) {
          a1[0x30][10] = 0;
          *(char (**)[16])a1[0x30] = v66;
          v6 = v66[6][0];
          goto label_10623f6ec;
        }
label_1062403cc:
        *(unsigned int *)v23 = 6;
        v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v23);
        if (a1[0x30][10] & 1) {
          __RNvXsa_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtNtB1G_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEENtNtNtB14_3ops4drop4Drop4dropB2c_(&v28);
          v31 = *(long *)*v28;
          *(long *)*v28 = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&v28);
          }
        }
        a1[0x30][10] = 0;
        v45 = a1[0x30][0xc];
      }
      else {
        *(unsigned int *)v23 = 6;
        v73 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v23);
        v45 = a1[0x30][0xc];
      }
      if (v45 & 1) {
        if (*(long *)*v55)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x2a],*(long *)*v55 << 5,8);
      }
      if (a1[0x30][0xb] & 1) {
        __RNvXs2_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb19merge_base_resolver19LocalBaseResolutionNtCs6SvTSpOxgPN_6anyhow5ErrorEENtNtNtB12_3ops4drop4Drop4dropB1D_(&a1[0x2f][8]);
        v31 = **(long **)&a1[0x2f][8];
        **(long **)&a1[0x2f][8] = v31 + -1;
        LORelease();
        if (v31 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x2f][8]);
        }
      }
label_10623f8a4:
      v27 = (char (*)[16])*(unsigned long *)v26;
      v144 = *(unsigned long *)&v26[8];
      a1[0x30][9] = 1;
      v55 = (char (*)[16])0xffffffffffffffff;
label_10623f8c0:
      *(unsigned long *)&v146[8] = v144;
      *(unsigned long *)v146 = (unsigned long)v27;
      v147 = v150;
      v145 = v150;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage12enqueue_readINtNtBM_6client18HistoryReadAttemptTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBM_7history12DeltaBatchIdEIB2w_NtB34_17HistoryDeltaBatchEENCNCNvMsY_B1Y_NtB1Y_6Client31fetch_and_insert_history_deltas00ENCNCINvB48_12read_historyB2u_B42_E00E0EBM_(&a1[0x29][8]);
      a1[0x29][1] = 0;
label_10623f8dc:
      v46 = (char)v61;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7storage20TransactionalStorageEBF_(&a1[0x19][8]);
      v103 = *(unsigned long *)v146;
      v104 = *(unsigned long *)&v146[8];
      v105 = v147;
      a1[0x29][0] = 1;
      if (v55 != (char (*)[16])0xfffffffffffffffe) {
        memcpy(&v106,&v146,0x10);
        v107 = v147;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client12read_historyTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBM_7history12DeltaBatchIdEIB1H_NtB2f_17HistoryDeltaBatchEENCNCNvBG_31fetch_and_insert_history_deltas00E0EBM_(&a1[0x16]);
        if (v55 == (char (*)[16])0xffffffffffffffff) {
          v54 = 1;
          v45 = a1[0x15][0xb];
          v59 = v46;
          goto label_10623f2ac;
        }
        *(char (**)[16])&a1[0xe][8] = v55;
        *(unsigned long *)a1[0xf] = v73;
        *(char (**)[16])&a1[0xf][8] = v66;
        a1[0x15][10] = 1;
        a1[0x10] = *(unsigned __int128 *)v106;
        *(unsigned long *)a1[0x11] = v107;
        *(char (**)[16])&a1[0x11][8] = v66;
        if ((char (*)[16])0x2 <= v66) {
          if ((char (*)[16])0x15 <= v66) goto label_106240548;
          __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltEB1q_(v73,v66,1,v29);
          goto label_1062404e4;
        }
        v57 = *(unsigned long *)&a1[0xe][8];
        v62 = *(unsigned long *)a1[0xf];
        v65 = *(unsigned long *)&a1[0xf][8];
        *(unsigned long *)a1[0x13] = 0;
        *(unsigned long *)&a1[0x13][8] = v65;
        *(unsigned long *)a1[0x12] = v57;
        *(unsigned long *)&a1[0x12][8] = v62;
        v31 = *(long *)&a1[0x11][8];
        goto label_1062404fc;
      }
    }
    *a0 = 2;
    v46 = 3;
    goto label_10624055c;
  }
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994aad0);
label_106240530:
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109948a18);
label_10624053c:
  __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949698);
label_106240548:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNvYBT_NtNtB8_3cmp10PartialOrd2ltEBX_(v73,v66,v29);
label_1062404e4:
  v57 = *(unsigned long *)&a1[0xe][8];
  v62 = *(unsigned long *)a1[0xf];
  v65 = *(unsigned long *)&a1[0xf][8];
  *(unsigned long *)a1[0x13] = 0;
  *(unsigned long *)&a1[0x13][8] = v65;
  *(unsigned long *)a1[0x12] = v57;
  *(unsigned long *)&a1[0x12][8] = v62;
  v31 = *(long *)&a1[0x11][8];
label_1062404fc:
  if (v31) {
    v47 = *(long **)&a1[0xc][8];
    if (v47) {
      *(unsigned long *)v10 = v31;
      memcpy(&v20,&dat_106fed490,0x10);
      (**(void **)(v47[1] + 0x28))(*v47 + (*(long *)(v47[1] + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,v20);
    }
  }
  a1[0x15][9] = 0;
  if (*(long *)a1[0x11]) {
    v50 = **(long **)&a1[6][8];
    v138 = *(void **)a1[7];
    v139 = *(char **)&a1[7][8];
    *(unsigned __int128 *)v8 = a1[8];
    a1[0x15][10] = 0;
    v132 = SUB168(*(unsigned __int128 *)v8,8);
    v131 = SUB167(*(unsigned __int128 *)v8,1);
    v130 = SUB161(*(unsigned __int128 *)v8,0);
    v133 = *(void **)a1[9];
    v134 = *(char (**)[16])&a1[9][8];
    v137 = *(char (**)[16])&a1[10][8];
    *(unsigned __int128 *)v8 = a1[0x10];
    v128 = SUB167(*(unsigned __int128 *)v8,9);
    v127 = SUB161(*(unsigned __int128 *)v8,8);
    ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v8,4);
    *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v8,0);
    v129 = *(char (**)[16])a1[0x11];
    v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[10] >> 0x20);
    v135 = (unsigned int)*(unsigned long *)a1[10];
    v31 = **(long **)(v50 + 0x548);
    **(long **)(v50 + 0x548) = v31 + 1;
    if (v31 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
      return;
    }
    v57 = *(unsigned long *)(v50 + 0x548);
    v31 = **(long **)(v50 + 0x558);
    **(long **)(v50 + 0x558) = v31 + 1;
    if (v31 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
      return;
    }
    v56 = *(char (**)[16])(v50 + 0x558);
    __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage13enqueue_writeTTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbEIB1m_NtNtB8_7history9HistoryIdEIB1m_NtB6_32HistoryCheckpointBoundaryInstallEENCINvMsY_B1W_NtB1W_6Client5writeB1j_NCNCNvB3W_31fetch_and_insert_history_deltas0s0_0E0EB8_(v10,v50 + 0x568,v50 + 0x590,0x10994aae8,&v22,0);
    *(unsigned long *)&v20[8] = (unsigned long)v56;
    *(unsigned long *)v20 = v57;
    v102 = 0;
    memcpy(&a1[0x16],v20,0x148);
    goto label_10623fa64;
  }
label_1062401dc:
  v31 = *(long *)(**(long **)&a1[6][8] + 0x2f8);
  *(unsigned __int128 *)v20 = a1[7];
  *(unsigned __int128 *)v8 = (**(void **)(v31 + 0x58))(*(long *)(**(long **)&a1[6][8] + 0x2f0) + (*(long *)(v31 + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,v20);
  *(long *)a1[0x14] = SUB168(*(unsigned __int128 *)v8,0);
  *(long *)&a1[0x14][8] = SUB168(*(unsigned __int128 *)v8,8);
  *(unsigned long *)a1[0x15] = 0;
  while( true ) {
    if (!*(long *)&a1[0x13][8]) break;
    *(unsigned long *)a1[0x16] = *(unsigned long *)&a1[6][8];
    *(char (*)[16])&a1[0x16][8] = a1[0x14];
    *(char (**)[16])&a1[0x17][8] = &a1[0x12];
    a1[0x1b][0] = 0;
label_1062405a4:
    __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client30fetch_next_history_delta_batch0B9_(v20,&a1[0x16],a2);
    memcpy(&v8,&v20,0x10);
    v57 = *(unsigned long *)v20;
    if (*(unsigned long *)v20 == -3) {
      *a0 = 2;
      v46 = 5;
      goto label_10624055c;
    }
    v73 = *(unsigned long *)&v20[8];
    v62 = *(unsigned long *)v10;
    if (a1[0x1b][0] == '\x03') {
      v65 = *(unsigned long *)a1[0x1a];
      v32 = *(unsigned long **)&a1[0x1a][8];
      if ((void *)*v32)
        (*(void *)*v32)(v65);
      if (v32[1])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v32[1],v32[2]);
      if (*(long *)&a1[0x18][8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x19],*(long *)&a1[0x18][8] << 5,8);
    }
    if (v57 == -1) {
      if ((char (*)[16])0x3 <= dat_109a3e0f8) {
        v81 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&a1[0xd]);
        memcpy(&v23,&v81,0xc);
        v129 = &a1[10];
        ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)&a1[7] >> 0x20);
        *(unsigned int *)&v22 = SUB84(&a1[7],0);
        v128 = 0x1062b7a;
        v127 = 0x6c;
        v132 = &a1[0x15];
        v131 = 0x1062ff8;
        v130 = 0x4c;
        v133 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v134 = &v23;
        v136 = 1;
        v135 = 0x6d3bf28;
        v21 = 0;
        v19 = 0x109217c4b;
        v93 = 0xf;
        v96 = (unsigned int *)&v22;
        v95 = 0x10943bf4e;
        *(unsigned __int128 *)v20 = ZEXT816(0x109217c4b) << 0x40;
        *(unsigned long *)&v10[8] = dat_106fe7068;
        *(unsigned long *)v10 = dat_106fe7060;
        *(unsigned long *)&v91[8] = dat_106fe70d0;
        *(unsigned long *)v91 = (unsigned long)"crates/deltadb/src/client.rs";
        v92 = dat_106fe70d8;
        v94 = dat_1092199a0;
        v97 = &v21;
        v98 = 0x10994cbb0;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v29,v20);
      }
      v54 = 0;
      v57 = *(unsigned long *)a1[0x14];
      v47 = *(long **)&a1[0x14][8];
      v49 = (void *)*v47;
      goto label_10624136c;
    }
    if (v57 == -2) goto label_1062413dc;
    *(long *)a1[0x15] = *(long *)a1[0x15] + 1;
    v47 = *(long **)&a1[0xc][8];
    if (v47) {
      *(unsigned long *)&v20[8] = *(long *)&a1[0x11][8] - *(long *)&a1[0x13][8];
      *(unsigned long *)v20 = 4;
      *(unsigned long *)v10 = *(long *)&a1[0x11][8];
      (**(void **)(v47[1] + 0x28))(*v47 + (*(long *)(v47[1] + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,v20);
    }
    v50 = **(long **)&a1[6][8];
    v138 = *(void **)a1[7];
    v139 = *(char **)&a1[7][8];
    *(unsigned __int128 *)v75 = a1[8];
    v132 = SUB168(*(unsigned __int128 *)v75,8);
    v131 = SUB167(*(unsigned __int128 *)v75,1);
    v130 = SUB161(*(unsigned __int128 *)v75,0);
    v134 = SUB168(a1[9],8);
    v133 = SUB168(a1[9],0);
    v137 = *(char (**)[16])&a1[10][8];
    ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v8,4);
    *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v8,0);
    v128 = SUB167(*(unsigned __int128 *)v8,9);
    v127 = SUB161(*(unsigned __int128 *)v8,8);
    v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[10] >> 0x20);
    v135 = (unsigned int)*(unsigned long *)a1[10];
    v129 = (char (*)[16])v62;
    v31 = **(long **)(v50 + 0x548);
    **(long **)(v50 + 0x548) = v31 + 1;
    if (v31 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
      return;
    }
    v57 = *(unsigned long *)(v50 + 0x548);
    v31 = **(long **)(v50 + 0x558);
    **(long **)(v50 + 0x558) = v31 + 1;
    if (v31 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
      return;
    }
    v62 = *(unsigned long *)(v50 + 0x558);
    __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage13enqueue_writeTTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbEIB1m_NtNtB8_7history9HistoryIdEIB1m_NtB6_32HistoryCheckpointBoundaryInstallEENCINvMsY_B1W_NtB1W_6Client5writeB1j_NCNCNvB3W_31fetch_and_insert_history_deltas0s0_0E0EB8_(v10,v50 + 0x568,v50 + 0x590,0x10994ab00,&v22,0);
    *(unsigned long *)&v20[8] = v62;
    *(unsigned long *)v20 = v57;
    v102 = 0;
    memcpy(&a1[0x16],v20,0x148);
    v6 = a1[0x2a][0];
    if (v6) { // branch-flip
label_106240714:
      if (v6 != '\x03') {
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949710);
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949230);
      }
    }
    else {
label_10623f090:
      v57 = *(unsigned long *)&a1[0x1d][8];
      v62 = *(unsigned long *)a1[0x1e];
      v65 = *(unsigned long *)&a1[0x1e][8];
      *(unsigned long *)&a1[0x26][8] = *(unsigned long *)a1[0x1d];
      *(unsigned long *)a1[0x27] = v57;
      *(unsigned long *)&a1[0x27][8] = v62;
      *(unsigned long *)a1[0x28] = v65;
      v57 = *(unsigned long *)&a1[0x1f][8];
      *(unsigned long *)&a1[0x28][8] = *(unsigned long *)a1[0x1f];
      *(unsigned long *)a1[0x29] = v57;
      *(unsigned long *)&a1[0x29][8] = *(unsigned long *)a1[0x20];
      v57 = *(unsigned long *)&a1[0x19][8];
      v62 = *(unsigned long *)a1[0x1a];
      v65 = *(unsigned long *)&a1[0x1a][8];
      *(unsigned long *)&a1[0x22][8] = *(unsigned long *)a1[0x19];
      *(unsigned long *)a1[0x23] = v57;
      *(unsigned long *)&a1[0x23][8] = v62;
      *(unsigned long *)a1[0x24] = v65;
      v57 = *(unsigned long *)&a1[0x1b][8];
      v62 = *(unsigned long *)a1[0x1c];
      v65 = *(unsigned long *)&a1[0x1c][8];
      *(unsigned long *)&a1[0x24][8] = *(unsigned long *)a1[0x1b];
      *(unsigned long *)a1[0x25] = v57;
      *(unsigned long *)&a1[0x25][8] = v62;
      *(unsigned long *)a1[0x26] = v65;
      v57 = *(unsigned long *)&a1[0x17][8];
      *(unsigned __int128 *)v8 = a1[0x18];
      *(unsigned long *)&a1[0x20][8] = *(unsigned long *)a1[0x17];
      *(unsigned long *)a1[0x21] = v57;
      *(char (*)[16])&a1[0x21][8] = *(unsigned __int128 *)v8;
    }
    v60 = v70;
    v56 = (char (*)[16])&a1[0x20][8];
    if (a1[0x29][10]) { // branch-flip
      if (a1[0x29][10] != '\x03') {
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x109949230);
      }
      v63 = *(char (**)[16])a1[0x29];
      v6 = v63[6][0];
label_106240894:
      if (!v6) {
        *(unsigned __int128 *)v8 = (*(void *)**(unsigned long **)(unsigned long *)*a2)(((unsigned long *)*a2)[1]);
        LOAcquire();
        v6 = v63[4][0];
        v63[4][0] = 1;
        LORelease();
        if (v6) {
          (**(void **)(SUB168(*(unsigned __int128 *)v8,0) + 0x18))(SUB168(*(unsigned __int128 *)v8,8));
          goto label_106240910;
        }
        if (*(long *)v63[3])
          (**(void **)(*(long *)v63[3] + 0x18))(*(unsigned long *)&v63[3][8]);
        *(long *)v63[3] = SUB168(*(unsigned __int128 *)v8,0);
        *(long *)&v63[3][8] = SUB168(*(unsigned __int128 *)v8,8);
        v63[4][0] = v74;
        if (v63[6][0]) goto label_106240910;
        a1[0x29][10] = 3;
label_106240a44:
        a1[0x2a][0] = 3;
        *a0 = 2;
        v46 = 6;
        goto label_10624055c;
      }
label_106240910:
      v67 = &a1[0x29];
      LOAcquire();
      v6 = v63[2][8];
      v63[2][8] = '\x01';
      LORelease();
      if (v6) { // branch-flip
        v68 = 1;
        v31 = *(long *)*v67;
        *(char *)(v31 + 0x60) = 1;
        LOAcquire();
        v6 = *(char *)(v31 + 0x40);
        *(char *)(v31 + 0x40) = '\x01';
        LORelease();
        v33 = v82;
      }
      else {
        v31 = *(long *)v63[1];
        *(unsigned long *)v63[1] = 0;
        if (v31 == 1) {
          v55 = *(char (**)[16])&v63[1][8];
          v82 = *(unsigned long *)v63[2];
        }
        v68 = (unsigned int)v31 ^ 1;
        v63[2][8] = v74;
        v31 = *(long *)*v67;
        *(char *)(v31 + 0x60) = 1;
        LOAcquire();
        v6 = *(char *)(v31 + 0x40);
        *(char *)(v31 + 0x40) = '\x01';
        LORelease();
        v33 = v82;
      }
      if (!v6) {
        v50 = *(long *)(v31 + 0x30);
        *(unsigned long *)(v31 + 0x30) = 0;
        *(char *)(v31 + 0x40) = v74;
        if (v50)
          (**(void **)(v50 + 0x18))(*(unsigned long *)(v31 + 0x38));
      }
      LOAcquire();
      v6 = *(char *)(v31 + 0x58);
      *(char *)(v31 + 0x58) = '\x01';
      LORelease();
      if (!v6) {
        v50 = *(long *)(v31 + 0x48);
        *(unsigned long *)(v31 + 0x48) = 0;
        *(char *)(v31 + 0x58) = v74;
        if (v50)
          (**(void **)(v50 + 8))(*(unsigned long *)(v31 + 0x50));
      }
      v31 = **(long **)*v67;
      **(long **)*v67 = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(&a1[0x29]);
      }
      v82 = v33;
      if (v68 & 1) goto label_106240e5c;
      if (!v55) {
        a1[0x29][0xb] = 0;
        goto label_106240a68;
      }
      v64 = *(unsigned long *)*v55;
      v73 = *(unsigned long *)&(*v55)[8];
      v86 = *(unsigned long **)v55[1];
      v85 = (unsigned char)v55[1][8];
      *(unsigned __int128 *)v23 = v55[2];
      v83 = *(long *)&v55[3][8];
      *(unsigned long *)v151 = *(unsigned long *)v55[3];
      v89 = *(unsigned long **)v55[4];
      v56 = *(char (**)[16])&v55[4][8];
      v84 = (unsigned char)v55[1][9];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,0x50,8);
      a1[0x29][0xb] = 0;
      v148 = *(unsigned long *)v151;
      a1[0x29][10] = 1;
      if (v64 == 0xfffffffffffffffe) goto label_106240a44;
    }
    else {
      *(int *)&a1[0x29][0xb] = (int)dat_106fed210;
      if (a1[0x29][8] & 1) { // branch-flip
label_106241548:
        *(unsigned int *)&v22 = 5;
label_106241554:
        v60 = v70;
        v33 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
        v45 = a1[0x29][0xe];
      }
      else {
        if (!(a1[0x29][9] & 1)) {
          *(unsigned int *)&v22 = 6;
          goto label_106241554;
        }
        if (*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0)) {
label_106241530:
          __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("recursive transactionSQLite version string is not valid UTF8 ?!openregex: thread ID allocation space exhaustedCannot write in read-only transactionStorage is closedsqlite_system_errno=unavailablesqlite_system_errno=unavailable (connection already closed by rusqlite)sqlite_system_errno=not_applicableedit_countedit_indexedit_rangeparent_positionreceiver_positionhistory_idrequested_versionsrequested_version_countreplay_base_versionFragmentLineageContextEventKindMaskFromUtf8ErrorbyteserrorSqliteSerializationDeserializationSchemaSchemaVersionMismatchfoundStorageClosedNodeNotFoundnode_typeidAnyhow",0x2b,0x10994e720);
          goto label_106241548;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v63 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8);
        if (!v63) {
label_106241518:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
label_106241524:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58);
          goto label_106241530;
        }
        *(unsigned long *)&v78[8] = 1;
        *(unsigned long *)v78 = 1;
        *v63 = *(unsigned __int128 *)v78;
        *(unsigned long *)v63[1] = 0;
        v63[2][8] = 0;
        *(unsigned long *)v63[3] = 0;
        v63[4][0] = 0;
        *(unsigned long *)&v63[4][8] = 0;
        v63[5][8] = 0;
        v63[6][0] = 0;
        v31 = *(long *)*v63;
        *(long *)*v63 = v31 + 1;
        if (v31 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x1062415b0))();
          return;
        }
        a1[0x29][0xb] = 1;
        *(unsigned long *)v26 = (unsigned long)v63;
        a1[0x29][0xe] = 0;
        v132 = *(char (**)[16])&a1[0x22][8];
        v133 = *(void **)a1[0x23];
        v134 = *(char (**)[16])&a1[0x23][8];
        v136 = (unsigned int)((unsigned long)*(unsigned long *)a1[0x24] >> 0x20);
        v135 = (unsigned int)*(unsigned long *)a1[0x24];
        v137 = *(char (**)[16])&a1[0x24][8];
        v138 = *(void **)a1[0x25];
        v139 = *(char **)&a1[0x25][8];
        *(unsigned __int128 *)v8 = *v56;
        *(unsigned __int128 *)v75 = *(char (*)[16])&a1[0x21][8];
        v128 = SUB167(*(unsigned __int128 *)v8,9);
        v127 = SUB161(*(unsigned __int128 *)v8,8);
        ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v8,4);
        *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v8,0);
        v131 = SUB167(*(unsigned __int128 *)v75,9);
        v130 = SUB161(*(unsigned __int128 *)v75,8);
        v129 = SUB168(*(unsigned __int128 *)v75,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v32 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8);
        if (!v32) goto label_106241524;
        v32[4] = (unsigned long)v132;
        v32[5] = (unsigned long)v133;
        v32[6] = (unsigned long)v134;
        v32[7] = CONCAT44(v136,v135);
        v32[8] = (unsigned long)v137;
        v32[9] = (unsigned long)v138;
        v32[10] = (unsigned long)v139;
        v13[8] = v130;
        *(unsigned long *)v13 = (unsigned long)v129;
        memcpy(&v13[9],&v131,7);
        *v32 = CONCAT44(((unsigned int *)&v22)[1],(unsigned int)v22);
        v32[1] = CONCAT71(v128,v127);
        *(char (*)[16])&v32[2] = *(unsigned __int128 *)v13;
        *(unsigned short *)&a1[0x29][0xc] = 0;
        v133 = *(void **)a1[0x27];
        v134 = *(char (**)[16])a1[0x26];
        v135 = *(unsigned int *)&a1[0x26][8];
        ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)v32 >> 0x20);
        *(unsigned int *)&v22 = SUB84(v32,0);
        v128 = 0x1099494;
        v127 = 8;
        *(unsigned __int128 *)v8 = a1[0x28];
        v131 = SUB167(*(unsigned __int128 *)v8,9);
        v130 = SUB161(*(unsigned __int128 *)v8,8);
        v129 = SUB168(*(unsigned __int128 *)v8,0);
        v132 = v63;
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkE4sendB11_(&v21,*(unsigned long *)&a1[0x27][8],&v22);
        v68 = v116;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEEB12_(&v21);
        if (v68 == 0xfffffffe) {
          a1[0x29][0xb] = 0;
          *(char (**)[16])a1[0x29] = v63;
          v6 = v63[6][0];
          goto label_106240894;
        }
label_106240e5c:
        *(unsigned int *)&v22 = 6;
        v33 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(&v22);
        if (a1[0x29][0xb] & 1) {
          v57 = *(unsigned long *)v26;
          *(char *)(*(unsigned long *)v26 + 0x60) = 1;
          LOAcquire();
          v6 = *(char *)(*(unsigned long *)v26 + 0x40);
          *(char *)(*(unsigned long *)v26 + 0x40) = '\x01';
          LORelease();
          if (!v6) {
            v31 = *(long *)(*(unsigned long *)v26 + 0x30);
            *(unsigned long *)(*(unsigned long *)v26 + 0x30) = 0;
            *(char *)(*(unsigned long *)v26 + 0x40) = v74;
            if (v31)
              (**(void **)(v31 + 0x18))(*(unsigned long *)(*(unsigned long *)v26 + 0x38));
          }
          LOAcquire();
          v6 = *(char *)(v57 + 0x58);
          *(char *)(v57 + 0x58) = '\x01';
          LORelease();
          if (!v6) {
            v31 = *(long *)(v57 + 0x48);
            *(unsigned long *)(v57 + 0x48) = 0;
            *(char *)(v57 + 0x58) = v74;
            if (v31)
              (**(void **)(v31 + 8))(*(unsigned long *)(v57 + 0x50));
          }
          v31 = *(long *)*(unsigned long *)v26;
          *(long *)*(unsigned long *)v26 = v31 + -1;
          LORelease();
          if (v31 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_5boxed3BoxDNtNtB1z_6marker4SendEL_ENtCs6SvTSpOxgPN_6anyhow5ErrorEEE9drop_slowCs3D23YHuNlAj_7deltadb(v26);
          }
        }
        a1[0x29][0xb] = 0;
        v45 = a1[0x29][0xe];
      }
      if (v45 & 1) {
        v31 = *(long *)&a1[0x21][8];
        if (v31) {
          v50 = 0;
          v48 = *(long *)a1[0x21];
          do {
            v47 = (long *)(v48 + v50 * 0x60);
            if (2 <= (unsigned long)v47[0xb])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[7],v47[0xb] << 5,8);
            v72 = v47[2];
            if (v72) {
              v58 = v47[1];
              do {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v58);
                v58 += 0x110;
                v72 -= 1;
              } while (v72);
            }
            if (*v47)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[1],*v47 * 0x110,8);
            v50 += 1;
          } while (v50 != v31);
        }
        v70 = v60;
        v89 = v71;
        if (*(long *)*v56)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[0x21],*(long *)*v56 * 0x60,8);
      }
      if ((a1[0x29][0xd] & 1) && (v31 = *(long *)a1[0x28], v31)) {
        v56 = *(char (**)[16])&a1[0x28][8];
        if (*(void **)*v56)
          (**(void **)*v56)(v31);
        if (*(long *)&(*v56)[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,*(long *)&(*v56)[8],*(unsigned long *)v56[1]);
      }
      if (a1[0x29][0xc] & 1) {
        v56 = (char (*)[16])&a1[0x27][8];
        v31 = *(long *)&a1[0x27][8];
        *(char *)(v31 + 0x88) = 1;
        LOAcquire();
        v6 = *(char *)(v31 + 0x68);
        *(char *)(v31 + 0x68) = '\x01';
        LORelease();
        if (!v6) {
          v50 = *(long *)(v31 + 0x58);
          *(unsigned long *)(v31 + 0x58) = 0;
          *(char *)(v31 + 0x68) = v74;
          if (v50)
            (**(void **)(v50 + 8))(*(unsigned long *)(v31 + 0x60));
        }
        LOAcquire();
        v6 = *(char *)(v31 + 0x80);
        *(char *)(v31 + 0x80) = '\x01';
        LORelease();
        if (!v6) {
          v50 = *(long *)(v31 + 0x70);
          *(unsigned long *)(v31 + 0x70) = 0;
          if (v50)
            (**(void **)(v50 + 0x18))(*(unsigned long *)(v31 + 0x78));
          *(char *)(v31 + 0x80) = v74;
        }
        v31 = **(long **)*v56;
        **(long **)*v56 = v31 + -1;
        LORelease();
        if (v31 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerNtNtCs3D23YHuNlAj_7deltadb7storage17QueuedStorageWorkEE9drop_slowB1y_(&a1[0x27][8]);
        }
      }
label_106240a68:
      v148 = *(unsigned long *)v151;
      a1[0x29][10] = 1;
      v64 = 0xffffffffffffffff;
      v73 = v33;
    }
    memcpy(&v30,&v23,0x10);
    v157 = v148;
    memcpy(&v24,&v23,0x10);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBK_20TransactionalStorage13enqueue_writeTTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtBM_6client9timelines15HistoryTimelineEbEIB20_NtNtBM_7history9HistoryIdEIB20_NtBK_32HistoryCheckpointBoundaryInstallEENCINvMsY_B2A_NtB2A_6Client5writeB1X_NCNCNvB4A_31fetch_and_insert_history_deltas0s0_0E0E0EBM_(&a1[0x20][8]);
    if (v64 != 0xffffffffffffffff) { // branch-flip
      __RINvMs1_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySharingState11mark_sharedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtB8_7history9HistoryIdEEB8_(*(long *)a1[0x16] + 0x10,v30);
      if (v56) {
        v57 = v39;
        v32 = v89;
label_106240ae4:
        v45 = *(unsigned char *)&v32[1];
        if (v45 != 2) {
          v65 = *v32;
          v33 = v32[5];
          v62 = v32[6];
          v108 = SUB167(*(char (*)[16])((long)v32 + 9),8);
          v21 = SUB168(*(char (*)[16])((long)v32 + 9),0);
          v31 = v32[4];
          v110 = (undefined7)((unsigned long)v32[3] >> 8);
          v109 = (char)v32[3];
          v50 = *(long *)&a1[0x16][8];
          if (*(char *)(v50 + 0x10)) { // branch-flip
            __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v50 + 0x10,v57,0xffffffff);
            v48 = *(long *)(v50 + 0x30);
            v57 = v40;
          }
          else {
            *(char *)(v50 + 0x10) = '\x01';
            v48 = *(long *)(v50 + 0x30);
          }
          if (v48) {
            v48 = 0;
            v52 = (v33 ^ ((unsigned long)(v31 * 0x517cc1b727220a95) >> 0x3b | v31 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v72 = *(long *)(v50 + 0x18);
            v4 = *(unsigned long *)(v50 + 0x20);
            v53 = v52 >> 0x39;
            v52 &= v4;
            *(unsigned long *)v80 = *(unsigned long *)(v72 + v52);
            *(unsigned long *)&v80[8] = 0;
            v2 = CONCAT17(-((unsigned char)(*(unsigned long *)v80 >> 0x38) == v53),CONCAT16(-((unsigned char)(*(unsigned long *)v80 >> 0x30) == v53),CONCAT15(-((unsigned char)(*(unsigned long *)v80 >> 0x28) == v53),CONCAT14(-((unsigned char)(*(unsigned long *)v80 >> 0x20) == v53),CONCAT13(-((unsigned char)(*(unsigned long *)v80 >> 0x18) == v53),CONCAT12(-((unsigned char)(*(unsigned long *)v80 >> 0x10) == v53),CONCAT11(-((unsigned char)(*(unsigned long *)v80 >> 8) == v53),-((unsigned char)*(unsigned long *)v80 == v53)))))))) & 0x8080808080808080;
label_106240b6c:
            if (!v2) {
              if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v80,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v80,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v80,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v80,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v80,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v80,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v80,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v80,0) == '\xff')))))))),1) & 1)) {
                v48 += 8;
                v52 = v52 + v48 & v4;
                *(unsigned long *)v80 = *(unsigned long *)(v72 + v52);
                *(unsigned long *)&v80[8] = 0;
                v2 = CONCAT17(-((unsigned char)(*(unsigned long *)v80 >> 0x38) == v53),CONCAT16(-((unsigned char)(*(unsigned long *)v80 >> 0x30) == v53),CONCAT15(-((unsigned char)(*(unsigned long *)v80 >> 0x28) == v53),CONCAT14(-((unsigned char)(*(unsigned long *)v80 >> 0x20) == v53),CONCAT13(-((unsigned char)(*(unsigned long *)v80 >> 0x18) == v53),CONCAT12(-((unsigned char)(*(unsigned long *)v80 >> 0x10) == v53),CONCAT11(-((unsigned char)(*(unsigned long *)v80 >> 8) == v53),-((unsigned char)*(unsigned long *)v80 == v53)))))))) & 0x8080808080808080;
                goto label_106240b6c;
              }
              goto label_106240c30;
            }
            v51 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
            v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
            v58 = v72 + (v52 + ((unsigned long)LZCOUNT(v51 >> 0x20 | v51 << 0x20) >> 3) & v4) * -0x18;
            if (v33 != *(unsigned long *)(v58 + -0x10) || v31 != *(long *)(v58 + -0x18)) {
              v2 = v2 - 1 & v2;
              goto label_106240b6c;
            }
            v47 = *(long **)(v58 + -8);
            if (v47 != (long *)0xffffffffffffffff) {
              v31 = *v47;
              goto label_106240bf0;
            }
          }
label_106240c30:
          v47 = NULL;
          goto label_106240c34;
        }
        goto label_106240cb4;
      }
label_106240cb4:
      if (v83)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v83 * 0x38,8);
      v31 = **(long **)a1[0x16];
      **(long **)a1[0x16] = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySharingStateE9drop_slowBK_(&a1[0x16]);
      }
      v31 = **(long **)&a1[0x16][8];
      **(long **)&a1[0x16][8] = v31 + -1;
      LORelease();
      v70 = v85 & 0xffffffff;
      v90 = (unsigned long *)(v84 & 0xffffffff);
      v71 = v86;
      if (v31 == 1) goto label_106240d74;
      a1[0x2a][0] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
    }
    else {
      v31 = **(long **)a1[0x16];
      **(long **)a1[0x16] = v31 + -1;
      LORelease();
      if (v31 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySharingStateE9drop_slowBK_(&a1[0x16]);
      }
      v31 = **(long **)&a1[0x16][8];
      **(long **)&a1[0x16][8] = v31 + -1;
      LORelease();
      if (v31 != 1) goto label_1062413cc;
label_106240d74:
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdINtB5_4WeakNtNtB37_6client19HistorySyncChannelsEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB37_(&a1[0x16][8]);
      a1[0x2a][0] = 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
    }
    if (v64 == 0xffffffffffffffff) goto label_1062413dc;
    v109 = (char)(v73 >> 0x38);
    v108 = (undefined7)v73;
    v111 = (char)((unsigned long)v71 >> 0x38);
    v110 = SUB87(v71,0);
    *(unsigned __int128 *)v20 = a1[7];
    v21 = v64;
    __RNvMs_NtNtCs3D23YHuNlAj_7deltadb6client9timelinesNtB4_19TimelineSubscribers24notify_timelines_created(*(long *)(**(long **)&a1[6][8] + 0x560) + 0x10,v20,&v21);
    if (v70 & 1) {
      v31 = *(long *)(**(long **)&a1[6][8] + 0x560);
      *(unsigned __int128 *)v91 = a1[7];
      *(unsigned __int128 *)v20 = a1[8];
      *(unsigned __int128 *)v10 = a1[9];
      v1 = (char *)(v31 + 0x30);
      if (*v1) { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v31 + 0x30,v44,0xffffffff);
        __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIdEE6retainNCNvMs_B1D_NtB1D_19TimelineSubscribers19notify_head_changed0EB1H_(v31 + 0x38,v20);
        if (*v1 != '\x01') { // branch-flip
label_106241594:
          __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v31 + 0x30,0);
        }
        else {
          *v1 = v74;
        }
      }
      else {
        *v1 = '\x01';
        __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderNtNtNtCs3D23YHuNlAj_7deltadb6client9timelines17HistoryTimelineIdEE6retainNCNvMs_B1D_NtB1D_19TimelineSubscribers19notify_head_changed0EB1H_(v31 + 0x38,v20);
        if (*v1 != '\x01') goto label_106241594;
        *v1 = v74;
      }
    }
    if ((unsigned long)v90 & 1) {
      *(unsigned __int128 *)v23 = a1[7];
      *(unsigned __int128 *)v75 = a1[8];
      *(unsigned __int128 *)v8 = a1[9];
      v128 = SUB167(*(unsigned __int128 *)v75,9);
      v127 = SUB161(*(unsigned __int128 *)v75,8);
      ((unsigned int *)&v22)[1] = SUB164(*(unsigned __int128 *)v75,4);
      *(unsigned int *)&v22 = SUB164(*(unsigned __int128 *)v75,0);
      v131 = SUB167(*(unsigned __int128 *)v8,9);
      v130 = SUB161(*(unsigned __int128 *)v8,8);
      v129 = SUB168(*(unsigned __int128 *)v8,0);
      *(unsigned long *)&v16[8] = 0;
      *(unsigned long *)v16 = *(unsigned long *)&v20[8];
      *(unsigned __int128 *)v20 = *(unsigned __int128 *)v16 << 0x40;
      v19._2_6_ = (undefined6)((unsigned long)v19 >> 0x10);
      v19 = CONCAT62(SUB86(v19,2),0x100);
      __RNvNtCs3D23YHuNlAj_7deltadb6client27enqueue_snapshot_cache_plan(*(unsigned long *)&a1[6][8],v23,&v22,v20);
    }
    a1[0x15][9] = a1[0x15][9] | (unsigned char)v70;
  }
  v81 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&a1[0xd]);
  memcpy(&v23,&v81,0xc);
  v63 = (char (*)[16])0x3;
  if (!SUB128(v81,0))
    v63 = (char (*)[16])0x4;
  if (v63 <= dat_109a3e0f8) {
    v129 = &a1[10];
    ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)&a1[7] >> 0x20);
    *(unsigned int *)&v22 = SUB84(&a1[7],0);
    v128 = 0x1062b7a;
    v127 = 0x6c;
    v132 = (char (*)[16])&a1[0x11][8];
    v134 = &a1[0xe];
    v131 = 0x1062ff8;
    v130 = 0x4c;
    v137 = &a1[0x15];
    v141 = &a1[0x15][9];
    v133 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v136 = 1;
    v135 = 0x6d3c274;
    v138 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v139 = v23;
    v140 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
    v142 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
    v21 = 0;
    v19 = 0x109217c4b;
    v93 = 0xf;
    v96 = (unsigned int *)&v22;
    v95 = 0x10943bf94;
    *(unsigned __int128 *)v20 = ZEXT816(0x109217c4b) << 0x40;
    *(unsigned long *)&v10[8] = dat_106fe7068;
    *(unsigned long *)v10 = dat_106fe7060;
    *(unsigned long *)&v91[8] = 0x1c;
    *(unsigned long *)v91 = (unsigned long)"crates/deltadb/src/client.rs";
    v94 = dat_1092199a8;
    v97 = &v21;
    v98 = 0x10994cbb0;
    v92 = v63;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v29,v20);
  }
  v46 = a1[0x15][9];
  v57 = *(unsigned long *)a1[0x14];
  v32 = *(unsigned long **)&a1[0x14][8];
  if ((void *)*v32)
    (*(void *)*v32)(v57);
  if (v32[1])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v32[1],v32[2]);
  v31 = *(long *)a1[0x12];
  if (v31)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[0x12][8],v31 << 5,8);
  if (a1[0x15][10] & 1) {
    v31 = *(long *)a1[0x11];
    if (v31) {
      v50 = 0;
      v48 = *(long *)&a1[0x10][8];
      do {
        v47 = (long *)(v48 + v50 * 0x60);
        if (2 <= (unsigned long)v47[0xb])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[7],v47[0xb] << 5,8);
        v72 = v47[2];
        if (v72) {
          v58 = v47[1];
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v58);
            v58 += 0x110;
            v72 -= 1;
          } while (v72);
        }
        if (*v47)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[1],*v47 * 0x110,8);
        v50 += 1;
      } while (v50 != v31);
    }
    if (*(long *)a1[0x10])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[0x10][8],*(long *)a1[0x10] * 0x60,8);
  }
  v54 = 0;
  *(unsigned short *)&a1[0x15][10] = 0;
  goto label_1062414f4;
  while( true ) {
    if (v31 < 0) goto label_10624139c;
    v48 = v31 + 1;
    v3 = *v47 == v31;
    v31 = *v47;
    if (v3) break;
label_10623ff84:
    if (!v31) goto label_10623ffc4;
  }
  *v47 = v48;
label_10623ffc8:
  v1 = (char *)(v50 + 0x10);
  if (*v1 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0,v2);
    v57 = v38;
  }
  else {
    *v1 = v74;
  }
  if (v47) {
    *(unsigned long *)v23 = (unsigned long)v47;
    ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)v62 >> 0x20);
    *(unsigned int *)&v22 = (unsigned int)v62;
    v129 = (char (*)[16])CONCAT71(v108,(char)(v21 >> 0x38));
    v128 = (undefined7)v21;
    v127 = v45;
    v130 = v109;
    v131 = v110;
    __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels34notify_waiters_settled_by_boundary(&v47[2],&v22,v2);
    v31 = *(long *)*(unsigned long *)v23;
    *(long *)*(unsigned long *)v23 = v31 + -1;
    LORelease();
    v57 = v36;
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(v23);
      v57 = v37;
    }
  }
  v32 = &v32[7];
  if (v32 == &v90[(long)v55 * 7]) goto label_106240048;
  goto label_10623fe78;
  while( true ) {
    if (v31 < 0) goto label_10624139c;
    v48 = v31 + 1;
    v3 = *v47 == v31;
    v31 = *v47;
    if (v3) break;
label_106240bf0:
    if (!v31) goto label_106240c30;
  }
  *v47 = v48;
label_106240c34:
  v1 = (char *)(v50 + 0x10);
  if (*v1 != '\x01') { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0,v62);
    v57 = v43;
  }
  else {
    *v1 = v74;
  }
  if (v47) {
    *(unsigned long *)v23 = (unsigned long)v47;
    ((unsigned int *)&v22)[1] = (unsigned int)((unsigned long)v65 >> 0x20);
    *(unsigned int *)&v22 = (unsigned int)v65;
    v129 = (char (*)[16])CONCAT71(v108,(char)(v21 >> 0x38));
    v128 = (undefined7)v21;
    v127 = v45;
    v130 = v109;
    v131 = v110;
    __RNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB6_19HistorySyncChannels34notify_waiters_settled_by_boundary(&v47[2],&v22,v62);
    v31 = *(long *)*(unsigned long *)v23;
    *(long *)*(unsigned long *)v23 = v31 + -1;
    LORelease();
    v57 = v41;
    if (v31 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(v23);
      v57 = v42;
    }
  }
  v32 = &v32[7];
  if (v32 == &v89[(long)v56 * 7]) goto label_106240cb4;
  goto label_106240ae4;
label_10624139c:
  v73 = 1;
  ((unsigned int *)&v22)[1] = 1;
  *(unsigned int *)&v22 = 0x99426f0;
  v128 = 0x1062ff8;
  v127 = 0x4c;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109437e81,&v22,0x109942768);
label_1062413cc:
  a1[0x2a][0] = 1;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtBK_6Client5writeTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtBK_9timelines15HistoryTimelineEbENCNCNvBG_31fetch_and_insert_history_deltas0s0_0Es_0EBM_(&a1[0x16]);
label_1062413dc:
  v54 = 1;
  v57 = *(unsigned long *)a1[0x14];
  v47 = *(long **)&a1[0x14][8];
  v49 = (void *)*v47;
label_10624136c:
  if (v49)
    (*v49)(v57);
  if (((long *)v47)[1])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,((long *)v47)[1],((long *)v47)[2]);
label_106241408:
  if (*(long *)a1[0x12])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[0x12][8],*(long *)a1[0x12] << 5,8);
  if (a1[0x15][10] & 1) {
    v31 = *(long *)a1[0x11];
    if (v31) {
      v50 = 0;
      v48 = *(long *)&a1[0x10][8];
      do {
        v47 = (long *)(v48 + v50 * 0x60);
        if (2 <= (unsigned long)v47[0xb])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[7],v47[0xb] << 5,8);
        v72 = v47[2];
        if (v72) {
          v58 = v47[1];
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v58);
            v58 += 0x110;
            v72 -= 1;
          } while (v72);
        }
        if (*v47)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[1],*v47 * 0x110,8);
        v50 += 1;
      } while (v50 != v31);
    }
    if (*(long *)a1[0x10])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[0x10][8],*(long *)a1[0x10] * 0x60,8);
  }
  a1[0x15][10] = 0;
  v59 = 2;
  v46 = 2;
  v45 = a1[0x15][0xb];
label_10623f2ac:
  if (v45 & 1) {
    v46 = v59;
    if (*(long *)a1[0xb])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[0xb][8],*(long *)a1[0xb] << 5,8);
  }
  a1[0x15][0xb] = 0;
label_1062414f4:
  *a0 = v54;
  a0[1] = v46;
  v46 = 1;
  *(unsigned long *)&a0[8] = v73;
label_10624055c:
  a1[0x15][8] = v46;
  return;
}
