// Generated c pseudocode; not original source.
// Address: 0x105e862f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend27reset_history_replica_stateB9_(int *a0,long a1,unsigned long *a2,long a3,long a4) // return-dupe x9
{
  char v1 [16]; // q0 | stack - 0x78 | stack - 0xd8 | stack - 0xe0 | w8 | w9 | x1 | x10 | x8
  char v2 [16]; // d0 | q0 | q1 | stack - 0x68 | stack - 0xd0 | x8
  long *v3; // d0 | stack - 0xb0 | x8
  long *v4 [2]; // stack - 0x70 | stack - 0x90 | x0 | x8
  unsigned long v5; // stack - 0x60
  unsigned long *v6; // stack - 0x50 | x8
  long *v7; // stack - 0x70 | x0 | x8
  long **v8; // x0
  unsigned long v9; // q0 | x0
  long v10; // stack - 0x78 | stack - 0x98 | x1 | x9
  unsigned __int128 v11; // x1:x0
  unsigned long v12; // d1 | stack - 0xc0 | x8
  long v13; // q1 | stack - 0xb8 | x1 | x2 | x21
  unsigned long v14; // q0 | stack - 0xa8
  unsigned long v15; // stack - 0xa0 | x11 | x8
  long v16; // stack - 0x98 | x1 | x20 | x3
  unsigned long v17; // stack - 0x80 | x8
  long v18; // stack - 0x78 | stack - 0xd8 | x1 | x10 | x8
  unsigned long v19; // stack - 0x68
  unsigned long v20; // stack - 0x58
  void *v21; // stack - 0x48
  
  __RINvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB6_20SqliteStorageBackendNtNtB8_19rusqlite_connection18RusqliteConnectionE20with_write_interningxNCNvB2_11history_key0EBa_(v1,a1,a2);
  if (*(unsigned int *)v1 != -1) {
    *(unsigned long *)&a0[4] = *(unsigned long *)v2;
    *(unsigned long *)&a0[6] = *(unsigned long *)&v2[8];
    *(unsigned long *)&a0[8] = v12;
    *(long *)&a0[10] = v13;
    *(long **)&a0[0xc] = v3;
    *(unsigned long *)&a0[0xe] = v14;
    *(unsigned long *)&a0[0x10] = v15;
    *a0 = *(unsigned int *)v1;
    a0[1] = *(unsigned int *)&v1[4];
    *(unsigned long *)&a0[2] = *(unsigned long *)&v1[8];
    return;
  }
  v17 = 1;
  v18 = *(unsigned long *)&v1[8];
  v5 = 0x1091e0300;
  v20 = 0x1a;
  if (0 <= a3) { // branch-flip
    v5 = 0x1091e036e;
    v20 = 0x2a;
    if (0 <= a4) {
      *(unsigned long *)v1 = 1;
      *(unsigned long *)&v2[8] = v19;
      *(unsigned long *)v2 = (unsigned long)v7;
      v12 = 1;
      v15 = 1;
      v13 = a3;
      v16 = a4;
      v11 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f686c,0x18c,v1,3);
      if (!(SUB168(v11,0) & 1)) {
        if (3 <= (unsigned long)*(unsigned long *)v1) {
          if ((*(unsigned long *)v1 != 3) && (*(unsigned long *)&v1[8] == -1)) {
            v10 = *(long *)*(unsigned long *)v2;
            *(long *)*(unsigned long *)v2 = v10 + -1;
            if (!(v10 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
          }
          else if (*(unsigned long *)&v1[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v2,*(unsigned long *)&v1[8],1);
        }
        if (3 <= v12) {
          if ((v12 != 3) && (v13 == -1)) {
            v10 = *v3;
            *v3 = v10 + -1;
            if (!(v10 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v3);
          }
          else if (v13)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13,1);
        }
        if (3 <= v15) {
          if ((v15 != 3) && (v16 == -1)) {
            v10 = *v4[0];
            *v4[0] = v10 + -1;
            if (!(v10 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v4);
          }
          else if (v16)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v16,1);
        }
        v9 = a2[1];
        *(unsigned long *)&a0[6] = *a2;
        *(unsigned long *)&a0[8] = v9;
        a0[2] = 0;
        a0[3] = 0;
        *(long *)&a0[10] = a3;
        *(long *)&a0[0xc] = a4;
        *a0 = -1;
        return;
      }
      *a0 = 10;
      *(long *)&a0[2] = SUB168(v11,8);
      if (3 <= (unsigned long)*(unsigned long *)v1) {
        if ((*(unsigned long *)v1 != 3) && (*(unsigned long *)&v1[8] == -1)) {
          v10 = *(long *)*(unsigned long *)v2;
          *(long *)*(unsigned long *)v2 = v10 + -1;
          if (!(v10 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v2);
        }
        else if (*(unsigned long *)&v1[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v2,*(unsigned long *)&v1[8],1);
      }
      if (3 <= v12) {
        if ((v12 != 3) && (v13 == -1)) {
          v10 = *v3;
          *v3 = v10 + -1;
          if (!(v10 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v3);
        }
        else if (v13)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13,1);
      }
      if (v15 <= 2)
        return;
      if (v15 != 3) { // branch-flip
        if (v16 == -1) {
          v10 = *v4[0];
          *v4[0] = v10 + -1;
          if (v10 + -1)
            return;
          v8 = v4;
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8); // return-dupe
          return;
        }
        if (!v16)
          return;
      }
      else if (!v16)
        return;
      v10 = v16;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v10,1); // return-dupe
      return;
    }
    v6 = &v5;
    v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v6);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v9;
    if (v17 <= 2)
      return;
    if (v17 == 3) goto label_105e866b4;
label_105e866fc:
    if (v18 == -1) {
      v10 = *v7;
      *v7 = v10 + -1;
      if (v10 + -1)
        return;
      v8 = &v7;
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
      return;
    }
    if (!v18)
      return;
  }
  else {
    v6 = &v5;
    v21 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v9 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v6);
    *a0 = 10;
    *(unsigned long *)&a0[2] = v9;
    if (v17 <= 2)
      return;
    if (v17 != 3) goto label_105e866fc;
label_105e866b4:
    if (!v18)
      return;
  }
  v4[0] = v7;
  v10 = v18;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[0],v10,1);
  return;
}
