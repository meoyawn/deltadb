// Generated c pseudocode; not original source.
// Address: 0x10081e67c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend53update_node_reference_count_and_data_with_measurementCs8hsSsqM5tuH_9delta_app(int *a0,long a1,long a2,int a3,int a4,char (*a5)[16],long a6,unsigned long a7) // return-dupe x9
{
  char v1 [8]; // d1 | q0 | stack - 0x110 | stack - 0x114 | stack - 0x118 | stack - 0x11c | stack - 0xc0 | stack - 0xd4 | stack - 0xd8 | stack - 0xdc | stack - 0xe0 | x1
  int v2; // stack - 0xe0
  unsigned int v3; // stack - 0xdc
  int v4; // stack - 0xe8 | w8
  char v5 [16]; // q0 | stack - 0x100
  unsigned int v6; // stack - 0x114 | stack - 0xd8
  long *v7; // q1 | stack - 0xb8 | x8
  long *v8 [2]; // stack - 0x98 | x8
  long *v9 [3]; // stack - 0x78 | x0 | x8
  unsigned long v10; // x1
  long v11; // stack - 0x80 | x1 | x9
  unsigned __int128 v12; // x1:x0
  unsigned long v13; // stack - 0xf0 | x8
  unsigned int v14; // stack - 0x120 | stack - 0xe4
  int v15; // stack - 0x11c | stack - 0xe0 | w10 | w24 | w3
  unsigned int v16; // stack - 0x118 | stack - 0xdc
  unsigned int v17; // stack - 0x110 | stack - 0xd4
  unsigned long v18; // q0 | stack - 0x10c | stack - 0xd0 | x9
  unsigned long v19; // stack - 0xc8 | x8 | x9
  unsigned long v20; // d0 | q0 | stack - 0x10c | stack - 0xb0 | stack - 0xd0 | x9
  unsigned long v21; // q0 | stack - 0xa8 | x8
  unsigned long v22; // stack - 0xa0 | stack - 0xc8 | x1 | x8 | x9
  unsigned long v23; // stack - 0x88 | x8
  long v24; // stack - 0x80 | stack - 0xe0 | x1 | x22
  
  v14 = 0;
  v4 = 1;
  v16 = (unsigned int)((unsigned long)a2 >> 0x20);
  v3 = v16;
  v15 = a2;
  v2 = v15;
  v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10777773b,0x77,&v4,1);
  if (3 <= CONCAT44(v14,v4)) {
    if ((CONCAT44(v14,v4) != 3) && (CONCAT44(v16,v15) == -1)) {
      v11 = *(long *)CONCAT44(v17,v6) + -1;
      *(long *)CONCAT44(v17,v6) = v11;
      if (!v11)
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v6);
    }
    else if (CONCAT44(v16,v15))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v17,v6),CONCAT44(v16,v15),1);
  }
  if (SUB168(v12,0) & 1) { // branch-flip
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v12,8);
    if (!*(long *)*a5)
      return;
    v9[0] = ((long **)*a5)[1];
    v11 = *(long *)*a5;
  }
  else {
    if (a6)
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement29record_overflow_chunk_deletes(a6,SUB168(v12,8));
    *(unsigned __int128 *)v5 = *a5;
    v13 = *(unsigned long *)a5[1];
    __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE26write_node_overflow_chunksCs8hsSsqM5tuH_9delta_app(&v4,a1,a2,v5,a6);
    if (v4 != -1) {
      *(char (*)[8])&a0[10] = *(unsigned long *)v1;
      *(long **)&a0[0xc] = v7;
      *(unsigned long *)&a0[0xe] = v20;
      *(unsigned long *)&a0[0x10] = v21;
      *(unsigned long *)&a0[1] = CONCAT44(v15,v14);
      *(unsigned long *)&a0[3] = CONCAT44(v6,v16);
      *(unsigned long *)&a0[4] = CONCAT44(v17,v6);
      *(unsigned long *)&a0[6] = v18;
      *a0 = v4;
      *(unsigned long *)&a0[8] = v19;
      return;
    }
    v22 = v19;
    *(unsigned int *)&v1[4] = v16;
    *(unsigned int *)v1 = v15;
    *(unsigned int *)&v1[8] = v6;
    *(unsigned int *)&v1[0xc] = v17;
    v14 = 0;
    v4 = 1;
    v16 = 0;
    v19 = 4;
    v20 = v18;
    v21 = 1;
    v23 = 1;
    v15 = a4;
    v24 = a2;
    v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,(char *)0x10778c1ce,0x45,&v4,4);
    if (!(SUB168(v12,0) & 1)) {
      if (3 <= CONCAT44(v14,v4)) {
        if ((CONCAT44(v14,v4) != 3) && (CONCAT44(v16,v15) == -1)) {
          v11 = *(long *)CONCAT44(v17,v6) + -1;
          *(long *)CONCAT44(v17,v6) = v11;
          if (!v11)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v6);
        }
        else if (CONCAT44(v16,v15))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v17,v6),CONCAT44(v16,v15),1);
      }
      if (3 <= v19) {
        if ((v19 != 3) && (*(unsigned long *)v1 == 0xffffffffffffffff)) {
          v11 = *v7;
          *v7 = v11 + -1;
          if (!(v11 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
        }
        else if (*(unsigned long *)v1)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)v1,1);
      }
      if (3 <= v21) {
        if ((v21 != 3) && (v22 == 0xffffffffffffffff)) {
          v11 = *v8[0];
          *v8[0] = v11 + -1;
          if (!(v11 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
        }
        else if (v22)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v22,1);
      }
      if (3 <= v23) {
        if ((v23 != 3) && (v24 == -1)) {
          v11 = *v9[0];
          *v9[0] = v11 + -1;
          if (!(v11 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
        }
        else if (v24)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v24,1);
      }
      if (a6) {
        v14 = 0;
        v4 = 0;
        v16 = SUB164(v12,0xc);
        v15 = SUB164(v12,8);
        v17 = 0;
        v6 = 0;
        v18 = 0;
        __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement18record_node_writes(a6,a7,&v4);
      }
      v15 = v2; // branch-flip
      v16 = v3;
      if (a4) {
        if (!a3) {
          v14 = 0;
          v4 = 1;
          v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a57,0x34,&v4,1);
          v10 = SUB168(v12,8);
          if (SUB168(v12,0) & 1) goto label_10081e7d0;
          if (a6)
            __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_deletes(a6,v10);
        }
      }
      else {
        v14 = 0;
        v4 = 1;
        v12 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a16,0x41,&v4,1);
        v10 = SUB168(v12,8);
        if (SUB168(v12,0) & 1) {
label_10081e7d0:
          *a0 = 10;
          *(unsigned long *)&a0[2] = v10;
          return;
        }
        if (a6)
          __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_upserts(a6,v10);
      }
      *a0 = -1;
      return;
    }
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v12,8);
    if (3 <= CONCAT44(v14,v4)) {
      if ((CONCAT44(v14,v4) != 3) && (CONCAT44(v16,v15) == -1)) {
        v11 = *(long *)CONCAT44(v17,v6) + -1;
        *(long *)CONCAT44(v17,v6) = v11;
        if (!v11)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v6);
      }
      else if (CONCAT44(v16,v15))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v17,v6),CONCAT44(v16,v15),1);
    }
    if (3 <= v19) {
      if ((v19 != 3) && (*(unsigned long *)v1 == 0xffffffffffffffff)) {
        v11 = *v7;
        *v7 = v11 + -1;
        if (!(v11 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (*(unsigned long *)v1)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)v1,1);
    }
    if (3 <= v21) {
      if ((v21 != 3) && (v22 == 0xffffffffffffffff)) {
        v11 = *v8[0];
        *v8[0] = v11 + -1;
        if (!(v11 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
      }
      else if (v22)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v22,1);
    }
    if (v23 <= 2)
      return;
    if (v23 != 3) { // branch-flip
      if (v24 == -1) {
        v11 = *v9[0];
        *v9[0] = v11 + -1;
        if (v11 + -1)
          return;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
        return;
      }
      if (!v24)
        return;
    }
    else if (!v24)
      return;
    v11 = v24;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[0],v11,1);
  return;
}
