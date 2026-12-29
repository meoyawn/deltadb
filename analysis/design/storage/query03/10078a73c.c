// Generated c pseudocode; not original source.
// Address: 0x10078a73c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE26write_node_overflow_chunksCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,long a2,long *a3,long a4) // return-dupe x3
{
  unsigned long v1; // stack - 0xc0 | x8
  long *v2 [2]; // stack - 0xb0 | x8
  long *v3 [2]; // stack - 0x90 | x8
  long *v4; // stack - 0x70 | x0 | x27 | x28 | x8
  long *v5; // x0 | x27 | x28
  unsigned long v6; // x1 | x28
  long v7; // q0 | stack - 0xe0 | x8
  long v8; // x9
  long v9; // x19 | x9
  unsigned long v10; // x20
  void *v11; // x24
  unsigned long v12; // stack - 0x68 | stack - 0x78 | x20 | x25 | x27 | x28
  unsigned __int128 v13; // x1:x0
  long v14; // stack - 0xb8 | stack - 0xc8 | x1 | x2 | x8
  unsigned long v15; // stack - 0xa0 | x8
  long v16; // stack - 0x98 | x1 | x22 | x26 | x8
  unsigned long v17; // stack - 0x80 | x8
  unsigned long v18; // stack - 0x68 | stack - 0x78 | x1 | x20 | x25 | x27 | x28 | x8
  unsigned long v19; // stack - 0x68 | stack - 0x78 | x20 | x25 | x27 | x28
  
  if ((unsigned long)a3[2] <= 1000000) {
    v7 = a3[1];
    *(long *)&a0[2] = *a3;
    *(long *)&a0[4] = v7;
    *(long *)&a0[6] = a3[2];
    *(unsigned long *)&a0[8] = 1;
    *a0 = 0xffffffff;
    return;
  }
  v10 = a3[2] - 1000000;
  v7 = a3[1];
  v11 = (void *)(v7 + 1000000);
  if (a4) { // branch-flip
    v9 = 1;
    do {
      v12 = v10;
      if (1000000 <= v10)
        v12 = 1000000;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
      if (!v5)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      memcpy(v5,v11,v12);
      v1 = 1;
      v15 = 1;
      v17 = 4;
      v4 = v5;
      v14 = a2;
      v16 = v9 + -1;
      v18 = v12;
      v19 = v12;
      v13 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777504,0x4e,&v1,3);
      v6 = SUB168(v13,8);
      if (SUB168(v13,0) & 1) {
label_10078ab34:
        *a0 = 10;
        *(unsigned long *)&a0[2] = v6;
        if (3 <= v1) {
          if ((v1 != 3) && (v14 == -1)) {
            v9 = *v2[0];
            *v2[0] = v9 + -1;
            if (!(v9 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
          }
          else if (v14)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v14,1);
        }
        if (3 <= v15) {
          if ((v15 != 3) && (v16 == -1)) {
            v9 = *v3[0];
            *v3[0] = v9 + -1;
            if (!(v9 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
          }
          else if (v16)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v16,1);
        }
        if (3 <= v17) {
          if ((v17 != 3) && (v18 == 0xffffffffffffffff)) {
            v9 = *v4;
            *v4 = v9 + -1;
            if (!(v9 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v4);
          }
          else if (v18)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v18,1);
        }
        if (*a3) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*a3,1);
          return;
        }
        return;
      }
      if (3 <= v1) {
        if ((v1 != 3) && (v14 == -1)) {
          v8 = *v2[0];
          *v2[0] = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
        }
        else if (v14)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v14,1);
      }
      if (3 <= v15) {
        if ((v15 != 3) && (v16 == -1)) {
          v8 = *v3[0];
          *v3[0] = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3,v6);
        }
        else if (v16)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v16,1);
      }
      if (3 <= v17) {
        if ((v17 != 3) && (v18 == 0xffffffffffffffff)) {
          v8 = *v4;
          *v4 = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v4,v6);
        }
        else if (v18)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v18,1);
      }
      v11 = &((char *)v11)[v12];
      v10 -= v12;
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement29record_overflow_chunk_inserts(a4,v6);
      v9 += 1;
    } while (v10);
  }
  else {
    v9 = 1;
    do {
      v12 = v10;
      if (1000000 <= v10)
        v12 = 1000000;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1);
      if (!v5) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12);
      }
      memcpy(v5,v11,v12);
      v1 = 1;
      v15 = 1;
      v17 = 4;
      v4 = v5;
      v14 = a2;
      v16 = v9 + -1;
      v18 = v12;
      v19 = v12;
      v13 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777504,0x4e,&v1,3);
      v6 = SUB168(v13,8);
      if (SUB168(v13,0) & 1) goto label_10078ab34;
      if (3 <= v1) {
        if ((v1 != 3) && (v14 == -1)) {
          v8 = *v2[0];
          *v2[0] = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
        }
        else if (v14)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v14,1);
      }
      if (3 <= v15) {
        if ((v15 != 3) && (v16 == -1)) {
          v8 = *v3[0];
          *v3[0] = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
        }
        else if (v16)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v16,1);
      }
      if (3 <= v17) {
        if ((v17 != 3) && (v18 == 0xffffffffffffffff)) {
          v8 = *v4;
          *v4 = v8 + -1;
          if (!(v8 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v4);
        }
        else if (v18)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v18,1);
      }
      v11 = &((char *)v11)[v12];
      v9 += 1;
      v10 -= v12;
    } while (v10);
  }
  a3[2] = 1000000;
  v7 = a3[1];
  *(long *)&a0[2] = *a3;
  *(long *)&a0[4] = v7;
  *(unsigned long *)&a0[6] = 1000000;
  *(long *)&a0[8] = v9;
  *a0 = 0xffffffff;
  return;
}
