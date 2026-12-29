// Generated c pseudocode; not original source.
// Address: 0x1007df228; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend14load_root_dataCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,unsigned long *a2) // return-dupe x8
{
  char (*v1)[16]; // stack - 0x80 | stack - 0xc8 | x28 | x8
  char v2 [16]; // q0 | q1 | ram 0x10776f813 | ram 0x10776f814 | ram 0x10776f815 | ram 0x10776f816 | ram 0x10776f817 | ram 0x10776f818 | ram 0x10776f819 | ram 0x10776f81a | ram 0x10776f81b | ram 0x10776f81c | ram 0x10776f81d | ram 0x10776f81e | ram 0x10776f81f | ram 0x10776f820 | ram 0x10776f821 | ram 0x10776f822 | stack - 0x100 | stack - 0xb0
  char v3 [16]; // q0 | stack - 0xa0 | stack - 0xf0
  long *v4; // stack - 0xe8 | x25
  char *v5; // stack - 0x88 | x22
  char v6; // stack - 0x12c | stack - 0x87 | w22 | w8
  char v7 [8]; // q0 | q1 | stack - 0x100 | stack - 0xb0 | x1 | x21 | x8 | x9
  char v8 [16]; // q0 | q1 | ram 0x106fe7200 | stack - 0x100 | stack - 0xb0 | stack - 0xf8 | x0 | x1 | x23 | x8
  long v9; // stack - 0x128
  char *v10; // stack - 0x12c | stack - 0x88 | w22 | w8 | x22 | x9
  void *v11; // stack - 0xa8 | x0 | x20 | x8
  char (*v12)[16]; // stack - 0x80 | stack - 0xd0 | x8
  char v13 [8]; // q0 | q1 | stack - 0xa0 | stack - 0xf0 | x0 | x22 | x8
  unsigned long v14; // stack - 0xe8 | x25 | x9
  bool v15; // cy | tmpcy
  unsigned long *v16; // stack - 0xf0 | x0
  unsigned long v17; // x0
  long v18; // x0
  void *v19; // stack - 0xa8 | x0 | x20
  char (*v20)[16]; // stack - 0x80 | stack - 0xb8 | stack - 0xc8 | x0 | x23 | x25
  undefined8 v21; // stack - 0xf0 | x0 | x8
  char v22 [8]; // stack - 0xb0 | x1 | x21
  undefined8 v23; // q0 | stack - 0xa0 | x2 | x26
  long *v24; // x8
  char v25 [8]; // stack - 0xf0 | x22
  long v26; // x11 | x27
  long v27; // stack - 0xf8 | x11 | x23 | x27 | x8 | x9
  char (*v28)[16]; // stack - 0xc8 | x28
  void *v29; // stack - 0x120 | stack - 0xa8 | x8
  char v30 [16]; // q0 | stack - 0x118 | stack - 0xa0
  long v31; // stack - 0x108 | stack - 0x90 | x10
  long v32; // stack - 0x90 | stack - 0xe0 | x8 | x9
  char (*v33)[16]; // stack - 0xc8
  char *v34; // stack - 0x88 | stack - 0xc0 | x9
  char (*v35)[16]; // stack - 0xb8 | stack - 0xc8 | x25
  char v36 [16]; // q0 | q1 | stack - 0xa0 | stack - 0xf0 | x26
  long v37; // stack - 0x90 | stack - 0xe0 | x10 | x8 | x9
  char (*v38)[16]; // stack - 0x80 | x0 | x23 | x8
  long v39; // stack - 0x78 | x10 | x24
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  if (!v16) {
    v17 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v25,0x10953fbe8); // return-dupe
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v23 = a2[1];
  *v16 = *a2;
  v16[1] = v23;
  memcpy(&v8,&dat_106fe7200,0x10);
  v14 = (long *)0x10;
  *(unsigned long *)v13 = (char[8])v16;
  __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(v7,a1 + 0x88,0x10778412b,0x30,v8,1);
  if (*(unsigned long *)v7 == 0xffffffffffffffff) {
    *a0 = 10;
    *(void **)&a0[2] = v11;
    if ((unsigned long)*(unsigned long *)v8 <= 2)
      return;
    if (*(unsigned long *)v8 != 3) { // branch-flip
      if (*(unsigned long *)&v8[8] == -1) {
        v27 = *(long *)*(unsigned long *)v13;
        *(long *)*(unsigned long *)v13 = v27 + -1;
        if (v27 + -1)
          return;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
        return;
      }
      if (!*(unsigned long *)&v8[8])
        return;
    }
    else if (!*(unsigned long *)&v8[8])
      return;
    v23 = 1;
    v21 = *(unsigned long *)v13;
    v22 = (char[8])*(unsigned long *)&v8[8];
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v22,v23); // return-dupe
    return;
  }
  memcpy(&v30,&v36,0x10);
  v31 = v37;
  v9 = (long)*(unsigned long *)v7;
  v29 = v11;
  if (3 <= (unsigned long)*(unsigned long *)v8) {
    if ((*(unsigned long *)v8 != 3) && (*(unsigned long *)&v8[8] == -1)) {
      v27 = *(long *)*(unsigned long *)v13;
      *(long *)*(unsigned long *)v13 = v27 + -1;
      if (!(v27 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
    }
    else if (*(unsigned long *)&v8[8])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v13,*(unsigned long *)&v8[8],1);
  }
  __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(v7,&v9);
  if (*(unsigned long *)v7 == 0xffffffffffffffff) {
    *(unsigned long *)&a0[2] = 0xffffffffffffffff;
label_1007df524:
    *a0 = 0xffffffff;
    return;
  }
  memcpy(&v8,&v7,0x10);
  memcpy(&v2,&v8,0x10);
  memcpy(&v13,&v36,0x10);
  memcpy(&v3,&v13,0x10);
  v32 = v37;
  v10 = "typemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson.gitHEADETagNoneSome";
  v38 = (char (*)[16])0x4;
  v14 = SUB168(*(unsigned __int128 *)v36,8);
  v4 = v14;
  memcpy(&v13,&v3,0x10);
  if (v37) {
    v17 = 0;
    v26 = v37 * 0x18;
    v14 = &v14[4];
    v27 = v26;
    do {
      if ((*v14 == 4) && (*(int *)v14[-1] == 0x65707974)) {
        *(unsigned long *)v13 = SUB168(*(unsigned __int128 *)v36,0);
        v25 = *(unsigned long *)v13;
        v15 = (unsigned long)*(unsigned long *)v13 <= v17;
        if (v15) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v25,0x10953fbe8);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
        }
        *(unsigned long *)&v8[8] = SUB168(*(unsigned __int128 *)v7,8);
        v27 = *(unsigned long *)&v8[8];
        v18 = *(unsigned long *)&v8[8] + v17 * 0x20;
        memcpy(&v8,&v2,0x10);
        __RNvXsr_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_12FromSqlValue14from_sql_value(v7,v18);
        v22 = *(unsigned long *)v7;
        v21 = (char[8])v11;
        v19 = v11;
        if (*(unsigned long *)v7 == 0xffffffffffffffff) goto label_1007df570;
        v17 = 0;
        v23 = *(unsigned long *)v36;
        v12 = &dat_10778168d;
        v33 = (void *)0x5;
        v24 = &v4[4];
        goto label_1007df42c;
      }
      v17 += 1;
      v14 = &v14[3];
      v27 -= 0x18;
    } while (v27);
  }
  v12 = (char (*)[16])&v10;
  v33 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
  v19 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&v12);
