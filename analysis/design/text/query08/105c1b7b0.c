// Generated c pseudocode; not original source.
// Address: 0x105c1b7b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs1B_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB7_8FragmentNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1) // return-dupe
{
  unsigned long v1; // x21 | x23 | x8
  long v2; // stack - 0x50 | x0
  long v3; // x0 | x1 | x10 | x21
  long v4; // x0 | x8
  long v5; // x9
  long *v6; // x20 | x22
  unsigned long v7; // x23
  unsigned long v8; // stack - 0x48
  
  v3 = a1[2];
  v4 = *a1;
  if (v4 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v3,1,1,1);
    v3 = a1[2];
    v4 = *a1;
  }
  v5 = a1[1];
  *(char *)(v5 + v3) = 0x93;
  v3 += 1;
  a1[2] = v3;
  if (v4 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
    v5 = a1[1];
    v3 = a1[2];
  }
  *(char *)(v5 + v3) = 0x92;
  a1[2] = v3 + 1;
  v3 = __RINvXsl_NtCs3D23YHuNlAj_7deltadb4textINtB6_11InsertionIdNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_((long)a0 + 0x18,a1);
  if (v3)
    return v3;
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,((unsigned long *)a0)[2]);
  if (v2 == 2) {
    v3 = __RINvXs1u_NtCs3D23YHuNlAj_7deltadb14fragment_indexNtB7_6LengthNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1);
    if (v3)
      return v3;
    v6 = *(long **)(long *)((long)a0 + 0x40);
    v7 = ((unsigned long *)a0)[0xc];
    v1 = ((unsigned long *)a0)[9];
    if (v7 <= 1)
      v1 = v7;
    __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
    if (v2 == 2) {
      if (v7 <= 1)
        v6 = (long *)((long)a0 + 0x40);
      if (!v1)
        return 0;
      v3 = v1 << 5;
      do {
        v4 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v6,a1);
        if (v4)
          return v4;
        v6 = &((long *)v6)[4];
        v3 -= 0x20;
      } while (v3);
      return 0;
    }
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v8); // tail-call
}
