// Generated c pseudocode; not original source.
// Address: 0x1007f7ba4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend28insert_node_with_measurementCs8hsSsqM5tuH_9delta_app(int *a0,long a1,unsigned long a2,unsigned long a3,void *a4,unsigned long a5,unsigned long a6,unsigned long a7,unsigned long a8) // return-dupe x8
{
  char v1 [16]; // q0 | stack - 0x10c | stack - 0x110 | stack - 0x114 | stack - 0x118 | stack - 0x130 | stack - 0x134 | stack - 0x138 | stack - 0x80
  unsigned int v2; // stack - 0x118
  unsigned int v3; // stack - 0x114
  unsigned long v4; // stack - 0x100 | x23 | x9
  unsigned long v5; // x2 | x24 | x28 | x7
  int v6; // stack - 0x120 | w8
  unsigned int v7; // stack - 0x110 | stack - 0x134
  long *v8; // q0 | stack - 0xf0 | x8
  long *v9; // stack - 0xd0 | x0 | x27 | x8
  long *v10; // stack - 0xb0 | x8
  long *v11 [2]; // stack - 0x90 | x8
  long v12; // x9
  unsigned long v13; // stack - 0x148 | x2 | x20 | x24 | x28 | x6 | x7
  unsigned __int128 v14; // x1:x0
  unsigned int v15; // stack - 0x11c
  unsigned int v16; // stack - 0x118
  unsigned int v17; // stack - 0x114 | stack - 0x138
  unsigned int v18; // stack - 0x10c | stack - 0x130
  unsigned long v19; // q0 | stack - 0x108 | stack - 0x12c | x8
  unsigned long v20; // stack - 0x100 | x23 | x8 | x9
  unsigned long v21; // d0 | stack - 0xf8 | x1 | x8
  unsigned long v22; // d0 | stack - 0xe8
  unsigned long v23; // q0 | stack - 0xe0 | x8
  unsigned long v24; // stack - 0xc8 | stack - 0xd8 | x1 | x25 | x4
  unsigned long v25; // stack - 0xc8 | stack - 0xd8 | x25 | x4
  unsigned long v26; // stack - 0xc0 | x8
  char v27 [8]; // q0 | stack - 0x80 | stack - 0xb8 | x1
  unsigned long v28; // q0 | stack - 0x108 | stack - 0x12c | stack - 0x70 | stack - 0xa8 | x8 | x9
  unsigned long v29; // stack - 0xa0 | x8
  long v30; // stack - 0x100 | stack - 0x98 | x1 | x23 | x9
  unsigned long v31; // q0 | stack - 0x108 | stack - 0x12c | stack - 0x70 | x8 | x9
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE26write_node_overflow_chunksCs8hsSsqM5tuH_9delta_app(&v6,a1,a2,a6,a7);
  if (v6 != -1) {
    *(unsigned long *)&a0[10] = v21;
    *(long **)&a0[0xc] = v8;
    *(unsigned long *)&a0[0xe] = v22;
    *(unsigned long *)&a0[0x10] = v23;
    *(unsigned long *)&a0[1] = CONCAT44(v16,v15);
    *(unsigned long *)&a0[3] = CONCAT44(v7,v17);
    *(unsigned long *)&a0[4] = CONCAT44(v18,v7);
    *(unsigned long *)&a0[6] = v19;
    *a0 = v6;
    *(unsigned long *)&a0[8] = v20;
    return;
  }
  v4 = v20;
  *(unsigned int *)&v1[4] = v17;
  *(unsigned int *)v1 = v16;
  *(unsigned int *)&v1[8] = v7;
  *(unsigned int *)&v1[0xc] = v18;
  v31 = v19;
  v13 = a7;
  v5 = a3;
  if (0 <= (long)a5) goto label_1007f7c88;
  a8 = 0;
  while( true ) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a8,a5);
    v13 = a7;
    v5 = a3;
