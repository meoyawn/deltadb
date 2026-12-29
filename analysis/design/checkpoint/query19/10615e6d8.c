// Generated c pseudocode; not original source.
// Address: 0x10615e6d8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2s_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_22CheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned char *a0,unsigned long a1,char *a2)
{
  char v1; // w26
  undefined5 v2; // stack - 0x1c38 | x24 | x8 | x9
  char v3 [15]; // stack - 0x1508 | stack - 0x150c | stack - 0x1510 | stack - 0x1830
  char v4 [16]; // d0 | q0 | stack - 0x1860 | stack - 0x6f2 | stack - 0x6f3 | stack - 0x6f4 | stack - 0x6f8 | stack - 0x6ff | stack - 0x700
  char v5 [16]; // d0 | q0 | stack - 0x1bf0 | stack - 0x3e0 | stack - 0x6ec | stack - 0x6f0
  unsigned long v6; // d0 | stack - 0x1bf0
  unsigned long v7; // stack - 0x1be0 | x10 | x8
  char v8; // stack - 0x1bcf | stack - 0x1c24 | stack - 0x707 | w8
  char v9; // stack - 0x18a8 | stack - 0x1c30 | stack - 0x3f8 | stack - 0xa78 | w8 | w9
  unsigned char v10; // stack - 0x1bd0 | w19 | w8
  unsigned char v11; // stack - 0x708 | w23
  char v12; // stack - 0x1bd5 | stack - 0x704
  unsigned int v13; // stack - 0x1c20 | stack - 0x1c38 | stack - 0x3dc | stack - 0x6f8 | w24 | w9
  char v14; // stack - 0x1c30 | stack - 0x1c38 | stack - 0x6f4 | w28 | w8 | w9
  char v15 [15]; // stack - 0x3df
  unsigned int v16; // stack - 0x1bcc | stack - 0x3dc | w19 | w9
  char v17 [3]; // q0 | stack - 0x11c1 | stack - 0x1840 | stack - 0x3e0 | stack - 0x706 | stack - 0x707 | stack - 0x708 | stack - 0xb1 | stack - 0xd98 | stack - 0xdc1 | stack - 0xf39 | w8 | x21 | x8
  char v18 [16]; // stack - 0x1889
  unsigned char v19; // stack - 0x3e0 | stack - 0x708 | w23 | w8
  char v20; // stack - 0x188a | tmpzr | w8 | zr
  unsigned int v21; // stack - 0x11d4 | stack - 0x11e4 | w10
  char v22 [16]; // stack - 0x1878
  char v23; // stack - 0x1879 | w23
  char v24 [16]; // q0 | stack - 0x1840
  char *v25; // stack - 0x1c50 | stack - 0x3e0 | stack - 0xd88 | x25 | x8 | x9
  unsigned char v26; // stack - 0x1bd0 | stack - 0x3cc | stack - 0x3e0 | w19 | w8 | w9
  char v27 [16]; // q0 | stack - 0xb1
  char v28 [16]; // stack - 0xa0
  char *v29; // stack - 0xa10
  char v30 [16]; // q0 | stack - 0x11c1
  char v31 [16]; // stack - 0x11b0
  char v32 [16]; // q0 | stack - 0xf39
  char v33 [16]; // stack - 0xf28
  char v34 [16]; // q0 | stack - 0xdc1
  char v35 [16]; // stack - 0xdb0
  char v36 [16]; // q0 | stack - 0xd98
  char v37 [16]; // stack - 0xa58
  char v38 [268]; // stack - 0x1308
  unsigned int v39; // stack - 0x6e8
  char v40 [456]; // stack - 0x14e8
  char v41 [456]; // stack - 0x5c0
  char v42; // stack - 0x11b1 | w8
  char v43; // stack - 0xf29 | w8
  char v44; // stack - 0xdb1 | w8
  char v45; // stack - 0xa59 | w8
  char v46 [16]; // stack - 0xa40
  char v47; // stack - 0xa1 | w8
  char v48 [16]; // stack - 0xf10
  char v49; // stack - 0xf11 | w23
  char v50 [271]; // stack - 0xf00
  unsigned int v51; // stack - 0x1c20 | stack - 0x1c38 | stack - 0x6f8 | w24 | w9
  char *v52; // stack - 0xd78 | x8
  char v53 [16]; // stack - 0xdf0
  char v54; // stack - 0xa41 | w24
  unsigned char v55; // stack - 0x1c20 | stack - 0x700 | w26 | w8
  char *v56; // stack - 0x3d8 | stack - 0xd80 | x24 | x8 | x9
  char v57 [457]; // stack - 0xc50
  char v58 [16]; // stack - 0x1188
  char v59; // stack - 0x1189 | w23
  char v60 [16]; // stack - 0x1170
  char v61; // stack - 0xdf1 | w8
  char v62 [4]; // stack - 0x3d0
  char v63; // stack - 0x1171 | w8
  char v64 [256]; // stack - 0x1160
  char v65 [271]; // stack - 0x1048
  char v66 [256]; // stack - 0xd70
  unsigned long v67; // d0 | stack - 0x1320 | stack - 0x1640
  char v68 [264]; // stack - 0x1620
  char v69 [456]; // stack - 0x1808
  char *v70; // stack - 0x1bb8 | x2 | x8
  char *v71; // stack - 0x1bc8 | stack - 0x1c48 | x21 | x8 | x9
  char v72 [264]; // stack - 0x1ba8
  char v73 [457]; // stack - 0x1a80
  char *v74; // stack - 0x1bc0 | stack - 0x1c38 | x1 | x8
  char v75 [16]; // stack - 0x11f4
  char v76; // stack - 0x11f5 | w8
  unsigned char v77; // stack - 0x11c2 | stack - 0x3cc | w9
  char v78 [40]; // stack - 0x88
  char *v79; // stack - 0x1bc8 | stack - 0x1c38 | stack - 0x1c48 | stack - 0x1c50 | stack - 0x3e0 | stack - 0xd88 | x0 | x21 | x25 | x8 | x9
  char **v80; // x0
  long v81; // x0
  unsigned char v82; // stack - 0x1c3c | w25 | w9
  unsigned int v83; // stack - 0x1c18 | w23 | w24 | w8 | w9
  unsigned long v84; // x9
  unsigned long v85; // stack - 0x1c08 | stack - 0x6e0 | x12 | x19 | x21 | x27 | x9
  unsigned int v86; // stack - 0x1bf4 | w10 | w23 | w8
  int v87; // w19 | w23 | w24
  unsigned char *v88; // stack - 0x1c00 | x23
  unsigned char v89; // stack - 0x1a98 | stack - 0x1c20 | stack - 0x5d8 | stack - 0x700 | stack - 0xc68 | w26 | w8
  unsigned char v90; // stack - 0x1c20 | stack - 0x700 | w28 | w8
  char *v91; // stack - 0x1c60 | stack - 0x5e0 | stack - 0xc70 | x0 | x23 | x8
  char *v92; // stack - 0x1c58 | stack - 0x3d8 | stack - 0xd78 | stack - 0xd80 | x24 | x8 | x9
  char *v93; // stack - 0x1c50 | stack - 0x3d8 | stack - 0x6f0 | stack - 0xd80 | stack - 0xd88 | x0 | x10 | x19 | x21 | x23 | x28 | x8 | x9
  char *v94; // stack - 0x1c48 | x8 | x9
  char *v95; // stack - 0x1c38 | x8
  unsigned long v96; // stack - 0x1c18 | stack - 0x3d8 | x0 | x24
  unsigned long v97; // stack - 0x1c10 | x0 | x11 | x19
  unsigned char *v98; // stack - 0x1c00 | x23 | x8
  unsigned long v99; // q0 | stack - 0x1be8
  unsigned int v100; // stack - 0x1bd8 | w10
  undefined3 v101; // stack - 0x1bd4
  char v102; // stack - 0x1bcf | stack - 0x1c24 | stack - 0x707 | w8
  char v103; // stack - 0x1bce
  char v104; // stack - 0x1bcd | stack - 0x3dd | w9
  unsigned short v105; // stack - 0x1bcc
  unsigned short v106; // stack - 0x1514 | stack - 0x1bca | w8
  char *v107; // stack - 0x1bb0 | stack - 0x1c58 | stack - 0x3d8 | stack - 0xd78 | stack - 0xd80 | x0 | x24 | x8 | x9
  char *v108; // stack - 0x1aa0 | stack - 0x1c60 | stack - 0x5e0 | stack - 0xc70 | x0 | x23 | x8
  unsigned char v109; // stack - 0x1a98 | stack - 0x1c20 | stack - 0x5d8 | stack - 0x700 | stack - 0xc68 | w8
  unsigned long v110; // d0 | stack - 0x1640 | stack - 0x1a97
  undefined7 v111; // stack - 0x1638 | stack - 0x1a8f
  char v112; // stack - 0x1631 | stack - 0x1a88
  undefined7 v113; // stack - 0x1630 | stack - 0x1a87
  undefined7 v114; // stack - 0x1818 | stack - 0x18b7
  char v115; // stack - 0x1811 | stack - 0x18b0
  undefined7 v116; // stack - 0x1810 | stack - 0x18af
  char v117; // stack - 0x18a8 | stack - 0x1c30 | stack - 0x3f8 | stack - 0xa78 | w8 | w9
  char v118 [15]; // stack - 0x1830 | stack - 0x18a7
  char v119; // stack - 0x1821 | stack - 0x1898
  undefined7 v120; // stack - 0x1820 | stack - 0x1897
  unsigned int v121; // stack - 0x1868 | w10
  undefined3 v122; // stack - 0x1864
  unsigned long v123; // stack - 0x1850 | x10 | x8
  char v124; // stack - 0x1501 | stack - 0x1821
  undefined7 v125; // stack - 0x1500 | stack - 0x1820
  undefined7 v126; // stack - 0x14f8 | stack - 0x1818
  char v127; // stack - 0x14f1 | stack - 0x1811
  undefined7 v128; // stack - 0x14f0 | stack - 0x1810
  undefined7 v129; // stack - 0x1318 | stack - 0x1638
  char v130; // stack - 0x1311 | stack - 0x1631
  undefined7 v131; // stack - 0x1310 | stack - 0x1630
  unsigned int v132; // stack - 0x11fc | stack - 0x1518 | stack - 0x1bce | stack - 0x90 | stack - 0xa48 | stack - 0xda0 | w8 | w9
  unsigned short v133; // stack - 0x11f8 | stack - 0x1514 | stack - 0x702 | stack - 0x8c | stack - 0xa44 | stack - 0xd9c | w8 | w9
  unsigned int v134; // stack - 0x1510
  unsigned int v135; // stack - 0x1509 | stack - 0x150c
  undefined7 v136; // stack - 0x1508 | stack - 0xa6f
  char v137; // stack - 0x1501 | stack - 0xa68
  undefined7 v138; // stack - 0x1500 | stack - 0xa67
  undefined7 v139; // stack - 0x14f8 | stack - 0x3f7 | stack - 0xa87
  char v140; // stack - 0x14f1 | stack - 0x3f0 | stack - 0xa80
  undefined7 v141; // stack - 0x14f0 | stack - 0x3ef | stack - 0xa7f
  unsigned long v142; // d0 | stack - 0x11a0 | stack - 0x1320 | stack - 0x5d7 | stack - 0xc67 | stack - 0xde0
  undefined7 v143; // stack - 0x1198 | stack - 0x1318 | stack - 0x5cf | stack - 0xc5f | stack - 0xdd8
  char v144; // stack - 0x1191 | stack - 0x1311 | stack - 0x5c8 | stack - 0x6f0 | stack - 0xc58 | stack - 0xdd1
  undefined7 v145; // stack - 0x1190 | stack - 0x1310 | stack - 0x5c7 | stack - 0xc57 | stack - 0xdd0
  unsigned int v146; // stack - 0x1050 | stack - 0x1178 | stack - 0x11fc | stack - 0x90 | stack - 0xa48 | stack - 0xda0 | stack - 0xf18 | w8 | w9
  unsigned short v147; // stack - 0x104c | stack - 0x1174 | stack - 0x11f8 | stack - 0x702 | stack - 0x8c | stack - 0xa44 | stack - 0xd9c | stack - 0xf14 | w8 | w9
  undefined3 v148; // stack - 0x11e0
  unsigned int v149; // stack - 0x11cc | stack - 0x11dc | w10
  undefined3 v150; // stack - 0x11d8
  unsigned int v151; // stack - 0x11d4 | stack - 0x11e4 | w10 | w8
  undefined3 v152; // stack - 0x11d0 | stack - 0x11e0
  unsigned int v153; // stack - 0x11cc | stack - 0x11dc | w10 | w8
  undefined3 v154; // stack - 0x11c8 | stack - 0x11d8
  unsigned long v155; // d0 | stack - 0x11a0
  char v156 [7]; // stack - 0x1198 | stack - 0x6f2 | stack - 0x6f3 | stack - 0x6f4
  char v157; // stack - 0x1191 | stack - 0x6f0
  undefined7 v158; // stack - 0x1190
  unsigned int v159; // stack - 0x1178 | w8
  unsigned short v160; // stack - 0x1174 | stack - 0x702 | w8
  unsigned long v161; // stack - 0x1060
  unsigned int v162; // stack - 0x1050 | stack - 0x1178 | w8
  unsigned short v163; // stack - 0x104c | stack - 0x1174 | stack - 0x702 | w8
  unsigned int v164; // stack - 0xf18 | w8
  unsigned short v165; // stack - 0x702 | stack - 0xf14 | w8
  unsigned long v166; // d0 | stack - 0xde0
  char v167 [7]; // stack - 0x6f2 | stack - 0x6f3 | stack - 0x6f4 | stack - 0xdd8
  char v168; // stack - 0x6f0 | stack - 0xdd1
  undefined7 v169; // stack - 0xdd0
  unsigned int v170; // stack - 0xda0 | w8 | w9
  unsigned short v171; // stack - 0x702 | stack - 0xd9c | w8 | w9
  char *v172; // stack - 0xc70 | x8
  unsigned char v173; // stack - 0x1c20 | stack - 0x700 | stack - 0xc68 | w8
  unsigned long v174; // d0 | stack - 0xc67
  undefined7 v175; // stack - 0xc5f
  char v176; // stack - 0xc58
  undefined7 v177; // stack - 0xc57
  undefined7 v178; // stack - 0xa87
  char v179; // stack - 0xa80
  undefined7 v180; // stack - 0xa7f
  char v181; // stack - 0x1c30 | stack - 0x3f8 | stack - 0xa78 | w8 | w9
  unsigned long v182; // d0 | stack - 0x1510 | stack - 0xa30 | stack - 0xa77
  undefined7 v183; // stack - 0xa28 | stack - 0xa6f
  char v184; // stack - 0xa21 | stack - 0xa68
  undefined7 v185; // stack - 0xa20 | stack - 0xa67
  unsigned int v186; // stack - 0xa48 | w8
  unsigned short v187; // stack - 0x702 | stack - 0xa44 | w8
  unsigned long v188; // stack - 0xa30
  undefined7 v189; // stack - 0x3ef | stack - 0xa28
  char v190; // stack - 0x3e8 | stack - 0xa21
  undefined7 v191; // stack - 0xa20
  unsigned long v192; // stack - 0xa08
  char v193; // stack - 0x1c24 | stack - 0x707 | w8
  char v194; // stack - 0x706
  char v195; // stack - 0x3dd | stack - 0x705 | w9
  char v196; // stack - 0x1bd5 | stack - 0x704
  char v197; // stack - 0x703
  unsigned short v198; // stack - 0x702 | w8
  undefined7 v199; // stack - 0x6ff
  char v200; // stack - 0x1c30 | stack - 0x1c38 | stack - 0x6f4 | w28 | w8 | w9
  char v201; // stack - 0x6f3
  unsigned short v202; // stack - 0x6f2
  unsigned int v203; // stack - 0x1191 | stack - 0x6f0 | stack - 0xdd1
  unsigned int v204; // stack - 0x11d9 | stack - 0x6ec | w8
  unsigned int v205; // stack - 0x11e1 | stack - 0x1865 | stack - 0x6e4 | w8 | w9
  unsigned long v206; // stack - 0x1c08 | stack - 0x6e0 | x12 | x21 | x27 | x9
  char *v207; // stack - 0x5e0 | x8
  unsigned char v208; // stack - 0x1c20 | stack - 0x5d8 | w8
  unsigned long v209; // d0 | stack - 0x5d7
  undefined7 v210; // stack - 0x5cf
  char v211; // stack - 0x5c8
  undefined7 v212; // stack - 0x5c7
  char v213; // stack - 0x1c30 | stack - 0x1c64 | stack - 0x3f8 | w28 | w8 | w9
  undefined7 v214; // stack - 0x3f7
  char v215; // stack - 0x3f0
  undefined7 v216; // stack - 0x3ef
  unsigned int v217; // stack - 0x3e8 | stack - 0xa21
  unsigned int v218; // stack - 0x150d | stack - 0x3e4 | w8
  char v219; // stack - 0x3dd | stack - 0x705 | w9
  char v220 [12]; // stack - 0x1bcc | stack - 0x3dc | stack - 0x702 | stack - 0x703 | stack - 0x704 | w19 | w9
  void *v221; // stack - 0x3d8 | stack - 0x6ff | stack - 0x700 | x0 | x10
  unsigned char v222; // stack - 0x3cc | w9
  unsigned char v223; // stack - 0x3cb | w8
  unsigned int v224; // stack - 0x90 | w8 | w9
  unsigned short v225; // stack - 0x702 | stack - 0x8c | w8 | w9
  
  v161 = 0;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(v17,a1);
  v16 = v220;
  if (v17[0] != 0xff) {
    v103 = SUB161(*(unsigned __int128 *)v17,2);
    v102 = SUB161(*(unsigned __int128 *)v17,1);
    v104 = v219;
    v26 = v17[0];
    v106 = SUB162(*(unsigned __int128 *)v17,6);
    v105 = SUB162(*(unsigned __int128 *)v17,4);
    v71 = (char *)v221;
    *(unsigned long *)&a0[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v26);
    *a0 = 2;
    return;
  }
  v26 = v17[0];
  if (!v220) {
    *(unsigned long *)&a0[8] = __RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0Bb_();
    *a0 = 2;
    goto label_10615fbd4;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v17 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v18,v17,0);
  }
  v20 = v1 == '\x01';
  __RINvXs13_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB7_21RepositoryFileVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBb_(&v19,a1,&v20);
  v12 = v196;
  v11 = v19;
  v88 = (unsigned char *)(unsigned long)v19;
  v86 = v19;
  if (v86 != 2) { // branch-flip
    v90 = (unsigned char)&v21;
    v101 = (undefined3)(CONCAT22(v198,CONCAT11(v197,v196)) >> 8);
    v100 = CONCAT13(v196,CONCAT12(v195,CONCAT11(v194,v193)));
    v6 = CONCAT26(v202,CONCAT15(v201,CONCAT14(v200,v51)));
    *(unsigned int *)&v5[8] = v203;
    *(unsigned long *)v5 = v6;
    *(unsigned int *)&v5[0xc] = v204;
    v97 = CONCAT71(v199,v55);
    v7 = CONCAT44(v205,v39);
    v85 = v206;
    if (v16 == 1) {
      v82 = 2;
      v89 = 2;
label_10615fa2c:
      v79 = v71;
      v10 = v26;
      if (v82 == 2) {
        *(unsigned long *)&a0[8] = __RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs8_0Bb_();
        *a0 = 2;
        if ((v86) && (2 <= v206))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v206 << 5,8);
label_10615fbd4:
        if (v26 == 0xff)
          return;
        if (v26 < 2) {
          if (v26) { // branch-flip
            if (v26 != 1)
              return;
          }
          else if (!v70)
            return;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
          return;
        }
        if (v26 == 2) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v71);
          return;
        }
        if (v26 == 4) {
          (**(void **)&v71[0x20])(v107,v74,v70);
          return;
        }
        if (v26 == 5) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
          return;
        }
        return;
      }
      if (v26 != 0xff) {
        if (v89 != 2) { // branch-flip
          v154 = v150;
          v153 = v149;
          v152 = v148;
          v151 = v21;
        }
        else {
          v88 = NULL;
          a2 = NULL;
          v96 = NULL;
          v89 = 1;
          v90 = 2;
        }
        *a0 = v11;
        *(unsigned int *)&a0[1] = v100;
        *(unsigned int *)&a0[4] = CONCAT31(v101,v12);
        *(unsigned long *)&a0[8] = v97;
        v99 = SUB168(*(unsigned __int128 *)v5,8);
        *(unsigned long *)&a0[0x10] = v6;
        *(unsigned long *)&a0[0x18] = v99;
        *(unsigned long *)&a0[0x20] = v7;
        *(unsigned long *)&a0[0x28] = v206;
        *(unsigned long *)&a0[0x60] = *(unsigned long *)v4;
        *(unsigned long *)&a0[0x68] = *(unsigned long *)&v4[8];
        *(unsigned long *)&a0[0x70] = v123;
        *(unsigned int *)&a0[0x79] = v121;
        *(unsigned int *)&a0[0x7c] = CONCAT31(v122,((char *)&v121)[3]);
        *(unsigned int *)&a0[0x81] = *(unsigned int *)((unsigned long)&v26 | 1);
        *(unsigned int *)&a0[0x84] = *(unsigned int *)((long)(unsigned int *)((unsigned long)&v26 | 1) + 3);
        memcpy(&a0[0x90],&v74,0x330);
        *(void **)&a0[0x30] = v96;
        a0[0x38] = v89;
        *(char **)&a0[0x41] = a2;
        *(unsigned char **)&a0[0x39] = v88;
        *(unsigned int *)&a0[0x49] = v153;
        *(unsigned int *)&a0[0x4c] = CONCAT31(v154,((char *)&v153)[3]);
        a0[0x50] = v90;
        *(unsigned int *)&a0[0x51] = v151;
        *(unsigned int *)&a0[0x54] = CONCAT31(v152,((char *)&v151)[3]);
        *(unsigned char **)&a0[0x58] = v98;
        a0[0x78] = v82;
        a0[0x80] = v10;
        *(char **)&a0[0x88] = v79;
        return;
      }
      *(unsigned long *)&a0[8] = __RNCINvXs1Y_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29HistoryCheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs6_0Bb_();
      *a0 = 2;
      if (!v86)
        return;
      if (v206 <= 1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v85 << 5,8); // return-dupe
      return;
    }
    if (v1) {
      *(unsigned __int128 *)v17 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v22,v17,1);
    }
    v23 = v1 != '\0';
    __RINvXsB_NtCs3D23YHuNlAj_7deltadb9file_treeINtB6_12ModeRegisterNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v19,a1,&v23);
    v82 = v39;
    v98 = (unsigned char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
    if (v82 == 2) {
      v29 = "deltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
      v192 = 0x33;
      *(char ***)v17 = &v29;
      v221 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v25,0x109430b92,v17);
      *(unsigned long *)v17 = (char **)0xffffffffffffffff;
      v96 = (unsigned long)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v25,v17);
      v88 = (unsigned char *)(unsigned long)v86;
      goto label_10615fe64;
    }
    memcpy(&v4[1],&v199,7);
    v4[0] = v55;
    *(unsigned int *)&v4[8] = v51;
    v4[0xc] = v200;
    v4[0xd] = v201;
    *(unsigned short *)&v4[0xe] = v202;
    v123 = CONCAT44(v204,v203);
    v122 = (undefined3)((unsigned int)v205 >> 8);
    v121._0_3_ = (undefined3)((unsigned int)v39 >> 8);
    ((char *)&v121)[3] = (char)v205;
    if (v16 < 3) {
      v89 = 2;
      v88 = v98;
      goto label_10615fa2c;
    }
    if (v1) {
      *(unsigned __int128 *)v17 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v24,v17,2);
    }
    __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(v17,a1);
    if (v223 == 2) {
      v93 = (void *)*(char **)v17;
      goto label_10615fdfc;
    }
    v77 = v222;
    v83 = v222;
    v96 = (unsigned long)CONCAT44(((unsigned int *)&v96)[1],v83);
    if (3 <= v83) { // branch-flip
      if (4 < v222) {
        if (v222 != 5) { // branch-flip
          if ((v222 == 6) && (!(v223 & 1))) {
            if (v1) {
              memcpy(&v17,&v24,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v27,v17,6);
            }
            __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v19,a1);
            if (v19 == 0xff) {
              v87 = CONCAT22(v198,CONCAT11(v197,v196));
              if (v87) { // branch-flip
                if (v1) {
                  memcpy(&v17,&v27,0x10);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v28,v17,0);
                }
                v47 = v1 != '\0';
                __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v47);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3l_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsz_0EB1e_(&v19,v17);
                if (v19 == 1) goto label_10615f4cc;
                v8 = v193;
                v224 = CONCAT13(v197,CONCAT12(v196,CONCAT11(v195,v194)));
                v225 = v198;
                v94 = (char *)CONCAT71(v199,v55);
                v2 = CONCAT14(v200,v51);
                do {
                  v87 -= 1;
                  if (!v87) {
                    v146 = v224;
                    v147 = v225;
                    goto label_10615f150;
                  }
                  v79 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                } while (!v79);
label_10615f130:
                v93 = (void *)v79;
              }
              else {
                v93 = (void *)__RNCINvXs24_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEsa_0Bb_();
              }
              goto label_10615fdfc;
            }
label_10615f19c:
            memcpy(&v5,&v17,0x10);
            v17[2] = v194;
            v17[1] = v193;
            v219 = v195;
            v220 = SUB1612(*(unsigned __int128 *)v5,4);
            memcpy(&v15,&v17[1],0xf);
            ((char *)&v220)[1] = v197;
            *(char *)&v220 = v196;
            ((unsigned short *)&v220)[1] = v198;
            v13 = v220;
            memcpy((char *)&v221 + 1,&v199,7);
            *(unsigned char *)&v221 = v55;
            v6 = (unsigned long)v221;
            v17[0] = v19;
            *(unsigned __int128 *)v17 = CONCAT151(v15,v17[0]);
            *(unsigned long *)v17 = (unsigned long)CONCAT44(v13,*(unsigned int *)v17);
            *(unsigned __int128 *)v17 = CONCAT88(v6,*(unsigned long *)v17);
            v93 = (void *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v17);
            goto label_10615fdfc;
          }
        }
        else if (!(v223 & 1)) {
          if (v1) {
            memcpy(&v17,&v24,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v36,v17,5);
          }
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v19,a1);
          if (v19 != 0xff) goto label_10615f19c;
          v83 = CONCAT22(v198,CONCAT11(v197,v196));
          v181 = '\x02';
          if (v83) { // branch-flip
            if (v1) {
              memcpy(&v17,&v36,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v37,v17,0);
            }
            v45 = v1 != '\0';
            __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v45);
            __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3l_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsm_0EB1e_(&v19,v17);
            if (v19 != 1) { // branch-flip
              v14 = v200;
              v13 = v51;
              v8 = v193;
              v186 = CONCAT13(v197,CONCAT12(v196,CONCAT11(v195,v194)));
              v187 = v198;
              v94 = (char *)CONCAT71(v199,v55);
              if (v83 == 1) {
label_10615f3ac:
                if (v181 != '\x02') {
                  v93 = (void *)v25;
                  v9 = v181;
label_10615f3c4:
                  v2 = CONCAT14(v14,v13);
                  v92 = v56;
                  memcpy(v38,&v52,0x108);
                  v142 = v174;
                  v143 = v175;
                  v91 = v172;
                  v145 = v177;
                  v144 = v176;
                  memcpy(v40,v57,0x1c8);
                  v139 = v178;
                  v141 = v180;
                  v140 = v179;
                  v135 = (unsigned int)((unsigned long)v182 >> 0x20);
                  v134 = (unsigned int)v182;
                  v136 = v183;
                  v138 = v185;
                  v137 = v184;
                  v146 = v186;
                  v147 = v187;
label_10615f6b4:
                  v95 = (char *)(unsigned long)v2;
                  v89 = v173;
                  goto label_10615f878;
                }
                v93 = (char *)__RNCINvXs2o_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_23CheckpointScratchBufferNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsi_0Bb_();
                goto label_10615ffdc;
              }
              if (v1) {
                memcpy(&v17,&v36,0x10);
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v46,v17,1);
              }
              v54 = v1 != '\0';
              __RINvXsl_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtB8_7storage16StorageAllocatorENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(v17,a1,&v54);
              __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtB1f_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B2H_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1f_18history_checkpointNtB4g_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsu_0EB1f_(&v19,v17);
              v93 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
              if (v213 != '\x02') {
                memcpy(&v29,&v55,0x308);
                v188 = CONCAT17(v215,v214);
                v189 = v216;
                v191 = (undefined7)(CONCAT44(v218,v217) >> 8);
                v190 = (char)v217;
                if (v181 != '\x02')
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v25);
                v25 = (char *)v93;
                memcpy(&v56,&v29,0x308);
                v181 = v213;
                v183 = v189;
                v182 = v188;
                v185 = v191;
                v184 = v190;
                v9 = v213;
                if (3 <= v83) {
                  v87 = v83 - 2;
                  do {
                    v93 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                    if (v93) goto label_10615ff28;
                    v87 -= 1;
                  } while (v87);
                  goto label_10615f3ac;
                }
                goto label_10615f3c4;
              }
            }
            else {
              v93 = (char *)CONCAT71(v199,v55);
            }
          }
          else {
            v93 = (char *)__RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
          }
