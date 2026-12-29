// Generated c pseudocode; not original source.
// Address: 0x105d42638; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs4P_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19CommitWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe
{
  char v1; // w27
  char v2 [16]; // q0 | stack - 0x110 | stack - 0xcb | stack - 0xd0 | stack - 0xd7
  long v3; // tmp
  char v4; // stack - 0xd8 | w25
  char v5; // stack - 0x90 | stack - 0xb0 | w8
  char v6 [16]; // stack - 0x120
  char v7 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  long v8; // stack - 0xe0 | stack - 0xe8 | w8 | x23
  char v9; // stack - 0x121 | tmpzr | w8 | zr
  char v10 [16]; // stack - 0xf8
  char v11; // stack - 0xf9 | w21
  char *v12; // stack - 0xc0
  long v13; // x0
  unsigned long v14; // stack - 0x98 | x0 | x20
  unsigned long v15; // x0
  int v16; // w24
  unsigned long v17; // d0 | stack - 0x110
  undefined7 v18; // stack - 0x108
  char v19; // stack - 0x101 | stack - 0xc8
  undefined7 v20; // stack - 0x100 | stack - 0xc7
  unsigned int v21; // stack - 0xdf | stack - 0xe8 | w8
  undefined3 v22; // stack - 0xe4
  char v23; // stack - 0xd8 | w25
  undefined7 v24; // stack - 0xd7
  undefined5 v25; // stack - 0xd0 | x8
  unsigned int v26; // stack - 0xcb
  undefined7 v27; // stack - 0xc7
  unsigned long v28; // stack - 0xb8
  unsigned short v29; // stack - 0x8f | stack - 0xaf | w9
  char v30; // stack - 0x8d | stack - 0xad | w9
  unsigned int v31; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v32; // stack - 0x88 | stack - 0xa8 | x10
  long v33; // stack - 0x98 | x0 | x20
  char v34 [12]; // stack - 0x8c | stack - 0xac | w24 | w9
  unsigned long v35; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v5,a1);
  if (v5 != '\xff') { // branch-flip
    v7[3] = v30;
    *(unsigned short *)&v7[1] = v29;
    v34 = SUB1612(*(unsigned __int128 *)v7,4);
    v7[0] = v5;
    v34 = v31;
    v35 = (void *)v32;
    v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v7);
  }
  else if (v31) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v6,v7,0);
    }
    v9 = v1 == '\x01';
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v8,a1,&v9);
    v4 = v23;
    v3 = v8;
    if (v23 != '\x02') { // branch-flip
      memcpy(&v2[7],&v25,5);
      memcpy(&v2,&v24,7);
      *(unsigned int *)&v2[0xc] = v26;
      v18 = SUB167(*(unsigned __int128 *)v2,8);
      v17 = CONCAT17((char)v25,v24);
      v20 = v27;
      v19 = ((char *)&v26)[3];
      if (v31 == 1) {
        v13 = __RNCINvXs4P_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19CommitWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
        goto label_105d428fc;
      }
      if (v1) {
        *(unsigned __int128 *)v7 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v10,v7,1);
      }
      v11 = v1 != '\0';
      __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v8,a1,&v11);
      if ((char)v8 != '\x01') {
        v22 = (undefined3)((unsigned long)v8 >> 0x28);
        v21 = *(unsigned int *)((char *)&v8 + 1);
        if (3 <= v31) {
          v16 = v31 - 2;
          do {
            v13 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v13) goto label_105d428fc;
            v16 -= 1;
          } while (v16);
        }
        *(unsigned int *)&a0[4] = v21;
        *(unsigned int *)((long)a0 + 0x23) = CONCAT31(v22,((char *)&v21)[3]);
        *(unsigned long *)((long)a0 + 9) = v17;
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v19,v18);
        a0[3] = CONCAT71(v20,v19);
        *a0 = v3;
        *(char *)&a0[1] = v4;
        *(unsigned long *)((long)a0 + 0x27) = CONCAT71(v24,v23);
        *(int *)((long)a0 + 0x2f) = (int)v25;
        ((char *)a0)[0x33] = (char)((undefined5)v25 >> 0x20);
        return;
      }
      v12 = "deltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
      v28 = 0x17;
      *(char ***)v7 = &v12;
      v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10942dccd,v7);
      *(unsigned long *)v7 = (char **)0xffffffffffffffff;
      v33 = CONCAT71(v24,v23);
      v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v5,v7);
      v15 = 0x10942ea44;
    }
    else {
      v12 = "deltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
      v28 = 0x1c;
      *(char ***)v7 = &v12;
      v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10942dccd,v7);
      v33 = v8;
      *(unsigned long *)v7 = (char **)0xffffffffffffffff;
      v14 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v5,v7);
      v15 = 0x109430877;
    }
    *(unsigned long **)v7 = (unsigned long *)&v8;
    v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v24 = 0;
    v23 = 0x25;
    v8 = (char *)0x1091c5df1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,v15,v7);
    *(unsigned long *)v7 = (char **)0xffffffffffffffff;
    v33 = v14;
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v5,v7);
  }
  else {
    v13 = __RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
  }
label_105d428fc:
  *a0 = v13;
  *(char *)&a0[1] = 2;
  return;
}
