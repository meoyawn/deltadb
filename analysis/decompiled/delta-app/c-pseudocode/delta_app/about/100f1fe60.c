// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::about::open_about_window
// Address: 0x100f1fe60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app5about17open_about_window(void *a0) // return-dupe x4
{
  void *v1; // x9
  void *v2; // x12
  unsigned int *v3; // x8
  unsigned char v4; // w8
  unsigned long v5; // tmp
  char v6 [8]; // q0 | stack - 0x25ac | stack - 0x25b0 | stack - 0x6d20 | w8
  char v7 [16]; // q0 | stack - 0x2588 | stack - 0x258c | stack - 0x2590
  char v8 [16]; // q0 | stack - 0x2570 | stack - 0xf4 | stack - 0xf8
  char v9 [16]; // stack - 0x6d1c | x1:x0
  char (*v10)[16]; // tmp
  unsigned int v11; // stack - 0x17c | stack - 0x180 | stack - 0x25ac | stack - 0x25b0 | w1 | w20 | w21 | w8
  unsigned long v12; // stack - 0x4868 | stack - 0x4870 | stack - 0x6b08 | x0 | x22
  void v13; // stack - 0x6b10
  unsigned long v14 [2]; // stack - 0x6c08
  char v15 [24]; // stack - 0x6bc8
  char v16 [20]; // stack - 0x6b34
  char v17 [32]; // stack - 0x310
  char v18 [16]; // q1 | stack - 0x1a0 | stack - 0x2590
  char v19 [8]; // d8 | stack - 0x1c0 | stack - 0x2590
  unsigned int v20; // stack - 0x180 | stack - 0x25b0 | w1 | w22 | w8
  unsigned long v21; // stack - 0x160
  unsigned long *v22; // d0 | stack - 0x2f0 | x8
  unsigned long v23; // d0 | stack - 0x128
  unsigned long v24; // stack - 0x150
  unsigned long v25; // d0 | stack - 0x110
  void *v26; // stack - 0x1c8 | x0 | x19
  unsigned int v27; // stack - 0xf8
  unsigned long v28; // d0 | stack - 0xd8
  unsigned long v29; // d0 | stack - 0xb8
  unsigned long *v30; // stack - 0x78 | stack - 0x88 | x22
  unsigned int v31; // stack - 0x25d0 | w1
  char (*v32)[16]; // q0 | q1 | stack - 0x25a8 | x0 | x20 | x22 | x8 | x9
  long *v33 [2]; // stack - 0x6cb0 | x8
  bool v34; // tmpzr | w23 | zr
  unsigned long v35; // x0 | x20
  void *v36; // x0 | x20
  unsigned long *v37; // stack - 0x2540 | x0 | x8 | x9
  unsigned long v38; // x0 | x12
  long v39; // stack - 0x1b8 | tmp_ldxn | x1 | x22 | x27 | x8
  char (*v40)[16]; // stack - 0x2598 | stack - 0x25a8 | x0 | x20 | x8
  void *v41; // x12 | x9
  unsigned long v42; // x9
  long v43; // tmp_ldxn | x10 | x8
  unsigned long v44; // x11
  long v45; // x13
  unsigned int v46; // stack - 0x17c | stack - 0x25ac | w10 | w20 | w23
  char (*v47)[16]; // stack - 0x6d18 | x0 | x20 | x8
  unsigned int v48; // stack - 0x25b0 | w21
  unsigned long *v49; // x21
  unsigned long *v50; // x0 | x22
  unsigned long *v51; // stack - 0x78 | stack - 0x88 | x0 | x22
  void *v52; // x23
  char v53 [16]; // d1 | q0 | q1 | q3 | ram 0x10780c310 | stack - 0x2598 | stack - 0x25a8 | stack - 0x6d30 | x1:x0
  char (*v54)[16]; // stack - 0x6d18 | x0
  long v55; // d1 | stack - 0x25a0 | stack - 0x6d10
  char (*v56)[16]; // q1 | stack - 0x2598 | stack - 0x6d08
  unsigned long v57; // stack - 0x6cf8
  unsigned long v58; // stack - 0x6ce8
  unsigned long v59; // q0 | stack - 0x6ce0
  unsigned long v60; // stack - 0x6cd8 | x11
  unsigned long v61; // stack - 0x6cd0
  unsigned long v62; // q0 | stack - 0x6cc8
  unsigned long v63; // stack - 0x6cc0 | x11
  unsigned char v64; // stack - 0x6cb8 | w8
  int v65; // stack - 0x6ca0 | w8
  char v66; // stack - 0x6c94
  unsigned long v67; // stack - 0x6c90
  unsigned int v68; // stack - 0x6c88
  char v69; // stack - 0x6c3a
  unsigned long v70; // stack - 0x6c38
  unsigned int v71; // stack - 0x6c30
  unsigned int v72; // stack - 0x6c2c
  unsigned int v73; // stack - 0x6c28 | w8
  unsigned int v74; // stack - 0x6c24
  unsigned long v75; // d0 | ram 0x107811c20 | stack - 0x6c10
  unsigned long v76; // stack - 0x6bf8
  unsigned long v77; // q0 | stack - 0x6bf0 | stack - 0x6ce0
  unsigned long v78; // stack - 0x6be8 | stack - 0x6cd8 | x11
  unsigned long v79; // stack - 0x6be0
  unsigned long v80; // q0 | stack - 0x6bd8 | stack - 0x6cc8
  unsigned long v81; // stack - 0x6bd0 | stack - 0x6cc0 | x11
  unsigned int v82; // stack - 0x6bb0
  unsigned long v83; // d0 | stack - 0x6bac
  char v84; // stack - 0x6ba4
  unsigned long v85; // stack - 0x6ba0
  unsigned int v86; // stack - 0x6b98
  char v87; // stack - 0x6b4a
  unsigned long v88; // stack - 0x6b48
  long v89; // stack - 0x6b40 | x8
  unsigned int v90; // stack - 0x6b38 | stack - 0x6c28 | w8
  unsigned long v91; // d0 | ram 0x107811df0 | stack - 0x6b20
  char *v92; // stack - 0x6b18 | x8
  undefined7 v93; // stack - 0x6b0f
  unsigned long v94; // stack - 0x6b08 | x22
  unsigned long v95; // stack - 0x6070
  unsigned long v96; // stack - 0x4868 | stack - 0x4870 | x0
  char v97 [16]; // q0 | stack - 0x25b0 | stack - 0x2e50
  char v98 [16]; // q1 | stack - 0x25a0 | stack - 0x2e40
  unsigned long v99; // stack - 0x2590 | stack - 0x2e30 | x8
  char v100 [16]; // stack - 0x2d30
  char (*v101)[16]; // q0 | stack - 0x2d28
  char v102 [16]; // d1 | q1 | stack - 0x25c0 | stack - 0x2d20
  void *v103; // d0 | stack - 0x2590 | stack - 0x2d10
  long v104; // q0 | stack - 0x2d08
  unsigned long v105; // stack - 0x2580 | stack - 0x2d00 | x8
  unsigned int v106; // stack - 0x25cc | w2
  char v107 [16]; // q1 | stack - 0x25c0
  long v108; // d1 | d2 | stack - 0x170 | stack - 0x25a0 | stack - 0x2d20 | x8
  char (*v109)[16]; // d0 | q1 | q2 | stack - 0x168 | stack - 0x2598 | stack - 0x25a8
  unsigned int v110; // stack - 0x2590
  unsigned int v111; // stack - 0x258c
  long v112; // q0 | stack - 0x1b8 | stack - 0x2588 | stack - 0x2d08 | x27
  char v113 [16]; // q0 | q1 | q2 | stack - 0x190 | stack - 0x1b0 | stack - 0x2580 | stack - 0x2d00 | x8
  char v114 [16]; // q1 | stack - 0x2560 | stack - 0xe8
  char v115; // stack - 0x2550
  unsigned long *v116; // stack - 0x2540 | x0
  unsigned long v117; // d0 | stack - 0x128 | stack - 0x2538
  unsigned long v118; // q0 | stack - 0x120 | stack - 0x2530
  unsigned long v119; // stack - 0x118 | stack - 0x2528 | x8
  unsigned long v120; // d0 | stack - 0x110 | stack - 0x2520
  unsigned long v121; // q0 | stack - 0x108 | stack - 0x2518
  unsigned long v122; // stack - 0x100 | stack - 0x2510 | x8
  unsigned long v123; // d0 | stack - 0x2508 | stack - 0xd8
  unsigned long v124; // q0 | stack - 0x2500 | stack - 0xd0
  unsigned long v125; // d1 | stack - 0x24f8 | stack - 0xc8
  unsigned long v126; // q1 | stack - 0x24f0 | stack - 0xc0
  unsigned long v127; // d0 | stack - 0x24e8 | stack - 0xb8
  unsigned long v128; // q0 | stack - 0x24e0 | stack - 0xb0
  unsigned long v129; // d1 | stack - 0x24d8 | stack - 0xa8
  unsigned long v130; // q1 | stack - 0x24d0 | stack - 0xa0
  unsigned long v131; // d0 | stack - 0x24c8 | stack - 0x98
  unsigned long v132; // q0 | stack - 0x24c0 | stack - 0x90
  unsigned long *v133; // d0 | stack - 0x24b8 | stack - 0x2f0
  void *v134; // q0 | stack - 0x24b0 | stack - 0x2e8
  unsigned long v135; // d1 | stack - 0x24a8 | stack - 0x2e0
  unsigned long v136; // q1 | stack - 0x24a0 | stack - 0x2d8
  char v137 [16]; // q2 | stack - 0x2498 | stack - 0x2d0
  void *v138; // q0 | stack - 0x2e8 | x9
  unsigned long v139; // d1 | stack - 0x2e0
  unsigned long v140; // q1 | stack - 0x2d8
  char v141 [16]; // q2 | stack - 0x2d0
  long v142; // stack - 0x1b8 | x0 | x27
  char v143 [16]; // q0 | stack - 0x1b0
  char v144 [16]; // q2 | stack - 0x190
  unsigned int v145; // stack - 0x17c | stack - 0x25ac | w23
  char (*v146)[16]; // q0 | stack - 0x178
  long v147; // d1 | stack - 0x170
  char (*v148)[16]; // q1 | stack - 0x168
  unsigned long v149; // stack - 0x158
  unsigned long v150; // stack - 0x148
  unsigned long v151; // stack - 0x140
  unsigned long v152; // stack - 0x138
  char v153; // stack - 0x130
  unsigned long v154; // q0 | stack - 0x120
  unsigned long v155; // stack - 0x118 | x8
  unsigned long v156; // q0 | stack - 0x108
  unsigned long v157; // stack - 0x100 | x8
  char v158 [12]; // stack - 0xf4
  char v159 [16]; // q1 | stack - 0xe8
  unsigned long v160; // q0 | stack - 0xd0
  unsigned long v161; // d1 | stack - 0xc8
  unsigned long v162; // q1 | stack - 0xc0
  unsigned long v163; // q0 | stack - 0xb0
  unsigned long v164; // d1 | stack - 0xa8
  unsigned long v165; // q1 | stack - 0xa0
  unsigned long v166; // d0 | stack - 0x98
  unsigned long v167; // q0 | stack - 0x90
  void *v168; // stack - 0x80 | x0
  unsigned long *v169; // stack - 0x78 | stack - 0x88 | x22
  
  v95 = 0;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&v11);
  v47 = (char (*)[16])v32;
  v49 = (unsigned long *)CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11);
  if (v108) {
    v41 = (void *)&(*(char (*)[16])v32)[4];
    do {
      if ((*(long *)&v41[0x1c] == -0x6a66f02c68f593ee && *(long *)&v41[0x14] == 0x47f26d6570d5cd87) && *(int *)&v41[-4]) {
        v13 = 1;
        v12 = 0;
        v32 = (char (*)[16])&v13;
        ((unsigned int *)&v11)[1] = (unsigned int)((unsigned long)&v12 >> 0x20);
        *(unsigned int *)&v11 = (unsigned int)&v12;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a0,*(int *)&v41[-4],*(unsigned int *)v41,&v11,0x109556530);
        if (!(v12 & 1)) goto label_100f20be4;
        if (!v96) goto label_100f2007c;
        goto label_100f20034;
      }
      v1 = &v41[0x28];
      v2 = &v41[0x24];
      v41 = v1;
    } while (v2 != (void *)((long)v32 + v108 * 0x28));
  }
  if (v49)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,(long)v49 * 0x28,8);
  if (((long *)a0)[0x81]) {
    v39 = 0;
    v42 = ((unsigned long *)a0)[0x7f];
    v43 = ((long *)a0)[0x7e];
    v50 = (unsigned long *)0xb0f2e2badf1919e0;
    v44 = v42 & 0x1aab9608dd3a69d;
    *(unsigned long *)v53 = *(unsigned long *)(v43 + v44);
    *(unsigned long *)&v53[8] = 0;
    v38 = CONCAT17(-((char)(*(unsigned long *)v53 >> 0x38) == '\0'),CONCAT16(-((char)(*(unsigned long *)v53 >> 0x30) == '\0'),CONCAT15(-((char)(*(unsigned long *)v53 >> 0x28) == '\0'),CONCAT14(-((char)(*(unsigned long *)v53 >> 0x20) == '\0'),CONCAT13(-((char)(*(unsigned long *)v53 >> 0x18) == '\0'),CONCAT12(-((char)(*(unsigned long *)v53 >> 0x10) == '\0'),CONCAT11(-((char)(*(unsigned long *)v53 >> 8) == '\0'),-((char)*(unsigned long *)v53 == '\0')))))))) & 0x8080808080808080;
label_100f1ff78:
    if (v38) {
      v5 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
      v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
      v45 = v43 + (v44 + ((unsigned long)LZCOUNT(v5 >> 0x20 | v5 << 0x20) >> 3) & v42) * -0x20;
      if (*(long *)(v45 + -0x18) == 0x1aab9608dd3a69d && *(long *)(v45 + -0x20) == -0x4f0d1d4520e6e620) {
        v35 = *(unsigned long *)(v45 + -0x10);
        (**(void **)(*(long *)(v45 + -8) + 0x18))(&v11,v35);
        if ((char (*)[16])v32 != (char (*)[16])0x1aab9608dd3a69d || CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11) != -0x4f0d1d4520e6e620) goto label_100f20c18;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v11,v35);
        *(unsigned int *)&v6[4] = ((unsigned int *)&v11)[1];
        *(unsigned int *)v6 = (unsigned int)v11;
        v54 = (char (*)[16])v32;
        v55 = v108;
        v56 = v109;
        goto label_100f200d8;
      }
      v38 = v38 - 1 & v38;
      goto label_100f1ff78;
    }
    if (!(NEON_umaxv(CONCAT17(-(SUB161(*(unsigned __int128 *)v53,7) == '\xff'),CONCAT16(-(SUB161(*(unsigned __int128 *)v53,6) == '\xff'),CONCAT15(-(SUB161(*(unsigned __int128 *)v53,5) == '\xff'),CONCAT14(-(SUB161(*(unsigned __int128 *)v53,4) == '\xff'),CONCAT13(-(SUB161(*(unsigned __int128 *)v53,3) == '\xff'),CONCAT12(-(SUB161(*(unsigned __int128 *)v53,2) == '\xff'),CONCAT11(-(SUB161(*(unsigned __int128 *)v53,1) == '\xff'),-(SUB161(*(unsigned __int128 *)v53,0) == '\xff')))))))),1) & 1)) {
      v39 += 8;
      v44 = v44 + v39 & v42;
      *(unsigned long *)v53 = *(unsigned long *)(v43 + v44);
      *(unsigned long *)&v53[8] = 0;
      v38 = CONCAT17(-((char)(*(unsigned long *)v53 >> 0x38) == '\0'),CONCAT16(-((char)(*(unsigned long *)v53 >> 0x30) == '\0'),CONCAT15(-((char)(*(unsigned long *)v53 >> 0x28) == '\0'),CONCAT14(-((char)(*(unsigned long *)v53 >> 0x20) == '\0'),CONCAT13(-((char)(*(unsigned long *)v53 >> 0x18) == '\0'),CONCAT12(-((char)(*(unsigned long *)v53 >> 0x10) == '\0'),CONCAT11(-((char)(*(unsigned long *)v53 >> 8) == '\0'),-((char)*(unsigned long *)v53 == '\0')))))))) & 0x8080808080808080;
      goto label_100f1ff78;
    }
  }
  *(unsigned int *)&v9[0xc] = 0;
  memcpy(&v9,&v6[4],0xc);
  *(unsigned __int128 *)v6 = *(unsigned __int128 *)v9 << 0x20;
