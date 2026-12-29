// Generated c pseudocode; not original source.
// Address: 0x1007deb88; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend14load_node_dataCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,char (*a2)[16]) // return-dupe x9
{
  char (*v1)[16]; // stack - 0x80 | stack - 0xb0 | x27 | x8
  char v2 [16]; // q0 | q1 | ram 0x10776f7fc | ram 0x10776f7fd | ram 0x10776f7fe | ram 0x10776f7ff | ram 0x10776f800 | ram 0x10776f801 | ram 0x10776f802 | ram 0x10776f803 | ram 0x10776f804 | ram 0x10776f805 | ram 0x10776f806 | ram 0x10776f807 | ram 0x10776f808 | ram 0x10776f809 | ram 0x10776f80a | ram 0x10776f80b | stack - 0x120 | stack - 0x170 | x1:x0
  char v3 [8]; // stack - 0x160 | x24
  long *v4; // stack - 0x158 | x28
  char v5 [8]; // d0 | q0 | q1 | stack - 0x120 | stack - 0x130 | stack - 0x170 | x1 | x23 | x8 | x9
  char (*v6)[16]; // stack - 0x80 | stack - 0xb8 | x8
  long v7; // stack - 0x198
  void *v8; // stack - 0x88 | x20 | x28 | x9
  void *v9; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x78 | x0 | x21 | x8
  void *v10; // stack - 0x88 | stack - 0xa8 | x0 | x8 | x9
  long *v11; // stack - 0x158 | x28
  char v12 [16]; // q0 | q1 | stack - 0x120 | stack - 0x170 | x0 | x25 | x8
  void *v13; // stack - 0x148 | stack - 0x88 | x1 | x28
  long v14; // stack - 0xd0 | x9
  void **v15; // stack - 0xc8 | x24
  char (*v16)[16]; // stack - 0xb0 | stack - 0xe0 | x1 | x22
  long v17; // stack - 0x1b0 | stack - 0xd8 | x1 | x10 | x8
  bool v18; // cy | tmpcy
  unsigned long v19; // x0
  long v20; // stack - 0x168 | stack - 0x1a8 | stack - 0x1b0 | stack - 0xd8 | x0 | x1 | x10 | x25 | x8
  void *v21; // stack - 0x118 | stack - 0xa8 | x0 | x21 | x8
  char (*v22)[16]; // stack - 0x1b8 | stack - 0xb0 | x0 | x8 | x9
  void *v23; // stack - 0x88 | x0 | x20 | x28
  char v24 [8]; // stack - 0x120 | x1 | x23
  undefined8 v25; // stack - 0x110 | stack - 0x1a0 | x2 | x8 | x9
  long *v26; // x8 | x9
  long v27; // x11 | x27
  unsigned int v28; // w22
  long v29; // stack - 0x168 | x11 | x24 | x25 | x27 | x8 | x9
  long v30; // x11 | x27
  char (*v31)[16]; // stack - 0xb0 | x27
  unsigned __int128 v32; // x1:x0
  void *v33; // stack - 0x118 | stack - 0x190 | x8
  char v34 [16]; // q0 | stack - 0x110 | stack - 0x188
  long v35; // stack - 0x100 | stack - 0x178 | x10
  char v36 [8]; // q0 | q1 | stack - 0x110 | stack - 0x160 | x24
  long v37; // stack - 0x100 | stack - 0x150 | x8 | x9
  char (*v38)[16]; // d0 | stack - 0x120 | stack - 0x140 | stack - 0x80 | x8
  void *v39; // q0 | stack - 0x118 | stack - 0x138 | stack - 0x78 | x9
  char v40 [16]; // q0 | stack - 0x120 | stack - 0x130
  char v41 [16]; // q0 | q1 | stack - 0x110 | stack - 0x160 | stack - 0x1a0 | x8 | x9
  long v42; // stack - 0x100 | stack - 0x150 | x10 | x8 | x9
  long *v43; // stack - 0xc0 | x8
  char (*v44)[16]; // stack - 0xb0 | x1
  char (*v45)[16]; // stack - 0xa0 | x11
  long *v46; // stack - 0x98 | x9
  void *v47; // stack - 0x90
  char (*v48)[16]; // stack - 0x80 | x8
  void *v49; // stack - 0x78 | x10 | x9
  
  v6 = (char (*)[16])0x1;
  v44 = (void *)a2;
  __RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection5query(v5,a1 + 0x88,0x1077840eb,0x40,&v6,1);
  if (*(unsigned long *)v5 == 0xffffffffffffffff) {
    *a0 = 10;
    *(void **)&a0[2] = v9;
    if (v6 <= (char (*)[16])0x2)
      return;
    if (v6 != (char (*)[16])0x3) { // branch-flip
      if ((char (*)[16])v44 == (char (*)[16])0xffffffffffffffff) {
        v29 = *(long *)v10;
        *(long *)v10 = v29 + -1;
        if (v29 + -1)
          return;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
        return;
      }
      if (!(char (*)[16])v44)
        return;
    }
    else if (!(char (*)[16])v44)
      return;
    v21 = v10;
    v24 = (char[8])v44;
    v25 = 1; // return-dupe
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24,v25); // return-dupe
    return;
  }
  memcpy(&v34,&v41,0x10);
  v35 = v42;
  v7 = (long)*(unsigned long *)v5;
  v33 = v9;
  if ((char (*)[16])0x3 <= v6) {
    if ((v6 != (char (*)[16])0x3) && ((char (*)[16])v44 == (char (*)[16])0xffffffffffffffff)) {
      v29 = *(long *)v10;
      *(long *)v10 = v29 + -1;
      if (!(v29 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
    }
    else if ((char (*)[16])v44)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v44,1);
  }
  __RNvMsi_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_11QueryResult10into_first(v5,&v7);
  if (*(unsigned long *)v5 == 0xffffffffffffffff) {
    *(unsigned long *)&a0[2] = 0xffffffffffffffff;
label_1007deee4:
    *a0 = 0xffffffff;
    return;
  }
  memcpy(&v12,&v5,0x10);
  memcpy(&v2,&v12,0x10);
  memcpy(&v36,&v41,0x10);
  v37 = v42;
  v8 = (void *)0x106fed3c4;
  v48 = (char (*)[16])0x4;
  v11 = SUB168(*(unsigned __int128 *)v41,8);
  v4 = v11;
  if (v42) {
    v19 = 0;
    v30 = v42 * 0x18;
    v26 = &v11[4];
    v29 = v30;
    do {
      if ((*v26 == 4) && (*(int *)v26[-1] == 0x65707974)) {
        *(unsigned long *)v36 = SUB168(*(unsigned __int128 *)v41,0);
        v3 = *(unsigned long *)v36;
        v18 = (unsigned long)*(unsigned long *)v36 <= v19;
        if (v18) {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v3,0x10953fbe8); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(unsigned long *)&v12[8] = SUB168(*(unsigned __int128 *)v5,8);
        v29 = *(unsigned long *)&v12[8];
        v20 = *(unsigned long *)&v12[8] + v19 * 0x20;
        memcpy(&v12,&v2,0x10);
        __RNvXsr_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_12FromSqlValue14from_sql_value(v5,v20);
        v24 = *(unsigned long *)v5;
        v21 = v9;
        if (*(unsigned long *)v5 == 0xffffffffffffffff) goto label_1007def2c;
        v19 = 0;
        v25 = *(unsigned long *)v41;
        v6 = (char (*)[16])0x10778ce18;
        v44 = (void *)0x8;
        v26 = &v4[4];
        v20 = v29;
        v27 = v30;
        goto label_1007ded70;
      }
      v19 += 1;
      v26 = &v26[3];
      v29 -= 0x18;
    } while (v29);
  }
  v6 = (char (*)[16])&v8;
  v44 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
  v21 = (void *)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,&v6);
