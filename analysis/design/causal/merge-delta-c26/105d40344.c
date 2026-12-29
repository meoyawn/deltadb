// Generated c pseudocode; not original source.
// Address: 0x105d40344; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB7_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *******a2) // return-dupe x8
{
  void *v1; // x9
  char v2; // w20
  char *******v3; // q0 | stack - 0x108 | stack - 0x160 | stack - 0x2a0 | x19 | x21 | x28 | x8 | x9
  char v4 [16]; // q0 | stack - 0x14f | stack - 0x150 | stack - 0x290
  char v5 [16]; // q0 | stack - 0x120 | stack - 0x14f | stack - 0x150 | stack - 0x270
  char v6 [16]; // q0 | stack - 0x14f | stack - 0x150 | stack - 0x250 | stack - 0xa0
  char v7 [16]; // d0 | q0 | stack - 0x14f | stack - 0x150 | stack - 0x220
  char v8 [16]; // q0 | stack - 0x100 | stack - 0x230 | stack - 0xc0
  bool v9; // tmp
  bool v10; // tmp
  unsigned char v11; // stack - 0x160 | w22
  unsigned char v12; // stack - 0x160
  undefined7 v13; // stack - 0x15f
  char *******v14; // d0 | stack - 0x158 | stack - 0x290 | stack - 0xf0
  char *******v15; // d0 | stack - 0x120 | stack - 0x158 | stack - 0x270
  char *******v16; // stack - 0x148 | stack - 0x280 | stack - 0xe0 | x11 | x8 | x9
  char *******v17; // stack - 0x110 | stack - 0x148 | stack - 0x260 | x12 | x8 | x9
  char *******v18; // stack - 0x148 | stack - 0x240 | x8
  unsigned long v19; // stack - 0x140 | stack - 0x2b8 | x12 | x23 | x27 | x8 | x9
  unsigned int v20; // stack - 0x11c | stack - 0x9c | w28 | w9
  char v21 [16]; // stack - 0x11c | stack - 0x120 | stack - 0x9c | stack - 0xa0 | w28 | w8 | w9 | x20 | x9
  char v22 [16]; // stack - 0x200
  char v23 [4]; // d0 | q0 | stack - 0x120 | stack - 0x250 | stack - 0xa0 | w8 | x26 | x8
  char *******v24; // d0 | stack - 0x168 | stack - 0x2b0 | stack - 0xa0 | x24 | x8
  char v25; // stack - 0x201 | tmpzr | w8 | zr
  char v26 [16]; // stack - 0x1cd
  char v27; // stack - 0x1ce | w24
  unsigned char v28; // stack - 0x160 | w22
  char *******v29; // d0 | stack - 0x118 | stack - 0x158 | stack - 0x290 | stack - 0xe0 | stack - 0xf0 | x8
  char v30 [16]; // stack - 0x1bc
  char v31; // stack - 0x1bd | w8
  char v32 [16]; // stack - 0x1ab
  char v33; // stack - 0x1ac | w8
  void *v34; // q0 | stack - 0x98 | x11
  char v35 [16]; // stack - 0x19a
  char v36; // stack - 0x19b | w8
  char v37 [16]; // d0 | q0 | stack - 0x230 | stack - 0xc0
  char v38 [16]; // stack - 0x189
  char v39; // stack - 0x18a | w8
  char v40 [16]; // stack - 0x178
  char v41; // stack - 0x179 | w8
  char v42 [16]; // stack - 0x130
  char v43; // stack - 0x131 | w8
  bool v44; // tmpzr | w19 | zr
  char *******v45; // stack - 0x108 | stack - 0x118 | stack - 0x168 | stack - 0x2b0 | stack - 0x2d8 | x0 | x10 | x14 | x19 | x20 | x23 | x24 | x8
  unsigned long v46; // stack - 0x2c0 | stack - 0x98 | x0 | x12 | x22
  unsigned long v47; // stack - 0x98 | x0
  long v48; // stack - 0x120 | x0 | x10 | x20
  long v49; // stack - 0x120 | x1 | x20
  bool v50; // w25 | w8
  unsigned long v51; // stack - 0x140 | stack - 0x2c8 | x20 | x8 | x9
  unsigned long v52; // x10
  unsigned long v53; // stack - 0x140 | stack - 0x2e8 | x10 | x27 | x8
  unsigned long v54; // x10
  unsigned long v55; // x10
  char *******v56; // stack - 0x118 | stack - 0x2d8 | x10 | x14 | x23
  void *v57; // x11
  char *******v58; // stack - 0x118 | stack - 0x2f0 | x11 | x26 | x28
  void *v59; // x11
  void *v60; // x11
  void *v61; // x11
  void *v62; // x11
  char *******v63; // x13
  char *******v64; // x13
  unsigned long v65; // x14
  unsigned long v66; // x14
  void *v67; // x15
  void *v68; // stack - 0x2f8 | x15 | x26
  void *v69; // x15
  void *v70; // x15
  unsigned long v71; // stack - 0x140 | stack - 0x298 | x11 | x19 | x22 | x8
  int v72; // w23
  char *******v73; // d0 | stack - 0x168 | stack - 0xa0 | x24
  bool v74; // w19 | w25
  char *******v75; // stack - 0x158 | stack - 0xa0 | x11 | x26
  char *******v76; // q0 | stack - 0x108 | stack - 0x110 | stack - 0x160 | stack - 0x2a0 | x19 | x2 | x21 | x27 | x28 | x8 | x9
  char *******v77; // stack - 0x110 | stack - 0x2e0 | x13 | x19
  unsigned long v78; // stack - 0x2d0 | x0 | x25
  unsigned long v79; // stack - 0x140 | stack - 0x2c8 | x12 | x20 | x8 | x9
  void *v80; // stack - 0x2a8 | stack - 0x2f8 | x0 | x11 | x15 | x24 | x26
  char *******v81; // q0 | stack - 0x288 | stack - 0xe8
  unsigned long v82; // q0 | stack - 0x118 | stack - 0x268
  char *******v83; // stack - 0x148 | stack - 0x240 | x8 | x9
  char *******v84; // stack - 0x148 | stack - 0x210 | x8
  unsigned long v85; // d0 | stack - 0x1f0
  undefined7 v86; // stack - 0x1e8
  char v87; // stack - 0x150 | stack - 0x1e1
  undefined7 v88; // stack - 0x14f | stack - 0x1e0
  undefined7 v89; // stack - 0x15f
  char *******v90; // d0 | stack - 0x120 | stack - 0x158 | stack - 0x270 | stack - 0x290 | stack - 0xf0 | x11 | x26
  char v91; // stack - 0x150
  undefined7 v92; // stack - 0x14f
  char *******v93; // stack - 0x110 | stack - 0x148 | stack - 0x210 | stack - 0x240 | stack - 0x260 | stack - 0x280 | stack - 0xe0 | x11 | x12 | x8 | x9
  unsigned long v94; // stack - 0x140 | stack - 0x298 | stack - 0x2b8 | stack - 0x2c8 | stack - 0x2e8 | x10 | x11 | x12 | x19 | x22 | x23 | x27 | x8 | x9
  char *******v95; // stack - 0x118 | stack - 0x2d8 | stack - 0x98 | stack - 0xe0 | x10 | x11 | x14 | x8
  char *******v96; // d0 | stack - 0x110 | stack - 0x148 | stack - 0x260 | stack - 0x2e0 | x12 | x13 | x27 | x8 | x9
  char *******v97; // q0 | stack - 0x108 | stack - 0x160 | stack - 0x168 | stack - 0x2a0 | stack - 0x2b0 | x0 | x19 | x21 | x24 | x28 | x8 | x9
  unsigned long v98; // stack - 0x100
  char v99 [16]; // d0 | q0 | stack - 0x110 | stack - 0x288 | stack - 0xe8
  char *******v100; // q0 | stack - 0x108 | stack - 0x118 | stack - 0x148 | stack - 0x280 | stack - 0xe0 | x11 | x8 | x9
  char *******v101; // stack - 0x118 | stack - 0xb0 | x8
  char v102 [12]; // stack - 0x11c | stack - 0x9c | w28 | w9
  char *******v103; // stack - 0x148 | stack - 0x240 | stack - 0x90 | x12 | x8 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v21,a1);
  v20 = ((unsigned int *)&v21)[1];
  if ((char)v21 != '\xff') {
    v102 = SUB1612(*(unsigned __int128 *)v23,4);
    v23._1_3_ = SUB163(v21,1);
    v23[0] = (char)v21;
    v102 = ((unsigned int *)&v21)[1];
    v34 = (void *)v95;
    v46 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v23);
label_105d40868:
    *a0 = 0xffffffffffffffff;
    a0[1] = v46;
    return;
  }
  v76 = (char *******)(unsigned long)((unsigned int *)&v21)[1];
  if (!((unsigned int *)&v21)[1]) {
    v46 = __RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    goto label_105d40868;
  }
  v2 = *(char *)a2;
  if (v2 == '\x01') {
    *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v22,v23,0);
  }
  v75 = (char *******)&v24;
  v25 = v2 == '\x01';
  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v24,a1,&v25);
  v11 = v28;
  v45 = v24;
  v71 = v28;
  if (v28 != 2) { // branch-flip
    v86 = (undefined7)((unsigned long)v90 >> 8);
    v85 = CONCAT17((char)v90,v89);
    v88 = v92;
    v87 = v91;
    if (v20 == 1) {
      v46 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0Bb_();
      goto label_105d40868;
    }
    if (v2) {
      *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v26,v23,1);
    }
    v27 = v2 != '\0';
    __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v21,a1,&v27);
    if (v21 == 1) {
      *(unsigned long *)&v37[8] = 0x24;
      *(unsigned long *)v37 = 0x1091d8357;
      v101 = v95;
      *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
      v45 = (char *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(v37,v23);
      v29 = (char *******)0x1091c5d60;
      v99 = (char *******)0x24;
      v46 = 0x1094314ef;
      *(char ********)v23 = (char *******)&v29;
      goto label_105d408c4;
    }
    v99 = v96;
    v100 = v97;
    v29 = v95;
    __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v28,&v29);
    v71 = v94;
    v16 = v93;
    v14 = v90;
    v4[8] = v91;
    *(unsigned long *)v4 = (unsigned long)v90;
    memcpy(&v4[9],&v92,7);
    v80 = (void *)CONCAT71(v89,v28);
    if (v20 <= 2) {
      v46 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsg_0Bb_();
      *a0 = 0xffffffffffffffff;
      a0[1] = v46;
      if (v94 < 2)
        return;
      v49 = v94 << 5;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v49,8); // return-dupe
      return;
    }
    if (v2) {
      *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v30,v23,2);
    }
    v31 = v2 != '\0';
    __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtB6_9Versioned16decode_versionedRShEB15_(&v24,a1,&v31);
    v13 = v89;
    v12 = v28;
    v73 = v24;
    v3 = (char *******)CONCAT71(v89,v28);
    if (v24 == (char *******)0xffffffffffffffff) {
      v29 = (char *******)0x1091c5d60;
      v99 = (char *******)0x24;
      *(char ********)v23 = (char *******)&v29;
      v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,0x109431530,v23);
      *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
      v97 = v3;
      v46 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v21,v23);
      v44 = 1;
      *a0 = 0xffffffffffffffff;
      a0[1] = v46;
      goto label_105d4099c;
    }
    v75 = v90;
    if (v20 != 3) {
      if (v2) {
        *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v32,v23,3);
      }
      v33 = v2 != '\0';
      __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v21,a1,&v33);
      v44 = v21 == 1;
      if (v44) {
        v29 = (char *******)0x1091d8357;
        v99 = (char *******)0x24;
        v100 = v95;
        *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
        v46 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v29,v23);
        v34 = (void *)v46;
      }
      else {
        v99 = v96;
        v100 = v97;
        v29 = v95;
        __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v34,&v29);
      }
      *(unsigned long *)v23 = (char *******)(unsigned long)v44;
      v78 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs42_B1c_NtB1c_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1e_(&v24,v23);
      v15 = v90;
      v46 = CONCAT71(v89,v28);
      v76 = v3;
      if (v24 == (char *******)0x1) {
        v44 = 1;
        *a0 = 0xffffffffffffffff;
        a0[1] = v46;
        goto label_105d4099c;
      }
      v19 = v94;
      v17 = v93;
      v5[8] = v91;
      *(unsigned long *)v5 = (unsigned long)v90;
      memcpy(&v5[9],&v92,7);
      v81 = SUB168(*(unsigned __int128 *)v4,8);
      v82 = SUB168(*(unsigned __int128 *)v5,8);
      if (v20 < 5) {
        v50 = 0;
        v74 = 0;
        v44 = 1;
        v49 = -1;
        v53 = v52;
        v58 = (char *******)v57;
        v77 = v63;
        v56 = (char *******)v65;
        v68 = v67;
        goto label_105d405fc;
      }
      if (v2) {
        *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v35,v23,4);
      }
      v36 = v2 != '\0';
      __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v21,a1,&v36);
      v44 = v21 == 1;
      if (v44) {
        v29 = (char *******)0x1091d8357;
        v99 = (char *******)0x24;
        v100 = v95;
        *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
        v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v29,v23);
        v34 = (void *)v47;
      }
      else {
        v99 = v96;
        v100 = v97;
        v29 = v95;
        __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v34,&v29);
      }
      *(unsigned long *)v23 = (char *******)(unsigned long)v44;
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs42_B1c_NtB1c_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB1e_(&v24,v23);
      v78 = CONCAT71(v89,v28);
      if (v24 != (char *******)0x1) { // branch-flip
        v51 = v94;
        v18 = v93;
        v6[8] = v91;
        *(unsigned long *)v6 = (unsigned long)v90;
        memcpy(&v6[9],&v92,7);
        v83 = v93;
        v79 = v94;
        if (v20 == 5) {
          v74 = 0;
          v44 = 1;
          v49 = -1;
          v53 = v54;
          v58 = (char *******)v59;
          v77 = v64;
          v56 = (char *******)v66;
          v68 = v69;
          v50 = 0;
          goto label_105d405fc;
        }
        if (v2) {
          *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v38,v23,5);
        }
        v39 = v2 != '\0';
        __RINvXs1r_NtCs3D23YHuNlAj_7deltadb3gitNtB7_10GitVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v23,a1,&v39);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb3git10GitVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Q_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs42_NtB1e_7historyNtB3p_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0EB1e_(&v21,v23);
        v56 = v95;
        if ((unsigned int)v21 & 1) { // branch-flip
          *a0 = 0xffffffffffffffff;
          a0[1] = (unsigned long)v95;
        }
        else {
          v77 = v96;
          *(unsigned long *)&v8[8] = v98;
          *(unsigned long *)v8 = (unsigned long)v97;
          if (v20 < 7) {
            v50 = 0;
            v44 = 1;
            v49 = -1;
            v74 = 1;
            v53 = v55;
            v58 = (char *******)v60;
            v68 = v70;
            goto label_105d405fc;
          }
          if (v2) {
            *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
            __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v40,v23,6);
          }
          v41 = v2 != '\0';
          __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v21,a1,&v41);
          v44 = v21 == 1;
          if (v44) {
            v29 = (char *******)0x1091d8357;
            v99 = (char *******)0x24;
            v100 = v95;
            *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v29,v23);
            v34 = (void *)v47;
          }
          else {
            v99 = v96;
            v100 = v97;
            v29 = v95;
            __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&v34,&v29);
          }
          *(unsigned long *)v23 = (char *******)(unsigned long)v44;
          __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs42_B1c_NtB1c_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0EB1e_(&v24,v23);
          v68 = (void *)CONCAT71(v89,v28);
          if (v24 != (char *******)0x1) { // branch-flip
            v7[8] = v91;
            *(unsigned long *)v7 = (unsigned long)v90;
            memcpy(&v7[9],&v92,7);
            v84 = v93;
            v53 = v94;
            if (v20 != 7) { // branch-flip
              __RINvCscrEF41KkH36_9versioned21consume_retired_fieldRShECs3D23YHuNlAj_7deltadb(v23,a1);
              v79 = v51;
              if (v23[0] != '\x01') {
                if (v23[1] & 1) { // branch-flip
                  v58 = (char *******)v62;
                  v49 = -1;
                }
                else {
                  if (v2) {
                    *(unsigned __int128 *)v23 = *(char (*)[16])((long)a2 + 1);
                    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v42,v23,7);
                  }
                  v43 = v2 != '\0';
                  __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdENtB6_9Versioned16decode_versionedRShEB15_(v23,a1,&v43);
                  __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdENtB5_5ErrorEINtB5_7ContextB1a_B2x_E12with_contextNtNtB1f_6string6StringNCINvXs42_NtB1L_7historyNtB3Q_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0EB1L_(&v21,v23);
                  if (v21 == -1) goto label_105d40fd8;
                  v58 = v95;
                  v49 = v21;
                  a2 = v96;
                }
                if (9 <= v20) {
                  v72 = v20 - 8;
                  do {
                    v48 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                    if (v48) {
                      v44 = 0;
                      *a0 = 0xffffffffffffffff;
                      a0[1] = v48;
                      v74 = 1;
                      v50 = 1;
                      v10 = v74;
                      v9 = 0;
                      goto label_105d4116c;
                    }
                    v72 -= 1;
                  } while (v72);
                  v103 = v18;
                  memcpy(&v37,&v8,0x10);
                  memcpy(&v23,&v6,0x10);
                  goto label_105d40650;
                }
                v44 = 0;
                v74 = 1;
                v50 = v74;
                goto label_105d405fc;
              }
              v95 = (char *******)v34;
label_105d40fd8:
              *a0 = 0xffffffffffffffff;
              a0[1] = (unsigned long)v95;
              v74 = 1;
              v50 = 1;
              v10 = 1;
              v45 = v56;
              v9 = 1;
label_105d40c48:
              if (2 <= v94) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v68,v53 << 5,8);
                v51 = v79;
                v56 = v45;
                v9 = v10;
              }
            }
            else {
              v44 = 0;
              v49 = -1;
              v74 = 1;
              v58 = (char *******)v61;
              v50 = 1;
label_105d405fc:
              v29 = v14;
              v99 = v81;
              v100 = v16;
              v96 = v17;
              v24 = v73;
              v28 = v12;
              v89 = v13;
              if (5 <= v20) {
                memcpy(&v23,&v6,0x10);
                v103 = v83;
                if (v74) {
                  memcpy(&v37,&v8,0x10);
                  v94 = v53;
                  if (v50) {
label_105d40650:
                    a0[0x1e] = *(unsigned long *)v7;
                    a0[0x1f] = *(unsigned long *)&v7[8];
                    a0[0x20] = (unsigned long)v84;
                    a0[0x21] = v94;
                    v44 = v49 != -1;
                    v76 = NULL;
                    if (v44)
                      v76 = a2;
                    v1 = (void *)0x8;
                    if (v44)
                      v1 = (void *)v58;
                    v48 = 0;
                    if (v44)
                      v48 = v49;
                    *(unsigned long *)((long)a0 + 0x39) = v85;
                    *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v87,v86);
                    a0[9] = CONCAT71(v88,v87);
                    a0[10] = (unsigned long)v80;
                    a0[0xb] = (unsigned long)v14;
                    a0[0xc] = (unsigned long)v81;
                    a0[0xd] = (unsigned long)v16;
                    a0[0xe] = v71;
                    a0[0xf] = v46;
                    *a0 = (unsigned long)v73;
                    a0[1] = (unsigned long)v3;
                    a0[0x10] = (unsigned long)v15;
                    a0[0x11] = v82;
                    a0[0x12] = (unsigned long)v17;
                    a0[0x13] = v19;
                    a0[0x14] = v78;
                    a0[0x15] = (unsigned long)*(unsigned long *)v23;
                    a0[0x16] = (unsigned long)v34;
                    a0[0x17] = (unsigned long)v103;
                    a0[0x18] = v79;
                    a0[0x19] = (unsigned long)v56;
                    a0[0x1a] = (unsigned long)v77;
                    a0[0x1b] = *(unsigned long *)v37;
                    a0[0x1c] = *(unsigned long *)&v37[8];
                    a0[2] = (unsigned long)v75;
                    a0[3] = v48;
                    a0[4] = (unsigned long)v1;
                    a0[5] = (unsigned long)v76;
                    a0[6] = (unsigned long)v45;
                    *(unsigned char *)&a0[7] = v11;
                    a0[0x1d] = (unsigned long)v68;
                    return;
                  }
                  v47 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsk_0Bb_();
                  *a0 = 0xffffffffffffffff;
                  a0[1] = v47;
                  if (2 <= v56) { // branch-flip
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,(long)v56 * 0x14,1);
                    if (v79 > 1) goto label_105d40dec;
label_105d40db0:
                    if (2 > v19) goto label_105d40e04;
label_105d40db8:
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v19 << 5,8);
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
                  }
                  else {
                    if (2 > v79) goto label_105d40db0;
label_105d40dec:
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v79 << 5,8);
                    if (v19 > 1) goto label_105d40db8;