label_100f200d8:
  v49 = v14;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v15,(char *)0x107bb843f,0xb);
  __RNvMst_NtCsknDSj2gI8Pz_4gpui8platformNtB5_12WindowBounds8centered(v16,a0);
  v64 = 0xff;
  v65 = 0;
  v66 = 0;
  v69 = 2;
  v67 = 0;
  v68 = 0x1fc9f08;
  v57 = 0;
  v58 = 0xffffffffffffffff;
  v74 = 0xffffffff;
  v71 = 0;
  v75 = dat_107811c20;
  v70 = 0;
  v61 = 0xffffffffffffffff;
  v90 = v73;
  v89 = (unsigned long)v72 << 0x20;
  v81 = v63;
  v76 = 0xffffffffffffffff;
  v77 = v59;
  v79 = 0xffffffffffffffff;
  v80 = v62;
  v78 = v60;
  v14[0] = 0;
  v82 = 1;
  v83 = NEON_fmov(0x41100000,4);
  v84 = 1;
  v85 = 0;
  v86 = 0x1fc9f08;
  v87 = 2;
  v88 = 0;
  v91 = dat_107811df0;
  v92 = v6;
  ((long *)a0)[0xad] = ((long *)a0)[0xad] + 1;
  v47 = ((char (**)[16])a0)[0x11];
  v40 = (char (*)[16])(unsigned long)((unsigned int *)a0)[0x24];
  if (v47 <= v40) {
    if (v47 <= (char (*)[16])0xfffffffe) {
      if (v47 == ((char (**)[16])a0)[0xf])
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_((long)a0 + 0x78);
      v37 = (unsigned long *)(((long *)a0)[0x10] + (long)v47 * 0x10);
      *v37 = 0;
      v49 = (unsigned long *)0x1;
      *(unsigned int *)&v37[1] = 1;
      ((char **)a0)[0x11] = &(*v47)[1];
      ((int *)a0)[0x24] = (int)v47 + 1;
      goto label_100f20254;
    }
label_100f20bcc:
    __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_("SlotMap is full",0xf,s_109554720);
label_100f20be4:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v11);
    v96 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,&v11);
