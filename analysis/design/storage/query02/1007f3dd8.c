// Generated c pseudocode; not original source.
// Address: 0x1007f3dd8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend27get_unreferenced_node_countCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1)
{
  unsigned long *v1; // stack - 0x58 | stack - 0x80 | x8 | x9
  void *v2; // stack - 0x50 | stack - 0x78 | x19 | x8
  unsigned long *v3; // stack - 0x58 | stack - 0x80 | x8 | x9
  long *v4; // stack - 0x68 | x8
  unsigned long v5; // stack - 0x30
  long v6; // x0 | x10 | x9
  unsigned long v7; // x0 | x1 | x8
  unsigned long v8; // x1
  long *v9; // x11 | x8
  unsigned long v10; // x8 | x9
  void *v11; // stack - 0x50 | stack - 0x78 | x0 | x19 | x8
  unsigned __int128 v12; // x1:x0
  long v13; // stack - 0x70 | x20 | x9
  unsigned long v14; // stack - 0x38 | stack - 0x60 | x10
  void *v15; // stack - 0x50 | stack - 0x78 | x19 | x8
  char v16 [16]; // q0 | stack - 0x48 | stack - 0x70
  unsigned long v17; // stack - 0x38 | x10
  unsigned long v18; // stack - 0x28
  
  v6 = __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&v3,a1 + 0x88,0x1077872c4,0xa4,8,0);
  v2 = v15;
  v1 = v3;
  if (v3 != (unsigned long *)0xffffffffffffffff) { // branch-flip
    v14 = v17;
    v13 = SUB168(v16,0);
    if (!v13) {
      v12 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107787368,0x1c,0x109535e90);
      v8 = SUB168(v12,8);
      v7 = SUB168(v12,0);
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v7,v8,0x10953fbe8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v5 = 0x10777ee4a;
    v18 = 5;
    v4 = SUB168(v16,8);
    if (*(long *)&v15[0x20]) {
      v7 = 0;
      v6 = *(long *)&v15[0x20] * 0x18;
      v9 = (long *)(*(long *)&v15[0x18] + 0x20);
      do {
        if ((*v9 == 5) && (*(int *)v9[-1] == 0x6e756f63 && *(char *)&((int *)v9[-1])[1] == 't')) {
          v8 = *(unsigned long *)&v15[0x10];
          if (v8 <= v7) {
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v7,v8,0x10953fbe8);
          }
          v12 = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(*(long *)&v15[8] + v7 * 0x20);
          v7 = SUB168(v12,8);
          v6 = SUB168(v12,0);
          if (v6 == 1) goto label_1007f3ecc;
          if (0x8000000000000000 <= v7)
            v7 = 0xffffffffffffffff;
          *(unsigned long *)&a0[2] = v7;
          *a0 = 0xffffffff;
          v10 = *v4;
          *v4 = v10 + -1;
          if (!(v10 + -1))
            v6 = __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
          if (v13) {
            v11 = v2;
            do {
              v9 = *(long **)&v11[0x18];
              v6 = *v9 + -1;
              *v9 = v6;
              if (v6) { // branch-flip
                v6 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v11);
                v10 = *(long *)v11;
              }
              else {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v11[0x18]);
                v6 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v11);
                v10 = *(long *)v11;
              }
              if (v10)
                v6 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)&v11[8],v10 << 5,8);
              v11 = &v11[0x28];
              v13 -= 1;
            } while (v13);
          }
          goto label_1007f4058;
        }
        v7 += 1;
        v9 = &v9[3];
        v6 -= 0x18;
      } while (v6);
    }
    v3 = &v5;
    v15 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
    v7 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&v3);
    v6 = 1;
label_1007f3ecc:
    *a0 = 10;
    *(unsigned long *)&a0[2] = v7;
    v10 = *v4;
    *v4 = v10 + -1;
    if (!(v10 + -1))
      v6 = __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
    if (v13) {
      v11 = v2;
      do {
        v9 = *(long **)&v11[0x18];
        v6 = *v9 + -1;
        *v9 = v6;
        if (v6) { // branch-flip
          v6 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v11);
          v10 = *(long *)v11;
        }
        else {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v11[0x18]);
          v6 = __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v11);
          v10 = *(long *)v11;
        }
        if (v10)
          v6 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)&v11[8],v10 << 5,8);
        v11 = &v11[0x28];
        v13 -= 1;
      } while (v13);
    }
label_1007f4058:
    if (v1)
      return __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,(long)v1 * 0x28,8);
  }
  else {
    *a0 = 10;
    *(void **)&a0[2] = v15;
  }
  return v6;
}
