// Generated c pseudocode; not original source.
// Address: 0x10615ba04; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1)
{
  unsigned long v1; // x22 | x24 | x8
  long v2; // stack - 0x50 | x0
  long v3; // x1 | x10 | x22
  long v4; // x8
  long v5; // x9
  long *v6; // x21 | x23
  unsigned long v7; // x24
  unsigned long v8; // stack - 0x48
  
  v3 = a1[2];
  v4 = *a1;
  if (v4 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v3,1,1,1);
    v3 = a1[2];
    v4 = *a1;
  }
  v5 = a1[1];
  *(char *)(v5 + v3) = 0x97;
  v3 += 1;
  a1[2] = v3;
  if (v4 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
    v5 = a1[1];
    v3 = a1[2];
  }
  *(char *)(v5 + v3) = 0x94;
  a1[2] = v3 + 1;
  if ((__RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x20,a1)) || (__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1)))
    return;
  v6 = *(long **)(long *)((long)a0 + 0x30);
  v7 = ((unsigned long *)a0)[10];
  v1 = ((unsigned long *)a0)[7];
  if (v7 <= 1)
    v1 = v7;
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
  if (v2 == 2) {
    if (v7 <= 1)
      v6 = (long *)((long)a0 + 0x30);
    if (v1) {
      v3 = v1 << 5;
      do {
        if (__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v6,a1))
          return;
        v6 = &((long *)v6)[4];
        v3 -= 0x20;
      } while (v3);
    }
    v6 = *(long **)(long *)((long)a0 + 0x58);
    v7 = ((unsigned long *)a0)[0xf];
    v1 = ((unsigned long *)a0)[0xc];
    if (v7 <= 1)
      v1 = v7;
    __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v1);
    if (v2 == 2) {
      if (v7 <= 1)
        v6 = (long *)((long)a0 + 0x58);
      if (v1) {
        v3 = v1 << 5;
        do {
          if (__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(v6,a1))
            return;
          v6 = &((long *)v6)[4];
          v3 -= 0x20;
        } while (v3);
      }
      if (__RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x80,a1))
        return;
      if (__RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x88,a1))
        return;
      if (__RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x90,a1))
        return;
      if (__RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x98,a1))
        return;
      if (__RINvXsH_CscrEF41KkH36_9versionedINtCsbBzRLphz2l6_8smallvec8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB18_((long)a0 + 0xa0,a1))
        return;
      __RINvXsa_CscrEF41KkH36_9versionedyNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 200,a1); // tail-call
      return;
    }
  }
  __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v8); // tail-call
  return;
}