label_100f20034:
    ((unsigned int *)&v11)[1] = (unsigned int)((unsigned long)&v12 >> 0x20);
    *(unsigned int *)&v11 = (unsigned int)&v12;
    v32 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v12 = v96;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568f20,0x107767f3a,&v11,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v12);
label_100f2007c:
    if (!v49)
      return;
    v39 = (long)v49 * 0x28;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v39,8); // return-dupe
    return;
  }
  v37 = (unsigned long *)(((long *)a0)[0x10] + (long)v40 * 0x10);
  v46 = *(unsigned int *)&v37[1];
  v49 = (unsigned long *)(unsigned long)(v46 | 1);
  ((unsigned int *)a0)[0x24] = *(unsigned int *)v37;
  *v37 = 0;
  *(unsigned int *)&v37[1] = v46 | 1;
  v47 = v40;
label_100f20254:
  memcpy(&v53,&dat_10780c310,0x10);
  ((int *)a0)[0x25] = ((int *)a0)[0x25] + 1;
  v48 = (unsigned int)v49;
  v46 = (unsigned int)v47;
  v32 = (void *)0x107812bd2;
  v108 = 0x1d;
  v111 = SUB164(dat_10780c310,0xc);
  v110 = SUB164(dat_10780c310,8);
  v109 = SUB168(dat_10780c310,0);
  v40 = v109;
  *(unsigned int *)&v11 = v48;
  ((unsigned int *)&v11)[1] = v46;
  __RNvMst_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window3new(&v13,&v11,v14,a0);
  if (CONCAT71(v93,v13) == 2) {
    if (((((unsigned long)v47 & 0xffffffff) < ((unsigned long *)a0)[0x11]) && (((long *)a0)[0x10])) && (v37 = (unsigned long *)(((long *)a0)[0x10] + ((unsigned long)v47 & 0xffffffff) * 0x10), *(unsigned int *)&v37[1] == v48)) {
      v35 = *v37;
      *(unsigned int *)v37 = ((unsigned int *)a0)[0x24];
      ((unsigned int *)a0)[0x24] = v46;
      ((int *)a0)[0x25] = ((int *)a0)[0x25] + -1;
      *(unsigned int *)&v37[1] = v48 + 1;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v35);
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
    v12 = v94;
    ((unsigned int *)&v11)[1] = (unsigned int)((unsigned long)&v12 >> 0x20);
    *(unsigned int *)&v11 = (unsigned int)&v12;
    v32 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568f08,0x107767f3a,&v11,1);
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v12);
label_100f20b08:
    if ((v64 != 0xff) && (0x19 <= v64)) {
      v39 = *v33[0];
      *v33[0] = v39 + -1;
      LORelease();
      if (v39 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v33);
      }
    }
