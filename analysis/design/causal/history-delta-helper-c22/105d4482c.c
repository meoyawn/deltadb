// Generated c pseudocode; not original source.
// Address: 0x105d4482c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs5N_NtCs3D23YHuNlAj_7deltadb7historyNtB7_22ScratchBufferEditDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x4
{
  char v1; // w26
  long *v2; // stack - 0x150 | stack - 0x98 | x21
  char v3 [16]; // q0 | stack - 0xc7 | stack - 0xc8 | stack - 0xd0 | stack - 0xf0
  long *v4; // stack - 0xe0 | x22
  char v5; // stack - 0xd8 | w24
  char v6; // stack - 0x90 | stack - 0xb0 | w8
  char v7 [16]; // stack - 0x130
  char v8 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  long *v9; // stack - 0xe0 | x22 | x26
  char v10; // stack - 0x131 | tmpzr | w8 | zr
  char v11 [16]; // stack - 0x100
  char v12; // stack - 0x101 | w21
  long *v13; // stack - 0x158 | stack - 0xe0 | x26 | x8
  char v14 [16]; // d0 | q0 | stack - 0x148 | stack - 0xf0 | x8
  char *v15; // stack - 0xc0
  long v16; // tmp_ldxn | x0 | x8
  int v17; // w21
  long *v18; // stack - 0x150 | stack - 0x98 | x21 | x9
  unsigned long v19; // d0 | stack - 0x120
  undefined7 v20; // stack - 0x118
  char v21; // stack - 0x111 | stack - 0xc8
  undefined7 v22; // stack - 0x110 | stack - 0xc7
  char v23; // stack - 0xd8 | w24
  undefined7 v24; // stack - 0xd7
  unsigned long v25; // stack - 0xd0
  char v26; // stack - 0xc8
  undefined7 v27; // stack - 0xc7
  unsigned long v28; // stack - 0xb8
  unsigned short v29; // stack - 0x8f | stack - 0xaf | w9
  char v30; // stack - 0x8d | stack - 0xad | w9
  unsigned int v31; // stack - 0x8c | stack - 0xac | w23 | w9
  unsigned long v32; // stack - 0x88 | stack - 0xa8 | x10
  long *v33; // stack - 0x150 | stack - 0x98 | stack - 0xe0 | x21 | x22
  char v34 [12]; // stack - 0x8c | stack - 0xac | w23 | w9
  unsigned long v35; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v6,a1);
  if (v6 != '\xff') {
    v8[3] = v30;
    *(unsigned short *)&v8[1] = v29;
    v34 = SUB1612(*(unsigned __int128 *)v8,4);
    v8[0] = v6;
    v34 = v31;
    v35 = (void *)v32;
    v16 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v8);
    goto label_105d449e0;
  }
  v13 = NULL;
  if (!v31) {
    v16 = __RNCINvXs5N_NtCs3D23YHuNlAj_7deltadb7historyNtB9_22ScratchBufferEditDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    goto label_105d44ad4;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v8,0);
  }
  v10 = v1 == '\x01';
  __RINvXs2F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15ScratchBufferIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v9,a1,&v10);
  v5 = v23;
  v4 = v9;
  if (v23 == '\xff') {
    v15 = (char *)0x1091c5fd1;
    v28 = 0x28;
    v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v8 = &v15;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942ed73,v8);
    v33 = v9;
label_105d44ac0:
    *(unsigned long *)v8 = (char **)0xffffffffffffffff;
    v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
label_105d44ad4:
    *a0 = v16;
    *(char *)&a0[1] = 0xff;
    if (!v13)
      return;
    v16 = *v13;
    *v13 = v16 + -1;
    LORelease();
    if (v16 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(&v13);
    }
    v16 = *(long *)*(unsigned long *)v14;
    *(long *)*(unsigned long *)v14 = v16 + -1;
    LORelease();
    if (v16 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14);
    return;
  }
  v20 = (undefined7)((unsigned long)v25 >> 8);
  v19 = CONCAT17((char)v25,v24);
  v22 = v27;
  v21 = v26;
  if (v31 != 1) {
    if (v1) {
      *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v8,1);
    }
    v12 = v1 != '\0';
    __RINvXsb_NtCs3D23YHuNlAj_7deltadb4textNtB6_13EditTextDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(&v9,a1,&v12);
    v2 = (long *)CONCAT71(v24,v23);
    if (!v9) {
      v15 = (char *)0x1091c5fd1;
      v28 = 0x28;
      v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(char ***)v8 = &v15;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942ec93,v8);
      v33 = v2;
      goto label_105d44ac0;
    }
    v3[8] = v26;
    *(unsigned long *)v3 = v25;
    memcpy(&v3[9],&v27,7);
    if (v13) {
      v16 = *v13;
      *v13 = v16 + -1;
      LORelease();
      if (v16 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb13worktree_text12InsertionRunE9drop_slowBL_(&v13);
      }
      v16 = *(long *)*(unsigned long *)v14;
      *(long *)*(unsigned long *)v14 = v16 + -1;
      LORelease();
      if (v16 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14);
      }
    }
    v13 = v9;
    memcpy(&v14,&v3,0x10);
    v18 = v2;
    if (3 <= v31) {
      v17 = v31 - 2;
      do {
        v16 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
        if (v16) goto label_105d44ad4;
        v17 -= 1;
      } while (v17);
    }
  }
  if (v13) {
    a0[6] = *(unsigned long *)v14;
    a0[7] = *(unsigned long *)&v14[8];
    *(unsigned long *)((long)a0 + 9) = v19;
    *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v21,v20);
    *a0 = (long)v4;
    *(char *)&a0[1] = v5;
    a0[3] = CONCAT71(v22,v21);
    a0[4] = (long)v13;
    a0[5] = (long)v18;
    return;
  }
  v16 = __RNCINvXs5N_NtCs3D23YHuNlAj_7deltadb7historyNtB9_22ScratchBufferEditDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
label_105d449e0:
  *a0 = v16;
  *(char *)&a0[1] = 0xff;
  return;
}
