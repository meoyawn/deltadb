// Generated c pseudocode; not original source.
// Address: 0x1007df714; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend15get_max_node_idCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1) // return-dupe
{
  long v1; // stack - 0x48 | stack - 0x70 | x8
  long *v2; // stack - 0x40 | stack - 0x68 | x0 | x19
  long v3; // stack - 0x48 | stack - 0x70 | x8 | x9
  long *v4; // stack - 0x58 | x8
  long *v5; // x8
  long v6; // x8 | x9
  long *v7; // stack - 0x40 | stack - 0x68 | x0 | x19
  long v8; // stack - 0x60 | x20 | x8
  unsigned long v9; // stack - 0x28 | stack - 0x50 | x9
  long *v10; // stack - 0x40 | stack - 0x68 | x0 | x19 | x8
  char v11 [16]; // q0 | stack - 0x38 | stack - 0x60
  unsigned long v12; // stack - 0x28 | x9
  
  __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&v3,a1 + 0x88,0x10778415b,0x23,8,0);
  v2 = v10;
  v1 = v3;
  if (v3 == -1) {
    *a0 = 10;
    *(long **)&a0[2] = v10;
    return;
  }
  v9 = v12;
  v8 = SUB168(v11,0);
  v4 = SUB168(v11,8); // branch-flip
  if (v8) {
    __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEECs8hsSsqM5tuH_9delta_app(&v3,v10,0x10778417e,6);
    if (v3 == 2) {
      *a0 = 10;
      *(long **)&a0[2] = v10;
      v6 = *v4;
      *v4 = v6 + -1;
      if (!(v6 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
      if (v8) {
        v7 = v2;
        do {
          v5 = (long *)v7[3];
          v6 = *v5 + -1;
          *v5 = v6;
          if (v6) { // branch-flip
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v7);
            v6 = *v7;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v7[3]);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v7);
            v6 = *v7;
          }
          if (v6)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[1],v6 << 5,8);
          v7 = &v7[5];
          v8 -= 1;
        } while (v8);
      }
      goto label_1007df8fc;
    }
    *(long *)&a0[2] = v3;
    v6 = 0x10;
  }
  else {
    v6 = 8;
    v10 = NULL;
  }
  *(long **)((long)a0 + v6) = v10;
  *a0 = 0xffffffff;
  v6 = *v4;
  *v4 = v6 + -1;
  if (!(v6 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
  if (v8) {
    v7 = v2;
    do {
      v5 = (long *)v7[3];
      v6 = *v5 + -1;
      *v5 = v6;
      if (v6) { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v7);
        v6 = *v7;
      }
      else {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v7[3]);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v7);
        v6 = *v7;
      }
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[1],v6 << 5,8);
      v7 = &v7[5];
      v8 -= 1;
    } while (v8);
  }
label_1007df8fc:
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1 * 0x28,8);
  return;
}
