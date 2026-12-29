// Generated c pseudocode; not original source.
// Address: 0x105e8ddb8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend29advance_history_replica_stateB9_(int *a0,long a1,void *a2,void *a3,void *a4) // return-dupe x10
{
  void *v1; // stack - 0x1b0 | stack - 0xc8 | x2 | x20
  unsigned long v2; // stack - 0x110 | w8 | w9 | x8
  void *v3; // d0 | q0 | stack - 0x108 | stack - 0x1a8 | stack - 0x88 | stack - 0xa8 | x1 | x10 | x21 | x3 | x8 | x9
  void *v4; // d0 | stack - 0x108 | stack - 0x1a0 | x1 | x23 | x9
  void **v5; // d0 | d1 | q0 | sp | stack - 0x100 | stack - 0xa0 | x10 | x8
  char v6 [16]; // d0 | d2 | d3 | q0 | q1 | stack - 0x80 | stack - 0xe0 | x24 | x8
  long *v7 [2]; // stack - 0xc0 | x8
  void *v8; // d1 | stack - 0x180 | stack - 0xe8 | x11
  char v9 [24]; // stack - 0x158
  void *v10; // q0 | stack - 0x108 | stack - 0x1a8 | stack - 0xa8 | x21 | x3
  char v11 [24]; // stack - 0x140
  void *v12; // q1 | stack - 0x178 | stack - 0xe0 | x24
  char v13 [24]; // stack - 0x128
  unsigned long *v14; // stack - 0x60 | x8
  unsigned long **v15; // stack - 0x90 | x8
  unsigned long v16; // stack - 0x70
  unsigned long v17; // stack - 0xb0
  char *v18; // x0
  undefined8 v19; // x0
  void *v20; // x10 | x9
  long v21; // x9
  unsigned __int128 v22; // x1:x0
  void *v23; // stack - 0x198
  char v24 [16]; // d0 | q0 | q2 | stack - 0x170 | stack - 0xf0
  void *v25; // d1 | d2 | q0 | stack - 0xf8
  unsigned long v26; // d1 | q1 | q2 | stack - 0xf0 | x8
  void *v27; // d1 | q1 | stack - 0x108 | stack - 0x88 | stack - 0xe8 | x1 | x10 | x11 | x8
  unsigned long v28; // q2 | q3 | stack - 0xd0 | x11 | x8
  void *v29; // stack - 0x1b0 | stack - 0xc8 | x1 | x2 | x20
  void *v30; // q0 | stack - 0x108 | stack - 0x1a8 | stack - 0xa8 | x21 | x3
  void **v31; // d1 | stack - 0xa0
  unsigned long v32; // q1 | stack - 0x98
  void *v33; // stack - 0x108 | stack - 0x88 | x10 | x8
  char v34 [16]; // q1 | stack - 0x80
  unsigned long v35; // stack - 0x68
  void *v36; // stack - 0x58
  
  v1 = a3;
  v10 = a4;
  __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend21history_replica_stateB9_(&v2);
  v19 = (unsigned long)*(unsigned long *)v6;
  if ((int)v2 != -1) {
    *(unsigned long *)&a0[0xe] = *(unsigned long *)&v6[8];
    *(unsigned long *)&a0[0x10] = v28;
    *(void **)&a0[6] = v25;
    *(unsigned long *)&a0[8] = v26;
label_105e8de80:
    *a0 = v2;
    a0[1] = ((int *)&v2)[1];
    *(void **)&a0[2] = v3;
    *(void ***)&a0[4] = v5;
    *(void **)&a0[10] = v27;
    *(void **)&a0[0xc] = *(void **)v6;
    return;
  }
  *(unsigned long *)&v24[8] = v26;
  *(unsigned long *)v24 = (unsigned long)v25;
  if (v3 == (void *)0x2) {
    v23 = __RNvXs2c_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9HistoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v4 = a2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10935943d,&v4);
    *(void **)&a0[6] = v25;
    *(unsigned long *)&a0[8] = v26;
    *(unsigned long *)&a0[0xe] = *(unsigned long *)&v6[8];
    *(unsigned long *)&a0[0x10] = v28;
    *(int *)&v2 = 8;
    goto label_105e8de80;
  }
  v4 = v3;
  v23 = (void *)v5;
  v8 = v27;
  v12 = *(unsigned long *)v6;
  if (v27 != a3) { // branch-flip
    v2 = &v8;
    v3 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v25 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v5 = &v1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x10935c0cb,&v2);
    v18 = v9;
  }
  else {
    v20 = (void *)((long)v5 + 1);
    if (v5 == (void **)0xffffffffffffffff)
      v20 = (void *)0xffffffffffffffff;
    if (!((unsigned long)v3 & 1))
      v20 = NULL;
    if (a4 != v20) { // branch-flip
      v2 = &v4;
      v3 = __RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionyENtNtB7_3fmt5Debug3fmtCs3D23YHuNlAj_7deltadb;
      v5 = &v10;
      v25 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x10935c095,&v2);
      v18 = v11;
    }
    else {
      if (a4 <= *(unsigned long *)v6) {
        __RINvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB6_20SqliteStorageBackendNtNtB8_19rusqlite_connection18RusqliteConnectionE20with_write_interningxNCNvB2_11history_key0EBa_(&v2,a1,a2);
        if ((int)v2 != -1) {
          *(void ***)&a0[4] = v5;
          *(void **)&a0[6] = v25;
          *(unsigned long *)&a0[8] = v26;
          *(void **)&a0[10] = v27;
          *(void **)&a0[0xc] = *(unsigned long *)v6;
          *(unsigned long *)&a0[0xe] = *(unsigned long *)&v6[8];
          *(unsigned long *)&a0[0x10] = v28;
          *a0 = v2;
          a0[1] = ((int *)&v2)[1];
          *(void **)&a0[2] = v3;
          return;
        }
        v14 = &dat_1091e032f;
        v36 = (void *)0x25;
        if (0 <= (long)a4) {
          v17 = 1;
          v15 = (unsigned long **)0x1;
          v33 = v3;
          v16 = 0x1091e0300;
          v35 = 0x1a;
          v30 = a4;
          if ((long)a3 < 0) {
            v14 = &v16;
            v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
            v19 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v14);
            *a0 = 10;
            *(unsigned long *)&a0[2] = v19;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v15);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueEBH_(&v17);
            return;
          }
          v2 = (void **)0x1;
          v5 = v31;
          v25 = (void *)v32;
          v27 = v3;
          v26 = 1;
          memcpy(&v6,&v34,0x10);
          v28 = 1;
          v3 = a4;
          v29 = a3;
          v22 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091f6e89,0x7e,&v2,3);
          if (!(SUB168(v22,0) & 1)) {
            if (3 <= v2) {
              if ((v2 != (void **)0x3) && (v3 == (void *)0xffffffffffffffff)) {
                v20 = *v5;
                *v5 = &v20[-1];
                if (!&v20[-1])
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v5);
              }
              else if (v3)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3,1);
            }
            if (3 <= v26) {
              if ((v26 != 3) && (v27 == (void *)0xffffffffffffffff)) {
                v21 = *(long *)*(unsigned long *)v6;
                *(long *)*(unsigned long *)v6 = v21 + -1;
                if (!(v21 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v6);
              }
              else if (v27)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v6,v27,1);
            }
            if (3 <= v28) {
              if ((v28 != 3) && (v29 == (void *)0xffffffffffffffff)) {
                v21 = *v7[0];
                *v7[0] = v21 + -1;
                if (!(v21 + -1))
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
              }
              else if (v29)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[0],v29,1);
            }
            *(unsigned long *)&a0[6] = *(unsigned long *)v24;
            *(unsigned long *)&a0[8] = *(unsigned long *)&v24[8];
            a0[2] = 1;
            a0[3] = 0;
            *(void **)&a0[4] = a4;
            *(void **)&a0[10] = a3;
            *(unsigned long *)&a0[0xc] = v19;
            *a0 = -1;
            return;
          }
          *a0 = 10;
          *(long *)&a0[2] = SUB168(v22,8);
          if (3 <= v2) {
            if ((v2 != (void **)0x3) && (v3 == (void *)0xffffffffffffffff)) {
              v20 = *v5;
              *v5 = &v20[-1];
              if (!&v20[-1])
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v5);
            }
            else if (v3)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3,1);
          }
          if (3 <= v26) {
            if ((v26 != 3) && (v27 == (void *)0xffffffffffffffff)) {
              v21 = *(long *)*(unsigned long *)v6;
              *(long *)*(unsigned long *)v6 = v21 + -1;
              if (!(v21 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v6);
            }
            else if (v27)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v6,v27,1);
          }
          if (v28 <= 2)
            return;
          if (v28 != 3) { // branch-flip
            if (v29 == (void *)0xffffffffffffffff) {
              v21 = *v7[0];
              *v7[0] = v21 + -1;
              if (!(v21 + -1)) {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v7);
                return;
              }
              return;
            }
            if (!v29)
              return;
          }
          else if (!v29)
            return;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[0],v29,1);
          return;
        }
        v15 = &v14;
        v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
        v19 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v15);
        goto label_105e8de8c;
      }
      v2 = &v12;
      v3 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v13,0x10935c059,&v2);
      v18 = v13;
    }
  }
  v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(v18);
label_105e8de8c:
  *a0 = 10;
  *(unsigned long *)&a0[2] = v19;
  return;
}
