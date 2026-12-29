// Generated c pseudocode; not original source.
// Address: 0x1055d4c40; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB7_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(long *a0,unsigned long a1,char *a2)
{
  char v1; // w8
  char v2 [16]; // q0 | stack - 0x120 | stack - 0x1f8 | stack - 0x200 | tmpzr | w8 | x8 | x9 | zr
  char v3 [16]; // stack - 0x40
  char v4; // stack - 0x41 | tmpzr | w21 | w8 | zr
  char v5 [16]; // d0 | q0 | stack - 0x118 | stack - 0x200 | x8 | x9
  long v6; // x0 | x10
  long v7; // x11
  unsigned int v8; // stack - 0x110 | stack - 0x1f0 | stack - 0x208 | w10 | w9
  char v9; // stack - 0x10c | stack - 0x1ec | w11
  unsigned char v10; // stack - 0x10b | stack - 0x1eb | w8
  unsigned short v11; // stack - 0x10a | stack - 0x1ea | w10
  long v12; // d0 | q0 | q1 | stack - 0x1e8
  long v13; // d0 | d1 | d2 | q0 | stack - 0x1e0 | x10
  long v14; // d0 | q0 | q1 | q2 | stack - 0x1d8
  long v15; // d0 | d1 | q0 | stack - 0x1d0 | x10
  long v16; // q0 | q1 | stack - 0x1c8 | x10
  long v17; // d0 | d1 | d3 | stack - 0x1c0 | x10 | x8
  long v18; // d0 | q0 | q1 | q3 | stack - 0x1b8
  long v19; // d0 | d2 | q0 | stack - 0x1b0
  long v20; // q0 | q2 | stack - 0x1a8 | x10
  long v21; // d0 | d1 | d2 | stack - 0x1a0
  long v22; // q0 | q1 | q2 | stack - 0x198
  long v23; // d0 | stack - 0x190
  long v24; // q0 | stack - 0x188
  long v25; // d1 | d3 | stack - 0x180 | x10
  long v26; // q1 | q3 | stack - 0x178
  long v27; // d0 | d1 | stack - 0x170
  long v28; // q0 | q1 | stack - 0x168
  long v29; // d0 | stack - 0x160 | x10
  long v30; // q0 | stack - 0x158
  long v31; // d0 | stack - 0x150
  long v32; // q0 | stack - 0x148
  long v33; // d2 | stack - 0x140
  long v34; // q2 | stack - 0x138
  long v35; // stack - 0x130 | x10
  unsigned int v36; // stack - 0x110 | stack - 0x208 | w10 | w9
  char v37; // stack - 0x10c | w11
  unsigned char v38; // stack - 0x10b | w8
  unsigned short v39; // stack - 0x10a | w10
  long v40; // q0 | stack - 0x108
  
  __RINvCscrEF41KkH36_9versioned17read_enum_variantRShECselsIFnXOfRf_12delta_remote(v2,a1);
  if (v38 == 2) {
label_1055d4c7c:
    *a0 = -1;
    a0[1] = *(long *)v2;
    return;
  }
  switch(v37) {
    case 1:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,1);
        }
        v4 = v1 == '\x01';
        __RINvXs3t_CshvfOvuTnwyl_21delta_remote_protocolNtB7_21UpdateHistoryResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol21UpdateHistoryResponseNtB5_5ErrorEINtB5_7ContextB1a_B2a_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          a0[9] = v17;
          *a0 = 0;
          a0[1] = *(unsigned long *)v5;
          a0[2] = *(unsigned long *)&v5[8];
          return;
        }
        goto label_1055d593c;
      }
      break;
    case 5:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,5);
        }
        v4 = v1 == '\x01';
        __RINvXs6L_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19PullHistoryResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history19PullHistoryResponseNtB5_5ErrorEINtB5_7ContextB1a_B23_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB3C_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs1_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 1;