label_10615ff28:
          if (v181 == '\x02') goto label_10615ffdc;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v25);
          goto label_10615fdfc;
        }
        goto label_10615ffe4;
      }
      if (v222 != 3) { // branch-flip
        if ((v222 != 4) || (v223 & 1)) goto label_10615ffe4;
        if (v1) {
          memcpy(&v17,&v24,0x10);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v25 + 1,v17,4);
        }
        v25 = (char *)CONCAT71(SUB87(v25,1),v1 != '\0');
        __RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(v17,a1,&v25);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB5_5ErrorEINtB5_7ContextB1a_B1K_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB3j_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsp_0EB3l_(&v19,v17);
        v94 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
        v79 = (char *)CONCAT71(v199,v55);
        if (v94) {
          v9 = '\0';
          v8 = '\0';
          v93 = (char *)CONCAT26(v202,CONCAT15(v201,CONCAT14(v200,v51)));
          v92 = (char *)CONCAT44(v204,v203);
          v95 = v79;
          v89 = 0;
          goto label_10615f878;
        }
label_10615f4c4:
        v93 = (void *)v79;
      }
      else {
        if (v223 & 1) goto label_10615ffe4;
        if (v1) {
          memcpy(&v17,&v24,0x10);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v34,v17,3);
        }
        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v19,a1);
        if (v19 != 0xff) goto label_10615f19c;
        v87 = CONCAT22(v198,CONCAT11(v197,v196));
        if (v87) { // branch-flip
          if (v1) {
            memcpy(&v17,&v34,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v35,v17,0);
          }
          v44 = v1 != '\0';
          __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v44);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3l_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsm_0EB1e_(&v19,v17);
          if (v19 != 1) {
            v8 = v193;
            v170 = CONCAT13(v197,CONCAT12(v196,CONCAT11(v195,v194)));
            v171 = v198;
            v94 = (char *)CONCAT71(v199,v55);
            v2 = CONCAT14(v200,v51);
            do {
              v87 -= 1;
              if (!v87) {
                v146 = v170;
                v147 = v171;
label_10615f150:
                v173 = 0;
                v9 = '\0';
                goto label_10615f6b4;
              }
              v79 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            } while (!v79);
            goto label_10615f130;
          }
