// Generated c pseudocode; not original source.
// Address: 0x1007f5e20; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend28delete_node_with_measurementCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,long a2,long a3,unsigned long a4) // return-dupe x3
{
  unsigned long v1; // stack - 0x60 | x8
  long *v2; // stack - 0x50 | x8 | x9
  unsigned long v3; // x1 | x24
  long v4; // x9
  unsigned __int128 v5; // x1:x0
  long v6; // stack - 0x58 | x1 | x22 | x8
  unsigned long v7; // stack - 0x48 | x1 | x24
  
  v1 = 1;
  v6 = a2;
  v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107787510,0x1e,&v1,1);
  if (SUB168(v5,0) & 1) {
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v5,8);
    if (v1 <= 2)
      return;
    if (v1 != 3) { // branch-flip
      if (v6 == -1) {
        v4 = *v2;
        *v2 = v4 + -1;
        if (v4 + -1)
          return;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v2);
        return;
      }
      if (!v6)
        return;
    }
    else if (!v6)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v6,1);
    return;
  }
  if (3 <= v1) {
    if ((v1 != 3) && (v6 == -1)) {
      v4 = *v2;
      *v2 = v4 + -1;
      if (!(v4 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v2);
    }
    else if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v6,1);
  }
  if (a3) {
    v1 = 0;
    v6 = 0;
    v2 = NULL;
    v7 = SUB168(v5,8);
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement18record_node_writes(a3,a4,&v1);
  }
  v1 = 1;
  v6 = a2;
  v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10777773b,0x77,&v1,1);
  v3 = SUB168(v5,8);
  if (3 <= v1) {
    if ((v1 != 3) && (v6 == -1)) {
      v4 = *v2;
      *v2 = v4 + -1;
      if (!(v4 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v2);
    }
    else if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v6,1);
  }
  if (!(SUB168(v5,0) & 1)) {
    if (a3) { // branch-flip
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement29record_overflow_chunk_deletes(a3,v3);
      v1 = 1;
      v6 = a2;
      v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a57,0x34,&v1,1);
      v3 = SUB168(v5,8);
      if (SUB168(v5,0) != 1) {
        __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_deletes(a3,v3);
label_1007f6050:
        *a0 = 0xffffffff;
        return;
      }
    }
    else {
      v1 = 1;
      v6 = a2;
      v5 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a57,0x34,&v1,1);
      v3 = SUB168(v5,8);
      if (!(SUB168(v5,0) & 1)) goto label_1007f6050;
    }
  }
  *a0 = 10;
  *(unsigned long *)&a0[2] = v3;
  return;
}
