// Generated c pseudocode; not original source.
// Address: 0x105ea340c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend35record_history_replica_announcementB9_(int *a0,long a1,void *a2,long a3,void *a4) // return-dupe x10
{
  void *v1; // d0 | stack - 0x118 | x24
  long *v2; // q0 | stack - 0x110 | x25
  unsigned long v3; // stack - 0x120 | w8 | w9 | x8 | x9
  void *v4; // d0 | q0 | q1 | stack - 0x118 | stack - 0x98 | stack - 0xb8 | stack - 0xf0 | x1 | x10 | x23 | x24 | x3 | x8
  void *v5; // d0 | stack - 0x118 | stack - 0x180 | x1 | x22 | x24
  long *v6; // d0 | d1 | q0 | stack - 0x110 | stack - 0xb0 | x25 | x8 | x9
  char v7 [16]; // d2 | d3 | q1 | q2 | stack - 0x90 | stack - 0xf0 | x8
  long *v8 [2]; // stack - 0xd0 | x8
  long v9; // stack - 0x160
  long v10; // stack - 0x188 | stack - 0xd8 | x2 | x20
  char v11 [24]; // stack - 0x138
  unsigned long *v12; // stack - 0x70 | x8
  unsigned long **v13; // stack - 0xa0 | x8
  unsigned long v14; // stack - 0x80
  unsigned long v15; // stack - 0xc0
  unsigned long v16; // x0
  long v17; // x9
  unsigned __int128 v18; // x1:x0
  void *v19; // stack - 0x178
  void *v20; // q1 | stack - 0x158 | stack - 0xf0 | x8
  char v21 [16]; // d0 | q0 | q2 | stack - 0x100 | stack - 0x150
  void *v22; // d1 | d2 | q0 | stack - 0x108
  unsigned long v23; // d1 | q1 | q2 | stack - 0x100 | x8
  void *v24; // d1 | q1 | stack - 0x118 | stack - 0x98 | stack - 0xf8 | x1 | x10 | x8 | x9
  unsigned long v25; // q2 | q3 | stack - 0xe0 | x11 | x8
  long v26; // stack - 0x188 | stack - 0xd8 | x1 | x2 | x20
  void *v27; // q0 | q1 | stack - 0x118 | stack - 0xb8 | stack - 0xf0 | x23 | x3 | x8
  long *v28; // d1 | stack - 0xb0
  unsigned long v29; // q1 | stack - 0xa8
  void *v30; // stack - 0x118 | stack - 0x98 | x10 | x8
  char v31 [16]; // q1 | stack - 0x90
  unsigned long v32; // stack - 0x78
  void *v33; // stack - 0x68
  
  v10 = a3;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend21history_replica_stateB9_(&v3);
  v1 = v4;
  if ((int)v3 != -1) { // branch-flip
    *(unsigned long *)&a0[0xe] = *(unsigned long *)&v7[8];
    *(unsigned long *)&a0[0x10] = v25;
    *(void **)&a0[6] = v22;
    *(unsigned long *)&a0[8] = v23;
  }
  else {
    v2 = v6;
    *(unsigned long *)&v21[8] = v23;
    *(unsigned long *)v21 = (unsigned long)v22;
    if (v4 != (void *)0x2) {
      v5 = v4;
      v19 = (void *)v6;
      v9 = (long)v24;
      v20 = *(unsigned long *)v7;
      if (v24 != (void *)a3) { // branch-flip
        v3 = &v9;
        v4 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v6 = &v10;
        v22 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x10935cbdf,&v3);
        v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v11);
      }
      else {
        if (a4 <= *(unsigned long *)v7)
          a4 = *(unsigned long *)v7;
        __RINvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB6_20SqliteStorageBackendNtNtB8_19rusqlite_connection18RusqliteConnectionE20with_write_interningxNCNvB2_11history_key0EBa_(&v3,a1,a2);
        if ((int)v3 != -1) {
          *(long **)&a0[4] = v6;
          *(void **)&a0[6] = v22;
          *(unsigned long *)&a0[8] = v23;
          *(void **)&a0[10] = v24;
          *(void **)&a0[0xc] = *(unsigned long *)v7;
          *(unsigned long *)&a0[0xe] = *(unsigned long *)&v7[8];
          *(unsigned long *)&a0[0x10] = v25;
          *a0 = v3;
          a0[1] = ((int *)&v3)[1];
          *(void **)&a0[2] = v4;
          return;
        }
        v12 = &dat_1091e036e;
        v33 = (void *)0x2a;
        if (0 <= (long)a4) {
          v15 = 1;
          v13 = (unsigned long **)0x1;
          v30 = v4;
          v14 = 0x1091e0300;
          v32 = 0x1a;
          v27 = a4;
          if (a3 < 0) {
            v12 = &v14;
            v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            v16 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v12);
            *a0 = 10;
            *(unsigned long *)&a0[2] = v16;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v13);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v15);
            return;
          }
          v3 = (long *)0x1;
          v6 = v28;
          v22 = (void *)v29;
          v24 = v4;
          v23 = 1;
          memcpy(&v7,&v31,0x10);
          v25 = 1;
          v4 = a4;
          v26 = a3;
          v18 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f8d99,0x83,&v3,3);
          if (!(SUB168(v18,0) & 1)) {
            if (3 <= v3) {
              if ((v3 != (long *)0x3) && (v4 == (void *)0xffffffffffffffff)) {
                v17 = *v6;
                *v6 = v17 + -1;
                if (!(v17 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v6);
              }
              else if (v4)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v4,1);
            }
            if (3 <= v23) {
              if ((v23 != 3) && (v24 == (void *)0xffffffffffffffff)) {
                v17 = *(long *)*(unsigned long *)v7;
                *(long *)*(unsigned long *)v7 = v17 + -1;
                if (!(v17 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
              }
              else if (v24)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,v24,1);
            }
            if (3 <= v25) {
              if ((v25 != 3) && (v26 == -1)) {
                v17 = *v8[0];
                *v8[0] = v17 + -1;
                if (!(v17 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
              }
              else if (v26)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v26,1);
            }
            *(unsigned long *)&a0[6] = *(unsigned long *)v21;
            *(unsigned long *)&a0[8] = *(unsigned long *)&v21[8];
            *(void **)&a0[2] = v1;
            *(long **)&a0[4] = v2;
            *(long *)&a0[10] = a3;
            *(void **)&a0[0xc] = a4;
            *a0 = -1;
            return;
          }
          *a0 = 10;
          *(long *)&a0[2] = SUB168(v18,8);
          if (3 <= v3) {
            if ((v3 != (long *)0x3) && (v4 == (void *)0xffffffffffffffff)) {
              v17 = *v6;
              *v6 = v17 + -1;
              if (!(v17 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v6);
            }
            else if (v4)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v4,1);
          }
          if (3 <= v23) {
            if ((v23 != 3) && (v24 == (void *)0xffffffffffffffff)) {
              v17 = *(long *)*(unsigned long *)v7;
              *(long *)*(unsigned long *)v7 = v17 + -1;
              if (!(v17 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
            }
            else if (v24)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v7,v24,1);
          }
          if (v25 <= 2)
            return;
          if (v25 != 3) { // branch-flip
            if (v26 == -1) {
              v17 = *v8[0];
              *v8[0] = v17 + -1;
              if (!(v17 + -1)) {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
                return;
              }
              return;
            }
            if (!v26)
              return;
          }
          else if (!v26)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[0],v26,1);
          return;
        }
        v13 = &v12;
        v30 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v16 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v13);
      }
      *a0 = 10;
      *(unsigned long *)&a0[2] = v16;
      return;
    }
    v19 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v5 = a2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v4,0x10935943d,&v5);
    *(void **)&a0[6] = v22;
    *(unsigned long *)&a0[8] = v23;
    *(unsigned long *)&a0[0xe] = *(unsigned long *)&v7[8];
    *(unsigned long *)&a0[0x10] = v25;
    *(int *)&v3 = 8;
  }
  *a0 = v3;
  a0[1] = ((int *)&v3)[1];
  *(void **)&a0[2] = v4;
  *(long **)&a0[4] = v6;
  *(void **)&a0[10] = v24;
  *(void **)&a0[0xc] = *(void **)v7;
  return;
}
