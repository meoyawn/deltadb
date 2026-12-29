// Generated c pseudocode; not original source.
// Address: 0x105d3bf64; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs1_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEB8_(unsigned long *a0)
{
  long v1; // stack - 0xc0 | x9
  unsigned long v2; // stack - 0x90 | stack - 0xb8 | x8
  char *v3; // stack - 0x68
  unsigned long v4 [6]; // stack - 0x50
  unsigned long v5; // x0
  unsigned long v6; // stack - 0xb8 | x8
  char v7 [16]; // q0 | stack - 0xb0
  char v8 [16]; // q1 | stack - 0xa0
  char v9 [16]; // q0 | stack - 0x88 | stack - 0xb0
  char v10 [16]; // q1 | stack - 0x78 | stack - 0xa0
  unsigned long v11; // stack - 0x60
  unsigned long v12; // stack - 0x58 | stack - 0xb8 | x8
  
  __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16decode_versionedRShEB18_(&v1);
  if (v1 != 1) {
    memcpy(&v9,&v7,0x10);
    memcpy(&v10,&v8,0x10);
    v2 = v6;
    __RINvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB6_14HistoryVersion8from_idsINtCsbBzRLphz2l6_8smallvec8SmallVecANtB6_12DeltaBatchIdj1_EEB8_(&a0[1],&v2);
    *a0 = 0;
    return;
  }
  v3 = "failed to decode history version idsassertion failed: len <= isize::MAX as usizemissing required field: parent_timeline_idmissing required field: parent_versionmissing required field: application_metadatamissing required field: created_at_msmissing required field: oid";
  v11 = 0x24;
  v12 = v6;
  v4[0] = 0xffffffffffffffff;
  v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs3D23YHuNlAj_7deltadb(&v3,v4);
  *a0 = 1;
  a0[1] = v5;
  return;
}
