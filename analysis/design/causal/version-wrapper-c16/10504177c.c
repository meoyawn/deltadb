// Generated c pseudocode; not original source.
// Address: 0x10504177c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCsd3o7nXBhynO_6thread(long *a0,unsigned long *a1) // return-dupe
{
  unsigned long v1; // x21 | x22 | x8
  long v2; // stack - 0x50 | x0
  long v3; // d0 | stack - 0x68 | x1
  long v4; // x0
  unsigned long *v5; // x0 | x20 | x23
  long v6; // x21
  unsigned long v7; // x22
  long v8; // q0 | stack - 0x60
  long v9; // stack - 0x58 | x8
  unsigned long v10; // stack - 0x48
  
  v3 = 0;
  v8 = 1;
  v9 = 0;
  v7 = a1[4];
  v5 = (unsigned long *)*a1;
  v1 = a1[1];
  if (v7 <= 1)
    v1 = v7;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECsd3o7nXBhynO_6thread(&v2,&v3,v1);
  if (v2 == 2) {
    if (v7 <= 1)
      v5 = a1;
    if (v1) {
      v6 = v1 << 5;
      do {
        v4 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECsd3o7nXBhynO_6thread(v5,&v3);
        if (v4) goto label_105041830;
        v5 = &v5[4];
        v6 -= 0x20;
      } while (v6);
    }
    *a0 = v3;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  v4 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCsd3o7nXBhynO_6thread(v2,v10);
label_105041830:
  *a0 = -1;
  a0[1] = v4;
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
  return;
}