label_10615f4cc:
          v93 = (void *)CONCAT71(v199,v55);
        }
        else {
          v93 = (void *)__RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
        }
      }
label_10615fdfc:
      v25 = "deltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
      v56 = (char *)0x33;
      *(unsigned long **)v17 = (unsigned long *)&v25;
      v221 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v19,0x109430bc6,v17);
      v204 = (unsigned int)((unsigned long)v93 >> 0x20);
      v203 = SUB84(v93,0);
      *(unsigned long *)v17 = (char **)0xffffffffffffffff;
      v96 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v19,v17);
    }
    else {
      if (!v83) {
        if (v223 & 1) goto label_10615ffe4;
        if (v1) {
          memcpy(&v17,&v24,0x10);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v30,v17,0);
        }
        __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v19,a1);
        if (v19 != 0xff) goto label_10615f19c;
        v83 = CONCAT22(v198,CONCAT11(v197,v196));
        v25 = NULL;
        if (v83) { // branch-flip
          if (v1) {
            memcpy(&v17,&v30,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v31,v17,0);
          }
          v42 = v1 != '\0';
          __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v42);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_5ErrorEINtB5_7ContextB1a_B1O_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3n_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0EB1e_(&v19,v17);
          v89 = v55;
          v91 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
          v93 = (void *)v91;
          if (v55 != 2) {
            v156[3] = v200;
            v156._0_3_ = (undefined3)((unsigned int)v51 >> 8);
            v156[4] = v201;
            *(unsigned short *)&v156[5] = v202;
            v155 = CONCAT17((char)v51,v199);
            v158 = (undefined7)(CONCAT44(v204,v203) >> 8);
            v157 = (char)v203;
            if (v83 != 1) { // branch-flip
              __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v17,a1);
              if (v17[0] == '\x01') {
label_10615ff10:
                v93 = v221;
                goto label_10615ffb4;
              }
              if (v17[1] & 1) { // branch-flip
                v95 = NULL;
                v8 = '\x02';
              }
              else {
                if (v1) {
                  memcpy(&v17,&v30,0x10);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v58,v17,1);
                }
                v59 = v1 != '\0';
                __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidENtB6_9Versioned16decode_versionedRShEB1a_(v17,a1,&v59);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidENtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1A_18history_checkpointNtB3I_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0EB1A_(&v19,v17);
                if (v19 == 1) {
                  v93 = (char *)CONCAT71(v199,v55);
                  goto label_10615ffb4;
                }
                v159 = CONCAT13(v197,CONCAT12(v196,CONCAT11(v195,v194)));
                v160 = v198;
                v94 = (char *)CONCAT71(v199,v55);
                v95 = (char *)(unsigned long)CONCAT15(v201,CONCAT14(v200,v51));
                v8 = v193;
              }
              if (3 <= v83) {
                __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v17,a1);
                if (v17[0] == '\x01') goto label_10615ff10;
                if (!(v17[1] & 1)) {
                  if (v1) {
                    memcpy(&v17,&v30,0x10);
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v60,v17,2);
                  }
                  v63 = v1 != '\0';
                  __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtB1b_5delta7DeltaIdNtNtB1b_7storage16StorageAllocatorEENtB6_9Versioned16decode_versionedRShEB1b_(v17,a1,&v63);
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtB1B_5delta7DeltaIdNtNtB1B_7storage16StorageAllocatorEENtB5_5ErrorEINtB5_7ContextB1a_B3o_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1B_18history_checkpointNtB4X_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0EB1B_(&v19,v17);
                  v93 = (char *)CONCAT71(v199,v55);
                  if (CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19)))))) == 1) {
                    goto label_10615ffb4;
                  }
                  memcpy(v64,&v51,0x110);
                  if ((v25) && (v56))
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v56);
                  v25 = (char *)0x1;
                  v56 = (char *)v93;
                  memcpy(&v52,v64,0x110);
                }
                for (v87 = v83 - 3; v87; v87 = v87 + -1) {
                  v93 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                  if (v93) goto label_10615ffb4;
                }
              }
              if (v8 == '\x02') goto label_10615f7e8;
              v162 = v159;
              v163 = v160;
            }
            else {
label_10615f7e8:
              v95 = NULL;
              v8 = '\0';
            }
            if (v25 != (char *)0x1) // branch-flip
              v93 = NULL;
            else {
              v92 = v52;
              v93 = (void *)v56;
              memcpy(v65,v66,0x108);
            }
            v142 = v155;
            memcpy(&v143,&v156,7);
            v145 = v158;
            v144 = v157;
            v146 = v162;
            v147 = v163;
            memcpy(v38,v65,0x108);
            v9 = '\0';
            goto label_10615f878;
          }
        }
        else {
          v93 = (char *)__RNCINvXs24_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_39HistoryCheckpointWorktreeFileRefContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs9_0Bb_();
        }