label_1007df570:
  *a0 = 10;
  *(void **)&a0[2] = v19;
  goto label_1007df668;
label_1007df4e4:
  do {
    v28 = &v1[2];
    *(unsigned __int128 *)v7 = *v1;
    *(unsigned __int128 *)v36 = v1[1];
    if (*(long *)*v1 != 4) { // branch-flip
      if ((*(long *)*v1 == 3) && (*(long *)&(*v1)[8]))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v36,*(long *)&(*v1)[8],1);
    }
    else {
      __RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob8into_vec(&v10,&v11);
      v5 = v10;
      if (v10 != (char *)0xffffffffffffffff) {
        v20 = v38;
        v33 = (void *)v28;
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v12);
        *(char (*)[8])&a0[2] = v22;
        *(char (*)[8])&a0[4] = v21;
        *(unsigned long *)&a0[6] = v23;
        *(char **)&a0[8] = v5;
        *(char (**)[16])&a0[10] = v20;
        *(long *)&a0[0xc] = v39;
        *(char *)&a0[0xe] = v6;
        goto label_1007df524;
      }
    }
    v27 -= 0x20;
    v1 = v28;
  } while (v27);
  v33 = (void *)v20;
label_1007df5a4:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v20 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1);
  if (!v20)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
  v2[0xf] = s_10776f5c9[0x259];
  v2[0] = s_10776f5c9[0x24a];
  v2[1] = s_10776f5c9[0x24b];
  v2[2] = s_10776f5c9[0x24c];
  v2[3] = s_10776f5c9[0x24d];
  v2[4] = s_10776f5c9[0x24e];
  v2[5] = s_10776f5c9[0x24f];
  v2[6] = s_10776f5c9[0x250];
  v2[7] = s_10776f5c9[0x251];
  v2[8] = s_10776f5c9[0x252];
  v2[9] = s_10776f5c9[0x253];
  v2[10] = s_10776f5c9[0x254];
  v2[0xb] = s_10776f5c9[0x255];
  v2[0xc] = s_10776f5c9[0x256];
  v2[0xd] = s_10776f5c9[599];
  v2[0xe] = s_10776f5c9[600];
  *v20 = *(unsigned __int128 *)v2;
  *(unsigned long *)&(*v20)[0xf] = CONCAT71(s_10776f5c9._602_7_,s_10776f5c9[0x259]);
  *a0 = 2;
  *(unsigned long *)&a0[2] = 0x17;
  *(char (**)[16])&a0[4] = v20;
  *(unsigned long *)&a0[6] = 0x17;
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v12);
  if (!v22)
    return;
  v23 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v22,v23);
  return;
  while( true ) {
    v17 += 1;
    v27 += 0x20;
    v24 = &v24[3];
    v26 -= 0x18;
    if (!v26) break;
label_1007df42c:
    if ((*v24 == 5) && (*(int *)v24[-1] == 0x65766173 && *(char *)&((int *)v24[-1])[1] == 'd')) {
      if ((unsigned long)v25 <= v17) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v25,0x10953fbe8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
      }
      __RNvXsv_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionbNtB5_12FromSqlValue14from_sql_value(&v10,v27);
      if ((char)v10 == '\x01') goto label_1007df644;
      v6 = ((char *)&v10)[1];
      memcpy(&v7,&v8,0x10);
      memcpy(&v36,&v13,0x10);
      v37 = v32;
      __RNvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_3Row11into_values(&v10,v7);
      v27 = v39 * 0x20;
      v20 = &v38[v39 * 2];
      v12 = v38;
      v33 = (void *)v38;
      v34 = v10;
      v35 = v20;
      if (!v39) goto label_1007df5a4;
      v1 = v38;
      goto label_1007df4e4;
    }
  }
  v11 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
  *(unsigned long *)v7 = (char[8])&v12;
  v38 = (char (*)[16])__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,v7);
label_1007df644:
  *a0 = 10;
  *(char (**)[16])&a0[2] = v38;
  if (v22)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v22,1);
label_1007df668:
  v27 = *v4;
  *v4 = v27 + -1;
  if (!(v27 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v14);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v8);
  if (!*(unsigned long *)v8)
    return;
  v23 = 8;
  v21 = (char[8])*(unsigned long *)&v8[8];
  v22 = (char[8])(*(unsigned long *)v8 << 5);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v22,v23);
  return;
}
