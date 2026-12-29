// Generated c pseudocode; not original source.
// Address: 0x105c23f68; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb3git9CommitOidj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB18_(unsigned long *a0,unsigned long a1)
{
  unsigned long v1; // x20 | x21 | x8
  long v2; // stack - 0x50 | x0
  long v3; // x0
  unsigned long v4; // x20
  long v5; // x21
  unsigned long *v6; // x20 | x22 | x23
  unsigned long v7; // stack - 0x48
  
  v4 = *a0;
  v6 = (unsigned long *)a0[1];
  v1 = a0[2];
  if (v4 <= 1)
    v1 = v4;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
  if (v2 != 2)
    return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v7); // tail-call
  if (v4 <= 1)
    v6 = &a0[1];
  if (v1) {
    v5 = v1 * 0x14;
    do {
      v3 = __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(v6,a1);
      if (v3)
        return v3;
      v6 = (unsigned long *)((long)v6 + 0x14);
      v5 -= 0x14;
    } while (v5);
    return 0;
  }
  return 0;
}