label_10615ffb4:
        if ((v25) && (v56))
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v56);
label_10615ffdc:
        goto label_10615fdfc;
      }
      if (v83 == 1) {
        if (!(v223 & 1)) {
          if (v1) {
            memcpy(&v17,&v24,0x10);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v32,v17,1);
          }
          __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v19,a1);
          if (v19 != 0xff) goto label_10615f19c;
          v83 = CONCAT22(v198,CONCAT11(v197,v196));
          v25 = NULL;
          if (v83) { // branch-flip
            if (v1) {
              memcpy(&v17,&v32,0x10);
              __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v33,v17,0);
            }
            v43 = v1 != '\0';
            __RINvXs4m_NtCs3D23YHuNlAj_7deltadb3gitNtB7_7BlobOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v43);
            v91 = (char *)__RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3l_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsm_0EB1e_(&v19,v17);
            if (v19 != 1) {
              v14 = v200;
              v13 = v51;
              v8 = v193;
              v164 = CONCAT13(v197,CONCAT12(v196,CONCAT11(v195,v194)));
              v165 = v198;
              v94 = (char *)CONCAT71(v199,v55);
              if (v83 != 1) { // branch-flip
                if (v1) {
                  memcpy(&v17,&v32,0x10);
                  __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v48,v17,1);
                }
                v49 = v1 != '\0';
                __RINvXsM_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(v17,a1,&v49);
                __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtB1f_5delta7DeltaIdNtNtB1f_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B31_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1f_18history_checkpointNtB4A_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsc_0EB1f_(&v19,v17);
                v79 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
                v93 = (char *)CONCAT71(v199,v55);
                if (!v79) goto label_10615f6f8;
                memcpy(v50,&v51,0x108);
                if (v25)
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v25);
                v25 = v79;
                v56 = (char *)v93;
                v91 = memcpy(&v52,v50,0x108);
                if (3 <= v83) { // branch-flip
                  if (v1) {
                    memcpy(&v17,&v32,0x10);
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v53,v17,2);
                  }
                  v61 = v1 != '\0';
                  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v61);
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_5ErrorEINtB5_7ContextB1a_B1O_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1e_18history_checkpointNtB3n_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEse_0EB1e_(&v19,v17);
                  v90 = v55;
                  v91 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
                  v93 = (void *)v91;
                  if (v55 == 2) goto label_10615f6f8;
                  v167[3] = v200;
                  v167._0_3_ = (undefined3)((unsigned int)v51 >> 8);
                  v167[4] = v201;
                  *(unsigned short *)&v167[5] = v202;
                  v166 = CONCAT17((char)v51,v199);
                  v169 = (undefined7)(CONCAT44(v204,v203) >> 8);
                  v87 = v83 - 3;
                  v168 = (char)v203;
                  if (v87) {
                    do {
                      v93 = (char *)__RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                      if (v93) goto label_10615f6f8;
                      v87 -= 1;
                    } while (v87);
                  }
                }
                else {
                  v90 = 2;
                }
              }
              else {
                v90 = 2;
              }
              v92 = v56;
              v79 = v25;
              if (v25) { // branch-flip
                v93 = (void *)v25;
                memcpy(v62,&v52,0x108);
                v221 = (void *)v92;
                *(char **)v17 = (char **)v79;
                if (v90 != 2) {
                  v2 = CONCAT14(v14,v13);
                  v142 = v166;
                  memcpy(&v143,&v167,7);
                  v145 = v169;
                  v144 = v168;
                  v146 = v164;
                  v147 = v165;
                  memcpy(v38,&v52,0x108);
                  v9 = '\0';
                  v173 = v90;
                  goto label_10615f6b4;
                }
                v93 = (char *)__RNCINvXs2v_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0Bb_();
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(v17);
              }
              else {
                v93 = (void *)__RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs8_0Bb_();
              }
              goto label_10615fdfc;
            }
            v93 = (char *)CONCAT71(v199,v55);
          }
          else {
            v93 = (char *)__RNCINvXs1S_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB9_33HistoryCheckpointScratchBufferRefNtCscrEF41KkH36_9versioned9Versioned16decode_versionedINtNtNtNtCs82bWklYMk3w_3std2io8buffered9bufreader9BufReaderNtB9_23CheckpointHashingReaderEEs7_0Bb_();
          }
