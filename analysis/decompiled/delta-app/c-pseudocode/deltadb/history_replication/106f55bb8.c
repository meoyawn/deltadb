// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::history_replication::encode_history_replication_pack_prefix
// Address: 0x106f55bb8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb19history_replication38encode_history_replication_pack_prefix(long *a0,char (*a1)[16]) // return-dupe x2
{
  long v1; // d0 | stack - 0x58 | x1 | x8
  long v2; // stack - 0x40 | x0
  long v3; // stack - 0x40 | stack - 0x48 | stack - 0x50 | x0 | x8 | x9
  long v4; // x21
  long v5; // q0 | stack - 0x50 | x8 | x9
  long v6; // stack - 0x48 | x1 | x8
  long v7; // stack - 0x38 | x9
  
  v1 = 0;
  v5 = 1;
  v6 = 0;
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,0,1,1,1);
  *(char *)(v5 + v6) = 0x96;
  v3 = v6 + 1;
  if (v1 != v3) { // branch-flip
    *(char *)(v5 + v3) = 0xc4;
    v6 += 2;
    v3 = v5;
    if (v1 == v6) {
label_106f55db0:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,v1,1,1,1);
      v3 = v5;
    }
  }
  else {
    v6 = v3;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,v3,1,1,1);
    *(char *)(v5 + v6) = 0xc4;
    v6 += 1;
    v3 = v5;
    if (v1 == v6) goto label_106f55db0;
  }
  *(char *)(v3 + v6) = 0x10;
  v6 += 1;
  if ((unsigned long)(v1 - v6) < 0x10)
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(&v1,v6,0x10,1,1);
  *(char (*)[16])(v5 + v6) = *a1;
  v6 += 0x10;
  __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v1,*(unsigned long *)a1[1]);
  v3 = v2;
  if (v2 != 2) { // branch-flip
label_106f55d24:
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v3,v7); // crossjump-dupe
  }
  else {
    v4 = *(long *)&a1[1][8];
    __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v1,v4);
    v3 = v2;
    if (v2 != 2) goto label_106f55d24;
    if (v4) { // branch-flip
      v7 = v4 + -1;
      v2 = 1;
      v3 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionyENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v1);
    }
    else {
      v2 = 0;
      v3 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionyENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v1);
    }
    if (!v3) {
      if (*(unsigned long *)a1[2] >> 0x20) {
        v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(2);
        *a0 = -1;
        a0[1] = v3;
        if (!v1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1); // return-dupe
        return;
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,&v1,*(unsigned long *)a1[2]);
      v3 = v2;
      if (v2 == 2) {
        *a0 = v1;
        a0[1] = v5;
        a0[2] = v6;
        return;
      }
      v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v3,v7);
    }
  }
  *a0 = -1;
  a0[1] = v3;
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  return;
}
