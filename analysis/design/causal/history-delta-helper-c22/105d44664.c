// Generated c pseudocode; not original source.
// Address: 0x105d44664; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs5H_NtCs3D23YHuNlAj_7deltadb7historyNtB7_24CreateScratchBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned long *a0,unsigned long a1,char *a2) // return-dupe x2
{
  char v1; // w8
  char v2; // stack - 0x60 | stack - 0x80 | w8
  char v3 [16]; // stack - 0xb0
  char v4 [4]; // q0 | stack - 0x5d | stack - 0x5f | stack - 0x60 | stack - 0x7d | stack - 0x7f | stack - 0x80 | w8 | w9 | x8
  long *v5; // stack - 0xa0 | stack - 0xc8 | x8
  char v6; // stack - 0xb1 | tmpzr | w8 | zr
  char *v7; // stack - 0x90
  long *v8; // stack - 0xa0 | stack - 0xc8 | x8
  long v9; // tmp_ldxn | x0 | x8
  unsigned long v10; // x0
  int v11; // w21
  unsigned long v12; // stack - 0x98 | stack - 0xc0 | x20 | x9
  unsigned long v13; // stack - 0x98 | stack - 0xc0 | x20 | x9
  unsigned long v14; // stack - 0x88
  unsigned short v15; // stack - 0x5f | stack - 0x7f | w9
  char v16; // stack - 0x5d | stack - 0x7d | w9
  int v17; // stack - 0x5c | stack - 0x7c | w22 | w9
  unsigned long v18; // stack - 0x58 | stack - 0x78 | x10
  unsigned long v19; // stack - 0x68 | stack - 0x98 | x20 | x9
  char v20 [12]; // stack - 0x5c | stack - 0x7c | w22 | w9
  unsigned long v21; // stack - 0x58
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v2,a1);
  if (v2 != '\xff') {
    v4[3] = v16;
    *(unsigned short *)&v4[1] = v15;
    v20 = SUB1612(*(unsigned __int128 *)v4,4);
    v4[0] = v2;
    v20 = v17;
    v21 = (void *)v18;
    v10 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v4);
    *a0 = 0;
    a0[1] = v10;
    return;
  }
  v8 = NULL;
  if (!v17) {
label_105d44740:
    v10 = __RNCINvXs5H_NtCs3D23YHuNlAj_7deltadb7historyNtB9_24CreateScratchBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
    *a0 = 0;
    a0[1] = v10;
    return;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v4,0);
  }
  v6 = v1 == '\x01';
  __RINvXsx_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v5,a1,&v6);
  if (!v5) {
    v7 = (char *)0x1091c5fa7;
    v14 = 0x2a;
    *(char ***)v4 = &v7;
    v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x109431bbc,v4);
    v19 = v13;
    *(unsigned long *)v4 = (char **)0xffffffffffffffff;
    v9 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v2,v4);
label_105d447f0:
    *a0 = 0;
    a0[1] = v9;
    if (!v8)
      return;
    v9 = *v8;
    *v8 = v9 + -1;
    LORelease();
    if (v9 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v8);
    return;
  }
  v8 = v5;
  v12 = v13;
  v11 = v17 + -1;
  if (v11) {
    do {
      v9 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      if (v9) goto label_105d447f0;
      v11 -= 1;
    } while (v11);
    if (!v8) goto label_105d44740;
    v5 = v8;
    v13 = v12;
  }
  *a0 = (unsigned long)v5;
  a0[1] = v13;
  return;
}