label_100f20b40:
    if (!*(unsigned int *)v6)
      return;
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
    if (v54 == (char (*)[16])0xffffffffffffffff)
      return;
    v39 = *(long *)&(*v54)[8];
    *(long *)&(*v54)[8] = v39 + -1;
    LORelease();
    if (v39 != 1)
      return;
    DataMemoryBarrier(2,1);
    v39 = 0x50;
    v47 = v54;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v39,8);
    return;
  }
  memcpy(&v12,&v13,0x22a0);
  v39 = ((long *)a0)[0x29];
  if (v39 == ((long *)a0)[0x27])
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCsknDSj2gI8Pz_4gpui8geometry5PointNtBP_6PixelsEE8grow_oneBR_((long)a0 + 0x138);
  v3 = (unsigned int *)(((long *)a0)[0x28] + v39 * 8);
  *v3 = v48;
  v3[1] = v46;
  ((long *)a0)[0x29] = v39 + 1;
  __RNvNtCs8jh2l0cvhm7_16delta_appearance20settings_integration21apply_window_rem_size(&v12,a0);
  ((long *)a0)[0xad] = ((long *)a0)[0xad] + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEB1a_(v17,(long)a0 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v19,v17);
  v26 = a0; // branch-flip
  if (*(unsigned int *)v6) {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v20,v6);
    v34 = v20 == 0;
  }
  else {
    v20 = 0;
    v34 = 1;
  }
  v21 = 1;
  v149 = 0;
  v24 = 0x107814c3c;
  v150 = 6;
  v151 = 0x107814c42;
  v152 = 0x28;
  v153 = 2;
  v22 = &v21;
  v138 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v11,0x109366018,&v22);
  v10 = (char (*)[16])v32;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v23,v32,v108);
  if (CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11),1);
  __RNvMNtCsf6Ugp14WWaS_9delta_app11auto_updateNtB2_10AppVersion12full_version(&v11,&v24);
  v10 = (char (*)[16])v32;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&v25,v32,v108);
  if (CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11),1);
  v46 = v145;
  v39 = v142;
  if (v34) {
    *(unsigned __int128 *)v9 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news_0EBX_(&v26);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v9,0),SUB168(*(unsigned __int128 *)v9,8));
    v27 = 0;
