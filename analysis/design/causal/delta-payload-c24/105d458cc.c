// Generated c pseudocode; not original source.
// Address: 0x105d458cc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs6h_NtCs3D23YHuNlAj_7deltadb7historyNtB7_14MapInsertDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w26
  int v2; // w22
  long v3; // stack - 0x150 | x27 | x8
  long v4; // stack - 0xf0 | x23
  char v5; // stack - 0x15c | stack - 0xe8 | w28 | w9
  long v6; // stack - 0xe0 | x27 | x28
  unsigned int v7; // stack - 0x9c | stack - 0xbc | w22 | w9
  char v8; // stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | w8
  char v9 [16]; // stack - 0x140
  char v10 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x8
  long v11; // stack - 0x158 | stack - 0xf0 | x23 | x27 | x28 | x9
  char v12; // stack - 0x141 | tmpzr | w8 | zr
  char v13 [17]; // stack - 0x111
  char *v14; // stack - 0xcc | stack - 0xd0 | w8 | w9
  char v15 [16]; // stack - 0x100
  long v16; // x0
  long v17; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x20
  long v18; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x24
  long v19; // stack - 0x158 | stack - 0xf0 | x0 | x27 | x9
  unsigned long v20; // d0 | stack - 0x130
  undefined7 v21; // stack - 0x128
  char v22; // stack - 0x121 | stack - 0xd8
  undefined7 v23; // stack - 0x120 | stack - 0xd7
  char v24; // stack - 0x15c | stack - 0xe8 | w28 | w9
  undefined7 v25; // stack - 0xe7
  long v26; // stack - 0xe0 | x25 | x27 | x28
  char v27; // stack - 0xd8
  undefined7 v28; // stack - 0xd7
  long v29; // stack - 0xc8 | x10
  unsigned short v30; // stack - 0x9f | stack - 0xbf | stack - 0xcf | w9
  char v31; // stack - 0x9d | stack - 0xbd | stack - 0xcd | w9
  unsigned int v32; // stack - 0x9c | stack - 0xbc | stack - 0xcc | w22 | w9
  long v33; // stack - 0x98 | stack - 0xb8 | stack - 0xc8 | x10 | x20 | x24
  unsigned long v34; // stack - 0xb0 | x9
  long v35; // stack - 0x158 | stack - 0x98 | stack - 0xa8 | stack - 0xb8 | stack - 0xf0 | x0 | x20 | x24 | x27 | x9
  char v36 [12]; // stack - 0x9c | stack - 0xbc | w22 | w9
  long v37; // stack - 0x98
  unsigned long v38; // stack - 0x90 | stack - 0xb0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v8,a1);
  if (v8 != '\xff') { // branch-flip
    v10[3] = v31;
    *(unsigned short *)&v10[1] = v30;
    v36 = SUB1612(*(unsigned __int128 *)v10,4);
    v10[0] = v8;
    v36 = v32;
    v37 = (void *)v33;
    v19 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v10);
  }
  else {
    v7 = v32;
    if (!v32) {
      v19 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0Bb_();
      goto label_105d45c10;
    }
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v10,0);
    }
    v12 = v1 == '\x01';
    __RINvXs1g_NtCs3D23YHuNlAj_7deltadb7historyNtB7_5MapIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v11,a1,&v12);
    v5 = v24;
    v19 = v11;
    if (v24 != '\xff') { // branch-flip
      v21 = (undefined7)((unsigned long)v26 >> 8);
      v20 = CONCAT17((char)v26,v25);
      v23 = v28;
      v22 = v27;
      if (v7 == 1) {
        v19 = __RNCINvXs6h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_14MapInsertDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs5_0Bb_();
        goto label_105d45c10;
      }
      if (v1) {
        *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v10,1);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v14,a1);
      if ((char)v14 != '\xff') { // branch-flip
        v30 = *(unsigned short *)((char *)&v14 + 1);
        v31 = ((char *)&v14)[3];
        v8 = (char)v14;
        v32 = ((unsigned int *)&v14)[1];
        v33 = v29;
        v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v8);
      }
      else {
        __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v8,a1,((unsigned int *)&v14)[1]);
        *(long *)v10 = (long)CONCAT44(v32,CONCAT13(v31,CONCAT21(v30,v8)));
        v17 = v33;
        if (*(long *)v10 != (unsigned long *)0xffffffffffffffff) {
          v37 = (void *)v33;
          v38 = v34;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v11,v10);
          v4 = v11;
          v17 = CONCAT71(v25,v24);
          if (v11) {
            v6 = v26;
            v3 = CONCAT71(v28,v27);
            if (3 <= v7) { // branch-flip
              if (v1) {
                *(unsigned __int128 *)v10 = *(char (*)[16])&a2[1];
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v15,v10,2);
              }
              __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v14,a1);
              if ((char)v14 != '\xff') { // branch-flip
                v30 = *(unsigned short *)((char *)&v14 + 1);
                v31 = ((char *)&v14)[3];
                v8 = (char)v14;
                v32 = ((unsigned int *)&v14)[1];
                v33 = v29;
                v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v8);
              }
              else {
                __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v8,a1,((unsigned int *)&v14)[1]);
                *(long *)v10 = (long)CONCAT44(v32,CONCAT13(v31,CONCAT21(v30,v8)));
                v18 = v33;
                if (*(long *)v10 != (unsigned long *)0xffffffffffffffff) {
                  v37 = (void *)v33;
                  v38 = v34;
                  __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v11,v10);
                  v18 = CONCAT71(v25,v24);
                  if (v11) {
                    v2 = v7 - 3;
                    while( true ) {
                      if (!v2) {
                        *(unsigned long *)((long)a0 + 9) = v20;
                        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v22,v21);
                        *a0 = v19;
                        *(char *)&a0[1] = v5;
                        a0[3] = CONCAT71(v23,v22);
                        a0[4] = v4;
                        a0[5] = v17;
                        a0[6] = v6;
                        a0[7] = v3;
                        a0[8] = v11;
                        a0[9] = v18;
                        a0[10] = v26;
                        a0[0xb] = CONCAT71(v28,v27);
                        return;
                      }
                      v16 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                      if (v16) break;
                      v2 -= 1;
                    }
                    *a0 = v16;
                    *(char *)&a0[1] = 0xff;
                    (**(void **)(v11 + 0x20))(CONCAT71(v28,v27),v18,v26);
                    (**(void **)(v4 + 0x20))(v3,v17,v6); // return-dupe
                    return;
                  }
                }
              }
              v14 = (char *)0x1091c611f;
              v29 = 0x20;
              *(unsigned long **)v10 = &v14;
              v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942f413,v10);
              *(unsigned long *)v10 = (unsigned long *)0xffffffffffffffff;
              v35 = v18;
              v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
            }
            else {
              v19 = __RNCINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
            }
            *a0 = v19;
            *(char *)&a0[1] = 0xff;
            (**(void **)(v4 + 0x20))(v3,v17,v6);
            return;
          }
        }
      }
      v14 = (char *)0x1091c611f;
      v29 = 0x20;
      v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(unsigned long **)v10 = &v14;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942f3e0,v10);
      v35 = v17;
    }
    else {
      v14 = (char *)0x1091c611f;
      v29 = 0x20;
      v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(unsigned long **)v10 = &v14;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x10942e102,v10);
      v35 = v11;
    }
    *(unsigned long *)v10 = (unsigned long *)0xffffffffffffffff;
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v8,v10);
  }
label_105d45c10:
  *a0 = v19;
  *(char *)&a0[1] = 0xff;
  return;
}
