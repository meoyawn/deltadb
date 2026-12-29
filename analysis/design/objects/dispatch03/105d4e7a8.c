// Generated c pseudocode; not original source.
// Address: 0x105d4e7a8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsbV_NtCs3D23YHuNlAj_7deltadb7historyNtB7_8MapValueNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w28
  long v2; // x23
  long v3; // stack - 0xf0 | x26
  long v4; // stack - 0xe0 | x22
  unsigned int v5; // stack - 0x9c | stack - 0xbc | w27 | w9
  char v6; // stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | w8
  char v7 [16]; // stack - 0x131
  char v8 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x8
  char *v9; // stack - 0xcc | stack - 0xd0 | w8 | w9
  long v10; // stack - 0xf0 | x24 | x26
  char v11 [16]; // stack - 0x120
  char v12; // stack - 0x121 | w24
  long v13; // x0
  long v14; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x20
  int v15; // w25
  unsigned long v16; // d0 | stack - 0x110
  undefined7 v17; // stack - 0x108
  char v18; // stack - 0x101 | stack - 0xd8
  undefined7 v19; // stack - 0x100 | stack - 0xd7
  char v20; // stack - 0xe8 | w28
  undefined7 v21; // stack - 0xe7
  long v22; // stack - 0xe0 | x22
  char v23; // stack - 0xd8
  undefined7 v24; // stack - 0xd7
  long v25; // stack - 0xc8 | x10
  unsigned short v26; // stack - 0x9f | stack - 0xbf | stack - 0xcf | w9
  char v27; // stack - 0x9d | stack - 0xbd | stack - 0xcd | w9
  unsigned int v28; // stack - 0x9c | stack - 0xbc | stack - 0xcc | w27 | w9
  long v29; // stack - 0x98 | stack - 0xb8 | stack - 0xc8 | x10 | x20
  unsigned long v30; // stack - 0xb0 | x9
  long v31; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | stack - 0xf0 | x0 | x20 | x24
  char v32 [12]; // stack - 0x9c | stack - 0xbc | w27 | w9
  long v33; // stack - 0x98
  unsigned long v34; // stack - 0x90 | stack - 0xb0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v6);
  if (v6 != '\xff') { // branch-flip
    v8[3] = v27;
    *(unsigned short *)&v8[1] = v26;
    v32 = SUB1612(*(unsigned __int128 *)v8,4);
    v8[0] = v6;
    v32 = v28;
    v33 = (void *)v29;
    v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v8);
  }
  else {
    v5 = v28;
    if (v28) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v8,0);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v9,a1);
      if ((char)v9 != '\xff') { // branch-flip
        v26 = *(unsigned short *)((char *)&v9 + 1);
        v27 = ((char *)&v9)[3];
        v6 = (char)v9;
        v28 = ((unsigned int *)&v9)[1];
        v29 = v25;
        v14 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v6);
      }
      else {
        __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v6,a1,((unsigned int *)&v9)[1]);
        *(long *)v8 = (long)CONCAT44(v28,CONCAT13(v27,CONCAT21(v26,v6)));
        v14 = v29;
        if (*(long *)v8 != (unsigned long *)0xffffffffffffffff) {
          v33 = (void *)v29;
          v34 = v30;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v10,v8);
          v3 = v10;
          v14 = CONCAT71(v21,v20);
          if (v10) {
            v4 = v22;
            v2 = CONCAT71(v24,v23);
            if (v5 != 1) { // branch-flip
              if (v1) {
                *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v8,1);
              }
              v12 = v1 != '\0';
              __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v10,a1,&v12);
              if (v20 != '\x02') {
                v17 = (undefined7)((unsigned long)v22 >> 8);
                v16 = CONCAT17((char)v22,v21);
                v19 = v24;
                v18 = v23;
                if (3 <= v5) {
                  v15 = v5 - 2;
                  do {
                    v13 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                    if (v13) goto label_105d4ea30;
                    v15 -= 1;
                  } while (v15);
                }
                *(unsigned long *)((long)a0 + 9) = v16;
                *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v18,v17);
                *a0 = v10;
                *(char *)&a0[1] = v20;
                a0[3] = CONCAT71(v19,v18);
                a0[4] = v3;
                a0[5] = v14;
                a0[6] = v4;
                a0[7] = v2;
                return;
              }
              v9 = (char *)0x1091d3672;
              v25 = 0x1a;
              *(unsigned long **)v8 = &v9;
              v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942fc12,v8);
              v31 = v10;
              *(unsigned long *)v8 = (unsigned long *)0xffffffffffffffff;
              v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
            }
            else {
              v13 = __RNCINvXsbV_NtCs3D23YHuNlAj_7deltadb7historyNtB9_8MapValueNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
            }
label_105d4ea30:
            *a0 = v13;
            *(char *)&a0[1] = 2;
            (**(void **)(v3 + 0x20))(v2,v14,v4);
            return;
          }
        }
      }
      v9 = (char *)0x1091d3672;
      v25 = 0x1a;
      *(unsigned long **)v8 = &v9;
      v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942fc4b,v8);
      *(unsigned long *)v8 = (unsigned long *)0xffffffffffffffff;
      v31 = v14;
      v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
    }
    else {
      v14 = __RNCINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
    }
  }
  *a0 = v14;
  *(char *)&a0[1] = 2;
  return;
}
