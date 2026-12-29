// Generated c pseudocode; not original source.
// Address: 0x105d44ddc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // stack - 0x80 | stack - 0xa0 | stack - 0xb0 | w8
  char v2 [16]; // stack - 0xe0
  char v3 [4]; // q0 | stack - 0x7d | stack - 0x7f | stack - 0x80 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | w8 | w9 | x8
  unsigned long v4; // stack - 0xac | stack - 0xb0 | w8 | w9
  long v5; // stack - 0xd0 | x25
  long v6; // stack - 0x78 | stack - 0x88 | stack - 0x98 | stack - 0xc8 | x0 | x21
  int v7; // stack - 0x7c | stack - 0x9c | w24 | w9
  long v8; // stack - 0xc8 | x21
  long v9; // stack - 0xc0 | x22
  long v10; // stack - 0xb8 | x23
  long v11; // stack - 0xa8 | x10
  unsigned short v12; // stack - 0x7f | stack - 0x9f | stack - 0xaf | w9
  char v13; // stack - 0x7d | stack - 0x9d | stack - 0xad | w9
  int v14; // stack - 0x7c | stack - 0x9c | stack - 0xac | w24 | w9
  long v15; // stack - 0x78 | stack - 0x98 | stack - 0xa8 | x10 | x21
  unsigned long v16; // stack - 0x90 | x9
  long v17; // stack - 0x78 | stack - 0x88 | stack - 0x98 | stack - 0xc8 | x0 | x21
  char v18 [12]; // stack - 0x7c | stack - 0x9c | w24 | w9
  long v19; // stack - 0x78
  unsigned long v20; // stack - 0x70 | stack - 0x90 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v1,a1);
  if (v1 != '\xff') { // branch-flip
    v3[3] = v13;
    *(unsigned short *)&v3[1] = v12;
    v18 = SUB1612(*(unsigned __int128 *)v3,4);
    v3[0] = v1;
    v18 = v14;
    v19 = (void *)v15;
    v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v3);
  }
  else {
    v7 = v14;
    if (v14) { // branch-flip
      if (*a2 == '\x01') {
        *(unsigned __int128 *)v3 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v2,v3,0);
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v4,a1);
      if ((char)v4 != '\xff') { // branch-flip
        v12 = *(unsigned short *)((char *)&v4 + 1);
        v13 = ((char *)&v4)[3];
        v1 = v4;
        v14 = ((int *)&v4)[1];
        v15 = v11;
        v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v1);
      }
      else {
        __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v1,a1,((int *)&v4)[1]);
        v6 = v15;
        if (CONCAT44(v14,CONCAT13(v13,CONCAT21(v12,v1))) != -1) {
          v20 = v16;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v5,v3);
          v6 = v8;
          if (v5) {
            do {
              v7 -= 1;
              if (!v7) {
                *a0 = v5;
                a0[1] = v8;
                a0[2] = v9;
                a0[3] = v10;
                return;
              }
              v6 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            } while (!v6);
            *a0 = 0;
            a0[1] = v6;
            (**(void **)(v5 + 0x20))(v10,v8,v9);
            return;
          }
        }
      }
      v4 = (char *)0x1091c601a;
      v11 = 0x25;
      *(unsigned long **)v3 = &v4;
      v19 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v1,0x10942fc4b,v3);
      *(unsigned long *)v3 = (unsigned long *)0xffffffffffffffff;
      v17 = v6;
      v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v1,v3);
    }
    else {
      v6 = __RNCINvXs5Z_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CreateRegisterDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
    }
  }
  *a0 = 0;
  a0[1] = v6;
  return;
}
