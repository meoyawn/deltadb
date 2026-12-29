// Generated c pseudocode; not original source.
// Address: 0x105d3d998; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs3L_NtCs3D23YHuNlAj_7deltadb7historyNtB7_25SetSerializedVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(unsigned int *a0,unsigned long a1,char *a2)
{
  char v1; // w8
  char v2; // stack - 0x60 | stack - 0x80 | w8
  char v3 [16]; // stack - 0xb0
  char v4 [4]; // q0 | stack - 0x5d | stack - 0x5f | stack - 0x60 | stack - 0x7d | stack - 0x7f | stack - 0x80 | w8 | w9 | x8
  int v5; // stack - 0xa0 | w8
  char v6; // stack - 0xb1 | tmpzr | w8 | zr
  char *v7; // stack - 0x90
  long v8; // x0
  unsigned int v9; // stack - 0x9c | w21
  unsigned long v10; // stack - 0x98 | x20
  unsigned long v11; // stack - 0x88
  unsigned short v12; // stack - 0x5f | stack - 0x7f | w9
  char v13; // stack - 0x5d | stack - 0x7d | w9
  int v14; // stack - 0x5c | stack - 0x7c | w22 | w9
  unsigned long v15; // stack - 0x58 | stack - 0x78 | x10
  unsigned long v16; // stack - 0x68 | stack - 0x98 | x20
  char v17 [12]; // stack - 0x5c | stack - 0x7c | w22 | w9
  unsigned long v18; // stack - 0x58
  
  __RINvNtCs4XOKGQdHBC6_3rmp6decode14read_array_lenRShECs3D23YHuNlAj_7deltadb(&v2,a1);
  if (v2 != '\xff') { // branch-flip
    v4[3] = v13;
    *(unsigned short *)&v4[1] = v12;
    v17 = SUB1612(*(unsigned __int128 *)v4,4);
    v4[0] = v2;
    v17 = v14;
    v18 = (void *)v15;
    v8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(v4);
  }
  else if (v14) { // branch-flip
    v1 = *a2;
    if (v1 == '\x01') {
      *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
      __RNvMsK_CscrEF41KkH36_9versionedNtB5_7FieldId4push(v3,v4,0);
    }
    v6 = v1 == '\x01';
    __RINvXs9_CscrEF41KkH36_9versionedmNtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v5,a1,&v6);
    if (v5 != 1) { // branch-flip
      do {
        if (!(v14 + -1)) {
          *a0 = 0;
          a0[1] = v9;
          return;
        }
        v8 = __RINvCscrEF41KkH36_9versioned17consume_raw_valueRShNCINvB2_10skip_valueBJ_E0ECs3D23YHuNlAj_7deltadb(a1);
        v14 -= 1;
      } while (!v8);
    }
    else {
      v7 = "deltadb::history::SetSerializedVersionDeltadeltadb::history::WorktreeIddeltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
      v11 = 0x2b;
      *(char ***)v4 = &v7;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x10942df64,v4);
      v16 = v10;
      *(unsigned long *)v4 = (char **)0xffffffffffffffff;
      v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v2,v4);
    }
  }
  else {
    v8 = __RNCINvXs3L_NtCs3D23YHuNlAj_7deltadb7historyNtB9_25SetSerializedVersionDeltaNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs0_0Bb_();
  }
  *(long *)&a0[2] = v8;
  *a0 = 1;
  return;
}
