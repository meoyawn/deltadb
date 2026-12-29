// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_mount_row
// Address: 0x102f2adfc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(unsigned long a0,void *a1,void *a2,struct_136 *a3) // early-return
{
  char v1 [16]; // d2 | q2 | stack - 0x168 | stack - 0x170 | stack - 0x1f7
  char v2 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x23e | stack - 0xe0
  unsigned long v3; // stack - 0x298 | x27
  char v4 [16]; // q1 | stack - 0x170 | stack - 0x2b8 | stack - 0xd7 | stack - 0xd8 | stack - 0xdf | stack - 0xe0 | x22
  char v5 [8]; // stack - 0x278 | x20
  long v6; // stack - 0x180 | x24
  unsigned long v7; // stack - 0x170 | stack - 0x2b8 | x22
  long *v8; // stack - 0xf0 | x26
  unsigned long *v9; // stack - 0x278 | x25 | x27
  unsigned long v10 [2]; // stack - 0x198
  char v11 [9]; // stack - 0xa0
  char v12; // stack - 0xd0
  long *v13; // d0 | stack - 0x2e8 | stack - 0xf0 | x1 | x19 | x26 | x8
  unsigned long v14; // stack - 0x2d0 | x19
  long v15; // d0 | d1 | stack - 0x180 | x0 | x24
  void *v16; // stack - 0x260 | stack - 0x270 | x24
  long *v17; // stack - 0x210 | stack - 0x2e8 | stack - 0xf0 | x12 | x8
  void *v18; // stack - 0x218 | stack - 0x228 | x26
  unsigned long v19; // stack - 0x248 | stack - 0x258 | x20 | x28
  char v20 [17]; // stack - 0x71
  void *v21; // stack - 0x2f8 | x0 | x1 | x22 | x23 | x8
  long v22; // stack - 0x260 | stack - 0xe0 | x0 | x23 | x8
  long *v23; // x0
  long *v24; // stack - 0x280 | stack - 0xe0 | stack - 0xf0 | x1 | x19
  char v25; // w9
  unsigned long v26; // x9
  unsigned long v27; // stack - 0x258 | x20 | x9
  unsigned long v28; // x9
  unsigned long v29; // x9
  unsigned long v30; // x9
  unsigned long v31; // x9
  unsigned long v32; // x9
  unsigned long v33; // x9
  char v34; // w10
  unsigned long v35; // x10
  unsigned long v36; // x10
  unsigned long v37; // x10
  unsigned long v38; // x10
  unsigned long v39; // x10
  unsigned long v40; // x10
  unsigned long v41; // x10
  unsigned long v42; // x10
  void *v43; // x13
  void *v44; // x13
  void *v45; // x13
  void *v46; // x13
  void *v47; // x13
  void *v48; // x13
  void *v49; // x13
  void *v50; // x13
  void *v51; // x13
  unsigned long v52; // stack - 0x2d0 | x19
  void *v53; // stack - 0x310 | x0 | x19 | x8
  char v54; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20
  unsigned long v55; // stack - 0x178 | x1 | x10 | x20 | x25
  long v56; // stack - 0x2a0 | x0 | x20 | x28 | x8
  void *v57; // stack - 0x280 | x0 | x23
  void *v58; // stack - 0x260 | stack - 0x270 | x24
  unsigned long *v59; // stack - 0x278 | stack - 0x2d8 | x25 | x27
  unsigned long *v60; // stack - 0x278 | x25 | x27
  unsigned long v61; // stack - 0x308 | x0 | x28
  char v62 [16]; // b0 | d0 | h0 | q0 | s0 | stack - 0xe7 | stack - 0xe8 | stack - 0xf0 | x1:x0
  char v63; // q0
  char v64; // q0
  undefined6 v65; // q0
  char v66; // q0
  undefined5 v67; // q0
  char v68; // q0
  unsigned int v69; // q0
  char v70; // q0
  undefined3 v71; // q0
  char v72; // q0
  unsigned short v73; // q0
  char v74; // q0
  void *v75; // stack - 0x300 | x0 | x12
  void *v76; // stack - 0x2f0 | x0 | x12
  long *v77; // stack - 0x2e8 | stack - 0xf0 | x12 | x8
  void *v78; // stack - 0x218 | stack - 0x228 | stack - 0x2e0 | x2 | x26
  unsigned long *v79; // stack - 0x278 | stack - 0x2d8 | x12 | x25 | x27
  long *v80; // d0 | stack - 0x2c8 | stack - 0x2e8 | stack - 0xf0 | x8
  unsigned long v81; // q0 | stack - 0x178 | stack - 0x2c0 | x25
  long *v82; // stack - 0x2a8 | stack - 0xf0 | x26
  long v83; // d0 | stack - 0x2a0 | x0 | x20 | x28
  unsigned long v84; // q0 | stack - 0x298 | x0 | x27
  unsigned long v85; // d0 | ram 0x106fe7200 | stack - 0x188 | stack - 0x290 | x1 | x14
  unsigned long *v86; // stack - 0x278 | stack - 0x288 | stack - 0x2d8 | x12 | x25 | x27
  long *v87; // stack - 0x280 | x0 | x19 | x23
  char v88 [8]; // q0 | ram 0x107bba6e0 | stack - 0x278 | x20
  long *v89; // stack - 0x268 | stack - 0x2f0 | stack - 0xf0 | x0 | x12 | x19
  void *v90; // stack - 0x260 | stack - 0x270 | x24
  void *v91; // stack - 0x250 | x0 | x13 | x22
  unsigned long v92; // stack - 0x248 | stack - 0x258 | x28
  char v93; // stack - 0x240 | w8
  char v94; // stack - 0x23f | w9
  char v95 [13]; // stack - 0x23e
  undefined3 v96; // stack - 0x231
  undefined5 v97; // stack - 0x22e
  char v98; // stack - 0x229 | w10
  void *v99; // stack - 0x220 | stack - 0x300 | x0 | x12
  void *v100; // stack - 0x218 | stack - 0x228 | x26
  char v101; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20 | w8
  long v102; // d0 | d1 | stack - 0x180 | stack - 0x207
  unsigned long v103; // q0 | q1 | stack - 0x178 | stack - 0x1ff
  unsigned long v104; // d1 | stack - 0x160 | stack - 0x1e7 | stack - 0xc7
  unsigned long v105; // q1 | stack - 0x158 | stack - 0x1df | stack - 0xbf
  unsigned long v106; // d0 | stack - 0x150 | stack - 0x1d7
  unsigned long v107; // q0 | stack - 0x148 | stack - 0x1cf
  unsigned long v108; // d0 | d1 | stack - 0x140 | stack - 0x1c7
  unsigned long v109; // q0 | q1 | stack - 0x138 | stack - 0x1bf
  unsigned long v110; // d1 | d2 | stack - 0x130 | stack - 0x1b7 | stack - 0x97
  undefined7 v111; // stack - 0x1af
  char v112; // stack - 0x1a8
  undefined7 v113; // stack - 0x1a7
  unsigned long v114; // q0 | stack - 0x1a0
  unsigned long v115; // stack - 0x188 | x14
  unsigned long v116; // q0 | q1 | stack - 0x178 | x25
  unsigned long v117; // d2 | stack - 0x170 | stack - 0x2b8 | x22
  unsigned long v118; // q2 | stack - 0x168
  unsigned long v119; // d1 | stack - 0x160 | stack - 0xc7
  unsigned long v120; // q1 | stack - 0x158 | stack - 0xbf
  unsigned long v121; // d0 | stack - 0x150
  unsigned long v122; // q0 | stack - 0x148
  unsigned long v123; // d0 | d1 | stack - 0x140
  unsigned long v124; // q0 | q1 | stack - 0x138
  unsigned long v125; // d1 | d2 | stack - 0x130 | stack - 0x97
  unsigned long v126; // q1 | q2 | stack - 0x128 | stack - 0x1af
  unsigned long v127; // d0 | stack - 0x110
  unsigned long v128; // q0 | stack - 0x108
  char v129; // q0 | stack - 0xe8 | w20
  undefined7 v130; // q0 | stack - 0xe7
  char v131; // stack - 0xe0
  undefined7 v132; // stack - 0xdf
  char v133; // stack - 0xd8
  undefined7 v134; // stack - 0xd7
  undefined7 v135; // stack - 0xcf
  char v136; // stack - 0xc8
  unsigned long v137; // d1 | stack - 0xc7
  unsigned long v138; // q1 | stack - 0xbf
  long v139; // d0 | stack - 0xb0
  long v140; // q0 | stack - 0xa8
  unsigned long v141; // d2 | stack - 0x97
  undefined7 v142; // stack - 0x8f
  char v143; // stack - 0x88
  undefined7 v144; // stack - 0x87
  unsigned long v145; // q1 | stack - 0x80
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&a3->field_0x8[0x28]);
  v59 = NULL;
  v60 = a3->field_0x58;
  v27 = (long)v60 * 5;
  v52 = (long)v60 * 0x14;
  if (SUB168(ZEXT816(v60) * ZEXT816(0x14),8)) goto label_102f2af08;
  if ((v27 & 0x3fffffffffffffff) >> 0x3d) goto label_102f2af08;
  v58 = a3->field_0x50;
  if (v52) goto label_102f2aee0;
  v9 = NULL;
  v21 = (void *)0x1;
  v55 = v35;
  v91 = v43;
  while( true ) {
    v57 = v21;
    v59 = v9;
    if (v60) {
      memcpy(v57,v58,v52);
      v27 = v26;
      v55 = v36;
      v91 = v44;
    }
    if (a3->field_0x60 != -1) goto label_102f2af14;
    v58 = (void *)0xffffffffffffffff;
    v79 = v59;
label_102f2ae94:
    v59 = v10;
    if (a3->field_0xc8 != '\x02') goto label_102f2af2c;
    v21 = a1;
    v78 = a2;
    v54 = '\x02';
    if (a3->field_0x0 == 1) goto label_102f2afac;
label_102f2aeb8:
    v98 = (char)v55;
    v94 = (char)v27;
    v52 = 0;
    a2 = a3->field_0xa8;
    v61 = a0;
    if ((void *)0xfffffffffffffffe <= a2) goto label_102f2afc8;
    while( true ) {
      v98 = (char)v55;
      v94 = (char)v27;
      a2 = a3->field_0xb8;
      if (0 <= (long)a2) { // branch-flip
        v61 = a0;
        if (!a2) {
          v75 = (void *)0x1;
          goto label_102f2afc8;
        }
        a1 = a3->field_0xb0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v53 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
        if (v53) {
          v75 = v53;
          memcpy(v53,a1,(unsigned long)a2);
          v91 = v51;
          v94 = v25;
          v98 = v34;
          goto label_102f2afc8;
        }
      }
      else {
        v55 = 0;
        a1 = v21;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,a2);
label_102f2aee0:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = (unsigned long *)0x1;
      v21 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1);
      v9 = v60;
      v55 = v37;
      v91 = v45;
      v27 = v28;
      if (v21) break;
label_102f2af08:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,v52);
      v27 = v29;
      v55 = v38;
      v91 = v46;
