// Generated c pseudocode; not original source.
// Address: 0x1007f48b0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend27update_node_reference_countCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,long a2,int a3,unsigned int a4) // return-dupe x3
{
  unsigned long v1; // stack - 0x80 | x8
  long *v2 [2]; // stack - 0x70 | x8
  long *v3 [2]; // stack - 0x50 | x8
  unsigned long v4; // x1
  long v5; // x9
  unsigned __int128 v6; // x1:x0
  unsigned long v7; // stack - 0x58 | stack - 0x78 | x1 | x21 | x8
  unsigned long v8; // stack - 0x60 | x8
  long v9; // stack - 0x58 | stack - 0x78 | x1 | x21
  
  v7 = a4;
  v1 = 1;
  v8 = 1;
  v9 = a2;
  v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,(char *)0x10778bd69,0x2a,&v1,2);
  if (SUB168(v6,0) & 1) {
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v6,8);
    if (3 <= v1) {
      if ((v1 != 3) && (v7 == 0xffffffffffffffff)) {
        v5 = *v2[0];
        *v2[0] = v5 + -1;
        if (!(v5 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
      }
      else if (v7)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v7,1);
    }
    if (v8 <= 2)
      return;
    if (v8 != 3) { // branch-flip
      if (v9 == -1) {
        v5 = *v3[0];
        *v3[0] = v5 + -1;
        if (!(v5 + -1)) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
          return;
        }
        return;
      }
      if (!v9)
        return;
    }
    else if (!v9)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v9,1);
    return;
  }
  if (3 <= v1) {
    if ((v1 != 3) && (v7 == 0xffffffffffffffff)) {
      v5 = *v2[0];
      *v2[0] = v5 + -1;
      if (!(v5 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
    }
    else if (v7)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[0],v7,1);
  }
  if (3 <= v8) {
    if ((v8 != 3) && (v9 == -1)) {
      v5 = *v3[0];
      *v3[0] = v5 + -1;
      if (!(v5 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v3);
    }
    else if (v9)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v9,1);
  }
  v7 = a2; // branch-flip
  if (a4) {
    if (!a3) {
      v1 = 1;
      v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a57,0x34,&v1,1);
      v4 = SUB168(v6,8);
      if (SUB168(v6,0) == 1) goto label_1007f4aa4;
    }
  }
  else {
    v1 = 1;
    v6 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x107777a16,0x41,&v1,1);
    v4 = SUB168(v6,8);
    if (SUB168(v6,0) & 1) {
label_1007f4aa4:
      *a0 = 10;
      *(unsigned long *)&a0[2] = v4;
      return;
    }
  }
  *a0 = 0xffffffff;
  return;
}
