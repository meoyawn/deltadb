// Generated c pseudocode; not original source.
// Address: 0x105d42238; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs4J_NtCs3D23YHuNlAj_7deltadb7historyNtB7_20SetWorktreeHeadDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long *a1,unsigned char *a2) // return-dupe x3
{
  unsigned char v1; // w21
  int v2; // w25
  char *v3; // stack - 0xf0 | x26
  char v4; // stack - 0xe8 | w27
  unsigned int v5; // stack - 0x9c | stack - 0xbc | w28 | w9
  char v6; // stack - 0xa0 | stack - 0xc0 | w8
  char v7 [16]; // stack - 0x140
  char v8 [4]; // q0 | stack - 0x9d | stack - 0x9f | stack - 0xa0 | stack - 0xbd | stack - 0xbf | stack - 0xc0 | w8 | w9 | x22 | x8
  char *v9; // stack - 0xf0 | x22 | x26
  char v10; // stack - 0x141 | tmpzr | w8 | zr
  char v11 [16]; // stack - 0x111
  char v12; // stack - 0x112 | w22
  char v13 [16]; // stack - 0x100
  char *v14; // stack - 0xd0
  char v15; // stack - 0x101 | w8
  unsigned long v16; // stack - 0x150 | x0 | x13 | x20
  char *v17; // stack - 0xf0 | x22 | x8
  long v18; // x0 | x23 | x9
  char *v19; // x10
  char *v20; // x10
  char *v21; // stack - 0x158 | stack - 0xb8 | stack - 0xf0 | x10 | x22 | x8 | x9
  char *v22; // x11
  char *v23; // x11
  char *v24; // stack - 0xb0 | stack - 0xf0 | x11 | x21 | x22 | x8
  unsigned long v25; // x13
  char *v26; // stack - 0xb0 | x21
  long v27; // x23
  unsigned long v28; // stack - 0xe0 | x24
  char *v29; // stack - 0x158 | stack - 0xb8 | x10 | x9
  unsigned long v30; // d0 | stack - 0x130
  undefined7 v31; // stack - 0x128
  char v32; // stack - 0x121 | stack - 0xd8
  undefined7 v33; // stack - 0x120 | stack - 0xd7
  char v34; // stack - 0xe8 | w27
  undefined7 v35; // stack - 0xe7
  unsigned long v36; // stack - 0xe0 | x24
  char v37; // stack - 0x121 | stack - 0xd8
  undefined7 v38; // stack - 0x120 | stack - 0xd7
  unsigned long v39; // stack - 0xc8
  unsigned short v40; // stack - 0x9f | stack - 0xbf | w9
  char v41; // stack - 0x9d | stack - 0xbd | w9
  unsigned int v42; // stack - 0x9c | stack - 0xbc | w28 | w9
  char *v43; // stack - 0x158 | stack - 0x98 | stack - 0xb8 | x10 | x9
  char *v44; // stack - 0xb0 | x21
  char *v45; // stack - 0xa8 | stack - 0xf0 | x13 | x20 | x26
  char v46 [12]; // stack - 0x9c | stack - 0xbc | w28 | w9
  char *v47; // stack - 0x98
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v6,a1);
  if (v6 != '\xff') {
    v8[3] = v41;
    *(unsigned short *)&v8[1] = v40;
    v46 = SUB1612(*(unsigned __int128 *)v8,4);
    v8[0] = v6;
    v46 = v42;
    v47 = (void *)v43;
    v16 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v8);
    goto label_105d42424;
  }
  v5 = v42;
  if (!v42) {
    v16 = __RNCINvXs31_NtCs3D23YHuNlAj_7deltadb7historyNtB9_6FileIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    goto label_105d42424;
  }
  v1 = *a2;
  v26 = (char *)(unsigned long)v1;
  if (v1 == 1) {
    *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v7,v8,0);
  }
  v10 = v1 == 1;
  __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v9,a1,&v10);
  v4 = v34;
  v3 = v9;
  if (v34 == '\x02') {
    v14 = "deltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
    v39 = 0x1c;
    *(char ***)v8 = &v14;
    v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942dccd,v8);
    v45 = v9;
    *(unsigned long *)v8 = (char **)0xffffffffffffffff;
    v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
    v9 = (char *)0x1091c5dcb;
    v35 = 0;
    v34 = '&';
    v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(char ***)v8 = &v9;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x109430877,v8);
    v45 = (char *)v16;
