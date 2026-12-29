// Generated c pseudocode; not original source.
// Address: 0x10616b5f4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXsR_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB6_20CachedCheckpointBaseNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(void *a0,long *a1) // return-dupe
{
  unsigned long v1; // x21 | x23 | x8
  long v2; // stack - 0x50 | x0
  long v3; // x0
  long v4; // x0 | x1 | x21
  long *v5; // x20 | x22
  unsigned long v6; // x23
  unsigned long v7; // stack - 0x48
  
  v4 = a1[2];
  if (*a1 == v4) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
    v4 = a1[2];
  }
  *(char *)(a1[1] + v4) = 0x93;
  a1[2] = v4 + 1;
  v4 = __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x20,a1);
  if ((v4) || (v4 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1), v4))
    return v4;
  v5 = *(long **)(long *)((long)a0 + 0x30);
  v6 = ((unsigned long *)a0)[10];
  v1 = ((unsigned long *)a0)[7];
  if (v6 <= 1)
    v1 = v6;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
  if (v2 == 2) {
    if (v6 <= 1)
      v5 = (long *)((long)a0 + 0x30);
    if (!v1)
      return 0;
    v4 = v1 << 5;
    do {
      v3 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v5,a1);
      if (v3)
        return v3;
      v5 = &((long *)v5)[4];
      v4 -= 0x20;
    } while (v4);
    return 0;
  }
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v7); // tail-call
}
