// Generated c pseudocode; not original source.
// Address: 0x10615d8ec; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,long a1,char *a2)
{
  char *v1; // stack - 0x90 | x22 | x8
  void *v2; // q2 | stack - 0x3e8 | stack - 0x410 | stack - 0x98 | stack - 0xb8 | x0 | x11 | x24 | x8 | x9
  char **v3; // stack - 0xa0 | x11 | x19
  char v4; // w23
  bool v5; // w24
  undefined4 v6; // stack - 0x1bc | stack - 0x39c | w27 | w9
  char v7 [16]; // stack - 0x1c0
  char v8; // stack - 0x3cc | stack - 0xb8 | w16 | w9
  char v9; // stack - 0xb0 | w20
  char v10 [16]; // q1 | stack - 0x180 | stack - 0x1b8 | stack - 0x1bc | stack - 0x1c0 | stack - 0x39c | stack - 0x3a0 | w27 | w8 | w9 | x10
  char v11 [16]; // stack - 0x290
  char v12 [4]; // d3 | q0 | stack - 0x1c0 | stack - 0x3a0 | stack - 0x3a8 | w8 | x23 | x8
  char *v13; // d2 | stack - 0x250 | stack - 0x3d8 | stack - 0x438 | stack - 0xa0 | stack - 0xc0 | w8 | x10 | x14 | x19 | x23 | x26
  char v14; // stack - 0x291 | tmpzr | w8 | zr
  char v15 [16]; // stack - 0x260
  char v16; // stack - 0x261 | w21
  char v17 [16]; // stack - 0x245
  char v18; // stack - 0x246 | w8
  char v19 [16]; // stack - 0x234
  char v20; // stack - 0x235 | w8
  char **v21; // d0 | stack - 0x430 | stack - 0x438 | stack - 0xa0 | x10 | x15 | x19 | x21 | x8
  char v22 [16]; // stack - 0x223
  char *v23; // stack - 0xd0
  char v24; // stack - 0x224 | w8
  char v25 [16]; // stack - 0x212
  char **v26; // stack - 0x2c8 | stack - 0xa0 | x19
  char **v27; // stack - 0x2f8 | stack - 0x430 | stack - 0xa0 | x15 | x8
  char v28; // stack - 0x213 | w8
  char **v29; // stack - 0x310 | stack - 0xa0 | x21
  char v30 [16]; // stack - 0x201
  char v31; // stack - 0x202 | w8
  char v32 [16]; // stack - 0x1f0
  char v33; // stack - 0x1f1 | w8
  char v34; // cy | stack - 0x3f4 | tmpcy | w22
  bool v35; // tmpzr | zr
  void *v36; // stack - 0x2e8 | stack - 0x3e8 | stack - 0x410 | stack - 0x428 | stack - 0x448 | stack - 0x98 | x0 | x11 | x19 | x24 | x8 | x9
  long v37; // tmp_ldxn | x0 | x1 | x8
  long v38; // q0 | stack - 0x1a8 | stack - 0x3b8 | x0 | x28 | x9
  void *v39; // stack - 0x410 | stack - 0x98 | x0 | x24 | x8
  char ***v40; // x1
  unsigned long v41; // stack - 0x3e0 | stack - 0x88 | x0 | x1 | x19 | x2 | x21
  unsigned long v42; // x8
  void *v43; // x11
  void *v44; // x11
  void *v45; // q0 | stack - 0x428 | stack - 0x98 | x0 | x11 | x19
  char *v46; // x16
  char *v47; // x16
  char *v48; // stack - 0x440 | stack - 0x90 | x12 | x16
  char **v49; // stack - 0xa0 | x19
  char v50; // w20
  char **v51; // d0 | stack - 0xa0 | x21
  char *v52; // stack - 0x90 | x22
  int v53; // w23
  char **v54; // d3 | stack - 0x1c0 | stack - 0x3a8 | x23 | x8
  char *v55; // stack - 0x90 | stack - 0xb0 | x12 | x26
  char *v56; // stack - 0x90 | stack - 0xb0 | x12 | x26
  unsigned long v57; // d4 | stack - 0x190 | stack - 0x3b0 | x27 | x8
  char **v58; // d2 | stack - 0x438 | stack - 0xa0 | stack - 0xc0 | x10 | x19 | x23 | x24
  char **v59; // stack - 0x430 | stack - 0xa0 | x15 | x20 | x8 | x9
  void *v60; // q0 | stack - 0x428 | stack - 0x98 | x0 | x11 | x19
  void *v61; // stack - 0x1b8 | stack - 0x420 | stack - 0x98 | x0 | x2 | x8 | x9
  unsigned long v62; // stack - 0x418 | stack - 0x78 | x3 | x8 | x9
  void *v63; // stack - 0x1b8 | stack - 0x410 | stack - 0x98 | x0 | x10 | x11 | x24 | x8
  long v64; // q4 | stack - 0x188 | stack - 0x3f0 | x9
  void *v65; // q2 | stack - 0x3e8 | stack - 0x98 | stack - 0xb8 | x0 | x8
  long v66; // d0 | stack - 0x1a0 | stack - 0x3c8 | x0 | x8
  long v67; // q3 | stack - 0x1b8 | stack - 0x3c0 | stack - 0xa8 | x8 | x9
  char v68 [16]; // q0 | stack - 0x170 | stack - 0x390
  long v69; // d0 | stack - 0x160 | stack - 0x380
  long v70; // q0 | stack - 0x158 | stack - 0x378
  long v71; // d1 | d2 | stack - 0x150 | stack - 0x370
  long v72; // q1 | q2 | stack - 0x148 | stack - 0x368
  long v73; // d0 | d1 | stack - 0x140 | stack - 0x360
  long v74; // q0 | q1 | stack - 0x138 | stack - 0x358
  long v75; // d0 | d2 | stack - 0x130 | stack - 0x350
  long v76; // q0 | q2 | stack - 0x128 | stack - 0x348
  long v77; // d0 | stack - 0x120 | stack - 0x340
  long v78; // q0 | stack - 0x118 | stack - 0x338
  long v79; // d1 | stack - 0x110 | stack - 0x330
  long v80; // q1 | stack - 0x108 | stack - 0x328
  long v81; // stack - 0x100 | stack - 0x320 | x13 | x8
  void *v82; // stack - 0x308 | stack - 0x428 | stack - 0x98 | x0 | x11
  char *v83; // stack - 0x300 | stack - 0x440 | stack - 0x90 | x16
  void *v84; // stack - 0x2f0 | stack - 0x448 | stack - 0x98 | x0 | x8 | x9
  char v85 [16]; // d0 | q0 | stack - 0x2e8 | stack - 0x2f0 | x0 | x8
  char v86 [16]; // d1 | q1 | stack - 0x2d8 | stack - 0x78 | stack - 0x80 | x8
  void *v87; // stack - 0x2c0 | stack - 0x410 | stack - 0x98 | x8
  char *v88; // stack - 0x2b8 | stack - 0x90 | x22
  char v89 [16]; // d0 | q0 | stack - 0x2b0
  long v90; // stack - 0x2a0 | stack - 0x80 | x12 | x8
  unsigned long v91; // d0 | stack - 0x1e0 | stack - 0x280
  undefined7 v92; // stack - 0x1d8 | stack - 0x278 | stack - 0xaf
  char v93; // stack - 0x1d1 | stack - 0x271 | stack - 0xa8
  undefined7 v94; // stack - 0x1d0 | stack - 0x270 | stack - 0xa7
  unsigned int v95; // stack - 0x250 | stack - 0xbf | w13 | w8
  undefined3 v96; // stack - 0x24c
  unsigned long v97; // d0 | stack - 0x1e0 | stack - 0x280
  undefined7 v98; // stack - 0x1d8 | stack - 0x278
  char v99; // stack - 0x1d1 | stack - 0x271
  undefined7 v100; // stack - 0x1d0 | stack - 0x270
  char v101 [12]; // stack - 0x1bc | stack - 0x39c | w27 | w9
  void *v102; // q3 | stack - 0x1b8 | stack - 0x3c0 | stack - 0xa8 | x8 | x9
  long v103; // d0 | stack - 0x1b0 | stack - 0x400 | x12
  long v104; // q0 | stack - 0x1a8 | stack - 0x3b8 | x0 | x28 | x9
  long v105; // d0 | stack - 0x1a0 | stack - 0x3c8 | x8
  long v106; // q0 | stack - 0x198 | stack - 0x408 | x14
  unsigned long v107; // d4 | stack - 0x190 | stack - 0x3b0 | x27 | x8
  long v108; // q4 | stack - 0x188 | stack - 0x3f0 | x9
  char v109 [16]; // d1 | q1 | stack - 0x180 | stack - 0x3a0
  char v110 [16]; // d0 | q0 | stack - 0x170 | stack - 0x390
  long v111; // d0 | stack - 0x160 | stack - 0x380
  long v112; // q0 | stack - 0x158 | stack - 0x378
  long v113; // d1 | d2 | stack - 0x150 | stack - 0x370
  long v114; // q1 | q2 | stack - 0x148 | stack - 0x368
  long v115; // d0 | d1 | stack - 0x140 | stack - 0x360
  long v116; // q0 | q1 | stack - 0x138 | stack - 0x358
  long v117; // d0 | d2 | stack - 0x130 | stack - 0x350
  long v118; // q0 | q2 | stack - 0x128 | stack - 0x348
  long v119; // d0 | stack - 0x120 | stack - 0x340
  long v120; // q0 | stack - 0x118 | stack - 0x338
  long v121; // d1 | stack - 0x110 | stack - 0x330
  long v122; // q1 | stack - 0x108 | stack - 0x328
  long v123; // stack - 0x100 | stack - 0x320 | x13 | x8
  long v124; // d0 | stack - 0x2b0 | stack - 0xf0
  long v125; // q0 | stack - 0x2a8 | stack - 0xe8
  long v126; // stack - 0x2a0 | stack - 0x80 | stack - 0xe0 | x12 | x8
  unsigned long v127; // stack - 0xc8
  char v128; // stack - 0x3cc | stack - 0xb8 | w16 | w9
  undefined7 v129; // stack - 0xb7
  char v130; // stack - 0xb0 | w20
  undefined7 v131; // stack - 0xaf
  char v132; // stack - 0xa8
  undefined7 v133; // stack - 0xa7
  void *v134; // stack - 0x3e8 | stack - 0x410 | stack - 0x420 | stack - 0x428 | stack - 0x448 | stack - 0x98 | x0 | x11 | x8 | x9
  char *v135; // stack - 0x440 | stack - 0x90 | x16 | x22 | x26
  char *v136; // stack - 0x88
  long v137; // stack - 0x80 | x8
  unsigned long v138; // stack - 0x78 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(v10);
  v6 = *(unsigned int *)&v10[4];
  if (v10[0] != '\xff') {
    v101 = SUB1612(*(unsigned __int128 *)v12,4);
    v12._1_3_ = SUB163(*(unsigned __int128 *)v10,1);
    v12[0] = v10[0];
    v101 = *(unsigned int *)&v10[4];
    v102 = (void *)*(unsigned long *)&v10[8];
    v38 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v12);
label_10615ded0:
    *a0 = 2;
    a0[1] = v38;
    return;
  }
  v57 = (unsigned int)*(unsigned int *)&v10[4];
  v29 = (char **)0xffffffffffffffff;
  v27 = (char **)0x2;
  v26 = (char **)0xffffffffffffffff;
  if (!*(unsigned int *)&v10[4]) {
    v38 = __RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEse_0Bb_();
    goto label_10615ded0;
  }
  v4 = *a2;
  if (v4 == '\x01') {
    *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v12,0);
  }
  v14 = v4 == '\x01';
  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v13,a1,&v14);
  v8 = v128;
  v56 = (char *)v13;
  if (v128 != '\x02') { // branch-flip
    v91 = CONCAT17(v130,v129);
    v92 = v131;
    v94 = v133;
    v93 = v132;
    if (v6 == 1) {
      v38 = __RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsf_0Bb_();
      goto label_10615ded0;
    }
    if (v4) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v15,v12,1);
    }
    v16 = v4 != '\0';
    __RINvXs7_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_17LocalRepositoryIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v13,a1,&v16);
    if ((char)v13 == '\x01') {
      v41 = CONCAT71(v129,v128);
      v23 = "deltadb::history_checkpoint::HistoryCheckpointWorktreedeltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
      v127 = 0x36;
      v102 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(char ***)v12 = &v23;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,0x10943075d,v12);
      v136 = (char *)v41;
      goto label_10615df20;
    }
    v9 = v130;
    v96 = (undefined3)((unsigned long)v13 >> 0x28);
    v34 = (unsigned int)v6 <= 2;
    v52 = (char *)(unsigned long)(unsigned char)v34;
    v55 = v56;
    v95 = *(unsigned int *)((char *)&v13 + 1);
    if ((unsigned int)v6 < 3) {
      v98 = v92;
      v97 = v91;
      v100 = v94;
      v99 = v93;
      v38 = __RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsg_0Bb_();
      *a0 = 2;
      a0[1] = v38;
      v54 = (char **)0xfffffffffffffffd;
      v51 = (char **)0xffffffffffffffff;
      v49 = (char **)0xffffffffffffffff;
      v50 = 0;
      v58 = (char **)0xffffffffffffffff;
      v59 = (char **)0x2;
      v38 = a1;
label_10615e058:
      if (v49 != (char **)0xffffffffffffffff) {
        if (v52) {
          v36 = v63;
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictEBF_(v36);
            v36 = &v36[0x48];
            v52 = &v52[-1];
          } while (v52);
        }
        if (v49)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,(long)v49 * 0x48,8);
      }
      v56 = v55;
      if (v59 != (char **)0x2) { // branch-flip
        if (v59) { // branch-flip
          if ((void *)0x2 <= v84) {
            v37 = (long)v84 * 0x14;
            v41 = 1;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(void **)v85,v37,v41); // crossjump-dupe
          }
        }
        else if (2 <= (unsigned long)*(unsigned long *)&v86[8]) {
          v37 = *(unsigned long *)&v86[8] << 5;
          v41 = 8;
          *(void **)v85 = v84;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(void **)v85,v37,v41);
        }
      }
      else {
      }
      goto label_10615e20c;
    }
    v41 = CONCAT71(v129,v128);
    if (v4) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v17,v12,2);
    }
    v18 = v4 != '\0';
    v36 = (void *)__RINvXsbc_NtCs3D23YHuNlAj_7deltadb7historyNtB7_12WorktreeHeadNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v12,a1,&v18);
    memcpy(&v7,&v12,0x10);
    v54 = *(char ***)v12;
    v67 = v102;
    if (*(char ***)v12 == (char **)0xfffffffffffffffd) {
      v23 = "deltadb::history_checkpoint::HistoryCheckpointWorktreedeltadb::history_checkpoint::HistoryCheckpointdeltadb::history::HistoryIddeltadb::history_checkpoint::CheckpointScratchBufferdeltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
      v127 = 0x36;
      v21 = &v23;
      v134 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10943079a,&v21);
      v133 = SUB167(v7,9);
      v132 = SUB161(v7,8);
      v21 = (char **)0xffffffffffffffff;
      v38 = -0xb0;
      v40 = &v21;
      goto label_10615dfc0;
    }
    v66 = v105;
    v77 = v119;
    v78 = v120;
    v79 = v121;
    v80 = v122;
    v81 = v123;
    v69 = v111;
    v70 = v112;
    v71 = v113;
    v72 = v114;
    v73 = v115;
    v74 = v116;
    v75 = v117;
    v76 = v118;
    memcpy(&v10,&v109,0x10);
    memcpy(&v68,&v110,0x10);
    v57 = v107;
    v38 = v104;
    v64 = v108;
    if (v6 == 3) {
      v34 = 0;
      v5 = 0;
      v58 = (char **)0xffffffffffffffff;
      v59 = (char **)0x2;
      v51 = (char **)0xffffffffffffffff;
      v49 = (char **)0xffffffffffffffff;
      v45 = v43;
      v48 = v46;
label_10615dcfc:
      v97 = v91;
      v98 = v92;
      v100 = v94;
      v99 = v93;
      v119 = v77;
      v120 = v78;
      v121 = v79;
      v122 = v80;
      v123 = v81;
      v111 = v69;
      v112 = v70;
      v113 = v71;
      v114 = v72;
      v115 = v73;
      v116 = v74;
      v117 = v75;
      v118 = v76;
      memcpy(&v109,&v10,0x10);
      memcpy(&v110,&v68,0x10);
      memcpy(&v12,&v7,0x10);
      if (v58 != (char **)0xffffffffffffffff) {
        v129 = (undefined7)((unsigned long)v65 >> 8);
        v128 = (char)v65;
        v131 = (undefined7)((unsigned long)v55 >> 8);
        v130 = SUB81(v55,0);
        v13 = v58;
        if (v51 == (char **)0xffffffffffffffff) {
          v38 = __RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsi_0Bb_();
          *a0 = 2;
          a0[1] = v38;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(&v13);
          if (v58)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,(long)v58 * 0x78,8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12WorktreeHeadEBF_(v12);
          if ((v5) && (2 <= v62))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v62 << 5,8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictEEEB1y_(&v26);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag17RepositoryVersionEEB13_(&v27);
          return;
        }
        if (v59 == (char **)0x2) {
          v21 = v51;
          v38 = __RNCINvXs2f_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsj_0Bb_();
          *a0 = 2;
          a0[1] = v38;
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22HistoryCheckpointInodeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v21);
          if (v51)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,(long)v51 * 0x218,8);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtBK_5delta7DeltaIdEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(&v13);
          if (v58)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,(long)v58 * 0x78,8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12WorktreeHeadEBF_(v12);
          if ((v5) && (2 <= v62))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v62 << 5,8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictEEEB1y_(&v26);
          return;
        }
        v35 = v49 != (char **)0xffffffffffffffff;
        v1 = NULL;
        if (v35)
          v1 = v52;
        v2 = (void *)0x8;
        if (v35)
          v2 = v63;
        v3 = NULL;
        if (v35)
          v3 = v49;
        if (v5) {
          v124 = *(unsigned long *)v89;
          v125 = *(unsigned long *)&v89[8];
          v126 = v90;
        }
        else {
          v62 = 0;
          v61 = NULL;
          v124 = 0;
          v125 = 0;
          v126 = 0;
        }
        a0[0x2b] = CONCAT71(v94,v93);
        *(unsigned long *)((long)a0 + 0x149) = v91;
        *(unsigned long *)((long)a0 + 0x151) = CONCAT17(v93,v92);
        *(unsigned long *)v109 = SUB168(*(unsigned __int128 *)v10,0);
        *(unsigned long *)&v109[8] = SUB168(*(unsigned __int128 *)v10,8);
        *(unsigned long *)v110 = SUB168(*(unsigned __int128 *)v68,0);
        *(unsigned long *)&v110[8] = SUB168(*(unsigned __int128 *)v68,8);
        a0[0x19] = *(unsigned long *)v110;
        a0[0x1a] = *(unsigned long *)&v110[8];
        a0[0x1b] = v69;
        a0[0x1c] = v70;
        a0[0x1d] = v71;
        a0[0x1e] = v72;
        a0[0x1f] = v73;
        a0[0x20] = v74;
        a0[0x11] = v103;
        a0[0x12] = v104;
        a0[0x13] = v105;
        a0[0x14] = v106;
        a0[0x15] = v107;
        a0[0x16] = v108;
        *(unsigned int *)&a0[0x2c] = v95;
        *(unsigned int *)((long)a0 + 0x163) = CONCAT31(v96,((char *)&v95)[3]);
        a0[0x17] = *(unsigned long *)v109;
        a0[0x18] = *(unsigned long *)&v109[8];
        a0[0xf] = (long)v54;
        a0[0x10] = (long)v67;
        a0[0x21] = v75;
        a0[0x22] = v76;
        a0[0x23] = v77;
        a0[0x24] = v78;
        a0[0x25] = v79;
        a0[0x26] = v80;
        a0[8] = (long)v55;
        a0[9] = (long)v51;
        a0[10] = (long)v45;
        a0[2] = (long)*(unsigned long *)v85;
        a0[3] = *(unsigned long *)&v85[8];
        a0[4] = *(unsigned long *)v86;
        a0[5] = *(unsigned long *)&v86[8];
        a0[6] = (long)v58;
        a0[7] = (long)v65;
        *a0 = (long)v59;
        a0[1] = (long)v36;
        a0[0xb] = (long)v48;
        a0[0xc] = (long)v3;
        a0[0xd] = (long)v2;
        a0[0xe] = (long)v1;
        a0[0x27] = v81;
        a0[0x28] = (long)v56;
        *(char *)&a0[0x29] = v8;
        *(unsigned long *)((long)a0 + 0x167) = v41;
        ((char *)a0)[0x16f] = v9;
        a0[0x2e] = (long)v61;
        a0[0x2f] = v124;
        a0[0x30] = v125;
        a0[0x31] = v126;
        a0[0x32] = v62;
        return;
      }
      v37 = __RNCINvXs1J_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_26HistoryCheckpointMapObjectNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
      *a0 = 2;
      a0[1] = v37;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12WorktreeHeadEBF_(v12);
      v50 = 0;
      v58 = (char **)0xffffffffffffffff;
      v60 = v45;
      if (v5) {
label_10615e03c:
        if (2 <= v62)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v62 << 5,8);
      }
      goto label_10615e058;
    }
    if (v4) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v19,v12,3);
    }
    v20 = v4 != '\0';
    __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB16_5delta7DeltaIdEENtB6_9Versioned16decode_versionedRShEB16_(v12,a1,&v20);
    v36 = (void *)__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtB1M_5delta7DeltaIdEENtB5_5ErrorEINtB5_7ContextB1a_B32_E12with_contextNtNtB1f_6string6StringNCINvXs2f_NtB1M_18history_checkpointNtB4l_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB4l_23CheckpointHashingReaderEEs5_0EB1M_(&v21,v12);
    v2 = v134;
    v58 = v21;
    if (v21 == (char **)0xffffffffffffffff) {
      v51 = (char **)0xffffffffffffffff;
      v36 = v134;
label_10615e1f4:
      v56 = v55;
      goto label_10615e1fc;
    }
    v55 = v135;
    if ((unsigned int)v6 < 5) {
      v45 = v44;
      v48 = v47;
      v51 = (char **)0xffffffffffffffff;
label_10615dcf4:
      v65 = v2;
      v5 = 0;
      v49 = (char **)0xffffffffffffffff;
      v59 = (char **)0x2;
      goto label_10615dcfc;
    }
    v65 = v134;
    if (v4) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v22,v12,4);
    }
    v24 = v4 != '\0';
    __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22HistoryCheckpointInodeENtB6_9Versioned16decode_versionedRShEB15_(v12,a1,&v24);
    v36 = (void *)__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22HistoryCheckpointInodeENtB5_5ErrorEINtB5_7ContextB1a_B2Q_E12with_contextNtNtB1f_6string6StringNCINvXs2f_B1J_NtB1J_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB1J_23CheckpointHashingReaderEEs7_0EB1L_(&v21,v12);
    v45 = v134;
    v51 = v21;
    if (v21 == (char **)0xffffffffffffffff) {
      v36 = v134;
      goto label_10615e1f4;
    }
    v48 = v135;
    v29 = v21;
    v82 = v134;
    v83 = v135;
    if (v6 == 5) goto label_10615dcf4;
    v60 = v134;
    if (v4) {
      *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v25,v12,5);
    }
    v28 = v4 != '\0';
    __RINvXsE_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB6_17RepositoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBa_(v12,a1,&v28);
    __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag17RepositoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B2b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2f_NtB1g_18history_checkpointNtB3K_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3K_23CheckpointHashingReaderEEs9_0EB1g_(&v21,v12);
    v36 = v134;
    v59 = v21;
    if (v21 == (char **)0x2) goto label_10615e1f4;
    *(unsigned long *)&v85[8] = (unsigned long)v136;
    *(unsigned long *)v85 = (void *)v135;
    *(unsigned long *)&v86[8] = v138;
    *(unsigned long *)v86 = v137;
    v27 = v21;
    v84 = v134;
    if ((unsigned int)v6 < 7) {
      v5 = 0;
      v49 = (char **)0xffffffffffffffff;
      goto label_10615dcfc;
    }
    v39 = (void *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
    if (v39) { // branch-flip
label_10615e268:
      v63 = v39;
label_10615e270:
      *a0 = 2;
      a0[1] = (long)v63;
    }
    else {
      if (v6 == 7) {
label_10615e300:
        v5 = 0;
        v49 = (char **)0xffffffffffffffff;
        goto label_10615dcfc;
      }
      v39 = (void *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      if (v39) goto label_10615e268;
      if ((unsigned int)v6 < 9) goto label_10615e300;
      __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v12,a1);
      if (v12[0] == '\x01') {
        v63 = v102;
        goto label_10615e270;
      }
      if (v12[1] & 1) // branch-flip
        v49 = (char **)0xffffffffffffffff;
      else {
        if (v4) {
          *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v30,v12,8);
        }
        v31 = v4 != '\0';
        __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictENtB6_9Versioned16decode_versionedRShEB15_(v12,a1,&v31);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictENtB5_5ErrorEINtB5_7ContextB1a_B2t_E12with_contextNtNtB1f_6string6StringNCINvXs2f_NtB1L_18history_checkpointNtB3M_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3M_23CheckpointHashingReaderEEsb_0EB1L_(&v21,v12);
        v39 = v134;
        v49 = v21;
        v63 = v134;
        if (v21 == (char **)0xffffffffffffffff) goto label_10615e270;
        v52 = v135;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictEEEB1y_(&v26);
        v26 = v49;
        v87 = v39;
        v88 = v52;
      }
      if (v6 == 9) {
        v5 = 0;
        goto label_10615dcfc;
      }
      __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v12,a1);
      if (v12[0] != '\x01') {
        if (v12[1] & 1) // branch-flip
          v5 = 0;
        else {
          if (v4) {
            *(unsigned __int128 *)v12 = *(char (*)[16])&a2[1];
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v32,v12,9);
          }
          v33 = v4 != '\0';
          __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(v12,a1,&v33);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2f_NtB1e_18history_checkpointNtB3x_25HistoryCheckpointWorktreeNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB3x_23CheckpointHashingReaderEEsd_0EB1e_(&v21,v12);
          v61 = v134;
          if (v21 == (char **)0x1) goto label_10615e59c;
          *(unsigned long *)&v89[8] = (unsigned long)v136;
          *(unsigned long *)v89 = (unsigned long)v135;
          v62 = v138;
          v90 = v137;
          v5 = 1;
        }
        if (0xb <= (unsigned int)v6) {
          v53 = v6 - 10;
          do {
            v60 = v45;
            v37 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v37) {
              *a0 = 2;
              a0[1] = v37;
              v34 = 1;
              v50 = 1;
              if (v5) goto label_10615e03c;
              goto label_10615e058;
            }
            v53 -= 1;
          } while (v53);
        }
        goto label_10615dcfc;
      }
      v61 = v102;
