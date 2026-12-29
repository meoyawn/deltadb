// Generated c pseudocode; not original source.
// Address: 0x105eb1574; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend47finish_history_checkpoint_builder_timeline_workB9_(unsigned int *a0,long a1,long *a2,unsigned long a3) // return-dupe x5
{
  unsigned long v1; // x13 | x15
  unsigned long v2; // x9
  long *v3; // stack - 0x138 | x23 | x8
  char v4 [16]; // q0 | stack - 0x130 | stack - 0x58 | stack - 0x60 | stack - 0x74 | stack - 0x7c | x1:x0 | x8
  unsigned int v5; // stack - 0x12f | stack - 0x130 | w10 | w8
  unsigned long v6; // d1 | stack - 0x110 | x8
  char v7 [8]; // d0 | stack - 0x68 | stack - 0x84
  unsigned int v8; // stack - 0x88
  long *v9; // stack - 0x138 | x23 | x8
  unsigned int v10; // stack - 0x120 | stack - 0x123
  long *v11; // d0 | stack - 0x100 | x8
  long *v12 [2]; // stack - 0xe0 | x8
  long *v13 [2]; // stack - 0xc0 | x8
  long *v14 [3]; // stack - 0xa0 | x8
  unsigned long v15; // stack - 0x50
  long v16; // tmp_ldxn | x1 | x8 | x9
  unsigned long v17; // x0 | x12 | x14
  unsigned char v18; // b0 | d0 | h0 | s0 | w10
  long v19; // stack - 0x128 | x10 | x11
  unsigned long v20; // x14 | x16
  long v21; // x15 | x17
  unsigned long v22; // d2 | x0
  unsigned int v23; // stack - 0x12c | w9
  char v24; // stack - 0x128
  unsigned int v25; // stack - 0x127
  int v26; // stack - 0x11f | w2
  undefined3 v27; // stack - 0x11b
  unsigned long v28; // q0 | stack - 0x118
  long v29; // q1 | stack - 0x108 | x1 | x12
  unsigned long v30; // q0 | stack - 0xf8
  unsigned long v31; // stack - 0xf0 | x11 | x8
  long v32; // stack - 0xe8 | x1 | x9
  unsigned long v33; // stack - 0xd0 | x8
  long v34; // stack - 0xc8 | x1 | x8
  unsigned long v35; // stack - 0xb0 | x8
  long v36; // stack - 0xa8 | x1 | x11
  unsigned int v37; // stack - 0x84
  unsigned int v38; // stack - 0x80
  unsigned int v39; // stack - 0x7c
  unsigned int v40; // stack - 0x78
  unsigned long v41; // stack - 0x58 | stack - 0x74 | x8
  unsigned long v42; // q0 | stack - 0x60 | stack - 0x7c
  unsigned long v43; // stack - 0x58 | stack - 0x74 | x8
  unsigned long v44; // stack - 0x48
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE14read_interningB9_(&v5,a1,&a2[4]);
  if (v5 != 0xffffffff) {
    *(unsigned long *)&a0[4] = CONCAT35(v27,CONCAT41(v26,((char *)&v10)[3]));
    *(unsigned long *)&a0[6] = v28;
    *(unsigned long *)&a0[8] = v6;
    *(long *)&a0[10] = v29;
    *(long **)&a0[0xc] = v11;
    *(unsigned long *)&a0[0xe] = v30;
    *(unsigned long *)&a0[0x10] = v31;
    *a0 = v5;
    a0[1] = v23;
    *(unsigned long *)&a0[2] = CONCAT35((undefined3)v10,CONCAT41(v25,v24));
    return;
  }
  v3 = (long *)CONCAT35((undefined3)v10,CONCAT41(v25,v24));
  *(unsigned __int128 *)v4 = *(char (*)[16])&a2[1];
  v25 = SUB164(*(unsigned __int128 *)v4,9);
  v24 = SUB161(*(unsigned __int128 *)v4,8);
  v23 = SUB164(*(unsigned __int128 *)v4,4);
  v5 = SUB164(*(unsigned __int128 *)v4,0);
  v26 = (unsigned long)*(unsigned long *)((long)a2 + 0x15) >> 0x20;
  v10 = (unsigned int)*(unsigned long *)((long)a2 + 0x15);
  v9 = v3;
  if (v3[5]) {
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdEB1J_(&v3[6],&a2[1]);
    v16 = v3[2];
    v2 = v3[3];
    v18 = v17 >> 0x39;
    if (v5 & 1) { // branch-flip
      v19 = 0;
      v17 &= v2;
      v22 = *(unsigned long *)(v16 + v17);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
label_105eb165c:
      if (v1) {
        v20 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
        v20 = v17 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v2;
        v21 = v16 + v20 * -0x20;
        if ((*(char *)(v21 + -0x20) == (char)v5) && (CONCAT44(v10,v25) == *(long *)(v21 + -0x17) && CONCAT17(v24,CONCAT43(v23,SUB43(v5,1))) == *(long *)(v21 + -0x1f))) goto label_105eb17a8;
        v1 = v1 - 1 & v1;
        goto label_105eb165c;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) {
        v19 += 8;
        v17 = v17 + v19 & v2;
        v22 = *(unsigned long *)(v16 + v17);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
        goto label_105eb165c;
      }
    }
    else {
      v19 = 0;
      v17 &= v2;
      v22 = *(unsigned long *)(v16 + v17);
      v1 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
label_105eb16f0:
      if (v1) {
        v20 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
        v20 = v17 + ((unsigned long)LZCOUNT(v20 >> 0x20 | v20 << 0x20) >> 3) & v2;
        v21 = v16 + v20 * -0x20;
        if (((unsigned int)*(unsigned char *)(v21 + -0x20) == (v5 & 0xff)) && ((CONCAT17(v24,CONCAT43(v23,SUB43(v5,1))) == *(long *)(v21 + -0x1f) && CONCAT44(v10,v25) == *(long *)(v21 + -0x17)) && v26 == *(int *)(v21 + -0xf))) goto label_105eb17a8;
        v1 = v1 - 1 & v1;
        goto label_105eb16f0;
      }
      if (!(NEON_umaxv(CONCAT17(-((char)((unsigned long)v22 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v22 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v22 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v22 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v22 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v22 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v22 >> 8) == '\xff'),-((char)v22 == '\xff')))))))),1) & 1)) {
        v19 += 8;
        v17 = v17 + v19 & v2;
        v22 = *(unsigned long *)(v16 + v17);
        v1 = CONCAT17(-((unsigned char)((unsigned long)v22 >> 0x38) == v18),CONCAT16(-((unsigned char)((unsigned long)v22 >> 0x30) == v18),CONCAT15(-((unsigned char)((unsigned long)v22 >> 0x28) == v18),CONCAT14(-((unsigned char)((unsigned long)v22 >> 0x20) == v18),CONCAT13(-((unsigned char)((unsigned long)v22 >> 0x18) == v18),CONCAT12(-((unsigned char)((unsigned long)v22 >> 0x10) == v18),CONCAT11(-((unsigned char)((unsigned long)v22 >> 8) == v18),-((unsigned char)v22 == v18)))))))) & 0x8080808080808080;
        goto label_105eb16f0;
      }
    }
  }
  *(char *)&a0[1] = 0;
  *a0 = 0xffffffff;
  v16 = *v3;
  *v3 = v16 + -1;
  LORelease();
  if (v16 != 1)
    return;
  DataMemoryBarrier(2,1); // return-dupe
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v9);
  return;
