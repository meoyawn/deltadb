// Generated c pseudocode; not original source.
// Address: 0x105d3dec0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs3h_NtCs3D23YHuNlAj_7deltadb7historyNtB7_17HistoryDeltaBatchNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1) // return-dupe
{
  unsigned long v1; // x22 | x24 | x8
  long v2; // stack - 0x50 | x0
  long v3; // x0 | x20
  long v4; // x0
  long v5; // x0 | x1 | x21 | x22
  long *v6; // x21 | x23
  unsigned long v7; // x24
  unsigned long v8; // stack - 0x48
  
  v5 = a1[2];
  if (*a1 == v5) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v5,1,1,1);
    v5 = a1[2];
  }
  *(char *)(a1[1] + v5) = 0x94;
  a1[2] = v5 + 1;
  v5 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x18,a1);
  if (v5)
    return v5;
  v5 = a1[2];
  if (*a1 == v5) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v5,1,1,1);
    v5 = a1[2];
  }
  *(char *)(a1[1] + v5) = 0xc0;
  a1[2] = v5 + 1;
  v6 = *(long **)(long *)((long)a0 + 0x38);
  v7 = ((unsigned long *)a0)[0xb];
  v1 = ((unsigned long *)a0)[8];
  if (v7 <= 1)
    v1 = v7;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
  if (v2 == 2) {
    if (v7 <= 1)
      v6 = (long *)((long)a0 + 0x38);
    if (v1) {
      v5 = v1 << 5;
      do {
        v3 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v6,a1);
        if (v3)
          return v3;
        v6 = &((long *)v6)[4];
        v5 -= 0x20;
      } while (v5);
    }
    v5 = ((long *)a0)[2];
    __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v5);
    if (v2 == 2) {
      if (!v5)
        return 0;
      v3 = ((long *)a0)[1];
      v5 *= 0x110;
      do {
        v4 = __RINvXs3z_NtCs3D23YHuNlAj_7deltadb7historyNtB7_12HistoryDeltaNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v3,a1);
        if (v4)
          return v4;
        v3 += 0x110;
        v5 -= 0x110;
      } while (v5);
      return 0;
    }
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v8); // tail-call
}
