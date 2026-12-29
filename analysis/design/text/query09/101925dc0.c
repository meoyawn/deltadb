// Generated c pseudocode; not original source.
// Address: 0x101925dc0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs1m_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB7_10FragmentIdNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(unsigned long *a0,long *a1)
{
  long v1; // stack - 0x40 | x0
  long v2; // x0 | x1 | x10
  long v3; // x8
  long v4; // x9
  unsigned long v5; // stack - 0x38
  
  v2 = a1[2];
  v3 = *a1;
  if (v3 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsltTK35yF6pL_14delta_headless(a1,v2,1,1,1);
    v2 = a1[2];
    v3 = *a1;
  }
  v4 = a1[1];
  *(char *)(v4 + v2) = 0x92;
  v2 += 1;
  a1[2] = v2;
  if (v3 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsltTK35yF6pL_14delta_headless(a1,v3,1,1,1);
    v4 = a1[1];
    v2 = a1[2];
  }
  *(char *)(v4 + v2) = 0x92;
  a1[2] = v2 + 1;
  v2 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(&a0[1],a1);
  if (v2)
    return v2;
  v2 = __RINvNtCs4XOKGQdHBC6_3rmp6encode12write_markerINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(a1,*(unsigned char *)&a0[5] | 0xffffffc2);
  if (v2)
    return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCsltTK35yF6pL_14delta_headless(v2); // tail-call
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(&v1,a1,*a0);
  if (v1 == 2)
    return 0;
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCsltTK35yF6pL_14delta_headless(v1,v5); // tail-call
}
