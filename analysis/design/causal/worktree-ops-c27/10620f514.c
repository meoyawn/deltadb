// Generated c pseudocode; not original source.
// Address: 0x10620f514; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringENtB6_9Versioned16encode_versionedINtNtB1a_3vec3VechEECs3D23YHuNlAj_7deltadb(long *a0,long *a1)
{
  long v1; // x8
  unsigned __int128 v2; // x1:x0
  
  if (*a0 == -1) {
    v1 = a1[2];
    if (*a1 == v1) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v1,1,1,1);
      v1 = a1[2];
    }
    *(char *)(a1[1] + v1) = 0x90;
    a1[2] = v1 + 1;
    return 0;
  }
  v1 = a1[2];
  if (*a1 == v1) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v1,1,1,1);
    v1 = a1[2];
  }
  *(char *)(a1[1] + v1) = 0x91;
  a1[2] = v1 + 1;
  v2 = __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3str9write_strINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(a1,a0[1],a0[2]);
  if (SUB168(v2,0) == 2)
    return 0;
  return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(SUB168(v2,0),SUB168(v2,8)); // tail-call
}