label_105d40e04:
                    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
                  }
                  if (v73)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,(long)v73 * 0x60,8);
                  if (2 <= v71)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v71 << 5,8);
                  if (v49 < 1)
                    return;
                  v49 *= 0x28;
                  v80 = (void *)v58;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v49,8);
                  return;
                }
                v47 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsj_0Bb_();
                *a0 = 0xffffffffffffffff;
                a0[1] = v47;
                if (2 <= v79) { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v79 << 5,8);
                  if (v19 > 1) goto label_105d40d3c;
label_105d40cc4:
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
                }
                else {
                  if (2 > v19) goto label_105d40cc4;
label_105d40d3c:
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v19 << 5,8);
                  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
                }
                if (v73)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,(long)v73 * 0x60,8);
                if (2 <= v71)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v71 << 5,8);
                if (1 <= v49)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v49 * 0x28,8);
                if (v53 <= 1)
                  v44 = 1;
                if (v44)
                  return;
                v49 = v53 << 5;
                v80 = v68;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v49,8);
                return;
              }
              v47 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsi_0Bb_();
              *a0 = 0xffffffffffffffff;
              a0[1] = v47;
              if (2 <= v19)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v19 << 5,8);
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
              if (v73)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,(long)v73 * 0x60,8);
              if (2 <= v71)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v71 << 5,8);
              v50 = 0;
              v10 = 0;
              v9 = v44;
