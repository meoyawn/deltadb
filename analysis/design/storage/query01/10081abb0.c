// Generated c pseudocode; not original source.
// Address: 0x10081abb0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend44update_node_reference_count_with_measurementCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,long a2,int a3,unsigned int a4,long a5,unsigned long a6) // return-dupe x7
{
  unsigned long v1; // stack - 0x90 | x8
  long *v2; // stack - 0x80 | x1 | x26 | x8
  long *v3 [2]; // stack - 0x60 | x8
  unsigned long v4; // x1
  long v5; // x9
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // stack - 0x68 | stack - 0x88 | x1 | x22 | x8
  unsigned long v8; // stack - 0x78
  unsigned long v9; // stack - 0x70 | x8
  long v10; // stack - 0x68 | stack - 0x88 | x1 | x22 | x8
  
  v7 = a4;
  v1 = 1;
  v9 = 1;
  v10 = a2;
  v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,(char *)0x10778bd69,0x2a,&v1,2);
  if (SUB168(v6,0) == 1) {
    *a0 = 10;
    *(long **)&a0[2] = SUB168(v6,8);
    if (3 <= v1) {
      if ((v1 != 3) && (v7 == 0xffffffffffffffff)) {
        v5 = *v2;
        *v2 = v5 + -1;
        if (!(v5 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v2);
      }
      else if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v7,1);
    }
    if (v9 <= 2)
      return;
    if (v9 != 3) { // branch-flip
      if (v10 == -1) {
        v5 = *v3[0];
        *v3[0] = v5 + -1;
        if (!(v5 + -1)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
          return;
        }
        return;
      }
      if (!v10)
        return;
    }
    else if (!v10)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v10,1);
    return;
  }
  if (3 <= v1) {
    if ((v1 != 3) && (v7 == 0xffffffffffffffff)) {
      v5 = *v2;
      *v2 = v5 + -1;
      if (!(v5 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v2);
    }
    else if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v7,1);
  }
  if (3 <= v9) {
    if ((v9 != 3) && (v10 == -1)) {
      v5 = *v3[0];
      *v3[0] = v5 + -1;
      if (!(v5 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
    }
    else if (v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v10,1);
  }
  if (a5) {
    v1 = 0;
    v7 = 0;
    v8 = 0;
    v2 = SUB168(v6,8);
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement18record_node_writes(a5,a6,&v1);
  }
  v7 = a2; // branch-flip
  if (a4) {
    if (!a3) {
      v1 = 1;
      v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a57,0x34,&v1,1);
      v4 = SUB168(v6,8);
      if (SUB168(v6,0) & 1) goto label_10081ada8;
      if (a5)
        __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_deletes(a5,v4);
    }
  }
  else {
    v1 = 1;
    v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a16,0x41,&v1,1);
    v4 = SUB168(v6,8);
    if (SUB168(v6,0) & 1) {
label_10081ada8:
      *a0 = 10;
      *(unsigned long *)&a0[2] = v4;
      return;
    }
    if (a5)
      __RNvMs0_NtCs3D23YHuNlAj_7deltadb7storageNtB5_20NodeWriteMeasurement32record_reclamation_queue_upserts(a5,v4);
  }
  *a0 = 0xffffffff;
  return;
}