label_105d4251c:
    *(unsigned long *)v8 = (char **)0xffffffffffffffff;
    v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v6,v8);
label_105d42424:
    *a0 = 0xfffffffffffffffe;
    a0[1] = v16;
    return;
  }
  v31 = (undefined7)((unsigned long)v36 >> 8);
  v30 = CONCAT17((char)v36,v35);
  v33 = v38;
  v32 = v37;
  v24 = v22;
  if (v5 == 1) {
    v17 = (char *)0xffffffffffffffff;
    v18 = -1;
    v21 = v19;
    v16 = v25;
    goto label_105d42400;
  }
  if (!a1[1]) {
    v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
    goto label_105d42424;
  }
  if (*(char *)*a1 != '\xc0') { // branch-flip
    if (v1) {
      *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v11,v8,1);
    }
    v12 = v1 != 0;
    __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v9,a1,&v12);
    v45 = (unsigned long)CONCAT71(v35,v34);
    v21 = v20;
    v24 = v23;
    v17 = v9;
    v16 = (unsigned long)v45;
    v28 = v36;
    if (v9 == (char *)0xfffffffffffffffe) {
      v14 = (char *)0x1091c5dcb;
      v39 = 0x26;
      *(char ***)v8 = &v14;
      v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v6,0x10942fc80,v8);
      goto label_105d4251c;
    }
  }
  else {
    *a1 = (unsigned long)&((char *)*a1)[1];
    a1[1] = a1[1] + -1;
    v21 = (char *)0xc0;
    v17 = (char *)0xfffffffffffffffe;
    v16 = v25;
  }
  if (3 <= v5) { // branch-flip
    if (!a1[1]) {
      a0[1] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb("unexpected end of inputunexpected end of input while reading MessagePack value",0x17);
label_105d4256c:
      *a0 = 0xfffffffffffffffe;
label_105d425a8:
      if ((long)v17 > 0) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v17,1);
        return;
      }
      return;
    }
    if (*(char *)*a1 != '\xc0') { // branch-flip
      if (v1) {
        *(unsigned __int128 *)v8 = *(char (*)[16])&a2[1];
        __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v13,v8,2);
      }
      v15 = v1 != 0;
      __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(v8,a1,&v15);
      __RINvXNtCs6SvTSpOxgPN_6anyhow7contextINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtBD_6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB5_5ErrorEINtB5_7ContextB1a_B29_E12with_contextB1w_NCINvXs4J_NtCs3D23YHuNlAj_7deltadb7historyNtB3a_20SetWorktreeHeadDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0EB3c_(&v6,v8);
      v27 = CONCAT44(v42,CONCAT13(v41,CONCAT21(v40,v6)));
      if (v27 == -2) {
        a0[1] = (unsigned long)v43;
        goto label_105d4256c;
      }
      v2 = v5 - 3;
      v29 = v43;
      v26 = v44;
    }
    else {
      *a1 = (unsigned long)&((char *)*a1)[1];
      a1[1] = a1[1] + -1;
      v27 = -2;
      v2 = v5 - 3;
    }
    for (; v2; v2 = v2 + -1) {
      v18 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      if (v18) {
        *a0 = 0xfffffffffffffffe;
        a0[1] = v18;
        if (1 <= v27)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v27,1);
        goto label_105d425a8;
      }
    }
    if (v17 == (char *)0xfffffffffffffffe)
      v17 = (char *)0xffffffffffffffff;
    v24 = v17;
    v21 = v17;
    if (v27 != -2) {
      v24 = v26;
      v21 = v29;
    }
    v18 = -1;
    if (v27 != -2)
      v18 = v27;
  }
  else {
    if (v17 == (char *)0xfffffffffffffffe)
      v17 = (char *)0xffffffffffffffff;
    v18 = -1;
  }
label_105d42400:
  *(unsigned long *)((long)a0 + 0x39) = v30;
  *(unsigned long *)((long)a0 + 0x41) = CONCAT17(v32,v31);
  a0[9] = CONCAT71(v33,v32);
  *a0 = (unsigned long)v17;
  a0[1] = v16;
  a0[2] = v28;
  a0[3] = v18;
  a0[4] = (unsigned long)v21;
  a0[5] = (unsigned long)v24;
  a0[6] = (unsigned long)v3;
  *(char *)&a0[7] = v4;
  return;
}
