// Generated c pseudocode; not original source.
// Address: 0x105d3c24c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RINvXs2F_NtCs3D23YHuNlAj_7deltadb7historyNtB7_15ScratchBufferIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1) // return-dupe
{
  long v1; // x8
  long v2; // x0 | x8
  
  if (((char *)a0)[8] != '\x02') { // branch-flip
    v2 = a1[2];
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x92;
    v1 = v2 + 1;
    a1[2] = v1;
    if (*a1 != v1) { // branch-flip
      *(char *)(a1[1] + v1) = 0;
      a1[2] = v2 + 2;
      v2 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1);
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v1,1,1,1);
      v2 = a1[2];
      *(char *)(a1[1] + v2) = 0;
      a1[2] = v2 + 1;
      v2 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(a0,a1);
    }
    if (!v2)
      return 0;
  }
  else {
    v2 = a1[2];
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x92;
    v2 += 1;
    a1[2] = v2;
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 1;
    a1[2] = v2 + 1;
    v2 = __RINvXsJ_CscrEF41KkH36_9versionedNtB6_7FieldIdNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 9,a1);
    if (!v2)
      return 0;
  }
  return v2;
}
