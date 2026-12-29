// Generated c pseudocode; not original source.
// Address: 0x10616f824; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB6_11InsertionIdNtNtB8_5delta12LocalDeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(void *a0,long *a1)
{
  unsigned char v1; // w21
  long v2; // stack - 0x40 | x0
  char v3; // w0
  unsigned int v4; // w1
  unsigned int v5; // w1
  long v6; // x1 | x10 | x20
  long v7; // x8
  long v8; // x9
  char v9 [12]; // w1:x0
  unsigned long v10; // stack - 0x38
  
  v6 = a1[2];
  v7 = *a1;
  if (v7 == v6) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v6,1,1,1);
    v6 = a1[2];
    v7 = *a1;
  }
  v8 = a1[1];
  *(char *)(v8 + v6) = 0x92;
  v6 += 1;
  a1[2] = v6;
  if (v7 == v6) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v7,1,1,1);
    v8 = a1[1];
    v6 = a1[2];
  }
  *(char *)(v8 + v6) = 0x92;
  a1[2] = v6 + 1;
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,((unsigned long *)a0)[4]);
  if (v2 == 2) {
    v9 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1);
    v4 = SUB124(v9,8);
    if (SUB128(v9,0))
      return SUB128(v9,0);
    v1 = ((unsigned char *)a0)[0x28];
    v6 = a1[2];
    if (*a1 == v6) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v6,1,1,1);
      v6 = a1[2];
      v4 = v5;
    }
    v3 = __RNvMNtCs4XOKGQdHBC6_3rmp6markerNtB2_6Marker5to_u8(v1 | 0xffffffc2,v4);
    *(char *)(a1[1] + v6) = v3;
    a1[2] = v6 + 1;
    return 0;
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v10); // tail-call
}