label_10615e59c:
      *a0 = 2;
      a0[1] = (long)v61;
      if (v49 != (char **)0xffffffffffffffff) {
        if (v52) {
          v39 = v63;
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb5merge13MergeConflictEBF_(v39);
            v39 = &v39[0x48];
            v52 = &v52[-1];
          } while (v52);
        }
        if (v49)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,(long)v49 * 0x48,8);
      }
    }
    if (v59) { // branch-flip
      if ((void *)0x2 <= v36) {
        v37 = (long)v36 * 0x14;
        v41 = 1;
        v36 = *(unsigned long *)v85;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v37,v41); // crossjump-dupe
      }
    }
    else if (2 <= (unsigned long)*(unsigned long *)&v86[8]) {
      v37 = *(unsigned long *)&v86[8] << 5;
      v41 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v37,v41);
    }
    v50 = 1;
    v34 = 1;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22HistoryCheckpointInodeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v29);
  }
  else {
    v23 = "deltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
    v127 = 0x1c;
    *(char ***)v12 = &v23;
    v102 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,0x10942dccd,v12);
    v136 = (char *)v13;
    *(char ***)v12 = (char **)0xffffffffffffffff;
    v41 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v21,v12);
    v13 = (char **)0x1091c5ae2;
    v129 = 0;
    v128 = '6';
    v102 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(unsigned long **)v12 = (char **)&v13;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,0x109430877,v12);
    v136 = (char *)v41;
