// Generated c pseudocode; not original source.
// Address: 0x1007ebc18; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend25get_unreferenced_node_idsCs8hsSsqM5tuH_9delta_app(char (*a0)[16],long a1,unsigned long a2) // return-dupe x4
{
  long *v1; // stack - 0x88 | stack - 0xd0 | x0 | x19
  char v2 [16]; // q1 | stack - 0x8c | stack - 0x90 | w8
  char v3 [16]; // q0 | stack - 0x40 | stack - 0x48 | stack - 0x80 | stack - 0xc8 | x8
  long *v4; // stack - 0x88 | stack - 0xd0 | x19
  int v5; // stack - 0x90 | w8
  long *v6; // stack - 0x88 | stack - 0xb0 | stack - 0xd0 | x19 | x8
  long v7; // stack - 0x48 | x8
  long *v8; // stack - 0xc0 | x8
  long *v9 [2]; // stack - 0xa0 | x8
  long *v10; // x8
  unsigned long v11; // x8 | x9
  long v12; // stack - 0xd8 | x8 | x9
  long v13; // stack - 0xc8 | x21
  unsigned long v14; // stack - 0x70 | stack - 0xb8 | x9
  long *v15; // stack - 0xa8 | x1 | x8
  unsigned int v16; // stack - 0x8c
  long *v17; // stack - 0x88 | stack - 0xd0 | x19
  char v18 [16]; // q0 | stack - 0x80 | stack - 0xc8
  unsigned long v19; // d0 | stack - 0x70 | x9
  unsigned long v20; // q0 | stack - 0x68
  unsigned long v21; // d1 | stack - 0x60
  unsigned long v22; // q1 | stack - 0x58
  unsigned long v23; // stack - 0x50 | x8
  unsigned long v24; // stack - 0x40
  unsigned long v25; // stack - 0x38 | x8
  
  if (0x7fffffffffffffff <= a2)
    a2 = 0x7fffffffffffffff;
  v6 = (long *)0x1;
  v15 = (long *)a2;
  __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&v5,a1 + 0x88,0x107786102,0xdf,&v6,1);
  v4 = v17;
  v12 = CONCAT44(v16,v5);
  if (v12 != -1) {
    memcpy(&v3,&v18,0x10);
    v14 = v19;
    if ((long *)0x3 <= v6) {
      if ((v6 != (long *)0x3) && (v15 == (long *)0xffffffffffffffff)) {
        v11 = *v9[0];
        *v9[0] = v11 + -1;
        if (!(v11 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
      }
      else if (v15)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v15,1);
    }
    v13 = SUB168(*(unsigned __int128 *)v3,0);
    v15 = &v4[v13 * 5];
    v5 = -1;
    v6 = v4;
    v9[0] = (long *)&v5;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecyEINtB2_12SpecFromIteryINtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB1k_3map3MapINtNtNtB1o_5slice4iter4IterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENCNvXsd_NtB2V_7backendINtB3X_20SqliteStorageBackendNtNtB2V_19rusqlite_connection18RusqliteConnectionENtB3X_14StorageBackend25get_unreferenced_node_ids0EINtNtB1o_6result6ResultNtNtB1o_7convert10InfallibleNtNtB2V_5error11SqliteErrorEEE9from_iterCs8hsSsqM5tuH_9delta_app(&v7,&v6);
    v8 = SUB168(*(unsigned __int128 *)v3,8);
    if (v5 != -1) { // branch-flip
      *(unsigned long *)a0[2] = v19;
      *(unsigned long *)&a0[2][8] = v20;
      *(unsigned long *)a0[3] = v21;
      *(unsigned long *)&a0[3][8] = v22;
      *(unsigned long *)a0[4] = v23;
      *(unsigned int *)&v2[4] = v16;
      *(unsigned int *)v2 = v5;
      *(unsigned long *)&v2[8] = (unsigned long)v17;
      *a0 = *(unsigned __int128 *)v2;
      a0[1] = *(unsigned __int128 *)v18;
      if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v7 << 3,8);
      v11 = *v8 + -1;
      *v8 = v11;
    }
    else {
      *(unsigned long *)&v3[8] = v24;
      *(unsigned long *)v3 = v7;
      *(char (*)[16])&(*a0)[8] = *(unsigned __int128 *)v3;
      *(unsigned long *)&a0[1][8] = v25;
      *(unsigned int *)*a0 = 0xffffffff;
      v11 = *v8 + -1;
      *v8 = v11;
    }
    v1 = v4;
    if (!v11)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v8);
    for (; v13; v13 = v13 + -1) {
      v10 = (long *)v1[3];
      v11 = *v10 + -1;
      *v10 = v11;
      if (v11) { // branch-flip
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v1);
        v11 = *v1;
      }
      else {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v1[3]);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v1);
        v11 = *v1;
      }
      if (v11)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[1],v11 << 5,8);
      v1 = &v1[5];
    }
    if (!v12)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v12 * 0x28,8);
    return;
  }
  *(unsigned int *)*a0 = 10;
  *(long **)&(*a0)[8] = v17;
  if (v6 <= (long *)0x2)
    return;
  if (v6 != (long *)0x3) { // branch-flip
    if (v15 == (long *)0xffffffffffffffff) {
      v12 = *v9[0];
      *v9[0] = v12 + -1;
      if (v12 + -1)
        return;
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
      return;
    }
    if (!v15)
      return;
  }
  else if (!v15)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v15,1);
  return;
}
