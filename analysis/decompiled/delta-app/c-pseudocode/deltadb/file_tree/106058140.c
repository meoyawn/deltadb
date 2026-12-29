// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::file_tree::EntryPath>::ancestors
// Address: 0x106058140; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs9_NtCs3D23YHuNlAj_7deltadb9file_treeNtB5_9EntryPath9ancestors(long *a0,void *a1)
{
  unsigned long *v1; // x8
  long v2; // stack - 0x58 | x8
  long v3; // stack - 0x48 | stack - 0x58 | x24 | x8
  long v4; // stack - 0x48 | x9
  long v5; // x0 | x20
  long v6; // x1 | x21
  long v7; // stack - 0x50 | x22
  unsigned __int128 v8; // x1:x0
  long v9; // stack - 0x50 | x22 | x8
  long v10; // stack - 0x48 | x24 | x8 | x9
  
  v2 = 0;
  v9 = 8;
  v10 = 0;
  v8 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(((long *)a1)[1] + 0x10,((unsigned long *)a1)[2]);
  v6 = SUB168(v8,8);
  v5 = SUB168(v8,0);
  v3 = 0;
  v4 = 0;
  v7 = 8;
  if (v5 && v6) {
    do {
      v8 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath8into_arc(v5,v6);
      v3 = v10;
      if (v10 == v2)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(&v2);
      v1 = (unsigned long *)(v9 + v3 * 0x10);
      *v1 = SUB168(v8,0);
      v1[1] = SUB168(v8,8);
      v10 = v3 + 1;
      v8 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(v5,v6);
      v6 = SUB168(v8,8);
      v5 = SUB168(v8,0);
    } while ((v5) && (v6));
    v3 = v2;
    v4 = v10;
    v7 = v9;
  }
  *a0 = v7;
  a0[1] = v7;
  a0[2] = v3;
  a0[3] = v7 + v4 * 0x10;
  return;
}
