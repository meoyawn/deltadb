// Generated c pseudocode; not original source.
// Address: 0x105041864; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCsd3o7nXBhynO_6thread(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  long v1; // stack - 0xd0 | x9
  unsigned long v2; // stack - 0xf8 | x0
  char v3 [17]; // stack - 0xe1
  void *v4; // d0 | stack - 0x58
  char *v5; // stack - 0xa0 | stack - 0xc8 | x8
  unsigned long v6; // stack - 0x78
  char **v7; // stack - 0x60 | x8
  unsigned long v8; // x0 | x20
  unsigned long v9; // stack - 0xf0 | x1
  char *v10; // stack - 0xc8 | x8
  unsigned long v11; // stack - 0xb8 | x0 | x20
  char v12 [16]; // q1 | stack - 0xb0
  unsigned long v13; // stack - 0x90
  char v14 [16]; // q1 | stack - 0x88 | stack - 0xb0
  unsigned long v15; // stack - 0x70
  char *v16; // stack - 0x68 | stack - 0xc8 | x8
  unsigned long v17; // q0 | stack - 0x50
  unsigned long v18; // d0 | stack - 0x48
  unsigned long v19; // q0 | stack - 0x40
  unsigned long v20; // stack - 0x38 | x9
  char v21 [16]; // stack - 0x98
  
  v3[0] = 0;
  v2 = a1;
  v9 = a2;
  __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShECsd3o7nXBhynO_6thread(&v1,&v2,v3);
  if (v1 != 1) {
    memcpy(&v14,&v12,0x10);
    v5 = v10;
    __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EECsd3o7nXBhynO_6thread(&v4,&v5);
    a0[1] = (unsigned long)v4;
    a0[2] = v17;
    a0[3] = v18;
    a0[4] = v19;
    a0[5] = v20;
    *a0 = 0;
    return;
  }
  v6 = 0x1090e75f5;
  v15 = 0x24;
  v16 = v10;
  v7 = (char **)0xffffffffffffffff;
  v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECsd3o7nXBhynO_6thread(&v6,&v7);
  v5 = "deltadb::history::HistoryVersionalloc::string::String";
  v21 = CONCAT88(v13,0x20);
  v7 = &v5;
  v4 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsd3o7nXBhynO_6thread;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v1,0x10940cbb2,&v7);
  v11 = v8;
  v7 = (char **)0xffffffffffffffff;
  v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsd3o7nXBhynO_6thread(&v1,&v7);
  *a0 = 1;
  a0[1] = v8;
  return;
}