label_100f205e0:
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&v28,a0,0x1095680e8);
    __RNvMNtNtCsEUXNfmgVVH_2ui10components9navigableNtB2_14NavigableEntry9focusable(&v29,a0);
    __RNvMNtNtCsEUXNfmgVVH_2ui10components9navigableNtB2_14NavigableEntry9focusable(&v22,a0);
    v4 = *(unsigned char *)(__RNvCse8sEpx4w0MC_14delta_settings7current(a0) + 0x1d9);
    v51 = *(unsigned long **)(v4 * 8UL + 0x107bb9790);
    v52 = *(void **)(v4 * 8UL + 0x10956c988);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,1);
    if (v36) {
      v168 = v36;
      v30 = v51;
      memcpy(v36,v52,(unsigned long)v51);
      v169 = v51;
      __RNvMsI_NtCsknDSj2gI8Pz_4gpui8platformNtB5_5Image10from_bytes(&v11,0,&v30);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v37 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (v37) { // branch-flip
        *v37 = 1;
        v37[1] = 1;
        v37[2] = CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11);
        v37[3] = (unsigned long)v32;
        v37[4] = v108;
        v37[5] = (unsigned long)v109;
        v37[6] = CONCAT44(v111,v110);
        v123 = v28;
        v124 = v160;
        v125 = v161;
        v126 = v162;
        v127 = v29;
        v128 = v163;
        v129 = v164;
        v130 = v165;
        v131 = v166;
        v132 = v167;
        v135 = v139;
        v136 = v140;
        memcpy(&v137,&v141,0x10);
        v133 = v22;
        v134 = v138;
        v116 = v37;
        v119 = v155;
        v117 = v23;
        v118 = v154;
        v122 = v157;
        v120 = v25;
        v121 = v156;
        v108 = v147;
        v109 = v148;
        ((unsigned int *)&v11)[1] = v145;
        *(unsigned int *)&v11 = v20;
        v32 = (void *)v146;
        v115 = 0xff;
        v110 = 0;
        memcpy(&v8[4],&v158,0xc);
        *(unsigned int *)v8 = v27;
        memcpy(&v114,&v159,0x10);
        v50 = &v11;
        if (v20) {
          *(unsigned __int128 *)v9 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a0 + 0x28,v20,v145);
          v50 = SUB168(*(unsigned __int128 *)v9,0);
          v51 = &v11;
          if ((v50) && ((**(void **)(SUB168(*(unsigned __int128 *)v9,8) + 0x18))(&v22), v51 = v50, v138 == (void *)0xf8336b6ac8f1f65a && v22 == (unsigned long *)0xacb0b0cdd4f85d52)) {
            if ((v50[1] || CARRY8(v50[1] - 1,(unsigned long)(2 <= *v50))) && ((*v50 & 0xe) != 6)) goto label_100f207b4;
            goto label_100f207c8;
          }
          goto label_100f20c54;
        }
