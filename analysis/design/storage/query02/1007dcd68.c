// Generated c pseudocode; not original source.
// Address: 0x1007dcd68; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend11delete_rootCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,unsigned long *a2)
{
  char v1 [16]; // q0 | ram 0x106fe7200 | stack - 0x50
  unsigned long *v2; // x0 | x20
  unsigned int v3; // w21
  unsigned long v4; // q0
  unsigned __int128 v5; // x1:x0
  unsigned long *v6; // stack - 0x40 | x0 | x20
  unsigned long v7; // stack - 0x38
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  if (v2) {
    v4 = a2[1];
    *v2 = *a2;
    v2[1] = v4;
    memcpy(&v1,&dat_106fe7200,0x10);
    v6 = v2;
    v7 = 0x10;
    v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10778311f,0x1e,v1,1);
    if (SUB168(v5,0) != 1) // branch-flip
      v3 = 0xffffffff;
    else {
      *(long *)&a0[2] = SUB168(v5,8);
      v3 = 10;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,0x10,1);
    *a0 = v3;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
