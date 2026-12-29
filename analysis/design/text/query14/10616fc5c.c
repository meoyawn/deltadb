// Generated c pseudocode; not original source.
// Address: 0x10616fc5c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB6_11InsertionIdNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(void *a0,long *a1)
{
  unsigned char v1; // w22
  char v2; // w0
  unsigned int v3; // w1
  unsigned int v4; // w1
  long v5; // x1 | x20
  char v6 [12]; // w1:x0
  
  v5 = a1[2];
  if (*a1 == v5) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v5,1,1,1);
    v5 = a1[2];
  }
  *(char *)(a1[1] + v5) = 0x92;
  a1[2] = v5 + 1;
  v6 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1);
  v3 = SUB124(v6,8);
  if (SUB128(v6,0))
    return SUB128(v6,0);
  v1 = ((unsigned char *)a0)[0x20];
  v5 = a1[2];
  if (*a1 == v5) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v5,1,1,1);
    v5 = a1[2];
    v3 = v4;
  }
  v2 = __RNvMNtCs4XOKGQdHBC6_3rmp6markerNtB2_6Marker5to_u8(v1 | 0xffffffc2,v3);
  *(char *)(a1[1] + v5) = v2;
  a1[2] = v5 + 1;
  return 0;
}
