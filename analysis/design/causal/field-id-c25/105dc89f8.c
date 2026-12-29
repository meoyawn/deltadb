// Generated c pseudocode; not original source.
// Address: 0x105dc89f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(unsigned char *a0,long *a1)
{
  unsigned char v1; // w19
  long v2; // stack - 0x40 | x0
  long *v3; // x1 | x20
  unsigned char *v4; // x0 | x21
  long v5; // x22
  unsigned long v6; // stack - 0x38
  
  v1 = *a0;
  if (0x10 <= v1) { // branch-flip
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(1,v1,0x10,0x10993aa20);
label_105dc8ab8:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(v3,v5,v1,1,1);
    v5 = v3[2];
  }
  else {
    __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin13write_bin_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
    if (v2 != 2)
      return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v6); // tail-call
    v5 = a1[2];
    v3 = a1;
    v4 = a0;
    if ((unsigned long)(*a1 - v5) < (unsigned long)v1) goto label_105dc8ab8;
    if (!v1) goto label_105dc8a68;
  }
  memcpy((void *)(v3[1] + v5),&v4[1],v1);
label_105dc8a68:
  v3[2] = v5 + (unsigned long)v1;
  return 0;
}