label_1007def2c:
  *a0 = 10;
  *(void **)&a0[2] = v21;
  goto label_1007df064;
  while( true ) {
    v19 += 1;
    v20 += 0x20;
    v26 = &v26[3];
    v27 -= 0x18;
    if (!v27) break;
label_1007ded70:
    if ((*v26 == 8) && (*(long *)v26[-1] == 0x746e756f63666572)) {
      if ((unsigned long)v3 <= v19) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v3,0x10953fbe8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
      }
      *(unsigned __int128 *)v2 = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v20);
      v20 = SUB168(*(unsigned __int128 *)v2,8);
      if (SUB168(*(unsigned __int128 *)v2,0) & 1) goto label_1007df044;
      v19 = 0;
      v6 = (char (*)[16])0x10776f7f1;
      v44 = (void *)0xb;
      v26 = &v4[4];
      goto label_1007dedf4;
    }
  }
  v9 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
  *(unsigned long *)v5 = (char[8])&v6;
  v20 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,v5);
  goto label_1007df044;
label_1007deea4:
  do {
    v31 = &v1[2];
    *(unsigned __int128 *)v5 = *v1;
    *(unsigned __int128 *)v41 = v1[1];
    if (*(long *)*v1 != 4) { // branch-flip
      if ((*(long *)*v1 == 3) && (*(long *)&(*v1)[8]))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v41,*(long *)&(*v1)[8],1);
    }
    else {
      __RNvMs5_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_7SqlBlob8into_vec(&v8,&v9);
      v23 = v8;
      if (v8 != (void *)0xffffffffffffffff) {
        v13 = v8;
        v38 = v48;
        v39 = v49;
        v44 = (void *)v31;
        __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v6);
        if (v20 <= 1) {
          *(unsigned long *)v5 = (char[8])v38;
          v9 = v39;
          v13 = v23;
label_1007df0f8:
          *(char (*)[8])&a0[10] = *(unsigned long *)v5;
          *(void **)&a0[0xc] = v9;
          *(char (*)[8])&a0[2] = v24;
          *(void **)&a0[4] = v21;
          *(unsigned long *)&a0[6] = v25;
          *(void **)&a0[8] = v13;
          a0[0xe] = SUB164(*(unsigned __int128 *)v2,8);
          goto label_1007deee4;
        }
        v14 = 1;
        v6 = (char (*)[16])0x1;
        v43 = &v14;
        v16 = a2;
        v17 = v20;
        v15 = &v13;
        v44 = (void *)a2;
        v23 = (void *)__RNvXs2_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection24ReadOnlySqliteConnection10query_each(a1 + 0x88,0x107777552,0x4c,&v6,1,&v15,0x109533c58);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs8hsSsqM5tuH_9delta_app(&v6,1);
        if (v23) // branch-flip
          v28 = 10;
        else {
          if (v14 == v20) {
            v9 = v39;
            *(unsigned long *)v5 = (char[8])v38;
            goto label_1007df0f8;
          }
          v6 = (char (*)[16])&v16;
          v44 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v10 = (void *)&v14;
          v45 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
          v46 = &v17;
          v47 = __RNvXse_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impxNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v8,0x109359f3e,&v6);
          v9 = v49;
          *(unsigned long *)v5 = (char[8])v48;
          v28 = 2;
          v23 = v8;
        }
        if (v13)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v13,1);
        memcpy(&v40,&v5,0x10);
        *(char (*)[16])&a0[4] = *(unsigned __int128 *)v5;
        *a0 = v28;
        *(void **)&a0[2] = v23;
        if (!v24)
          return;
        v25 = 1; // return-dupe
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24,v25);
        return;
      }
    }
    v29 -= 0x20;
    v1 = v31;
  } while (v29);
  v44 = (void *)v22;
