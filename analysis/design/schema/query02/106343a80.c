// Generated c pseudocode; not original source.
// Address: 0x106343a80; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtBc_6client11ClientStateEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB26_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceBc_(unsigned long *a0,unsigned long a1,long *a2)
{
  long v1; // x0 | x1
  
  v1 = a2[2];
  if (*a2 == v1) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a2,v1,1,1,1);
    v1 = a2[2];
  }
  *(char *)(a2[1] + v1) = 0x91;
  a2[2] = v1 + 1;
  v1 = __RINvXsq_CscrEF41KkH36_9versionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta17LocalRepositoryIdNtNtB1t_6client21PersistedGitCommonDirINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1t_(a1,a2);
  if (v1) {
    *a0 = 0xffffffffffffffff;
    a0[1] = v1;
    return;
  }
  __RINvNtNtCsgM0rPfGsOym_8lz4_flex5block8compress27compress_into_vec_with_dictKb0_ECs3D23YHuNlAj_7deltadb(a0,a2[1],a2[2]); // tail-call
  return;
}
