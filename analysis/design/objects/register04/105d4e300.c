// Generated c pseudocode; not original source.
// Address: 0x105d4e300; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXsbP_NtCs3D23YHuNlAj_7deltadb7historyNtB7_13RegisterEntryNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1)
{
  void *v1; // x22
  unsigned long v2; // x21
  long v3; // stack - 0x50 | x0
  long v4; // x1 | x23
  unsigned long v5; // stack - 0x48
  
  v4 = a1[2];
  if (*a1 == v4) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
    v4 = a1[2];
  }
  *(char *)(a1[1] + v4) = 0x92;
  a1[2] = v4 + 1;
  v1 = ((void **)a0)[5];
  v2 = ((unsigned long *)a0)[6];
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin13write_bin_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v3,a1,v2);
  if (v3 != 2)
    return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v3,v5); // tail-call
  v4 = a1[2];
  if (v2 <= (unsigned long)(*a1 - v4)) { // branch-flip
    if (!v2) goto label_105d4e390;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,v2,1,1);
    v4 = a1[2];
  }
  memcpy((void *)(a1[1] + v4),v1,v2);
label_105d4e390:
  v4 += v2;
  a1[2] = v4;
  if (((char *)a0)[8] == '\x02') {
    if (*a1 == v4) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
      v4 = a1[2];
    }
    *(char *)(a1[1] + v4) = 0x90;
    a1[2] = v4 + 1;
    return 0;
  }
  if (*a1 == v4) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v4,1,1,1);
    v4 = a1[2];
  }
  *(char *)(a1[1] + v4) = 0x91;
  a1[2] = v4 + 1;
  return __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1); // tail-call
}
