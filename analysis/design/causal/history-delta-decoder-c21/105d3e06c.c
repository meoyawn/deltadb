// Generated c pseudocode; not original source.
// Address: 0x105d3e06c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs3z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2)
{
  char v1; // w8
  char v2 [16]; // q0 | stack - 0x160 | stack - 0x270 | tmpzr | w21 | w8 | x8 | x9 | zr
  int v3; // stack - 0x48 | w8
  unsigned long v4; // stack - 0x160 | stack - 0x270 | x8 | x9
  unsigned long v5; // x0 | x10
  char v6 [16]; // q0 | stack - 0x270
  char v7; // stack - 0x268 | w9
  undefined7 v8; // stack - 0x267
  unsigned int v9; // stack - 0x150 | stack - 0x260 | stack - 0x278 | w10 | w9
  char v10; // stack - 0x14c | stack - 0x25c | w10
  unsigned char v11; // stack - 0x14b | stack - 0x25b | w8
  unsigned short v12; // stack - 0x14a | stack - 0x25a | w11
  char v13; // stack - 0x258
  undefined7 v14; // stack - 0x257
  char v15; // stack - 0x250
  undefined7 v16; // stack - 0x24f
  char v17; // stack - 0x248
  undefined7 v18; // stack - 0x247
  char v19; // stack - 0x240
  undefined7 v20; // stack - 0x23f
  char v21; // stack - 0x238
  undefined7 v22; // stack - 0x237
  char v23; // stack - 0x230
  undefined7 v24; // stack - 0x22f
  char v25; // stack - 0x228
  undefined7 v26; // stack - 0x227
  char v27; // stack - 0x220
  undefined7 v28; // stack - 0x21f
  char v29; // stack - 0x218
  undefined7 v30; // stack - 0x217
  char v31; // stack - 0x210
  undefined7 v32; // stack - 0x20f
  char v33; // stack - 0x208
  undefined7 v34; // stack - 0x207
  char v35; // stack - 0x200
  undefined7 v36; // stack - 0x1ff
  char v37; // stack - 0x1f8
  undefined7 v38; // stack - 0x1f7
  unsigned long v39; // d1 | q0 | stack - 0x1f0 | x10
  unsigned long v40; // q1 | stack - 0x1e8
  unsigned long v41; // d0 | stack - 0x1e0
  unsigned long v42; // q0 | stack - 0x1d8
  unsigned long v43; // d1 | stack - 0x1d0
  unsigned long v44; // q1 | stack - 0x1c8
  unsigned long v45; // d0 | stack - 0x1c0
  unsigned long v46; // q0 | stack - 0x1b8
  unsigned long v47; // d1 | stack - 0x1b0
  unsigned long v48; // q1 | stack - 0x1a8
  unsigned long v49; // d0 | stack - 0x1a0
  unsigned long v50; // q0 | stack - 0x198
  unsigned long v51; // d1 | stack - 0x190
  unsigned long v52; // q1 | stack - 0x188
  unsigned long v53; // d0 | stack - 0x180
  unsigned long v54; // q0 | stack - 0x178
  unsigned long v55; // d1 | stack - 0x170
  unsigned long v56; // q1 | stack - 0x168
  unsigned int v57; // stack - 0x150 | stack - 0x278 | w10 | w9
  char v58; // stack - 0x14c | w10
  unsigned char v59; // stack - 0x14b | w8
  unsigned short v60; // stack - 0x14a | w11
  unsigned long v61; // q0 | stack - 0x148
  unsigned int v62; // stack - 0x44 | w8
  unsigned long v63; // stack - 0x40 | x8 | x9
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECs3D23YHuNlAj_7deltadb(v2);
  if (v59 == 2) {
    *a0 = 0xffffffffffffffff;
    a0[1] = *(unsigned long *)v2;
    return;
  }
  switch(v58) {
    case 0:
      if (v59 & 1) {
        *a0 = 0x8000000000000000;
        return;
      }
      break;
    case 1:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          v6 = *(char (*)[16])&a2[1];
          v8 = SUB167(v6,9);
          v7 = SUB161(v6,8);
          v4 = SUB168(v6,0);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],&v4,1);
        }
        v2[0] = v1 == '\x01';
        __RINvXs5H_NtCs3D23YHuNlAj_7deltadb7historyNtB7_24CreateScratchBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v4,a1,v2);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history24CreateScratchBufferDeltaNtB5_5ErrorEINtB5_7ContextB1a_B28_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs_0EB1e_(&v3,&v4);
        if (CONCAT44(v62,v3)) {
          *a0 = 0x8000000000000001;
          a0[1] = CONCAT44(v62,v3);
          a0[2] = v63;
          return;
        }
