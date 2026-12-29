// Generated c pseudocode; not original source.
// Address: 0x106136394; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvYNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtCscrEF41KkH36_9versioned9Versioned21deserialize_versionedCs3D23YHuNlAj_7deltadb(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // stack - 0xb0 | x0
  char v2; // stack - 0xa0 | w8
  char v3; // stack - 0x70 | stack - 0xa0 | w8
  char **v4; // stack - 0x50 | x8
  char *v5; // stack - 0x80
  unsigned long v6; // q0 | stack - 0x58 | stack - 0x68 | stack - 0x98 | x0 | x20
  unsigned long v7; // stack - 0xa8 | x1
  unsigned short v8; // stack - 0x9f | w9
  char v9; // stack - 0x9d | w9
  unsigned int v10; // stack - 0x9c | w9
  unsigned long v11; // q0 | stack - 0x98 | x10 | x20
  unsigned long v12; // d1 | stack - 0x90
  unsigned long v13; // q1 | stack - 0x88
  unsigned long v14; // stack - 0x78
  unsigned short v15; // stack - 0x6f | stack - 0x9f | w9
  char v16; // stack - 0x6d | stack - 0x9d | w9
  unsigned int v17; // stack - 0x6c | stack - 0x9c | w9
  unsigned long v18; // stack - 0x68 | stack - 0x98 | x10 | x20
  unsigned long v19; // stack - 0x60 | x9
  unsigned long v20; // q0 | stack - 0x58 | stack - 0x68 | stack - 0x98 | x0 | x20
  void *v21; // stack - 0x48
  unsigned long v22; // stack - 0x40 | stack - 0x60 | x9
  
  v1 = a1;
  v7 = a2;
  __RINvNtCs4XOKGQdHBC6_3rmp6decode12read_bin_lenRShECs3D23YHuNlAj_7deltadb(&v2,&v1);
  if (v2 != '\xff') { // branch-flip
    v15 = v8;
    v16 = v9;
    v3 = v2;
    v17 = v10;
    v18 = v11;
    v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6decode14ValueReadErrorE4fromCs3D23YHuNlAj_7deltadb(&v3);
  }
  else {
    __RINvCscrEF41KkH36_9versioned19read_declared_bytesRShECs3D23YHuNlAj_7deltadb(&v3,&v1,v10);
    v6 = v18;
    if (CONCAT44(v17,CONCAT13(v16,CONCAT21(v15,v3))) != -1) {
      v21 = (void *)v18;
      v22 = v19;
      __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&v2,&v4);
      if (CONCAT44(v10,CONCAT13(v9,CONCAT21(v8,v2)))) {
        *a0 = CONCAT44(v10,CONCAT13(v9,CONCAT21(v8,v2)));
        a0[1] = v11;
        a0[2] = v12;
        a0[3] = v13;
        return;
      }
      v6 = v11;
    }
  }
  v5 = "bytes::bytes::Bytes(deltadb::delta::ActorUuid, deltadb::merge_base_records::BranchDiffBaseRef)called `Result::unwrap()` on an `Err` valuerepository delta should apply to parent worktree snapshotdeltadb::worktreefile path can\'t be emptyworktree should exist in snapshot./empty path";
  v14 = 0x13;
  v4 = &v5;
  v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x109434de3,&v4);
  v4 = (char **)0xffffffffffffffff;
  v20 = v6;
  v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs3D23YHuNlAj_7deltadb(&v3,&v4);
  *a0 = 0;
  a0[1] = v6;
  return;
}