label_102f2af14:
      v58 = a3->field_0x70;
      if (0 <= (long)v58) goto label_102f2affc;
      v55 = 0;
      while( true ) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,v58);
label_102f2af2c:
        v139 = a3->field_0x100;
        v140 = a3->field_0x108;
        v62[0] = a3->field_0xc0[0];
        v62[1] = a3->field_0xc0[1];
        v62[2] = a3->field_0xc0[2];
        v62[3] = a3->field_0xc0[3];
        v62[4] = a3->field_0xc0[4];
        v62[5] = a3->field_0xc0[5];
        v62[6] = a3->field_0xc0[6];
        v62[7] = a3->field_0xc0[7];
        v62[8] = a3->field_0xc8;
        v63 = a3->field_0xc9[0];
        v64 = a3->field_0xc9[1];
        v66 = a3->field_0xc9[2];
        v68 = a3->field_0xc9[3];
        v70 = a3->field_0xc9[4];
        v72 = a3->field_0xc9[5];
        v74 = a3->field_0xc9[6];
        v73 = CONCAT11(v74,v72);
        v71 = CONCAT21(v73,v70);
        v69 = CONCAT31(v71,v68);
        v67 = CONCAT41(v69,v66);
        v65 = CONCAT51(v67,v64);
        v62._9_7_ = CONCAT61(v65,v63);
        *(unsigned __int128 *)v2 = *(char (*)[16])&a3->field_0xc9[7];
        v13 = SUB168(*(unsigned __int128 *)v62,0);
        v134 = SUB167(*(unsigned __int128 *)v2,9);
        v133 = SUB161(*(unsigned __int128 *)v2,8);
        v132 = SUB167(*(unsigned __int128 *)v2,1);
        v131 = SUB161(*(unsigned __int128 *)v2,0);
        v129 = v62[8];
        memcpy(&v130,&v62[9],7);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,&a3[1]);
        (*(void *)*a3->field_0xe0)(&v12,a3->field_0xf8,a3->field_0xe8,a3->field_0xf0);
        v77 = v13;
        v126 = CONCAT17(v143,v142);
        v123 = *(unsigned long *)((long)v59 + 0xf1);
        v124 = *(unsigned long *)((long)v59 + 0xf9);
        v125 = v141;
        *(unsigned long *)((long)v59 + 0x77) = CONCAT71(v144,v143);
        *(unsigned long *)((long)v59 + 0x7f) = v145;
        v118 = CONCAT17(v136,v135);
        v15 = CONCAT17(v131,v130);
        v116 = CONCAT17(v133,v132);
        v117 = CONCAT17(v12,v134);
        v119 = v137;
        v120 = v138;
        v121 = *(unsigned long *)((long)v59 + 0xe1);
        v122 = *(unsigned long *)((long)v59 + 0xe9);
        v27 = v30;
        v55 = v39;
        v91 = v47;
        v21 = a1;
        v78 = a2;
        v54 = v129;
        if (a3->field_0x0 != 1) goto label_102f2aeb8;