label_10615f6f8:
          if (v25)
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v25);
          goto label_10615fdfc;
        }
label_10615ffe4:
        v221 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
        *(unsigned char **)v17 = (char **)&v77;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v78,0x10935f570,v17);
        v93 = (void *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v78);
        goto label_10615fdfc;
      }
      if ((v222 != 2) || (v223 & 1)) goto label_10615ffe4;
      if (v1) {
        memcpy(&v17,&v24,0x10);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v25 + 1,v17,2);
      }
      v25 = (char *)CONCAT71(SUB87(v25,1),v1 != '\0');
      __RINvXsl_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtB8_7storage16StorageAllocatorENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(v17,a1,&v25);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtB1f_7storage16StorageAllocatorENtB5_5ErrorEINtB5_7ContextB1a_B2H_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2v_NtB1f_18history_checkpointNtB4g_29CheckpointWorktreeFileContentNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsj_0EB1f_(&v19,v17);
      v79 = (char *)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
      if (v213 == '\x02') goto label_10615f4c4;
      v95 = (char *)CONCAT71(v199,v55);
      v93 = (char *)CONCAT26(v202,CONCAT15(v201,CONCAT14(v200,v51)));
      v92 = (char *)CONCAT44(v204,v203);
      memcpy(v38,&v39,0x108);
      v142 = v209;
      v143 = v210;
      v91 = v207;
      v145 = v212;
      v144 = v211;
      memcpy(v40,v41,0x1c8);
      v8 = '\0';
      v139 = v214;
      v141 = v216;
      v140 = v215;
      v9 = v217;
      v135._0_3_ = (undefined3)((unsigned int)v218 >> 8);
      v134._0_3_ = (undefined3)((unsigned int)v217 >> 8);
      ((char *)&v134)[3] = (char)v218;
      v94 = v79;
      v89 = v208;