label_10615df20:
    *(unsigned long *)v12 = (char **)0xffffffffffffffff;
    v38 = -0x90;
    v40 = (char ***)v12;
label_10615dfc0:
    v51 = (char **)0xffffffffffffffff;
    v36 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&(&Stackfffffffffffffff0)[v38],v40);
    v54 = (char **)0xfffffffffffffffd;
    v58 = (char **)0xffffffffffffffff;
    v104 = a1;
label_10615e1fc:
    *a0 = 2;
    a0[1] = (long)v36;
    v34 = 1;
    v50 = 1;
    v38 = v104;
label_10615e20c:
    v55 = v56;
    v2 = v65;
    if (v51 == (char **)0xffffffffffffffff) goto label_10615e358;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint22HistoryCheckpointInodeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v29);
    v45 = v60;
  }
  if (v51)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,(long)v51 * 0x218,8);
label_10615e358:
  if (((bool)v34) && (v58 != (char **)0xffffffffffffffff)) {
    if (v55) {
      v36 = (void *)((long)v2 + 0x18);
      do {
        v37 = **(long **)&v36[-0x10];
        **(long **)&v36[-0x10] = v37 + -1;
        LORelease();
        if (v37 != 1) // branch-flip
          v42 = *(unsigned long *)v36;
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v36[-0x10]);
          v42 = *(unsigned long *)v36;
        }
        if (2 <= v42)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v36[8],v42 * 0x58,8);
        v36 = &v36[0x78];
        v55 = &v55[-1];
      } while (v55);
    }
    if (v58)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,(long)v58 * 0x78,8);
  }
  if (!(bool)v50)
    return;
  if ((long)v54 + 3UL <= 1)
    return;
  if (2 <= (long)v54 + 1UL)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v54,1);
  if ((unsigned long)(v38 - 1U) <= 0xfffffffffffffffd)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v38,1);
  if (v57 > 1) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v57 * 0x14,1);
    return;
  }
  return;
}
