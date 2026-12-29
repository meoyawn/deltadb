// Generated c pseudocode; not original source.
// Address: 0x105d43c80; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs4x_NtCs3D23YHuNlAj_7deltadb7historyNtB7_19UpdateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x5
{
  char v1; // stack - 0x100 | w21 | w27
  unsigned int v2; // stack - 0x1ac | stack - 0xfc | w25 | w9
  char v3 [16]; // stack - 0x100
  void *v4; // stack - 0x98 | stack - 0xf8 | x20 | x26
  char *v5; // stack - 0xb0 | x22
  char v6; // stack - 0xa8 | w24
  char v7; // stack - 0x100 | stack - 0x1b0 | w21 | w8
  char v8 [16]; // stack - 0x170
  char v9 [4]; // q0 | stack - 0x100 | stack - 0x108 | stack - 0x1ad | stack - 0x1af | stack - 0x1b0 | stack - 0xfd | stack - 0xff | w21 | w8 | w9 | x26 | x8
  char *v10; // stack - 0xb0 | x22
  char v11; // stack - 0x171 | tmpzr | w8 | zr
  char v12 [16]; // stack - 0x140
  char v13; // stack - 0x141 | w21
  char *v14; // stack - 0xc0
  char **v15; // stack - 0x90 | x8
  long v16; // x0
  unsigned long v17; // x0 | x20
  int v18; // w21
  unsigned short v19; // stack - 0x1af | stack - 0xff | w9
  char v20; // stack - 0x1ad | stack - 0xfd | w9
  unsigned int v21; // stack - 0x1ac | stack - 0xfc | w10 | w25 | w8 | w9
  long v22; // stack - 0x1a8 | stack - 0xf8 | x10 | x9
  char v23 [16]; // d0 | q0 | stack - 0x130 | stack - 0x1a0 | stack - 0xf0
  long v24; // d1 | stack - 0x120 | stack - 0x190
  long v25; // q1 | stack - 0x118 | stack - 0x188
  long v26; // stack - 0x110 | stack - 0x180 | stack - 0xd0 | x10 | x8
  unsigned long v27; // d0 | stack - 0x160
  undefined7 v28; // stack - 0x158
  char v29; // stack - 0x151 | stack - 0x98
  undefined7 v30; // stack - 0x150 | stack - 0x97
  char v31 [16]; // q0 | stack - 0x130 | stack - 0xf0
  char v32 [16]; // d1 | q1 | stack - 0x120 | stack - 0xe0
  long v33; // stack - 0x110 | stack - 0xd0 | x8
  unsigned int v34; // stack - 0x108 | stack - 0x1af | stack - 0xff | w8
  undefined3 v35; // stack - 0x104
  char v36 [12]; // stack - 0x1ac | stack - 0xfc | w25 | w9
  void *v37; // stack - 0x98 | stack - 0xf8 | x20 | x26
  char v38 [16]; // q0 | stack - 0xf0
  char v39 [16]; // q1 | stack - 0xe0
  long v40; // stack - 0xd0 | x8
  unsigned long v41; // stack - 0xb8
  char v42; // stack - 0xa8 | w24
  undefined7 v43; // stack - 0xa7
  unsigned long v44; // stack - 0xa0
  char v45; // stack - 0x98
  undefined7 v46; // stack - 0x97
  void *v47; // stack - 0x88
  char *v48; // stack - 0x78 | stack - 0xb0 | x22
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v7,a1);
  if (v7 != '\xff') {
    v9[3] = v20;
    *(unsigned short *)&v9[1] = v19;
    v36 = SUB1612(*(unsigned __int128 *)v9,4);
    v9[0] = v7;
    v36 = v21;
    v37 = (void *)v22;
    v16 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v9);