label_10615f878:
      v90 = (unsigned char)&v67;
      v133 = v147;
      v132 = v146;
      memcpy(v68,v38,0x108);
      v67 = v142;
      v129 = v143;
      v131 = v145;
      v130 = v144;
      memcpy(v69,v40,0x1c8);
      v126 = v139;
      v128 = v141;
      v127 = v140;
      *(unsigned int *)&v3[4] = v135;
      *(unsigned int *)v3 = v134;
      memcpy(&v3[8],&v136,7);
      v125 = v138;
      v124 = v137;
      if (v26 == 0xff) goto label_10615f960;
      if (2 <= v26) { // branch-flip
        if (v26 != 2) { // branch-flip
          if (v26 != 4) { // branch-flip
            if (v26 == 5) {
              v80 = &v70;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v80); // crossjump-dupe
            }
          }
          else {
            (**(void **)&v71[0x20])(v107,v74,v70);
          }
        }
        else {
          v80 = &v71;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v80);
        }
      }
      else if (v26) { // branch-flip
        if (v26 == 1) {
label_10615f954:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
        }
      }
      else if (v70) goto label_10615f954;
label_10615f960:
      v26 = v222;
      v105 = (unsigned short)((unsigned int)v132 >> 0x10);
      v104 = (char)((unsigned int)v132 >> 8);
      v103 = (char)v132;
      v106 = v133;
      v88 = &v26;
      v71 = v94;
      v74 = v95;
      v70 = (char *)v93;
      v107 = v92;
      v102 = v8;
      memcpy(v72,v68,0x108);
      v108 = v91;
      v110 = v67;
      v111 = v129;
      v113 = v131;
      v112 = v130;
      v109 = v89;
      memcpy(v73,v69,0x1c8);
      v114 = v126;
      v116 = v128;
      v115 = v127;
      memcpy(&v118,&v3,0xf);
      v120 = v125;
      v119 = v124;
      v117 = v9;
      if (v16 == 3) {
        v89 = 2;
label_10615fa24:
        goto label_10615fa2c;
      }
      __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v17,a1);
      if (v17[0] != '\x01') {
        if (v17[1] & 1) // branch-flip
          v89 = 2;
        else {
          if (v1) {
            *(unsigned __int128 *)v17 = *(char (*)[16])&a2[1];
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v75,v17,3);
          }
          v76 = v1 != '\0';
          __RINvXs17_NtCs3D23YHuNlAj_7deltadb9file_treeINtB7_18LineEndingRegisterNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v17,a1,&v76);
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCs3D23YHuNlAj_7deltadb9file_tree18LineEndingRegisterNtNtB1f_5delta7DeltaIdENtB5_5ErrorEINtB5_7ContextB1a_B2s_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs2s_NtB1f_18history_checkpointNtB41_22CheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1f_(&v19,v17);
          v96 = (unsigned long)CONCAT26(v198,CONCAT15(v197,CONCAT14(v196,CONCAT13(v195,CONCAT12(v194,CONCAT11(v193,v19))))));
          if (v55 == 2) goto label_10615fe60;
          a2 = (char *)CONCAT17((char)v203,CONCAT25(v202,CONCAT14(v201,CONCAT13(v200,SUB43(v51,1)))));
          v88 = (unsigned char *)CONCAT17((char)v51,v199);
          v150 = (undefined3)((unsigned int)v204 >> 8);
          v149._0_3_ = (undefined3)((unsigned int)v203 >> 8);
          ((char *)&v149)[3] = (char)v204;
          v90 = v39;
          v148 = (undefined3)((unsigned int)v205 >> 8);
          v21._0_3_ = (undefined3)((unsigned int)v39 >> 8);
          ((char *)&v21)[3] = (char)v205;
          v89 = v55;
        }
        if (v16 <= 4) goto label_10615fa2c;
        v87 = v16 - 4;
        do {
          v81 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
          if (v81) {
            *(long *)&a0[8] = v81;
            *a0 = 2;
            if (v26 == 0xff) goto label_10615ff84;
            if (v26 >= 2) {
              if (v26 != 2) { // branch-flip
                if (v26 != 4) { // branch-flip
                  if (v26 == 5)
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
                }
                else {
                  (**(void **)&v71[0x20])(v107,v74,v70);
                }
              }
              else {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&v71);
              }
              goto label_10615ff84;
            }
            if (v26) { // branch-flip
              if (v26 != 1) goto label_10615ff84;
            }
            else if (!v70) goto label_10615ff84;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
            goto label_10615ff84;
          }
          v87 -= 1;
        } while (v87);
        goto label_10615fa24;
      }
      v96 = v221;
    }