label_102f2afac:
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v13,a3->field_0x8);
        v98 = (char)v40;
        v94 = (char)v31;
        v52 = 1;
        a2 = a3->field_0xa8;
        v27 = v31;
        v55 = v40;
        v91 = v48;
        v61 = a0;
        if (a2 <= (void *)0xfffffffffffffffd) break;
label_102f2afc8:
        if (a3->field_0x78 == -1) {
          a0 = 0xffffffffffffffff;
          v93 = 0xff;
label_102f2b0f0:
          v83 = *v59;
          v84 = v59[1];
          v108 = v123;
          v109 = v124;
          v110 = v125;
          v111 = (undefined7)v126;
          v114 = *(unsigned long *)((long)v59 + 0x7f);
          v113 = (undefined7)((unsigned long)*(unsigned long *)((long)v59 + 0x77) >> 8);
          v112 = (char)*(unsigned long *)((long)v59 + 0x77);
          v106 = v121;
          v107 = v122;
          *(unsigned long *)&v1[8] = v118;
          *(unsigned long *)v1 = v117;
          v102 = v15;
          v103 = v116;
          v104 = v119;
          v105 = v120;
          v81 = CONCAT71(v130,v129);
          memcpy(&v4[1],&v132,7);
          v4[0] = v131;
          v4[8] = v133;
          memcpy(&v4[9],&v134,7);
          v80 = v13;
          v85 = v115;
          v86 = v79;
          v16 = v58;
          *(unsigned long *)v88 = (char[8])v60;
          v89 = v76;
          v99 = v75;
          v17 = v77;
          *(unsigned long *)&v2[8] = v128;
          *(unsigned long *)v2 = v127;
          v95._0_13_ = SUB1613(*(unsigned __int128 *)v2,0);
          v97 = (undefined5)((unsigned long)*(unsigned long *)((long)v59 + 0x95) >> 0x18);
          v96 = (undefined3)*(unsigned long *)((long)v59 + 0x95);
          v13 = NULL;
          v130 = 0;
          v129 = 1;
          v132 = 0;
          v131 = 0;
          v14 = v52;
          v87 = v57;
          v90 = v58;
          v19 = a0;
          v92 = a0;
          v18 = a2;
          v100 = a2;
          v101 = v54;
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,0,1,1,1);
          *(char *)(CONCAT71(v130,v129) + CONCAT71(v132,v131)) = 0x9a;
          v22 = CONCAT71(v132,v131) + 1;
          v132 = (undefined7)((unsigned long)v22 >> 8);
          v131 = (char)v22;
          v22 = __RINvXsy_CscrEF41KkH36_9versionedeNtB6_16VersionedUnsized16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v84,v85,&v13);
          if (v22) goto label_102f2b1dc;
          v5 = *(unsigned long *)v88;
          __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v15,&v13,*(unsigned long *)v88);
          if (v15 != 2) {
            v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs22YO9kUvf1T_14worktree_mount(v15,v116);
            goto label_102f2b1dc;
          }
          if (!v5) goto label_102f2b270;
          v56 = (long)v5 * 0x14;
          v24 = v87;
          goto label_102f2b254;
        }
        a0 = a3->field_0x88;
        if (0 <= (long)a0) {
          if (a0) { // branch-flip
            v53 = a3->field_0x80;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a1 = (void *)0x1;
            v91 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,1);
            if (!v91) goto label_102f2aff0;
            memcpy(v91,v53,a0);
          }
          else {
            v91 = (void *)0x1;
          }
          v93 = a3->field_0x90;
          v94 = a3->field_0x91;
          v127 = *(unsigned long *)a3->field_0x92;
          v128 = *(unsigned long *)&a3->field_0x92[8];
          *(unsigned long *)((long)v59 + 0x95) = *(unsigned long *)&a3->field_0x92[0xd];
          v98 = a3->field_0xa7;
          goto label_102f2b0f0;
        }
        a1 = NULL;