label_1007def8c:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v22 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1);
  if (!v22) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
  }
  v2[0xf] = s_10776f5c9[0x242];
  v2[0] = s_10776f5c9[0x233];
  v2[1] = s_10776f5c9[0x234];
  v2[2] = s_10776f5c9[0x235];
  v2[3] = s_10776f5c9[0x236];
  v2[4] = s_10776f5c9[0x237];
  v2[5] = s_10776f5c9[0x238];
  v2[6] = s_10776f5c9[0x239];
  v2[7] = s_10776f5c9[0x23a];
  v2[8] = s_10776f5c9[0x23b];
  v2[9] = s_10776f5c9[0x23c];
  v2[10] = s_10776f5c9[0x23d];
  v2[0xb] = s_10776f5c9[0x23e];
  v2[0xc] = s_10776f5c9[0x23f];
  v2[0xd] = s_10776f5c9[0x240];
  v2[0xe] = s_10776f5c9[0x241];
  *v22 = *(unsigned __int128 *)v2;
  *(unsigned long *)&(*v22)[0xf] = CONCAT71(s_10776f5c9._579_7_,s_10776f5c9[0x242]);
  *a0 = 2;
  *(unsigned long *)&a0[2] = 0x17;
  *(char (**)[16])&a0[4] = v22;
  *(unsigned long *)&a0[6] = 0x17;
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&v6);
  if (!v24)
    return;
  v25 = 1;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24,v25);
  return;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v3,0x10953fbe8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
  while( true ) {
    v19 += 1;
    v29 += 0x20;
    v26 = &v26[3];
    v30 -= 0x18;
    if (!v30) break;
label_1007dedf4:
    if ((*v26 == 0xb) && (*(long *)v26[-1] == 0x6f635f6b6e756863 && *(long *)(v26[-1] + 3) == 0x746e756f635f6b6e)) {
      if ((unsigned long)v3 <= v19) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v3,0x10953fbe8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
      }
      v32 = __RNvXsm_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionxNtB5_12FromSqlValue14from_sql_value(v29);
      v20 = SUB168(v32,8);
      if (SUB168(v32,0) & 1) goto label_1007df044;
      memcpy(&v5,&v12,0x10);
      memcpy(&v41,&v36,0x10);
      v42 = v37;
      __RNvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB5_3Row11into_values(&v8,v5);
      v29 = (long)v49 * 0x20;
      v45 = (char (*)[16])&v48[(long)v49 * 2];
      v6 = v48;
      v44 = (void *)v48;
      v10 = v8;
      if (!v49) goto label_1007def8c;
      v22 = &v48[(long)v49 * 2];
      v1 = v48;
      goto label_1007deea4;
    }
  }
  v9 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
  *(unsigned long *)v5 = (char[8])&v6;
  v20 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093612ff,v5);
label_1007df044:
  *a0 = 10;
  *(long *)&a0[2] = v20;
  if (v24)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24,1);
label_1007df064:
  v29 = *v4;
  *v4 = v29 + -1;
  if (!(v29 + -1))
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v11);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v12);
  if (!*(unsigned long *)v12)
    return;
  v24 = (char (*)[16])(*(unsigned long *)v12 << 5);
  v25 = 8;
  v21 = (void *)*(unsigned long *)&v12[8];
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v24,v25);
  return;
}