label_10615fe60:
    v88 = (unsigned char *)(unsigned long)v86;
  }
  else {
    v29 = "deltadb::history_checkpoint::CheckpointWorktreeFiledeltadb::history::RegisterIddeltadb::history_checkpoint::CheckpointWorktreeFileContentdeltadb::history::FileId";
    v192 = 0x33;
    *(char ***)v17 = &v29;
    v221 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v25,0x10942df64,v17);
    *(unsigned long *)v17 = (char **)0xffffffffffffffff;
    v96 = (unsigned long)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v25,v17);
    v85 = v84;
  }
label_10615fe64:
  v86 = (unsigned int)v88;
  *(void **)&a0[8] = v96;
  *a0 = 2;
  if (v26 == 0xff) goto label_10615ff84;
  if (2 <= v26) { // branch-flip
    if (v26 != 2) { // branch-flip
      if (v26 != 4) { // branch-flip
        if (v26 == 5) {
          v80 = &v70;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v80); // crossjump-dupe
        }
      }
      else {
        (**(void **)&v71[0x20])(v107,v74,v70);
      }
    }
    else {
      v80 = &v71;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v80);
    }
  }
  else if (v26) { // branch-flip
    if (v26 == 1) {
label_10615fef8:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&v70);
    }
  }
  else if (v70) goto label_10615fef8;
label_10615ff84:
  if (v86 != 1)
    return;
  if (v85 <= 1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,v85 << 5,8);
  return;
}
