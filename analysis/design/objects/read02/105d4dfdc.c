// Generated c pseudocode; not original source.
// Address: 0x105d4dfdc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsbP_NtCs3D23YHuNlAj_7deltadb7historyNtB7_13RegisterEntryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long *a1,char *a2) // return-dupe x2
{
  long v1; // x22
  char *v2; // stack - 0x110 | x26
  long v3; // stack - 0x100 | x21
  unsigned int v4; // stack - 0x9c | stack - 0xbc | w27 | w9
  char v5; // stack - 0xa0 | stack - 0xc0 | stack - 0xd0 | w8
  char v6 [16]; // stack - 0x151
  char v7 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x8
  char *v8; // stack - 0xcc | stack - 0xd0 | w8 | w9
  char *v9; // stack - 0x110 | x24 | x26
  char v10 [16]; // stack - 0x140
  char v11; // stack - 0x141 | w24
  long v12; // x0
  long v13; // stack - 0x98 | stack - 0xa8 | stack - 0xb8 | x0 | x20
  int v14; // w25
  char v15; // stack - 0x108 | w28
  unsigned long v16; // d0 | stack - 0x130
  undefined7 v17; // stack - 0x128
  char v18; // stack - 0x121 | stack - 0xf8
  undefined7 v19; // stack - 0x120 | stack - 0xf7
  char v20; // stack - 0x108 | w28
  undefined7 v21; // stack - 0x107
  long v22; // stack - 0x100 | x21
  char v23; // stack - 0x121 | stack - 0xf8
  undefined7 v24; // stack - 0x120 | stack - 0xf7
  unsigned long v25; // d0 | stack - 0x130 | stack - 0xf0
  undefined7 v26; // stack - 0x128 | stack - 0xe8
  char v27; // stack - 0x121 | stack - 0xe1 | stack - 0xf8
  undefined7 v28; // stack - 0x120 | stack - 0xe0 | stack - 0xf7
  long v29; // stack - 0xc8 | x10
  unsigned short v30; // stack - 0x9f | stack - 0xbf | stack - 0xcf | w9
  char v31; // stack - 0x9d | stack - 0xbd | stack - 0xcd | w9
  unsigned int v32; // stack - 0x9c | stack - 0xbc | stack - 0xcc | w27 | w9
  long v33; // stack - 0x98 | stack - 0xb8 | stack - 0xc8 | x10 | x20
  unsigned long v34; // stack - 0xb0 | x9
  char *v35; // stack - 0x110 | stack - 0xa8 | x24
  char v36 [12]; // stack - 0x9c | stack - 0xbc | w27 | w9
  long v37; // stack - 0x98
  unsigned long v38; // stack - 0x90 | stack - 0xb0 | x9
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v5);
  if (v5 != '\xff') { // branch-flip
    v7[3] = v31;
    *(unsigned short *)&v7[1] = v30;
    v36 = SUB1612(*(unsigned __int128 *)v7,4);
    v7[0] = v5;
    v36 = v32;
    v37 = (void *)v33;
    v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v7);
  }
  else {
    v4 = v32;
    if (!v32) {
      v13 = __RNCINvXsbP_NtCs3D23YHuNlAj_7deltadb7historyNtB9_13RegisterEntryNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
      goto label_105d4e254;
    }
    v15 = *a2;
    if (v15 == '\x01') {
      *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v6,v7,0);
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v8,a1);
    if ((char)v8 != '\xff') { // branch-flip
      v30 = *(unsigned short *)((char *)&v8 + 1);
      v31 = ((char *)&v8)[3];
      v5 = (char)v8;
      v32 = ((unsigned int *)&v8)[1];
      v33 = v29;
      v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v5);
    }
    else {
      __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v5,a1,((unsigned int *)&v8)[1]);
      *(long *)v7 = (long)CONCAT44(v32,CONCAT13(v31,CONCAT21(v30,v5)));
      v13 = v33;
      if (*(long *)v7 != (unsigned long *)0xffffffffffffffff) {
        v37 = (void *)v33;
        v38 = v34;
        __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v9,v7);
        v2 = v9;
        v13 = CONCAT71(v21,v20);
        if (v9) {
          v3 = v22;
          v1 = CONCAT71(v24,v23);
          if (v4 != 1) {
            if (!a1[1]) {
              v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_105d4e2ac:
              *a0 = v12;
              *(char *)&a0[1] = 0xff;
              (**(void **)&v2[0x20])(v1,v13,v3);
              return;
            }
            if (*(char *)*a1 != '\xc0') { // branch-flip
              if (v15) {
                *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
                __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v10,v7,1);
              }
              v11 = v15 != '\0';
              __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdENtB6_9Versioned16decode_versionedRShEB1a_(&v9,a1,&v11);
              if (v20 == '\xff') {
                v8 = (char *)0x1091d3638;
                v29 = 0x1f;
                *(unsigned long **)v7 = &v8;
                v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10942fc12,v7);
                v35 = v9;
                *(unsigned long *)v7 = (unsigned long *)0xffffffffffffffff;
                v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v5,v7);
                goto label_105d4e2ac;
              }
              v17 = (undefined7)((unsigned long)v22 >> 8);
              v16 = CONCAT17((char)v22,v21);
              v18 = v23;
              v19 = v24;
              a2 = v9;
              v15 = v20;
            }
            else {
              *a1 = (unsigned long)&((char *)*a1)[1];
              a1[1] = a1[1] + -1;
              v15 = '\xff';
            }
            if (3 <= v4) {
              v14 = v4 - 2;
              do {
                v12 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
                if (v12) goto label_105d4e2ac;
                v14 -= 1;
              } while (v14);
            }
            if (v15 != '\xff') {
              v25 = v16;
              v26 = v17;
              v28 = v19;
              v27 = v18;
              goto label_105d4e180;
            }
          }
          v15 = '\x02';
label_105d4e180:
          *a0 = (long)a2;
          *(char *)&a0[1] = v15;
          *(unsigned long *)((long)a0 + 9) = v25;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v27,v26);
          a0[3] = CONCAT71(v28,v27);
          a0[4] = (long)v2;
          a0[5] = v13;
          a0[6] = v3;
          a0[7] = v1;
          return;
        }
      }
    }
    v8 = (char *)0x1091d3638;
    v29 = 0x1f;
    *(unsigned long **)v7 = &v8;
    v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10942ede2,v7);
    *(unsigned long *)v7 = (unsigned long *)0xffffffffffffffff;
    v35 = (char *)v13;
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v5,v7);
  }
label_105d4e254:
  *a0 = v13;
  *(char *)&a0[1] = 0xff;
  return;
}