label_1055d5b34:
          *a0 = v7;
          a0[1] = *(long *)v5;
          a0[2] = *(long *)&v5[8];
          a0[3] = v6;
          return;
        }
        goto label_1055d593c;
      }
      break;
    case 6:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,6);
        }
        v4 = v1 == '\x01';
        __RINvXs7C_NtCs3D23YHuNlAj_7deltadb7historyNtB7_25FetchHistorySinceResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history25FetchHistorySinceResponseNtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB3I_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 == -1) goto label_1055d593c;
        a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
        a0[4] = v12;
        a0[5] = v13;
        a0[6] = v14;
        a0[7] = v15;
        v6 = 2;
        *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
        *(unsigned long *)v2 = *(unsigned long *)v5;
        goto label_1055d52f4;
      }
      break;
    case 0xb:
      if (v38 & 1) break;
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0xb);
      }
      v4 = v1 == '\x01';
      __RINvXs4L_CshvfOvuTnwyl_21delta_remote_protocolNtB7_26CreateSharedThreadResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol26CreateSharedThreadResponseNtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0ECselsIFnXOfRf_12delta_remote(v5,v2);
      if (*(unsigned long *)v5 != -2) {
        a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
        a0[4] = v12;
        a0[5] = v13;
        a0[6] = v14;
        a0[7] = v15;
        a0[8] = v16;
        v6 = 4;
        *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
        *(unsigned long *)v2 = *(unsigned long *)v5;
        goto label_1055d52f4;
      }
      goto label_1055d5938;
    case 0xc:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0xc);
        }
        v4 = v1 == '\x01';
        __RINvXs4V_CshvfOvuTnwyl_21delta_remote_protocolNtB7_23GetSharedThreadResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol23GetSharedThreadResponseNtB5_5ErrorEINtB5_7ContextB1a_B2c_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs7_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -2) {
          a0[0xf] = v23;
          a0[0x10] = v24;
          a0[0x11] = v25;
          a0[0x12] = v26;
          a0[0x13] = v27;
          a0[0x14] = v28;
          a0[7] = v15;
          a0[8] = v16;
          a0[9] = v17;
          a0[10] = v18;
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[0x15] = v29;
          a0[5] = v13;
          a0[6] = v14;
          v6 = 5;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d5938;
      }
      break;
    case 0xd:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0xd);
        }
        v4 = v1 == '\x01';
        __RINvXs47_CshvfOvuTnwyl_21delta_remote_protocolNtB7_23FetchActorUsersResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol23FetchActorUsersResponseNtB5_5ErrorEINtB5_7ContextB1a_B2c_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs9_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 6;
          goto label_1055d5b34;
        }
        goto label_1055d593c;
      }
      break;
    case 0xe:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0xe);
        }
        v4 = v1 == '\x01';
        __RINvXs43_CshvfOvuTnwyl_21delta_remote_protocolNtB7_29FetchHistoryTimelinesResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol29FetchHistoryTimelinesResponseNtB5_5ErrorEINtB5_7ContextB1a_B2i_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsb_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 7;
          goto label_1055d5b34;
        }
        goto label_1055d593c;
      }
      break;
    case 0x17:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x17);
        }
        v4 = v1 == '\x01';
        __RINvXs3T_CshvfOvuTnwyl_21delta_remote_protocolNtB7_30FetchHistoryCheckpointResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol30FetchHistoryCheckpointResponseNtB5_5ErrorEINtB5_7ContextB1a_B2j_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsd_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[0x15] = v29;
          a0[0x16] = v30;
          a0[0x17] = v31;
          a0[0x18] = v32;
          a0[0x19] = v33;
          a0[0x1a] = v34;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[0xf] = v23;
          a0[0x10] = v24;
          a0[0x11] = v25;
          a0[0x12] = v26;
          a0[0x13] = v27;
          a0[0x14] = v28;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          a0[9] = v17;
          a0[10] = v18;
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0x1b] = v35;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          v6 = 8;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x18:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x18);
        }
        v4 = v1 == '\x01';
        __RINvXs5p_CshvfOvuTnwyl_21delta_remote_protocolNtB7_26UpdateSharedThreadResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol26UpdateSharedThreadResponseNtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          v6 = 9;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x1a:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x1a);
        }
        v4 = v1 == '\x01';
        __RINvXs7L_CshvfOvuTnwyl_21delta_remote_protocolNtB7_30SyncRepositoryMetadataResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol30SyncRepositoryMetadataResponseNtB5_5ErrorEINtB5_7ContextB1a_B2j_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsh_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[7] = v15;
          a0[8] = v16;
          a0[9] = v17;
          a0[10] = v18;
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          v6 = 10;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x1b:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x1b);
        }
        v4 = v1 == '\x01';
        __RINvXs7w_NtCs3D23YHuNlAj_7deltadb7historyNtB7_26FetchHistoryDeltasResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCs3D23YHuNlAj_7deltadb7history26FetchHistoryDeltasResponseNtB5_5ErrorEINtB5_7ContextB1a_B2a_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB3J_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsj_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          v6 = 3;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x1e:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],v5,0x1e);
        }
        v2[0] = v1 == '\x01';
        v6 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB2H_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsl_0ECselsIFnXOfRf_12delta_remote(__RINvXsB_CscrEF41KkH36_9versioneduNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(a1,v2));
        if (!v6) {
          *a0 = 0xb;
          return;
        }
