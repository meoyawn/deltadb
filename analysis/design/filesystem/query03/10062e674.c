// Generated c pseudocode; not original source.
// Address: 0x10062e674; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB6_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs8hsSsqM5tuH_9delta_app(long *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w26
  unsigned int v2; // stack - 0x8c | stack - 0xac | w24 | w9
  char v3; // stack - 0x90 | stack - 0xb0 | w8
  char v4 [16]; // stack - 0x120
  char v5 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  long v6; // stack - 0xf8 | x23
  char v7; // stack - 0x121 | tmpzr | w8 | zr
  char v8 [16]; // stack - 0xd0
  unsigned long v9; // stack - 0xc0
  long v10; // x0 | x20
  int v11; // w22
  unsigned long v12; // d0 | stack - 0x110
  undefined7 v13; // stack - 0x108
  char v14; // stack - 0x101 | stack - 0xe0
  undefined7 v15; // stack - 0x100 | stack - 0xdf
  char v16; // stack - 0xf0 | w25
  undefined7 v17; // stack - 0xef
  unsigned long v18; // stack - 0xe8
  char v19; // stack - 0xe0
  undefined7 v20; // stack - 0xdf
  unsigned long v21; // stack - 0xb8
  unsigned short v22; // stack - 0x8f | stack - 0xaf | w9
  char v23; // stack - 0x8d | stack - 0xad | w9
  unsigned int v24; // stack - 0x8c | stack - 0xac | w21 | w24 | w9
  unsigned long v25; // stack - 0x88 | stack - 0xa8 | x10
  long v26; // stack - 0x98 | stack - 0xf8 | x0 | x20 | x23
  char v27 [12]; // stack - 0x8c | stack - 0xac | w21 | w24 | w9
  unsigned long v28; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs8hsSsqM5tuH_9delta_app(&v3);
  if (v3 != '\xff') { // branch-flip
    v5[3] = v23;
    *(unsigned short *)&v5[1] = v22;
    v5[0] = v3;
    v27 = v24;
    v28 = (void *)v25;
    v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v5);
  }
  else {
    v2 = v24;
    if (v24) { // branch-flip
      v1 = *a2;
      if (v1 == '\x01') {
        *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v4,v5,0);
      }
      v7 = v1 == '\x01';
      __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShECs8hsSsqM5tuH_9delta_app(&v6,a1,&v7);
      v26 = v6;
      if (v16 != '\x02') { // branch-flip
        v13 = (undefined7)((unsigned long)v18 >> 8);
        v12 = CONCAT17((char)v18,v17);
        v15 = v20;
        v14 = v19;
        if (v2 == 1) {
          v10 = __RNCINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB8_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs8hsSsqM5tuH_9delta_app();
          goto label_10062e8a8;
        }
        if (v1) {
          *(unsigned __int128 *)v5 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v5,1);
        }
        __RINvNtCs4XOKGQdHBC6_3rmp6decode8read_intmRShECs8hsSsqM5tuH_9delta_app(&v3,a1);
        if (v3 == '\xff') {
          if (3 <= v2) {
            v11 = v2 - 2;
            do {
              v10 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs8hsSsqM5tuH_9delta_app(a1);
              if (v10) goto label_10062e8a8;
              v11 -= 1;
            } while (v11);
          }
          *(unsigned long *)((long)a0 + 9) = v12;
          *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v14,v13);
          a0[3] = CONCAT71(v15,v14);
          *a0 = v6;
          *(char *)&a0[1] = v16;
          *(unsigned int *)&a0[4] = v24;
          return;
        }
        v5[3] = v23;
        *(unsigned short *)&v5[1] = v22;
        v5[0] = v3;
        v27 = v24;
        v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode17NumValueReadErrorE4fromCs8hsSsqM5tuH_9delta_app(v5);
        v6 = 0x107767e3f;
        v17 = 0;
        v16 = '!';
        v28 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        *(long **)v5 = &v6;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10935627c,v5);
        v26 = v10;
      }
      else {
        v9 = 0x107767e3f;
        v21 = 0x21;
        v28 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        *(unsigned long **)v5 = &v9;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x1093561d2,v5);
      }
      *(unsigned long *)v5 = (long *)0xffffffffffffffff;
      v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs8hsSsqM5tuH_9delta_app(&v3,v5);
    }
    else {
      v10 = __RNCINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB8_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Cs8hsSsqM5tuH_9delta_app();
    }
  }
label_10062e8a8:
  *a0 = v10;
  *(char *)&a0[1] = 2;
  return;
}
