// Generated c pseudocode; not original source.
// Address: 0x105e79458; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend23history_version_reachesB9_(int *a0) // return-dupe
{
  int v1; // stack - 0x68 | w8
  unsigned char v2; // w8 | w9
  int v3; // stack - 0x64 | w9
  long v4; // d0 | stack - 0x60 | x1
  unsigned char *v5; // q0 | stack - 0x58 | x0
  long v6; // stack - 0x50 | x10 | x8
  unsigned long v7; // d1 | stack - 0x48
  unsigned long v8; // q1 | stack - 0x40
  unsigned long v9; // d2 | stack - 0x38
  unsigned long v10; // q2 | stack - 0x30
  unsigned long v11; // stack - 0x28 | x11
  
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend34history_versions_reaching_ancestorB9_(&v1);
  if (v1 != -1) {
    *(unsigned long *)&a0[8] = v7;
    *(unsigned long *)&a0[10] = v8;
    *(unsigned long *)&a0[0xc] = v9;
    *(unsigned long *)&a0[0xe] = v10;
    *(unsigned long *)&a0[0x10] = v11;
    *a0 = v1;
    a0[1] = v3;
    *(long *)&a0[2] = v4;
    *(unsigned char **)&a0[4] = v5;
    *(long *)&a0[6] = v6;
    return;
  }
  if (v6) // branch-flip
    v2 = *v5;
  else {
    v2 = 2;
  }
  *(unsigned char *)&a0[1] = (v2 == 2 | v2) & 1;
  *a0 = -1;
  if (!v4)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4,1); // tail-call
  return;
}