label_105d43e64:
    *a0 = v16;
    *(char *)&a0[1] = 2;
    return;
  }
  v2 = v21;
  if (v21) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v8,v9,0);
    }
    v11 = v1 == '\x01';
    __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v10,a1,&v11);
    v6 = v42;
    v5 = v10;
    if (v42 != '\x02') {
      v28 = (undefined7)((unsigned long)v44 >> 8);
      v27 = CONCAT17((char)v44,v43);
      v30 = v46;
      v29 = v45;
      if (v2 != 1) {
        if (v1) {
          *(unsigned __int128 *)v9 = *(char (*)[16])&a2[1];
          __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v12,v9,1);
        }
        v13 = v1 != '\0';
        __RINvXs1A_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB7_9TreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEBb_(v9,a1,&v13);
        memcpy(&v3,&v9,0x10);
        v1 = v9[0];
        v4 = v37;
        if (v9[0] == '\xff') {
          v14 = (char *)0x1091c5f0d;
          v41 = 0x25;
          v15 = &v14;
          v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v10,0x109431a95,&v15);
          v46 = SUB167(v3,9);
          v45 = SUB161(v3,8);
          v15 = (char **)0xffffffffffffffff;
          *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v10,&v15);
          *(char *)&a0[1] = 2;
          if (v7 == '\xff')
            return;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag9TreeDeltaEBH_(&v7); // return-dupe
          return;
        }
        v35 = SUB163(*(unsigned __int128 *)v9,5);
        memcpy(&v31,&v38,0x10);
        memcpy(&v32,&v39,0x10);
        v33 = v40;
        v34 = *(unsigned int *)&v9[1];
        if (v7 != '\xff')
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag9TreeDeltaEBH_(&v7);
        v7 = v1;
        v20 = (char)((unsigned int)v34 >> 0x10);
        v19 = (unsigned short)v34;
        v21 = CONCAT31(v35,((char *)&v34)[3]);
        v22 = (long)v4;
        memcpy(&v23,&v31,0x10);
        v24 = *(unsigned long *)v32;
        v25 = *(unsigned long *)&v32[8];
        v26 = v33;
        if (3 <= v2) {
          v18 = v2 - 2;
          do {
            v16 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
            if (v16) goto label_105d43f60;
            v18 -= 1;
          } while (v18);
        }
      }
      if (v7 != '\xff') {
        *(unsigned int *)((long)a0 + 0x21) = CONCAT13((char)v21,CONCAT12(v20,v19));
        ((unsigned int *)a0)[9] = v21;
        a0[6] = *(unsigned long *)v23;
        a0[7] = *(unsigned long *)&v23[8];
        a0[8] = v24;
        a0[9] = v25;
        a0[10] = v26;
        *(unsigned long *)((long)a0 + 9) = v27;
        *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v29,v28);
        a0[3] = CONCAT71(v30,v29);
        *a0 = (long)v5;
        *(char *)&a0[1] = v6;
        *(char *)&a0[4] = v7;
        a0[5] = v22;
        return;
      }
      v16 = __RNCINvXs4x_NtCs3D23YHuNlAj_7deltadb7historyNtB9_19UpdateWorktreeDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
      goto label_105d43e64;
    }
    v14 = "deltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
    v41 = 0x1c;
    *(char ***)v9 = &v14;
    v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v15,0x10942dccd,v9);
    v48 = v10;
    *(unsigned long *)v9 = (char **)0xffffffffffffffff;
    v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v15,v9);
    v10 = (char *)0x1091c5f0d;
    v43 = 0;
    v42 = '%';
    v37 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v9 = &v10;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v15,0x109430877,v9);
    v48 = (char *)v17;
    *(unsigned long *)v9 = (char **)0xffffffffffffffff;
    v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v15,v9);
label_105d43f60:
    *a0 = v16;
    *(char *)&a0[1] = 2;
    if (v7 == '\xff')
      return;
  }
  else {
    *a0 = __RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    *(char *)&a0[1] = 2;
    if (v7 == '\xff')
      return;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb10repository3dag9TreeDeltaEBH_(&v7);
  return;
}
