// Generated c pseudocode; not original source.
// Address: 0x105eaa858; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend39transition_checkpoint_publication_phaseB9_(unsigned int *a0,long a1,long *a2,unsigned char a3,unsigned char a4,long a5) // return-dupe x7
{
  unsigned long *v1; // stack - 0x108 | stack - 0x130 | x8 | x9
  unsigned long *v2; // stack - 0x108 | x9
  unsigned long v3; // stack - 0xe0 | x8
  long *v4; // stack - 0x118 | x9
  long *v5 [2]; // stack - 0xd0 | x8
  long *v6 [2]; // stack - 0xb0 | x8
  long *v7; // stack - 0x90 | x0 | x8
  long *v8 [2]; // stack - 0x128 | stack - 0x70 | x0 | x8
  unsigned long v9; // stack - 0x60
  unsigned long v10; // stack - 0x78 | x1
  unsigned long v11; // x0 | x2
  long v12; // q0 | x8 | x9
  void *v13; // stack - 0x128 | x0
  char v14 [8]; // q0 | stack - 0x120 | stack - 0xf8 | x8
  unsigned long v15; // stack - 0x110 | stack - 0xe8 | x10
  long *v16; // stack - 0x100 | x8
  char v17 [16]; // q0 | stack - 0xf8
  unsigned long v18; // stack - 0xe8 | x10
  unsigned long v19; // stack - 0xd8 | x1 | x24 | x3 | x8
  unsigned long v20; // stack - 0xc0 | x8
  long v21; // stack - 0xb8 | x1 | x21 | x4
  unsigned long v22; // d0 | ram 0x106fe7200 | stack - 0xa0 | x8
  long v23; // q0 | ram 0x106fe7208 | stack - 0x98 | x1
  char v24 [16]; // q0 | ram 0x10776b700 | stack - 0x88 | x8
  unsigned long v25; // stack - 0x78 | x1 | x2 | x22 | x9
  unsigned long v26; // stack - 0x58
  
  v9 = 0x1091e2286;
  v26 = 0x22;
  if (a5 < 0) {
    v1 = &v9;
    v13 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v11 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v1);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v11;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  if (!v7)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v12 = a2[1];
  *v7 = *a2;
  v7[1] = v12;
  v3 = 1;
  v20 = 1;
  v22 = dat_106fe7200;
  v23 = dat_106fe7208;
  memcpy(&v24,&dat_10776b700,0x10);
  v19 = a4;
  v21 = a5;
  v25 = a3;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v2,a1 + 0x88,0x1091fa0a3,0xb2,&v3,4,0);
  if (v2 != (unsigned long *)0xffffffffffffffff) { // branch-flip
    memcpy(&v14,&v17,0x10);
    v15 = v18;
    v1 = v2;
    v13 = (void *)v16;
    if (3 <= v3) {
      if ((v3 != 3) && (v19 == 0xffffffffffffffff)) {
        v12 = *v5[0];
        *v5[0] = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v5);
      }
      else if (v19)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[0],v19,1);
    }
    if (3 <= v20) {
      if ((v20 != 3) && (v21 == -1)) {
        v12 = *v6[0];
        *v6[0] = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v6);
      }
      else if (v21)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6[0],v21,1);
    }
    if (3 <= v22) {
      if ((v22 != 3) && (v23 == -1)) {
        v12 = *v7;
        *v7 = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (v23)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v23,1);
    }
    if (3 <= (unsigned long)*(unsigned long *)&v24[8]) {
      if ((*(unsigned long *)&v24[8] != 3) && (v25 == 0xffffffffffffffff)) {
        v12 = *(long *)v8[0];
        *(long *)v8[0] = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
      }
      else if (v25)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v25,1);
    }
    *(bool *)&a0[1] = *(unsigned long *)v14 != 0;
    *a0 = 0xffffffff;
    v12 = *v4;
    *v4 = v12 + -1;
    if (!(v12 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v1);
    if (!v1)
      return;
    v11 = 8;
    v8[0] = v13;
    v10 = (long)v1 * 0x28;
  }
  else {
    *a0 = 10;
    *(long **)&a0[2] = v16;
    if (3 <= v3) {
      if ((v3 != 3) && (v19 == 0xffffffffffffffff)) {
        v12 = *v5[0];
        *v5[0] = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v5);
      }
      else if (v19)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[0],v19,1);
    }
    if (3 <= v20) {
      if ((v20 != 3) && (v21 == -1)) {
        v12 = *v6[0];
        *v6[0] = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v6);
      }
      else if (v21)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6[0],v21,1);
    }
    if (3 <= v22) {
      if ((v22 != 3) && (v23 == -1)) {
        v12 = *v7;
        *v7 = v12 + -1;
        if (!(v12 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (v23)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v23,1);
    }
    if ((unsigned long)*(unsigned long *)&v24[8] <= 2)
      return;
    if (*(unsigned long *)&v24[8] != 3) { // branch-flip
      if (v25 == 0xffffffffffffffff) {
        v12 = *(long *)v8[0];
        *(long *)v8[0] = v12 + -1;
        if (v12 + -1)
          return;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
        return;
      }
      if (!v25)
        return;
    }
    else if (!v25)
      return;
    v11 = 1;
    v10 = v25;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v10,v11);
  return;
}