label_105eb17a8:
  v19 = a2[6];
  v15 = 0x1091e3994;
  v44 = 0x2e;
  if (0 <= v19) {
    v15 = 0x1091e39da;
    v44 = 0x32;
    if (0 <= a2[7]) {
      v23 = 0;
      v5 = 1;
      v10._0_3_ = (undefined3)((unsigned long)v19 >> 0x28);
      v25 = (unsigned int)((unsigned long)v19 >> 8);
      v24 = (char)v19;
      v6 = 1;
      v31 = 1;
      v33 = 1;
      v35 = 1;
      v29 = v3[0xe];
      v32 = *(long *)(v16 + v20 * -0x20 + -8);
      v34 = *a2;
      v36 = a2[7];
      *(unsigned __int128 *)v4 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091fb34b,0xf9,&v5,5);
      v16 = SUB168(*(unsigned __int128 *)v4,8);
      if (SUB168(*(unsigned __int128 *)v4,0) != 1) { // branch-flip
        if (v16) {
          if (a3 & 1) {
            *(unsigned __int128 *)v4 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1091fb444,0x1aa,&v6,3);
            v16 = SUB168(*(unsigned __int128 *)v4,8);
            if (SUB168(*(unsigned __int128 *)v4,0) == 1) goto label_105eb1828;
            if (v16 != 1) {
              v37 = (unsigned int)((unsigned long)a2 >> 0x20);
              v8 = SUB84(a2,0);
              v39 = 1;
              v38 = 0x5e65fa4;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10935e875,&v8);
              v38 = SUB84(*(unsigned long *)v7,4);
              v37 = SUB84(*(unsigned long *)v7,0);
              v40 = (unsigned int)((unsigned long)v42 >> 0x20);
              v39 = (unsigned int)v42;
              v41 = v43;
              *a0 = 8;
              *(unsigned long *)&a0[1] = CONCAT44(v37,v8);
              *(unsigned long *)&a0[3] = CONCAT44(v39,v38);
              *(unsigned long *)&v4[8] = v43;
              *(unsigned long *)v4 = v42;
              *(char (*)[16])&a0[4] = *(unsigned __int128 *)v4;
              goto label_105eb18c8;
            }
          }
          *(char *)&a0[1] = 1;
          *a0 = 0xffffffff;
          if (3 <= CONCAT44(v23,v5)) {
            if (CONCAT44(v23,v5) != 3) { // branch-flip
              v16 = CONCAT35((undefined3)v10,CONCAT41(v25,v24));
              if (v16 == -1) {
                v3 = (long *)CONCAT35(v27,CONCAT41(v26,((char *)&v10)[3]));
                v16 = *v3 + -1;
                *v3 = v16;
                if (!v16)
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v10 + 3);
                goto label_105eb1b28;
              }
            }
            else {
              v16 = CONCAT35((undefined3)v10,CONCAT41(v25,v24));
            }
            if (v16)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v27,CONCAT41(v26,((char *)&v10)[3])),v16,1);
          }
