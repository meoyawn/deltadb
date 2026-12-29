// Generated c pseudocode; not original source.
// Address: 0x105e76824; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend21history_replica_stateB9_(int *a0,long a1,char (*a2)[16]) // return-dupe x3
{
  char v1 [16]; // d3 | q0 | q3 | stack - 0x178 | stack - 0x180 | stack - 0x78 | stack - 0x80 | x1:x0
  char v2 [16]; // q1 | stack - 0x138 | stack - 0x140 | stack - 0xc8 | x8
  char v3 [16]; // stack - 0x118 | x9
  int v4; // stack - 0xa8 | w8
  unsigned long v5; // stack - 0xe0 | x21 | x8
  long v6; // stack - 0x128 | x8 | x9
  long *v7; // stack - 0xd0 | x8
  unsigned long v8; // stack - 0xb8
  char (*v9)[16]; // d0 | d1 | stack - 0x170 | stack - 0xa0 | x10 | x24 | x8
  unsigned long *v10; // stack - 0x60 | x8
  char (*v11)[16]; // stack - 0x158 | stack - 0xa0 | x10 | x8
  long v12; // stack - 0x118 | x9
  long v13; // tmp_ldxn | x8 | x9
  char (*v14)[16]; // d0 | stack - 0x170 | x1 | x10 | x23
  unsigned long v15; // stack - 0xe0 | x21
  int v16; // w23
  char (*v17)[16]; // d0 | stack - 0xa0 | x24
  unsigned long v18; // d1 | x25
  unsigned long v19; // q1
  unsigned long v20; // d3 | stack - 0x180 | stack - 0x80
  unsigned long v21; // q3 | stack - 0x178 | stack - 0x78
  char (*v22)[16]; // d0 | d1 | stack - 0x170 | stack - 0xa0 | x1 | x21 | x23 | x24
  long v23; // q0 | q1 | stack - 0x168 | stack - 0x98
  unsigned long v24; // d0 | stack - 0x150
  unsigned long v25; // q0 | stack - 0x148
  unsigned long v26; // d1 | stack - 0x140
  unsigned long v27; // q1 | stack - 0x138
  char (*v28)[16]; // stack - 0x120 | stack - 0xa0 | x8
  unsigned long v29; // stack - 0x108 | stack - 0x88 | x10
  char v30 [16]; // d0 | q0 | stack - 0x100 | stack - 0x68 | stack - 0x70
  char v31 [16]; // d1 | q0 | q1 | q2 | stack - 0x88 | stack - 0xe8 | stack - 0xf0
  char v32 [8]; // q0 | stack - 0xd8 | x1
  unsigned long v33; // stack - 0xb0
  unsigned int v34; // stack - 0xa4 | w20 | w9
  long v35; // d0 | q1 | stack - 0x118 | stack - 0x168 | stack - 0x98 | x9
  long *v36; // d2 | q0 | stack - 0x110 | stack - 0x90 | stack - 0xf0 | x8
  unsigned long v37; // d1 | q2 | stack - 0x88 | stack - 0xe8 | x10
  unsigned long v38; // d3 | q1 | stack - 0x80
  unsigned long v39; // d0 | q3 | stack - 0x78
  unsigned long v40; // q0 | stack - 0x70
  unsigned long v41; // stack - 0x68 | x11
  void *v42; // stack - 0x58
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v4,a1,a2);
  if (v4 != -1) {
    *(long *)&a0[4] = v35;
    *(long **)&a0[6] = v36;
    *(unsigned long *)&a0[8] = v37;
    *(unsigned long *)&a0[10] = v38;
    *(unsigned long *)&a0[0xc] = v39;
    *(unsigned long *)&a0[0xe] = v40;
    *(unsigned long *)&a0[0x10] = v41;
    *a0 = v4;
    a0[1] = v34;
    *(char (**)[16])&a0[2] = v9;
    return;
  }
  v11 = v9;
  if (*(long *)v9[7] < 0) {
    a0[2] = 2;
    a0[3] = 0;
    *a0 = -1;
    v13 = *(long *)*v9;
    *(long *)*v9 = v13 + -1;
    LORelease();
    if (v13 != 1)
      return;
    DataMemoryBarrier(2,1); // return-dupe
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v11);
    return;
  }
  v5 = 1;
  *(unsigned long *)v32 = (char[8])*(long *)v9[7];
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v4,a1 + 0x88,0x1091f3b5c,0x98,&v5,1,1);
  v6 = CONCAT44(v34,v4);
  if (v6 != -1) { // branch-flip
    v29 = v37;
    v28 = v9;
    if (v35) { // branch-flip
      v15 = *(unsigned long *)*v9;
      v24 = *(unsigned long *)&(*v9)[8];
      v25 = *(unsigned long *)v9[1];
      v26 = *(unsigned long *)&v9[1][8];
      v27 = *(unsigned long *)v9[2];
      v12 = v35 + -1;
      v14 = (char (*)[16])((long)v9 + v12 * 0x28);
      *(unsigned __int128 *)v1 = *v14;
      v18 = *(unsigned long *)v14[1];
      v19 = *(unsigned long *)&v14[1][8];
      *(unsigned long *)v9[2] = *(unsigned long *)v14[2];
      *v9 = *(unsigned __int128 *)v1;
      *(unsigned long *)v9[1] = v18;
      *(unsigned long *)&v9[1][8] = v19;
      v13 = *v36 + -1;
      *v36 = v13;
    }
    else {
      v15 = 0xffffffffffffffff;
      v13 = *v36 + -1;
      *v36 = v13;
      v12 = 0;
    }
    *(unsigned long *)&v3[8] = (unsigned long)v36;
    *(unsigned long *)v3 = v12;
    if (!v13)
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(&v3[8]);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v6);
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v6 * 0x28,8);
    if (3 <= v5) {
      if ((v5 != 3) && (*(unsigned long *)v32 == 0xffffffffffffffff)) {
        v13 = *v7;
        *v7 = v13 + -1;
        if (!(v13 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (*(unsigned long *)v32)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)v32,1);
    }
    if (v15 != 0xffffffffffffffff) { // branch-flip
      v7 = (long *)v25;
      *(unsigned long *)v32 = (char[8])v24;
      *(unsigned long *)&v2[8] = v27;
      *(unsigned long *)v2 = v26;
      v16 = 10;
      v5 = v15;
      *(unsigned __int128 *)v1 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v5,0x1091e02f6,10);
      v14 = SUB168(*(unsigned __int128 *)v1,8);
      if (SUB168(*(unsigned __int128 *)v1,0) & 1) { // branch-flip
        v23 = 0;
        v22 = v14;
      }
      else {
        v8 = 0x1091e0300;
        v33 = 0x1a;
        if (0 <= (long)v14) { // branch-flip
          __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getINtNtCs8Mbv00yxnRz_4core6option6OptionxEEBa_(&v4,&v5,0x1091e031a,0x15);
          if (CONCAT44(v34,v4) != 2) { // branch-flip
            if (CONCAT44(v34,v4) != 1) // branch-flip
              v18 = 0;
            else {
              v8 = 0x1091e032f;
              v33 = 0x25;
              if ((long)v9 < 0) goto label_105e76ba4;
              v18 = 1;
              v17 = v9;
            }
            *(unsigned __int128 *)v1 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(&v5,0x1091e0354,0x1a);
            v22 = SUB168(*(unsigned __int128 *)v1,8);
            if (!(SUB168(*(unsigned __int128 *)v1,0) & 1)) {
              v8 = 0x1091e036e;
              v33 = 0x2a;
              if (0 <= (long)v22) {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowEBH_(&v5);
                *(unsigned __int128 *)v31 = *a2;
                *(char (*)[16])&a0[6] = *(unsigned __int128 *)v31;
                *(unsigned long *)&a0[2] = v18;
                *(char (**)[16])&a0[4] = v17;
                *(char (**)[16])&a0[10] = v14;
                *(char (**)[16])&a0[0xc] = v22;
                goto label_105e76a60;
              }
              goto label_105e76ba4;
            }
          }
          else {
            v22 = v9;
          }
          v23 = 0;
          v16 = 10;
        }
        else {
label_105e76ba4:
          v10 = &v8;
          v42 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x109436771,&v10);
          a2 = (char (*)[16])(unsigned long)v34;
          *(unsigned long *)&v30[8] = v41;
          *(unsigned long *)v30 = v40;
          v20 = v38;
          v21 = v39;
          v22 = v9;
          v23 = v35;
          *(unsigned long *)&v31[8] = v37;
          *(unsigned long *)v31 = (unsigned long)v36;
          v16 = 2;
        }
      }
      v13 = *(long *)*(unsigned long *)v2;
      *(long *)*(unsigned long *)v2 = v13 + -1;
      if (!(v13 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v2);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v5);
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v32,v5 << 5,8);
      *(unsigned long *)&a0[6] = *(unsigned long *)v31;
      *(unsigned long *)&a0[8] = *(unsigned long *)&v31[8];
      *(unsigned long *)&a0[0xe] = *(unsigned long *)v30;
      *(unsigned long *)&a0[0x10] = *(unsigned long *)&v30[8];
      *a0 = v16;
      a0[1] = (int)a2;
      *(unsigned long *)&v1[8] = v21;
      *(unsigned long *)v1 = v20;
      *(char (**)[16])&a0[2] = v22;
      *(long *)&a0[4] = v23;
      *(char (*)[16])&a0[10] = *(unsigned __int128 *)v1;
    }
    else {
      a0[2] = 2;
      a0[3] = 0;
label_105e76a60:
      *a0 = -1;
    }
  }
  else {
    *a0 = 10;
    *(char (**)[16])&a0[2] = v9;
    if (3 <= v5) {
      if ((v5 != 3) && (*(unsigned long *)v32 == 0xffffffffffffffff)) {
        v13 = *v7;
        *v7 = v13 + -1;
        if (!(v13 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (*(unsigned long *)v32)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)v32,1);
    }
  }
  v13 = *(long *)*v11;
  *(long *)*v11 = v13 + -1;
  LORelease();
  if (v13 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v11);
  return;
}
