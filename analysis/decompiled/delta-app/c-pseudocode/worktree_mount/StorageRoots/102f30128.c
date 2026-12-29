// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::StorageRoots>::namespace_paths
// Address: 0x102f30128; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_Cs22YO9kUvf1T_14worktree_mountNtB4_12StorageRoots15namespace_paths(char (*a0)[16],void *a1,struct_3 *a2) // return-dupe x2
{
  unsigned long v1; // x24
  unsigned long v2; // x22
  char v3 [16]; // q1 | stack - 0x98 | stack - 0xa0
  char v4 [16]; // q0 | stack - 0x88 | stack - 0x90
  long v5; // stack - 0xa0 | x20
  unsigned long v6; // stack - 0x98 | x21
  unsigned long v7; // stack - 0x90 | x23
  long v8; // stack - 0xa0 | x20
  unsigned long v9; // stack - 0x88
  unsigned long v10; // d1 | stack - 0x70
  long v11; // stack - 0x58 | x0
  unsigned long v12; // stack - 0x98 | x21
  unsigned long v13; // stack - 0x90 | x23
  unsigned long v14; // d0 | stack - 0x80
  unsigned long v15; // q0 | stack - 0x78
  unsigned long v16; // q1 | stack - 0x68
  unsigned long v17; // stack - 0x60 | x8
  
  if (((char *)a1)[0x30] == '\x01') {
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    return;
  }
  v8 = 0;
  v12 = 1;
  v13 = 0;
  v11 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v8,a2->field_0x0 + 0x10,a2->field_0x8);
  v5 = v8;
  if (!v11) {
    v7 = v13;
    v6 = v12;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&v8,((unsigned long *)a1)[1],((unsigned long *)a1)[2],v12,v13);
    v1 = ((unsigned long *)a1)[4];
    v2 = ((unsigned long *)a1)[5];
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&v9,v1,v2,v6,v7);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath13join_rel_path(&v10,v1,v2,v6,v7);
    *(unsigned long *)a0[2] = v14;
    *(unsigned long *)&a0[2][8] = v15;
    *(unsigned long *)a0[3] = v10;
    *(unsigned long *)&a0[3][8] = v16;
    *(unsigned long *)a0[4] = v17;
    *(unsigned long *)&v3[8] = v12;
    *(unsigned long *)v3 = v8;
    *(unsigned long *)&v4[8] = v9;
    *(unsigned long *)v4 = v13;
    *a0 = *(unsigned __int128 *)v3;
    a0[1] = *(unsigned __int128 *)v4;
    if (!v5)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("namespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x28,&v11,0x10967f9b0,0x10967f938); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