label_1055d5ae0:
        *a0 = -1;
        a0[1] = v6;
        return;
      }
      break;
    case 0x1f:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x1f);
        }
        v4 = v1 == '\x01';
        __RINvXs8_CshvfOvuTnwyl_21delta_remote_protocolNtB6_29CreateHistoryTimelineResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol29CreateHistoryTimelineResponseNtB5_5ErrorEINtB5_7ContextB1a_B2i_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsn_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -2) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0xc;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d5938;
      }
      break;
    case 0x20:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],v5,0x20);
        }
        v2[0] = v1 == '\x01';
        v6 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB2H_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsp_0ECselsIFnXOfRf_12delta_remote(__RINvXsB_CscrEF41KkH36_9versioneduNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(a1,v2));
        if (!v6) {
          *a0 = 0xd;
          return;
        }
        goto label_1055d5ae0;
      }
      break;
    case 0x21:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v2[1],v5,0x21);
        }
        v2[0] = v1 == '\x01';
        v6 = __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultuNtB5_5ErrorEINtB5_7ContextuB1b_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB2H_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsr_0ECselsIFnXOfRf_12delta_remote(__RINvXsB_CscrEF41KkH36_9versioneduNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(a1,v2));
        if (!v6) {
          *a0 = 0xe;
          return;
        }
        goto label_1055d5ae0;
      }
      break;
    case 0x22:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x22);
        }
        v4 = v1 == '\x01';
        __RINvXs4Z_CshvfOvuTnwyl_21delta_remote_protocolNtB7_31GetSharedThreadSettingsResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol31GetSharedThreadSettingsResponseNtB5_5ErrorEINtB5_7ContextB1a_B2k_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEst_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -2) {
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[0xf] = v23;
          a0[0x10] = v24;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          a0[0x11] = v25;
          a0[9] = v17;
          a0[10] = v18;
          v6 = 0xf;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d5938;
      }
      break;
    case 0x23:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x23);
        }
        v4 = v1 == '\x01';
        __RINvXs3N_CshvfOvuTnwyl_21delta_remote_protocolNtB7_38FetchHistoryCheckpointBackfillResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol38FetchHistoryCheckpointBackfillResponseNtB5_5ErrorEINtB5_7ContextB1a_B2r_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsv_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[9] = v17;
          a0[10] = v18;
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[0xf] = v23;
          a0[0x10] = v24;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          v6 = 0x10;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x24:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x24);
        }
        v4 = v1 == '\x01';
        __RINvXs3R_CshvfOvuTnwyl_21delta_remote_protocolNtB7_35FetchHistoryCheckpointRangeResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol35FetchHistoryCheckpointRangeResponseNtB5_5ErrorEINtB5_7ContextB1a_B2o_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsx_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x11;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x25:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x25);
        }
        v4 = v1 == '\x01';
        __RINvXs6i_CshvfOvuTnwyl_21delta_remote_protocolNtB7_25FetchUserProfilesResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol25FetchUserProfilesResponseNtB5_5ErrorEINtB5_7ContextB1a_B2e_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsz_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 0x12;
          goto label_1055d5b34;
        }
        goto label_1055d593c;
      }
      break;
    case 0x26:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x26);
        }
        v4 = v1 == '\x01';
        __RINvXs7o_CshvfOvuTnwyl_21delta_remote_protocolNtB7_25GetSharedWorktreeResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol25GetSharedWorktreeResponseNtB5_5ErrorEINtB5_7ContextB1a_B2e_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsB_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        *(unsigned long *)v2 = *(unsigned long *)v5;
        if (v17 != -3) {
          a0[3] = *(unsigned long *)&v5[8];
          a0[4] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[5] = v12;
          a0[6] = v13;
          a0[7] = v14;
          a0[8] = v15;
          a0[0xd] = v20;
          *a0 = 0x13;
          a0[0xb] = v18;
          a0[0xc] = v19;
          a0[2] = *(unsigned long *)v5;
          a0[9] = v16;
          a0[10] = v17;
          return;
        }
        goto label_1055d4c7c;
      }
      break;
    case 0x27:
      if (!(v38 & 1)) {
        if (*a2 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v4,v2,0x27);
        }
        __RINvXs7H_CshvfOvuTnwyl_21delta_remote_protocolNtB7_30SharedWorktreeMutationResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol30SharedWorktreeMutationResponseNtB5_5ErrorEINtB5_7ContextB1a_B2j_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsD_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x14;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x28:
      if (!(v38 & 1)) {
        if (*a2 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(&v4,v2,0x28);
        }
        __RINvXs7H_CshvfOvuTnwyl_21delta_remote_protocolNtB7_30SharedWorktreeMutationResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol30SharedWorktreeMutationResponseNtB5_5ErrorEINtB5_7ContextB1a_B2j_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsF_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x15;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x29:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x29);
        }
        v4 = v1 == '\x01';
        __RINvXs7s_CshvfOvuTnwyl_21delta_remote_protocolNtB7_26FindSharedWorktreeResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol26FindSharedWorktreeResponseNtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsH_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -2) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 0x16;
          goto label_1055d5b34;
        }
        goto label_1055d5938;
      }
      break;
    case 0x2a:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x2a);
        }
        v4 = v1 == '\x01';
        __RINvXs7i_CshvfOvuTnwyl_21delta_remote_protocolNtB7_28CreateSharedWorktreeResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol28CreateSharedWorktreeResponseNtB5_5ErrorEINtB5_7ContextB1a_B2h_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsJ_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x17;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x2b:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x2b);
        }
        v4 = v1 == '\x01';
        __RINvXs9q_CshvfOvuTnwyl_21delta_remote_protocolNtB7_24PutHistoryRecordResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol24PutHistoryRecordResponseNtB5_5ErrorEINtB5_7ContextB1a_B2d_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsL_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[9] = v17;
          a0[10] = v18;
          a0[0xb] = v19;
          a0[0xc] = v20;
          a0[0xd] = v21;
          a0[0xe] = v22;
          a0[0xf] = v23;
          a0[0x10] = v24;
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          a0[6] = v14;
          a0[7] = v15;
          a0[8] = v16;
          v6 = 0x18;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x2c:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x2c);
        }
        v4 = v1 == '\x01';
        __RINvXs9g_CshvfOvuTnwyl_21delta_remote_protocolNtB7_25GetHistoryRecordsResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol25GetHistoryRecordsResponseNtB5_5ErrorEINtB5_7ContextB1a_B2e_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsN_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x19;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0x2d:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0x2d);
        }
        v4 = v1 == '\x01';
        __RINvXs9i_CshvfOvuTnwyl_21delta_remote_protocolNtB7_26ListHistoryRecordsResponseNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtCshvfOvuTnwyl_21delta_remote_protocol26ListHistoryRecordsResponseNtB5_5ErrorEINtB5_7ContextB1a_B2f_E12with_contextNtNtCshxvaOLs88l5_5alloc6string6StringNCINvXs9e_B1c_NtB1c_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsP_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          a0[3] = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          a0[4] = v12;
          a0[5] = v13;
          v6 = 0x1a;
          *(unsigned long *)&v2[8] = *(unsigned long *)&v5[8];
          *(unsigned long *)v2 = *(unsigned long *)v5;
          goto label_1055d52f4;
        }
        goto label_1055d593c;
      }
      break;
    case 0xff:
      if (!(v38 & 1)) {
        v1 = *a2;
        if (v1 == '\x01') {
          *(unsigned __int128 *)v2 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v2,0xff);
        }
        v4 = v1 == '\x01';
        __RINvXs0_CscrEF41KkH36_9versionedNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_9Versioned16decode_versionedRShECselsIFnXOfRf_12delta_remote(v2,a1,&v4);
        __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_5ErrorEINtB5_7ContextB1a_B1M_E12with_contextB1a_NCINvXs9e_CshvfOvuTnwyl_21delta_remote_protocolNtB2N_12ResponseBodyNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsR_0ECselsIFnXOfRf_12delta_remote(v5,v2);
        if (*(unsigned long *)v5 != -1) {
          v6 = CONCAT26(v11,CONCAT15(v10,CONCAT14(v9,v8)));
          v7 = 0x1b;
          goto label_1055d5b34;
        }
        goto label_1055d593c;
      }
    
  }
  v8 = v36;
  v9 = v37;
  v10 = v38;
  v11 = v39;
  __RINvCscrEF41KkH36_9versioned25read_unknown_enum_variantRShECselsIFnXOfRf_12delta_remote(v2,a1,v5);
  *(unsigned long *)&v5[8] = *(unsigned long *)&v2[8];
  if (*(unsigned long *)v2) {
    a0[3] = CONCAT26(v39,CONCAT15(v38,CONCAT14(v37,v36)));
    a0[4] = v40;
    v6 = 0x1c;
label_1055d52f4:
    *a0 = v6;
    a0[1] = *(long *)v2;
    a0[2] = *(long *)&v2[8];
    return;
  }
label_1055d5938:
  *(long *)v5 = -1;
label_1055d593c:
  *a0 = *(long *)v5;
  a0[1] = *(long *)&v5[8];
  return;
}
