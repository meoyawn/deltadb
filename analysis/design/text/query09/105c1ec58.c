// Generated c pseudocode; not original source.
// Address: 0x105c1ec58; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXs1u_NtCs3D23YHuNlAj_7deltadb14fragment_indexNtB7_6LengthNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(long *a0,long *a1)
{
  long v1; // stack - 0x20 | x0
  long v2; // x8
  long v3; // x9
  long v4; // x10
  unsigned long v5; // stack - 0x18
  
  if (*a0 == 1) {
    v2 = a1[2];
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 1;
    a1[2] = v2 + 1;
    return 0;
  }
  v2 = a1[2];
  v3 = *a1;
  if (v3 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
    v2 = a1[2];
    v3 = *a1;
  }
  v4 = a1[1];
  *(char *)(v4 + v2) = 0x92;
  v2 += 1;
  a1[2] = v2;
  if (v3 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v3,1,1,1);
    v4 = a1[1];
    v2 = a1[2];
  }
  *(char *)(v4 + v2) = 0;
  a1[2] = v2 + 1;
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,a0[1]);
  if (v1 == 2)
    return 0;
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v5); // tail-call
}