label_105d4116c:
              if (1 <= v49) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v49 * 0x28,8);
                v44 = v9;
              }
              v51 = v79;
              v9 = v10;
              v45 = v56;
              v94 = v53;
              if (!v44) goto label_105d40c48;
            }
            if (v74) goto label_105d40f24;
          }
          else {
            *a0 = 0xffffffffffffffff;
            a0[1] = (unsigned long)v68;
            v9 = 1;
            v50 = 1;
label_105d40f24:
            if (2 <= v56)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v77,(long)v56 * 0x14,1);
          }
          if (!v9)
            return;
          if (!v50) goto label_105d40f70;
        }
        if (2 <= v51)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,v51 << 5,8);
      }
      else {
        *a0 = 0xffffffffffffffff;
        a0[1] = v78;
      }
label_105d40f70:
      v44 = 1;
      if (2 <= v19) {
        v44 = 1;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v19 << 5,8);
      }
      goto label_105d4099c;
    }
    v46 = __RNCINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB9_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0Bb_();
    *a0 = 0xffffffffffffffff;
    a0[1] = v46;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history17WorktreeTextMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v24);
    if (v73)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,(long)v73 * 0x60,8);
    if (v71 <= 1)
      return;
  }
  else {
    v29 = (char *******)0x1091c5ca2;
    v99 = (char *******)0x1c;
    *(char ********)v23 = (char *******)&v29;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,0x10942dccd,v23);
    v97 = v24;
    *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
    v45 = (char *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v21,v23);
    v24 = (char *******)0x1091c5d60;
    v89 = 0;
    v28 = 0x24;
    v46 = 0x109430877;
    *(char ********)v23 = v75;
label_105d408c4:
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v73 = (char *******)0xffffffffffffffff;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v21,v46,v23);
    *(unsigned long *)v23 = (char *******)0xffffffffffffffff;
    v97 = v45;
    v46 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v21,v23);
    v44 = 0;
    *a0 = 0xffffffffffffffff;
    a0[1] = v46;
label_105d4099c:
    if (v73 != (char *******)0xffffffffffffffff) {
      if (v75) {
        v45 = &v76[4];
        do {
          if (v45[-4])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45[-3],(long)v45[-4] * 0x38,8);
          if (v45[-1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v45,(long)v45[-1] << 5,8);
          v45 = &v45[0xc];
          v75 = (char *******)((long)v75 + -1);
        } while (v75);
      }
      if (v73)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v76,(long)v73 * 0x60,8);
    }
    v74 = 0;
    if (2 <= v71)
      v74 = v44;
    if (!v74)
      return;
  }
  v49 = v71 << 5;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,v49,8);
  return;
}