label_105d3e98c:
        *a0 = 0xffffffffffffffff;
        a0[1] = v63;
        return;
      }
      break;
    case 2:
      if (v59 & 1) goto label_105d3e54c;
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,2);
      }
      v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
      __RINvXs5N_NtCs3D23YHuNlAj_7deltadb7historyNtB7_22ScratchBufferEditDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history22ScratchBufferEditDeltaNtB5_5ErrorEINtB5_7ContextB1a_B26_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs1_0EB1e_(&v4,v2);
      *(unsigned long *)&v2[8] = v4;
      if (v7 != '\xff') {
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
        *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
        *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
        *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
        *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
        *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
        a0[8] = CONCAT71(v22,v21);
        v5 = 0x8000000000000002;
label_105d3edfc:
        *a0 = v5;
        a0[1] = v4;
        *(char *)&a0[2] = v7;
        return;
      }
      goto label_105d3edb4;
    case 3:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,3);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19CreateRegisterDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4) {
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          v5 = 0x8000000000000003;
          goto label_105d3e598;
        }
        goto label_105d3edb4;
      }
      break;
    case 4:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,4);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs65_NtCs3D23YHuNlAj_7deltadb7historyNtB7_16RegisterSetDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history16RegisterSetDeltaNtB5_5ErrorEINtB5_7ContextB1a_B20_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\xff') {
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          a0[8] = CONCAT71(v22,v21);
          v5 = 0x8000000000000004;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 5:
      if (!(v59 & 1)) {
        if (*a2 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v4,v2,5);
        }
        v5 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14CreateMapDeltaNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0EB1e_(__RINvXs6b_NtCs3D23YHuNlAj_7deltadb7historyNtB7_14CreateMapDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(a1));
        if (v5) {
          *a0 = 0xffffffffffffffff;
          a0[1] = v5;
          return;
        }
        *a0 = 0x8000000000000005;
        return;
      }
      break;
    case 6:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,6);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs6h_NtCs3D23YHuNlAj_7deltadb7historyNtB7_14MapInsertDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14MapInsertDeltaNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\xff') {
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v23,v22);
          *(unsigned long *)((long)a0 + 0x49) = CONCAT17(v25,v24);
          *(unsigned long *)((long)a0 + 0x51) = CONCAT17(v27,v26);
          *(unsigned long *)((long)a0 + 0x59) = CONCAT17(v29,v28);
          a0[0xc] = CONCAT71(v30,v29);
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          v5 = 0x8000000000000006;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 7:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,7);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs6n_NtCs3D23YHuNlAj_7deltadb7historyNtB7_14MapRemoveDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history14MapRemoveDeltaNtB5_5ErrorEINtB5_7ContextB1a_B1Y_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\xff') {
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          a0[8] = CONCAT71(v22,v21);
          v5 = 0x8000000000000007;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 8:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,8);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs4r_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19CreateWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xfffffffffffffffd) {
          a0[0xb] = CONCAT71(v28,v27);
          a0[0xc] = CONCAT71(v30,v29);
          a0[0xd] = CONCAT71(v32,v31);
          a0[0xe] = CONCAT71(v34,v33);
          a0[0xf] = CONCAT71(v36,v35);
          a0[0x10] = CONCAT71(v38,v37);
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          a0[5] = CONCAT71(v16,v15);
          a0[6] = CONCAT71(v18,v17);
          a0[7] = CONCAT71(v20,v19);
          a0[8] = CONCAT71(v22,v21);
          a0[0x11] = v39;
          a0[9] = CONCAT71(v24,v23);
          a0[10] = CONCAT71(v26,v25);
          v5 = 0x8000000000000008;
          goto label_105d3e598;
        }
        goto label_105d3edb4;
      }
      break;
    case 9:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,9);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs4x_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19UpdateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19UpdateWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\x02') {
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v23,v22);
          *(unsigned long *)((long)a0 + 0x49) = CONCAT17(v25,v24);
          a0[10] = CONCAT71(v26,v25);
          a0[0xb] = CONCAT71(v28,v27);
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          v5 = 0x8000000000000009;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 10:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,10);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs4D_NtCs3D23YHuNlAj_7deltadb7historyNtB7_18ResetWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history18ResetWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B22_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\x02') {
          *(unsigned long *)((long)a0 + 0x51) = CONCAT17(v27,v26);
          *(unsigned long *)((long)a0 + 0x59) = CONCAT17(v29,v28);
          *(unsigned long *)((long)a0 + 0x61) = CONCAT17(v31,v30);
          *(unsigned long *)((long)a0 + 0x69) = CONCAT17(v33,v32);
          *(unsigned long *)((long)a0 + 0x71) = CONCAT17(v35,v34);
          *(unsigned long *)((long)a0 + 0x79) = CONCAT17(v37,v36);
          a0[0x10] = CONCAT71(v38,v37);
          a0[0x11] = v39;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v23,v22);
          *(unsigned long *)((long)a0 + 0x49) = CONCAT17(v25,v24);
          v5 = 0x800000000000000a;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 0xb:
      if (v59 & 1) goto label_105d3e54c;
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0xb);
      }
      v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
      __RINvXs4J_NtCs3D23YHuNlAj_7deltadb7historyNtB7_20SetWorktreeHeadDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history20SetWorktreeHeadDeltaNtB5_5ErrorEINtB5_7ContextB1a_B24_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsj_0EB1e_(&v4,v2);
      *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
      if (v4 == 0xfffffffffffffffe) goto label_105d3edb4;
      a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
      a0[4] = CONCAT71(v14,v13);
      a0[5] = CONCAT71(v16,v15);
      a0[6] = CONCAT71(v18,v17);
      a0[7] = CONCAT71(v20,v19);
      a0[8] = CONCAT71(v22,v21);
      a0[9] = CONCAT71(v24,v23);
      a0[10] = CONCAT71(v26,v25);
      v5 = 9;
      goto label_105d3e58c;
    case 0xc:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          v6 = *(char (*)[16])&a2[1];
          v8 = SUB167(v6,9);
          v7 = SUB161(v6,8);
          v4 = SUB168(v6,0);
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],&v4,0xc);
        }
        v2[0] = v1 == '\x01';
        __RINvXs3L_NtCs3D23YHuNlAj_7deltadb7historyNtB7_25SetSerializedVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v4,a1,v2);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history25SetSerializedVersionDeltaNtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsl_0EB1e_(&v3,&v4);
        if (v3 != 1) {
          *a0 = 0x800000000000000c;
          *(unsigned int *)&a0[1] = v62;
          return;
        }
        goto label_105d3e98c;
      }
      break;
    case 0xd:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0xd);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs3F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateTimelineDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19CreateTimelineDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsn_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\xff') {
          *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v23,v22);
          *(unsigned long *)((long)a0 + 0x49) = CONCAT17(v25,v24);
          *(unsigned long *)((long)a0 + 0x51) = CONCAT17(v27,v26);
          *(unsigned long *)((long)a0 + 0x59) = CONCAT17(v29,v28);
          *(unsigned long *)((long)a0 + 0x61) = CONCAT17(v31,v30);
          *(unsigned long *)((long)a0 + 0x69) = CONCAT17(v33,v32);
          a0[0xe] = CONCAT71(v34,v33);
          a0[0xf] = CONCAT71(v36,v35);
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          v5 = 0x800000000000000d;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 0xf:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0xf);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs57_NtCs3D23YHuNlAj_7deltadb7historyNtB7_25SetWorktreeMergeBaseDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history25SetWorktreeMergeBaseDeltaNtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsp_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xffffffffffffffff) {
          a0[9] = CONCAT71(v24,v23);
          a0[10] = CONCAT71(v26,v25);
          a0[0xb] = CONCAT71(v28,v27);
          a0[0xc] = CONCAT71(v30,v29);
          a0[0xd] = CONCAT71(v32,v31);
          a0[0xe] = CONCAT71(v34,v33);
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          a0[5] = CONCAT71(v16,v15);
          a0[6] = CONCAT71(v18,v17);
          a0[0xf] = CONCAT71(v36,v35);
          a0[7] = CONCAT71(v20,v19);
          a0[8] = CONCAT71(v22,v21);
          v5 = 0x800000000000000e;
          goto label_105d3e598;
        }
        goto label_105d3edb8;
      }
      break;
    case 0x10:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x10);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs5d_NtCs3D23YHuNlAj_7deltadb7historyNtB7_28SetWorktreeRemoteBranchDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history28SetWorktreeRemoteBranchDeltaNtB5_5ErrorEINtB5_7ContextB1a_B2c_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsr_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xffffffffffffffff) {
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          a0[5] = CONCAT71(v16,v15);
          a0[6] = CONCAT71(v18,v17);
          a0[7] = CONCAT71(v20,v19);
          a0[8] = CONCAT71(v22,v21);
          a0[9] = CONCAT71(v24,v23);
          a0[10] = CONCAT71(v26,v25);
          v5 = 0x800000000000000f;
          goto label_105d3e598;
        }
        goto label_105d3edb8;
      }
      break;
    case 0x11:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x11);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs5j_NtCs3D23YHuNlAj_7deltadb7historyNtB7_27SetWorktreeMergeBaseV2DeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history27SetWorktreeMergeBaseV2DeltaNtB5_5ErrorEINtB5_7ContextB1a_B2b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEst_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xffffffffffffffff) {
          a0[9] = CONCAT71(v24,v23);
          a0[10] = CONCAT71(v26,v25);
          a0[0xb] = CONCAT71(v28,v27);
          a0[0xc] = CONCAT71(v30,v29);
          a0[0xd] = CONCAT71(v32,v31);
          a0[0xe] = CONCAT71(v34,v33);
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          a0[5] = CONCAT71(v16,v15);
          a0[6] = CONCAT71(v18,v17);
          a0[0xf] = CONCAT71(v36,v35);
          a0[7] = CONCAT71(v20,v19);
          a0[8] = CONCAT71(v22,v21);
          v5 = 0x8000000000000010;
          goto label_105d3e598;
        }
        goto label_105d3edb8;
      }
      break;
    case 0x12:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x12);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs5T_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15SealBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history15SealBufferDeltaNtB5_5ErrorEINtB5_7ContextB1a_B1Z_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsv_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\xff') {
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          a0[6] = CONCAT71(v18,v17);
          v5 = 0x8000000000000011;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 0x13:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x13);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs42_NtCs3D23YHuNlAj_7deltadb7historyNtB7_18MergeWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history18MergeWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B22_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsx_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xffffffffffffffff) {
          a0[0x1a] = v49;
          a0[0x1b] = v50;
          a0[0x1c] = v51;
          a0[0x1d] = v52;
          a0[0x1e] = v53;
          a0[0x1f] = v54;
          a0[0x20] = v55;
          a0[0x21] = v56;
          a0[0x12] = v41;
          a0[0x13] = v42;
          a0[0x14] = v43;
          a0[0x15] = v44;
          a0[0x16] = v45;
          a0[0x17] = v46;
          a0[0x18] = v47;
          a0[0x19] = v48;
          a0[10] = CONCAT71(v28,v27);
          a0[0xb] = CONCAT71(v30,v29);
          a0[0xc] = CONCAT71(v32,v31);
          a0[0xd] = CONCAT71(v34,v33);
          a0[0xe] = CONCAT71(v36,v35);
          a0[0xf] = CONCAT71(v38,v37);
          a0[0x10] = v39;
          a0[0x11] = v40;
          a0[2] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[3] = CONCAT71(v14,v13);
          a0[4] = CONCAT71(v16,v15);
          a0[5] = CONCAT71(v18,v17);
          a0[6] = CONCAT71(v20,v19);
          a0[7] = CONCAT71(v22,v21);
          a0[8] = CONCAT71(v24,v23);
          a0[9] = CONCAT71(v26,v25);
          *a0 = v4;
          a0[1] = *(unsigned long *)&v2[8];
          return;
        }
        goto label_105d3edb8;
      }
      break;
    case 0x14:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x14);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs4P_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CommitWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19CommitWorktreeDeltaNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsz_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\x02') {
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          a0[6] = CONCAT71(v18,v17);
          a0[7] = CONCAT71(v20,v19);
          v5 = 0x8000000000000013;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 0x15:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x15);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs4V_NtCs3D23YHuNlAj_7deltadb7historyNtB7_26SetWorktreeGitVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history26SetWorktreeGitVersionDeltaNtB5_5ErrorEINtB5_7ContextB1a_B2a_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsB_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = v4;
        if (v7 != '\x02') {
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17((char)v9,v8);
          *(unsigned long *)((long)a0 + 0x19) = CONCAT17(v13,CONCAT25(v12,CONCAT14(v11,CONCAT13(v10,SUB43(v9,1)))));
          *(unsigned long *)((long)a0 + 0x21) = CONCAT17(v15,v14);
          *(unsigned long *)((long)a0 + 0x29) = CONCAT17(v17,v16);
          *(unsigned long *)((long)a0 + 0x31) = CONCAT17(v19,v18);
          *(unsigned long *)((long)a0 + 0x39) = CONCAT17(v21,v20);
          a0[8] = CONCAT71(v22,v21);
          v5 = 0x8000000000000014;
          goto label_105d3edfc;
        }
        goto label_105d3edb4;
      }
      break;
    case 0x16:
      if (!(v59 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push((long)&v3 + 1,v2,0x16);
        }
        v3 = CONCAT31(SUB43(v3,1),v1 == '\x01');
        __RINvXs51_NtCs3D23YHuNlAj_7deltadb7historyNtB7_29RefreshWorktreeMergeBaseDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(v2,a1,&v3);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history29RefreshWorktreeMergeBaseDeltaNtB5_5ErrorEINtB5_7ContextB1a_B2d_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs3z_B1c_NtB1c_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsD_0EB1e_(&v4,v2);
        *(unsigned long *)&v2[8] = CONCAT71(v8,v7);
        if (v4 != 0xfffffffffffffffe) {
          a0[7] = CONCAT71(v20,v19);
          a0[8] = CONCAT71(v22,v21);
          a0[9] = CONCAT71(v24,v23);
          a0[10] = CONCAT71(v26,v25);
          a0[0xb] = CONCAT71(v28,v27);
          a0[0xc] = CONCAT71(v30,v29);
          a0[0xd] = CONCAT71(v32,v31);
          a0[0xe] = CONCAT71(v34,v33);
          a0[3] = CONCAT26(v12,CONCAT15(v11,CONCAT14(v10,v9)));
          a0[4] = CONCAT71(v14,v13);
          a0[5] = CONCAT71(v16,v15);
          a0[6] = CONCAT71(v18,v17);
          v5 = 0x8000000000000015;
          goto label_105d3e598;
        }
        goto label_105d3edb4;
      }
    
  }
label_105d3e54c:
  v4 = *(unsigned long *)v2;
  v8 = SUB167(*(unsigned __int128 *)v2,9);
  v7 = SUB161(*(unsigned __int128 *)v2,8);
  v9 = v57;
  v10 = v58;
  v11 = v59;
  v12 = v60;
  __RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECs3D23YHuNlAj_7deltadb(v2,a1,&v4);
  if (!*(unsigned long *)v2) {
label_105d3edb4:
    v4 = 0xffffffffffffffff;
label_105d3edb8:
    *a0 = v4;
    a0[1] = *(unsigned long *)&v2[8];
    return;
  }
  a0[3] = CONCAT26(v60,CONCAT15(v59,CONCAT14(v58,v57)));
  a0[4] = v61;
  v5 = 0x14;
  v4 = *(unsigned long *)v2;
label_105d3e58c:
  v5 |= 0x8000000000000002;
label_105d3e598:
  *a0 = v5;
  a0[1] = v4;
  a0[2] = *(unsigned long *)&v2[8];
  return;
}
