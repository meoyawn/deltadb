// Generated c pseudocode; not original source.
// Address: 0x105d4555c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs65_NtCs3D23YHuNlAj_7deltadb7historyNtB7_16RegisterSetDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w23
  char v2; // stack - 0xd8 | w26
  unsigned int v3; // stack - 0x8c | stack - 0xac | w25 | w9
  char v4; // stack - 0x90 | stack - 0xb0 | stack - 0xc0 | w8
  char v5 [16]; // stack - 0x120
  char v6 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  long v7; // stack - 0xe0 | x24 | x27
  char v8; // stack - 0x121 | tmpzr | w8 | zr
  char v9 [16]; // stack - 0xf0
  unsigned long v10; // stack - 0xbc | stack - 0xc0 | w8 | w9
  long v11; // x0
  long v12; // stack - 0xe0 | x0 | x24
  int v13; // w25
  unsigned long v14; // d0 | stack - 0x110
  undefined7 v15; // stack - 0x108
  char v16; // stack - 0x101 | stack - 0xc8
  undefined7 v17; // stack - 0x100 | stack - 0xc7
  char v18; // stack - 0xd8 | w26
  undefined7 v19; // stack - 0xd7
  long v20; // stack - 0xd0 | x22
  char v21; // stack - 0xc8
  undefined7 v22; // stack - 0xc7
  long v23; // stack - 0xb8 | x10
  unsigned short v24; // stack - 0x8f | stack - 0xaf | stack - 0xbf | w9
  char v25; // stack - 0x8d | stack - 0xad | stack - 0xbd | w9
  unsigned int v26; // stack - 0x8c | stack - 0xac | stack - 0xbc | w25 | w9
  long v27; // stack - 0x88 | stack - 0xa8 | stack - 0xb8 | x10 | x21
  unsigned long v28; // stack - 0xa0 | x9
  long v29; // stack - 0x88 | stack - 0x98 | stack - 0xa8 | stack - 0xe0 | x0 | x21 | x24
  char v30 [12]; // stack - 0x8c | stack - 0xac | w25 | w9
  long v31; // stack - 0x88
  unsigned long v32; // stack - 0x80 | stack - 0xa0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v4,a1);
  if (v4 != '\xff') { // branch-flip
    v6[3] = v25;
    *(unsigned short *)&v6[1] = v24;
    v30 = SUB1612(*(unsigned __int128 *)v6,4);
    v6[0] = v4;
    v30 = v26;
    v31 = (void *)v27;
    v12 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v6);
  }
  else {
    v3 = v26;
    if (v26) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v5,v6,0);
      }
      v8 = v1 == '\x01';
      __RINvXs2u_NtCs3D23YHuNlAj_7deltadb7historyNtB7_10RegisterIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v7,a1,&v8);
      v2 = v18;
      v12 = v7;
      if (v18 != '\xff') { // branch-flip
        v15 = (undefined7)((unsigned long)v20 >> 8);
        v14 = CONCAT17((char)v20,v19);
        v17 = v22;
        v16 = v21;
        if (v3 == 1) {
          v12 = __RNCINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
          goto label_105d457f8;
        }
        if (v1) {
          *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v6,1);
        }
        __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v10,a1);
        if ((char)v10 != '\xff') { // branch-flip
          v24 = *(unsigned short *)((char *)&v10 + 1);
          v25 = ((char *)&v10)[3];
          v4 = v10;
          v26 = ((unsigned int *)&v10)[1];
          v27 = v23;
          v29 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v4);
        }
        else {
          __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v4,a1,((unsigned int *)&v10)[1]);
          v29 = v27;
          if (CONCAT44(v26,CONCAT13(v25,CONCAT21(v24,v4))) != -1) {
            v32 = v28;
            __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v7,v6);
            v29 = CONCAT71(v19,v18);
            if (v7) {
              if (3 <= v3) {
                v13 = v3 - 2;
                do {
                  v11 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                  if (v11) {
                    *a0 = v11;
                    *(char *)&a0[1] = 0xff;
                    (**(void **)(v7 + 0x20))(CONCAT71(v22,v21),v29,v20);
                    return;
                  }
                  v13 -= 1;
                } while (v13);
              }
              *(unsigned long *)((long)a0 + 9) = v14;
              *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v16,v15);
              *a0 = v12;
              *(char *)&a0[1] = v2;
              a0[3] = CONCAT71(v17,v16);
              a0[4] = v7;
              a0[5] = v29;
              a0[6] = v20;
              a0[7] = CONCAT71(v22,v21);
              return;
            }
          }
        }
        v10 = (char *)0x1091c60fd;
        v23 = 0x22;
        v31 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long **)v6 = &v10;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942e094,v6);
      }
      else {
        v10 = (char *)0x1091c60fd;
        v23 = 0x22;
        v31 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        *(unsigned long **)v6 = &v10;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942e102,v6);
        v29 = v7;
      }
      *(unsigned long *)v6 = (unsigned long *)0xffffffffffffffff;
      v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,v6);
    }
    else {
      v12 = __RNCINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB9_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs4_0Bb_();
    }
  }
label_105d457f8:
  *a0 = v12;
  *(char *)&a0[1] = 0xff;
  return;
}