label_102f2aff0:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,a0);
        v27 = v32;
        v55 = v41;
        v91 = v49;
label_102f2affc:
        v79 = v59;
        if (!v58) {
          v76 = (void *)0x1;
          goto label_102f2ae94;
        }
        v53 = a3->field_0x68;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v21 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1);
        if (v21) {
          v76 = v21;
          memcpy(v21,v53,(unsigned long)v58);
          v27 = v33;
          v55 = v42;
          v91 = v50;
          goto label_102f2ae94;
        }
      }
    }
  }
  while( true ) {
    v24 = (void *)((long)v24 + 0x14);
    v56 -= 0x14;
    if (!v56) break;
label_102f2b254:
    v22 = __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v24,&v13);
    if (v22) goto label_102f2b1dc;
  }
label_102f2b270:
  v24 = (long *)CONCAT71(v132,v131);
  if (v13 == v24) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,v24,1,1,1);
    v24 = (long *)CONCAT71(v132,v131);
  }
  ((char *)v24)[CONCAT71(v130,v129)] = 0xc0;
  v132 = (undefined7)((unsigned long)((long)v24 + 1) >> 8);
  v131 = (char)((long)v24 + 1);
  v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v16,&v13);
  if (!v22) {
    v24 = (long *)CONCAT71(v132,v131);
    if (v13 == v24) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,v24,1,1,1);
      v24 = (long *)CONCAT71(v132,v131);
    }
    ((char *)v24)[CONCAT71(v130,v129)] = 0xc0;
    v24 = (long *)((long)v24 + 1);
    v132 = (undefined7)((unsigned long)v24 >> 8);
    v131 = SUB81(v24,0);
    if (v13 == v24) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,v24,1,1,1);
      v24 = (long *)CONCAT71(v132,v131);
    }
    ((char *)v24)[CONCAT71(v130,v129)] = 0xc0;
    v24 = (long *)((long)v24 + 1);
    v132 = (undefined7)((unsigned long)v24 >> 8);
    v131 = SUB81(v24,0);
    if (v101 != '\x02') { // branch-flip
      if (v13 == v24) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,v24,1,1,1);
        v24 = (long *)CONCAT71(v132,v131);
      }
      ((char *)v24)[CONCAT71(v130,v129)] = 0x91;
      v132 = (undefined7)((unsigned long)((long)v24 + 1) >> 8);
      v131 = (char)((long)v24 + 1);
      v22 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v17,&v13);
      if (v22) goto label_102f2b1dc;
    }
    else {
      if (v13 == v24) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&v13,v24,1,1,1);
        v24 = (long *)CONCAT71(v132,v131);
      }
      ((char *)v24)[CONCAT71(v130,v129)] = 0x90;
      v132 = (undefined7)((unsigned long)((long)v24 + 1) >> 8);
      v131 = (char)((long)v24 + 1);
    }
    v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&v14,&v13);
    if (((!v22) && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs22YO9kUvf1T_14worktree_mount16ManagedMountRootENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB18_(&v18,&v13), !v22)) && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs22YO9kUvf1T_14worktree_mount15directory_mount20DirectoryMountRecordENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1a_(&v19,&v13), !v22)) {
      v24 = v13;
      v22 = CONCAT71(v130,v129);
      if (v13 != (long *)0xffffffffffffffff) {
        v27 = CONCAT71(v132,v131);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&v14);
        v15 = 0;
        v116 = 1;
        v117 = 0;
        v132 = 0x600000;
        v131 = 0x20;
        v13 = &v15;
        v130 = 0x10967fd;
        v129 = 0x68;
        v56 = ((long *)v78)[4];
        v55 = ((unsigned long *)v78)[5];
        if (__RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v56 + 0x10,v55,&v13)) // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey",0x37,v20,0x10967f9d0,0x10967fd98);
        else {
          v7 = v117;
          v55 = v116;
          v6 = v15;
          __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(&v13,v78);
          v8 = v13;
          v56 = CONCAT71(v130,v129);
          if (v13 == (long *)0xffffffffffffffff) {
            if (v6)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v6,1);
            if (v24) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v24,1);
              return v56;
            }
            return v56;
          }
          v3 = CONCAT71(v132,v131);
          *(unsigned __int128 *)v62 = *(char (*)[16])&a3[1].field_0x8[0x20];
          v130 = SUB167(*(unsigned __int128 *)v62,9);
          v129 = SUB161(*(unsigned __int128 *)v62,8);
          v13 = SUB168(*(unsigned __int128 *)v62,0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v23 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
          if (v23) {
            *v23 = (long)v13;
            v23[1] = CONCAT71(v130,v129);
            v89 = v24;
            v14 = 3;
            v80 = (long *)v6;
            v81 = v55;
            *(unsigned long *)&v4[8] = 4;
            *(unsigned long *)v4 = v7;
            v82 = v8;
            v85 = dat_106fe7200;
            v86 = (unsigned long *)dat_106fe7208;
            v87 = v23;
            memcpy(&v88,&dat_107bba6e0,0x10);
            v83 = v56;
            v84 = v3;
            v90 = (void *)v22;
            v19 = v27;
            *(unsigned __int128 *)v62 = (*((void **)v21)[8])(v61,0x107e6a4d4,0x7f,&v14,4);
            if (SUB168(*(unsigned __int128 *)v62,0) == 1) {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&v14,4);
              return SUB168(*(unsigned __int128 *)v62,8);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&v14,4);
            return 0;
          }
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&v14); // return-dupe
      return v22;
    }
  }
label_102f2b1dc:
  if (v13)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v130,v129),v13,1);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&v14);
  return v22;
}
