// Generated c pseudocode; not original source.
// Address: 0x106343df4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNCINvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB8_19PersistenceRegistry13register_typeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesEs_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtNtB2f_3ptr8non_null7NonNulluEQINtNtCshxvaOLs88l5_5alloc3vec3VechEEE9call_onceBc_(unsigned long *a0,void *a1,long *a2)
{
  void *v1; // x22
  unsigned long v2; // x21
  long v3; // stack - 0x50 | x0
  unsigned long v4; // x0
  long v5; // x23
  long v6; // x24
  unsigned long v7; // stack - 0x48
  
  v1 = ((void **)a1)[1];
  v2 = ((unsigned long *)a1)[2];
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin13write_bin_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v3,a2,v2);
  if (v3 != 2) {
    v4 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v3,v7);
    *a0 = 0xffffffffffffffff;
    a0[1] = v4;
    return;
  }
  v5 = a2[2];
  if (v2 <= (unsigned long)(*a2 - v5)) { // branch-flip
    if (!v2) {
      v6 = a2[1];
      goto label_106343e68;
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a2,v5,v2,1,1);
    v5 = a2[2];
  }
  v6 = a2[1];
  memcpy((void *)(v6 + v5),v1,v2);
label_106343e68:
  a2[2] = v5 + v2;
  __RINvNtNtCsgM0rPfGsOym_8lz4_flex5block8compress27compress_into_vec_with_dictKb0_ECs3D23YHuNlAj_7deltadb(a0,v6,v5 + v2); // tail-call
  return;
}
