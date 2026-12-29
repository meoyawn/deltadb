// Generated c pseudocode; not original source.
// Address: 0x1007e77c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend24get_node_reference_countCs8hsSsqM5tuH_9delta_app(unsigned long *a0,long a1,long a2) // return-dupe x4
{
  void *v1; // stack - 0x70 | stack - 0x98 | x0 | x19
  char **v2; // stack - 0x78 | stack - 0xa0 | x8
  void *v3; // stack - 0x70 | stack - 0x98 | x19
  char **v4; // stack - 0x78 | stack - 0xa0 | x8
  char *v5; // stack - 0x50 | x8
  long *v6; // stack - 0x88 | x8
  long *v7 [2]; // stack - 0x40 | x8
  unsigned long v8; // x0
  unsigned long v9; // d0 | ram 0x10778cd08 | x0 | x1
  long *v10; // x10 | x8
  unsigned long v11; // x8 | x9
  unsigned __int128 v12; // x1:x0
  long v13; // stack - 0x90 | x21
  unsigned long v14; // stack - 0x58 | stack - 0x80 | x9
  void *v15; // stack - 0x70 | stack - 0x98 | x19
  char v16 [16]; // q0 | stack - 0x68 | stack - 0x90
  unsigned long v17; // stack - 0x58 | x9
  long v18; // stack - 0x48 | x1
  
  v5 = (char *)0x1;
  v18 = a2;
  __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(&v4,a1 + 0x88,0x107785ebb,0x27,&v5,1);
  v3 = v15;
  v2 = v4;
  if (v4 == (char **)0xffffffffffffffff) {
    *(unsigned int *)a0 = 10;
    a0[1] = (unsigned long)v15;
    if (v5 <= (char *)0x2)
      return;
    if (v5 != (char *)0x3) { // branch-flip
      if (v18 == -1) {
        v11 = *v7[0];
        *v7[0] = v11 + -1;
        if (!(v11 + -1)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
          return;
        }
        return;
      }
      if (!v18)
        return;
    }
    else if (!v18)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[0],v18,1);
    return;
  }
  v14 = v17;
  if ((char *)0x3 <= v5) {
    if ((v5 != (char *)0x3) && (v18 == -1)) {
      v11 = *v7[0];
      *v7[0] = v11 + -1;
      if (!(v11 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
    }
    else if (v18)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[0],v18,1);
  }
  v13 = SUB168(v16,0);
  v6 = SUB168(v16,8); // branch-flip
  if (v13) {
    v5 = "refcountQUESTIONKEYWORDSminimizebyte_lenop_count$";
    v18 = 8;
    if (*(long *)&v3[0x20]) {
      v8 = 0;
      v11 = *(long *)&v3[0x20] * 0x18;
      v10 = (long *)(*(long *)&v3[0x18] + 0x20);
      do {
        if ((*v10 == 8) && (*(long *)v10[-1] == 0x746e756f63666572)) {
          if (*(unsigned long *)&v3[0x10] <= v8)
            __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8,*(unsigned long *)&v3[0x10],0x10953fbe8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          v12 = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(*(long *)&v3[8] + v8 * 0x20);
          v9 = SUB168(v12,8);
          if (SUB168(v12,0) & 1) goto label_1007e7930;
          *(int *)&a0[1] = SUB164(v12,8);
          v9 = dat_10778cd08;
          goto label_1007e79c4;
        }
        v8 += 1;
        v10 = &v10[3];
        v11 -= 0x18;
      } while (v11);
    }
    v4 = &v5;
    v15 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&v4);
label_1007e7930:
    *(unsigned int *)a0 = 10;
    a0[1] = v9;
    v11 = *v6 + -1;
    *v6 = v11;
  }
  else {
    v9 = 0xffffffff;
label_1007e79c4:
    *a0 = v9;
    v11 = *v6 + -1;
    *v6 = v11;
  }
  v1 = v3;
  if (!v11)
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v6);
  while (v13) {
    v10 = *(long **)&v1[0x18];
    v11 = *v10 + -1;
    *v10 = v11;
    if (v11) { // branch-flip
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v1);
      v11 = *(long *)v1;
    }
    else {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v1[0x18]);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v1);
      v11 = *(long *)v1;
    }
    if (v11)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(long *)&v1[8],v11 << 5,8);
    v1 = &v1[0x28];
    v13 -= 1;
  }
  if (v2) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,(long)v2 * 0x28,8);
    return;
  }
  return;
}
