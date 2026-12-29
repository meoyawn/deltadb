// Generated c pseudocode; not original source.
// Address: 0x105e29b08; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection30configure_read_only_connection(unsigned long a0) // early-return, return-dupe
{
  char v1 [16]; // q0 | stack - 0x38 | stack - 0x60
  long v2; // stack - 0x48 | stack - 0x70 | x8
  long v3; // stack - 0x48 | x8
  long *v4; // stack - 0x58 | x8
  long v5; // x9
  unsigned long v6; // stack - 0x40 | stack - 0x68 | x0
  unsigned long v7; // stack - 0x28 | stack - 0x50 | x9
  unsigned long v8; // stack - 0x40 | x0
  char v9 [16]; // q0 | stack - 0x38 | stack - 0x60
  unsigned long v10; // stack - 0x28 | x9
  char v11 [8]; // q0 | stack - 0x38 | stack - 0x60
  
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,a0,0x1091e41d3,0x16,8,0,0);
  if (v3 != -1) {
    memcpy(&v11,&v9,0x10);
    memcpy(&v1,&v11,0x10);
    v7 = v10;
    v2 = v3;
    v6 = v8;
    v4 = SUB168(*(unsigned __int128 *)v9,8);
    v5 = *v4;
    *v4 = v5 + -1;
    memcpy(&v11,&v1,0x10);
    if (!(v5 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v2);
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x28,8);
    __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,a0,0x1091e41e9,0x1a,8,0,0);
    if (v3 != -1) {
      memcpy(&v11,&v9,0x10);
      memcpy(&v1,&v11,0x10);
      v7 = v10;
      v2 = v3;
      v6 = v8;
      v4 = SUB168(*(unsigned __int128 *)v9,8);
      v5 = *v4;
      *v4 = v5 + -1;
      memcpy(&v11,&v1,0x10);
      if (!(v5 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v2);
      if (v2)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x28,8);
      __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,a0,0x1091e415a,0x1a,8,0,0);
      if (v3 != -1) {
        memcpy(&v11,&v9,0x10);
        memcpy(&v1,&v11,0x10);
        v7 = v10;
        v2 = v3;
        v6 = v8;
        v4 = SUB168(*(unsigned __int128 *)v9,8);
        v5 = *v4;
        *v4 = v5 + -1;
        memcpy(&v11,&v1,0x10);
        if (!(v5 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v2);
        if (v2)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x28,8);
        __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v3,a0,0x1091e4174,0x19,8,0,0);
        if (v3 != -1) {
          memcpy(&v11,&v9,0x10);
          memcpy(&v1,&v11,0x10);
          v7 = v10;
          v2 = v3;
          v6 = v8;
          v4 = SUB168(*(unsigned __int128 *)v9,8);
          v5 = *v4;
          *v4 = v5 + -1;
          memcpy(&v11,&v1,0x10);
          if (!(v5 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v4);
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v2);
          if (!v2)
            return 0;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x28,8);
          return 0;
        }
      }
    }
  }
  return v8;
}