label_100f207b4:
        __RNvMNtCs8hsSsqM5tuH_9delta_app5aboutNtB2_11AboutWindow17check_for_updates(&v11,&v26);
label_100f207c8:
        memcpy(&v22,&v11,0x128);
        if (v142 != -1) {
          v39 = *(long *)(v142 + 8);
          *(long *)(v142 + 8) = v39 + -1;
          LORelease();
          if (v39 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v142,0x50,8);
          }
        }
        if (((long *)a0)[0x29]) // branch-flip
          v109 = *(char (**)[16])(((long *)a0)[0x28] + ((long *)a0)[0x29] * 8 + -8);
        else {
          v109 = NULL;
        }
        v112 = SUB168(*(unsigned __int128 *)v18,8);
        v111 = SUB164(*(unsigned __int128 *)v18,4);
        v110 = SUB164(*(unsigned __int128 *)v18,0);
        memcpy(&v113,&v144,0x10);
        v108 = SUB168(*(unsigned __int128 *)v53,8);
        *(unsigned int *)&v11 = 5;
        v32 = (void *)v40;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a0,&v11);
        __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEB19_(&v31,(long)a0 + 0x28,v17,&v22);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
        *(unsigned __int128 *)v53 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner((long)a0 + 0x28,v31,v106);
        v51 = SUB168(*(unsigned __int128 *)v53,0);
        if ((!v51) || ((**(void **)(SUB168(*(unsigned __int128 *)v53,8) + 0x18))(&v11), v50 = v51, (char (*)[16])v32 != (char (*)[16])0x95990fd3970a6c12 || CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11) != 0x47f26d6570d5cd87)) goto label_100f20c24;
        __RNvXs7_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v11,&v51[0x1b]);
        __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window15activate_window(&v12);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&v11,&v12,a0);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v11);
        v39 = *(long *)*(char (*)[16])v32;
        *(long *)*(char (*)[16])v32 = v39 + -1;
        LORelease();
        if (v39 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&v32);
        }
        if (((long *)a0)[0x29])
          ((long *)a0)[0x29] = ((long *)a0)[0x29] + -1;
        ((unsigned int *)&v11)[1] = SUB164(v100,4);
        *(unsigned int *)&v11 = SUB164(v100,0);
        v32 = (void *)v101;
        v108 = *(unsigned long *)v102;
        v109 = (char (*)[16])*(unsigned long *)&v102[8];
        v111 = (unsigned int)((unsigned long)v103 >> 0x20);
        v110 = SUB84(v103,0);
        v112 = v104;
        *(unsigned long *)v113 = v105;
        memcpy(&v102,&v107,0x10);
        v103 = __RINvNtNtCsknDSj2gI8Pz_4gpui4view8any_view6renderNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowEBO_;
        v104 = 0x107812bd2;
        v105 = 0x1d;
        if (((unsigned int)v11) && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v11), (char (*)[16])v32 != (char (*)[16])0xffffffffffffffff)) {
          v39 = *(long *)&(*(char (*)[16])v32)[8];
          *(long *)&(*(char (*)[16])v32)[8] = v39 + -1;
          LORelease();
          if (v39 == 1) {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v40 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
        if (!v40) goto label_100f20bb4;
        *v40 = *(unsigned __int128 *)v97;
        v40[1] = *(unsigned __int128 *)v98;
        *(unsigned long *)v40[2] = v99;
        v32 = (void *)v40;
        v108 = 0x109558830;
        *(unsigned int *)&v11 = 4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a0,&v11);
        __RNvMs3_NtCsknDSj2gI8Pz_4gpui6windowNtB5_16ArenaClearNeeded5clear(__RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window4draw(&v12,a0),a0);
        v32 = SUB168(*(unsigned __int128 *)v97,8);
        ((unsigned int *)&v11)[1] = SUB164(*(unsigned __int128 *)v97,4);
        *(unsigned int *)&v11 = SUB164(*(unsigned __int128 *)v97,0);
        v109 = SUB168(*(unsigned __int128 *)v98,8);
        v108 = SUB168(*(unsigned __int128 *)v98,0);
        v111 = (unsigned int)((unsigned long)v99 >> 0x20);
        v110 = (unsigned int)v99;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsknDSj2gI8Pz_4gpui6window8WindowIdNtBP_15AnyWindowHandleNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCs8hsSsqM5tuH_9delta_app(&v22,(long)a0 + 0x2e8,v49,v47,&v11);
        if ((((unsigned long *)a0)[0x11] <= ((unsigned long)v47 & 0xffffffff)) || (v51 = (unsigned long *)(((long *)a0)[0x10] + ((unsigned long)v47 & 0xffffffff) * 0x10), *(unsigned int *)&v51[1] != v48)) goto label_100f20c48;
        memcpy(&v11,&v12,0x22a0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22a0,8);
        if (v36) {
          memcpy(v36,&v11,0x22a0);
          v38 = *v51;
          *v51 = (unsigned long)v36;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc5boxed3BoxNtNtCsknDSj2gI8Pz_4gpui6window6WindowEEECs8hsSsqM5tuH_9delta_app(v38);
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a0);
          if (v65 != 2) goto label_100f20b08;
          goto label_100f20b40;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
label_100f20bb4:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x22a0);
      goto label_100f20bcc;
    }
  }
  else {
    if ((v142 != -1) && (v43 = *(long *)(v142 + 8), *(long *)(v142 + 8) = v43 + 1, v43 < 0)) {
      (*(void *)SoftwareBreakpoint(1,0x100f20c88))(); // jump-as-call, return-dupe
      return;
    }
    v50 = (unsigned long *)(unsigned long)v20;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&v11,&v20);
    v111 = SUB84(*(unsigned long *)v19,4);
    v110 = SUB84(*(unsigned long *)v19,0);
    v112 = v39;
    memcpy(&v113,&v143,0x10);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v37 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8);
    if (v37) {
      *v37 = CONCAT44(((unsigned int *)&v11)[1],(unsigned int)v11);
      v37[1] = (unsigned long)v32;
      v37[2] = v108;
      v37[3] = (unsigned long)v109;
      *(unsigned int *)&v7[4] = v111;
      *(unsigned int *)v7 = v110;
      *(unsigned long *)&v7[8] = v112;
      *(char (*)[16])&v37[4] = *(unsigned __int128 *)v7;
      *(char (*)[16])&v37[6] = *(unsigned __int128 *)v113;
      *(unsigned __int128 *)v9 = __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12new_observer(a0,v50,v46,v37,0x109555360);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v9,0),SUB168(*(unsigned __int128 *)v9,8));
      *(unsigned __int128 *)v9 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs8hsSsqM5tuH_9delta_app5about11AboutWindowE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news_0EBX_(&v26);
      __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(*(unsigned __int128 *)v9,0),SUB168(*(unsigned __int128 *)v9,8));
      __RNvMNtCs8hsSsqM5tuH_9delta_app5aboutNtB2_11AboutWindow13restart_error(&v27,&v20,&v26);
      goto label_100f205e0;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
label_100f20c18:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10955cd50);
label_100f20c24:
    v51 = v50;
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812bd2,0x1d,0x109561360);
label_100f20c48:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095655f8);
label_100f20c54:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107812925,4,0x107812c22,0x23,0x109561360);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v51);
  (*(void *)SoftwareBreakpoint(1,0x100f20c88))();
  return;
}