label_1007f7c88:
    a3 = a8;
    a7 = v5;
    if (!a5) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a8 = 1;
    v9 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5,1);
    if (v9) {
      memcpy(v9,a4,a5);
label_1007f7cd4:
      memcpy(&v27,&v1,0x10);
      v21 = a7 & 0xffffffff;
      v15 = 0;
      v6 = 1;
      v17 = (unsigned int)((unsigned long)a2 >> 0x20);
      v3 = v17;
      v16 = (unsigned int)a2;
      v2 = v16;
      v20 = 1;
      v23 = 3;
      v26 = 4;
      v28 = v31;
      v29 = 1;
      v30 = v4;
      v24 = a5;
      v25 = a5;
      v14 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10778768c,0x50,&v6,5);
      if (!(SUB168(v14,0) & 1)) {
        if (3 <= CONCAT44(v15,v6)) {
          if ((CONCAT44(v15,v6) != 3) && (CONCAT44(v17,v16) == -1)) {
            v12 = *(long *)CONCAT44(v18,v7) + -1;
            *(long *)CONCAT44(v18,v7) = v12;
            if (!v12)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
          }
          else if (CONCAT44(v17,v16))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v18,v7),CONCAT44(v17,v16),1);
        }
        if (3 <= v20) {
          if ((v20 != 3) && (v21 == 0xffffffffffffffff)) {
            v12 = *v8;
            *v8 = v12 + -1;
            if (!(v12 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
          }
          else if (v21)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v21,1);
        }
        if (3 <= v23) {
          if ((v23 != 3) && (v24 == 0xffffffffffffffff)) {
            v12 = *v9;
            *v9 = v12 + -1;
            if (!(v12 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
          }
          else if (v24)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v24,1);
        }
        if (3 <= v26) {
          if ((v26 != 3) && (*(unsigned long *)v27 == 0xffffffffffffffff)) {
            v12 = *v10;
            *v10 = v12 + -1;
            if (!(v12 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (*(unsigned long *)v27)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*(unsigned long *)v27,1);
        }
        if (3 <= v29) {
          if ((v29 != 3) && (v30 == -1)) {
            v12 = *v11[0];
            *v11[0] = v12 + -1;
            if (!(v12 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11);
          }
          else if (v30)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v30,1);
        }
        if (v13) {
          v15 = SUB164(v14,0xc);
          v6 = SUB164(v14,8);
          v17 = 0;
          v16 = 0;
          v18 = 0;
          v7 = 0;
          v19 = 0;
          __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement18record_node_writes(v13,a3,&v6);
        }
        if (!(int)a7) {
          v15 = 0;
          v6 = 1;
          v16 = v2;
          v17 = v3;
          v14 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a16,0x41,&v6,1);
          if (SUB168(v14,0) & 1) {
            *a0 = 10;
            *(long *)&a0[2] = SUB168(v14,8);
            return;
          }
          if (v13)
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_upserts(v13);
        }
        *a0 = -1;
        return;
      }
      *a0 = 10;
      *(long *)&a0[2] = SUB168(v14,8);
      if (3 <= CONCAT44(v15,v6)) {
        if ((CONCAT44(v15,v6) != 3) && (CONCAT44(v17,v16) == -1)) {
          v12 = *(long *)CONCAT44(v18,v7) + -1;
          *(long *)CONCAT44(v18,v7) = v12;
          if (!v12)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
        }
        else if (CONCAT44(v17,v16))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v18,v7),CONCAT44(v17,v16),1);
      }
      if (3 <= v20) {
        if ((v20 != 3) && (v21 == 0xffffffffffffffff)) {
          v12 = *v8;
          *v8 = v12 + -1;
          if (!(v12 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v8);
        }
        else if (v21)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v21,1);
      }
      if (3 <= v23) {
        if ((v23 != 3) && (v24 == 0xffffffffffffffff)) {
          v12 = *v9;
          *v9 = v12 + -1;
          if (!(v12 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v9);
        }
        else if (v24)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v24,1);
      }
      if (3 <= v26) {
        if ((v26 != 3) && (*(unsigned long *)v27 == 0xffffffffffffffff)) {
          v12 = *v10;
          *v10 = v12 + -1;
          if (!(v12 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
        }
        else if (*(unsigned long *)v27)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*(unsigned long *)v27,1);
      }
      if (v29 <= 2)
        return;
      if (v29 != 3) { // branch-flip
        if (v30 == -1) {
          v12 = *v11[0];
          *v11[0] = v12 + -1;
          if (!(v12 + -1)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11);
            return;
          }
          return;
        }
        if (!v30)
          return;
      }
      else if (!v30)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v30,1);
      return;
    }
  }
  v9 = (long *)0x1;
  goto label_1007f7cd4;
}
