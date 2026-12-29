// Generated c pseudocode; not original source.
// Address: 0x1008b13d8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXsB_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_11ActorIdStubNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(char *a0,long *a1)
{
  long v1; // x0 | x1
  unsigned long v2; // x1
  unsigned __int128 v3; // x1:x0
  
  if (*a0 != '\x01') { // branch-flip
    v1 = a1[2];
    if (*a1 == v1) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v1,1,1,1);
      v1 = a1[2];
    }
    *(char *)(a1[1] + v1) = 0x92;
    v1 += 1;
    a1[2] = v1;
    if (*a1 == v1) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v1,1,1,1);
      v1 = a1[2];
    }
    *(char *)(a1[1] + v1) = 0;
    a1[2] = v1 + 1;
    v3 = __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin9write_binINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(a1,&a0[1],0x14);
    v2 = SUB168(v3,8);
    v1 = SUB168(v3,0);
  }
  else {
    v1 = a1[2];
    if (*a1 == v1) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v1,1,1,1);
      v1 = a1[2];
    }
    *(char *)(a1[1] + v1) = 0x92;
    v1 += 1;
    a1[2] = v1;
    if (*a1 == v1) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v1,1,1,1);
      v1 = a1[2];
    }
    *(char *)(a1[1] + v1) = 1;
    a1[2] = v1 + 1;
    v3 = __RINvNtNtCs4XOKGQdHBC6_3rmp6encode3bin9write_binINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(a1,&a0[1],0x10);
    v2 = SUB168(v3,8);
    v1 = SUB168(v3,0);
  }
  if (v1 != 2)
    return __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs8hsSsqM5tuH_9delta_app(v1,v2); // tail-call
  return 0;
}
