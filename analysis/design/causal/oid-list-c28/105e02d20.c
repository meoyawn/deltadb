// Generated c pseudocode; not original source.
// Address: 0x105e02d20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs3X_NtCs3D23YHuNlAj_7deltadb3gitNtB7_9CommitOidNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB9_(char *a0)
{
  char v1; // stack - 0x98 | w8
  char *v2; // stack - 0x80
  char v3 [24]; // stack - 0x70
  char **v4; // stack - 0x50 | x8
  unsigned int v5; // stack - 0x97 | w9
  undefined3 v6; // stack - 0x93
  unsigned long v7; // stack - 0x90 | x20 | x9
  unsigned int v8; // stack - 0x88 | w10
  char v9; // stack - 0x84 | w11
  unsigned long v10; // stack - 0x78
  unsigned long v11; // stack - 0x58 | stack - 0x90 | x20 | x9
  void *v12; // stack - 0x48
  
  __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16decode_versionedRShECs3D23YHuNlAj_7deltadb(&v1);
  if (v1 != '\x01') {
    *(unsigned int *)&a0[1] = v5;
    *(unsigned int *)&a0[4] = CONCAT31(v6,((char *)&v5)[3]);
    *(unsigned long *)&a0[8] = v7;
    a0[0x14] = v9;
    *(unsigned int *)&a0[0x10] = v8;
    *a0 = 0;
    return;
  }
  v2 = "deltadb::git::CommitOiddelta_collections::log_vec::Level<deltadb::history::HistoryVersion>";
  v10 = 0x17;
  v4 = &v2;
  v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x10942dccd,&v4);
  v11 = v7;
  v4 = (char **)0xffffffffffffffff;
  *(unsigned long *)&a0[8] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(v3,&v4);
  *a0 = 1;
  return;
}