label_105eb1b28:
          if (3 <= v6) {
            if ((v6 != 3) && (v29 == -1)) {
              v16 = *v11;
              *v11 = v16 + -1;
              if (!(v16 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
            }
            else if (v29)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v29,1);
          }
          if (3 <= v31) {
            if ((v31 != 3) && (v32 == -1)) {
              v16 = *v12[0];
              *v12[0] = v16 + -1;
              if (!(v16 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
            }
            else if (v32)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v32,1);
          }
          if (3 <= v33) {
            if ((v33 != 3) && (v34 == -1)) {
              v16 = *v13[0];
              *v13[0] = v16 + -1;
              if (!(v16 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
            }
            else if (v34)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v34,1);
          }
          if (3 <= v35) {
            if ((v35 != 3) && (v36 == -1)) {
              v16 = *v14[0];
              *v14[0] = v16 + -1;
              if (!(v16 + -1))
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
            }
            else if (v36)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v36,1);
          }
          v16 = *v9;
          *v9 = v16 + -1;
          LORelease();
          if (v16 != 1)
            return;
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v9);
          return;
        }
        *(char *)&a0[1] = 0;
        *a0 = 0xffffffff;
      }
      else {
label_105eb1828:
        *a0 = 10;
        *(long *)&a0[2] = v16;
      }
label_105eb18c8:
      if (3 <= CONCAT44(v23,v5)) {
        if (CONCAT44(v23,v5) != 3) { // branch-flip
          v16 = CONCAT35((undefined3)v10,CONCAT41(v25,v24));
          if (v16 == -1) {
            v3 = (long *)CONCAT35(v27,CONCAT41(v26,((char *)&v10)[3]));
            v16 = *v3 + -1;
            *v3 = v16;
            if (!v16)
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_((long)&v10 + 3);
            goto label_105eb192c;
          }
        }
        else {
          v16 = CONCAT35((undefined3)v10,CONCAT41(v25,v24));
        }
        if (v16)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT35(v27,CONCAT41(v26,((char *)&v10)[3])),v16,1);
      }
label_105eb192c:
      if (3 <= v6) {
        if ((v6 != 3) && (v29 == -1)) {
          v16 = *v11;
          *v11 = v16 + -1;
          if (!(v16 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v11);
        }
        else if (v29)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v29,1);
      }
      if (3 <= v31) {
        if ((v31 != 3) && (v32 == -1)) {
          v16 = *v12[0];
          *v12[0] = v16 + -1;
          if (!(v16 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v12);
        }
        else if (v32)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[0],v32,1);
      }
      if (3 <= v33) {
        if ((v33 != 3) && (v34 == -1)) {
          v16 = *v13[0];
          *v13[0] = v16 + -1;
          if (!(v16 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v13);
        }
        else if (v34)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[0],v34,1);
      }
      if (3 <= v35) {
        if ((v35 != 3) && (v36 == -1)) {
          v16 = *v14[0];
          *v14[0] = v16 + -1;
          if (!(v16 + -1)) {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v14);
            v16 = *v9;
            *v9 = v16 + -1;
            LORelease();
            if (v16 != 1)
              return;
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v9);
            return;
          }
        }
        else if (v36)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[0],v36,1);
      }
      v16 = *v9;
      *v9 = v16 + -1;
      LORelease();
      if (v16 != 1)
        return;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v9);
      return;
    }
  }
  v37 = (unsigned int)((unsigned long)&v15 >> 0x20);
  v8 = SUB84(&v15,0);
  v39 = 1;
  v38 = 0x62ff84c;
  v22 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1094377b5,&v8);
  *a0 = 10;
  *(unsigned long *)&a0[2] = v22;
  v16 = *v9;
  *v9 = v16 + -1;
  LORelease();
  if (v16 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtCs3D23YHuNlAj_7deltadb7storage7backend16HistoryInterningE9drop_slowBM_(&v9);
  return;
}
