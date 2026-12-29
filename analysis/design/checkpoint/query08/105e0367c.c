// Generated c pseudocode; not original source.
// Address: 0x105e0367c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXsk_CscrEF41KkH36_9versionedNtCsghpBqRFaYSg_4uuid4UuidNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(unsigned long *a0,long *a1)
{
  unsigned long v1; // x8
  long v2; // x9
  long v3; // x10
  unsigned long v4; // q0
  
  v2 = a1[2];
  v1 = *a1;
  if (v1 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
    v2 = a1[2];
    v1 = *a1;
  }
  v3 = a1[1];
  *(char *)(v3 + v2) = 0xc4;
  v2 += 1;
  a1[2] = v2;
  if (v1 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v1,1,1,1);
    v3 = a1[1];
    v2 = a1[2];
    v1 = *a1;
  }
  *(char *)(v3 + v2) = 0x10;
  v2 += 1;
  a1[2] = v2;
  if ((unsigned long)(v1 - v2) < 0x10) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,0x10,1,1);
    v3 = a1[1];
    v2 = a1[2];
  }
  v4 = a0[1];
  *(unsigned long *)(v3 + v2) = *a0;
  ((unsigned long *)(v3 + v2))[1] = v4;
  a1[2] = v2 + 0x10;
  return 0;
}
