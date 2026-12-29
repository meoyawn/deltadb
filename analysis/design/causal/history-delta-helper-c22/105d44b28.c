// Generated c pseudocode; not original source.
// Address: 0x105d44b28; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs5T_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15SealBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(long *a0,unsigned long a1,char *a2) // return-dupe x4
{
  char v1; // w26
  char *v2; // stack - 0xf8 | x22
  char v3; // stack - 0xf0 | w24
  char v4; // stack - 0x90 | stack - 0xb0 | w8
  char v5 [16]; // stack - 0x120
  char v6 [4]; // q0 | stack - 0x8d | stack - 0x8f | stack - 0x90 | stack - 0xad | stack - 0xaf | stack - 0xb0 | w8 | w9 | x8
  char *v7; // stack - 0xf8 | x22
  char v8; // stack - 0x121 | tmpzr | w8 | zr
  char v9 [16]; // stack - 0xd0
  long *v10; // stack - 0xc0 | x21
  char v11; // stack - 0xd1 | w21
  long *v12; // stack - 0x138 | stack - 0xc0 | x21 | x8
  long v13; // tmp_ldxn | x0 | x8
  int v14; // w21
  long *v15; // stack - 0x138 | stack - 0xc0 | x21
  char *v16; // stack - 0x130 | stack - 0xb8 | x20 | x25
  char *v17; // stack - 0x130 | stack - 0xb8 | x20 | x25
  unsigned long v18; // d0 | stack - 0x110
  undefined7 v19; // stack - 0x108
  char v20; // stack - 0x101 | stack - 0xe0
  undefined7 v21; // stack - 0x100 | stack - 0xdf
  char v22; // stack - 0xf0 | w24
  undefined7 v23; // stack - 0xef
  unsigned long v24; // stack - 0xe8
  char v25; // stack - 0xe0
  undefined7 v26; // stack - 0xdf
  char *v27; // stack - 0xb8 | x20 | x25
  unsigned short v28; // stack - 0x8f | stack - 0xaf | w9
  char v29; // stack - 0x8d | stack - 0xad | w9
  unsigned int v30; // stack - 0x8c | stack - 0xac | w23 | w9
  unsigned long v31; // stack - 0x88 | stack - 0xa8 | x10
  char *v32; // stack - 0x98 | stack - 0xb8 | stack - 0xf8 | x20 | x22 | x25
  char v33 [12]; // stack - 0x8c | stack - 0xac | w23 | w9
  unsigned long v34; // stack - 0x88
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v4,a1);
  if (v4 != '\xff') {
    v6[3] = v29;
    *(unsigned short *)&v6[1] = v28;
    v33 = SUB1612(*(unsigned __int128 *)v6,4);
    v6[0] = v4;
    v33 = v30;
    v34 = (void *)v31;
    v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v6);
    goto label_105d44cb0;
  }
  v12 = NULL;
  if (!v30) {
    v13 = __RNCINvXs5N_NtCs3D23YHuNlAj_7deltadb7historyNtB9_22ScratchBufferEditDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs2_0Bb_();
    goto label_105d44da8;
  }
  v1 = *a2;
  if (v1 == '\x01') {
    *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
    __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v5,v6,0);
  }
  v8 = v1 == '\x01';
  __RINvXs2F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15ScratchBufferIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(&v7,a1,&v8);
  v3 = v22;
  v2 = v7;
  if (v22 == '\xff') {
    v10 = (long *)0x1091c5ff9;
    v27 = (char *)0x21;
    v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    *(long ***)v6 = &v10;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10942ed73,v6);
    v32 = v2;
label_105d44d94:
    *(unsigned long *)v6 = (long **)0xffffffffffffffff;
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v4,v6);
label_105d44da8:
    *a0 = v13;
    *(char *)&a0[1] = 0xff;
    if (!v12)
      return;
    v13 = *v12;
    *v12 = v13 + -1;
    LORelease();
    if (v13 != 1)
      return;
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEE9drop_slowB1r_(&v12);
    return;
  }
  v19 = (undefined7)((unsigned long)v24 >> 8);
  v18 = CONCAT17((char)v24,v23);
  v21 = v26;
  v20 = v25;
  if (v30 != 1) {
    if (v1) {
      *(unsigned __int128 *)v6 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v9,v6,1);
    }
    v11 = v1 != '\0';
    __RINvXsx_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc4sync3ArcSINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEENtB6_9Versioned16decode_versionedRShEB1N_(&v10,a1,&v11);
    v16 = v27;
    v15 = v10;
    if (!v10) {
      v7 = (char *)0x1091c5ff9;
      v23 = 0;
      v22 = '!';
      v34 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      *(char ***)v6 = (long **)&v7;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x109431bf0,v6);
      v32 = v16;
      goto label_105d44d94;
    }
    if (v12) {
      v13 = *v12;
      *v12 = v13 + -1;
      LORelease();
      if (v13 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEE9drop_slowB1r_(&v12);
      }
    }
    v12 = v15;
    v17 = v16;
    if (v30 <= 2) goto label_105d44c94;
    v14 = v30 - 2;
    do {
      v13 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
      if (v13) goto label_105d44da8;
      v14 -= 1;
    } while (v14);
  }
  if (v12) {
    v15 = v12;
    v16 = v17;
label_105d44c94:
    *(unsigned long *)((long)a0 + 9) = v18;
    *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v20,v19);
    *a0 = (long)v2;
    *(char *)&a0[1] = v3;
    a0[3] = CONCAT71(v21,v20);
    a0[4] = (long)v15;
    a0[5] = (long)v16;
    return;
  }
  v13 = __RNCINvXs5T_NtCs3D23YHuNlAj_7deltadb7historyNtB9_15SealBufferDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Bb_();
label_105d44cb0:
  *a0 = v13;
  *(char *)&a0[1] = 0xff;
  return;
}
