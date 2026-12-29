// Generated c pseudocode; not original source.
// Address: 0x1007dd008; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend11upsert_rootCs8hsSsqM5tuH_9delta_app(unsigned int *a0,long a1,unsigned long *a2,char *a3,unsigned long a4,long *a5,unsigned int a6) // return-dupe x10
{
  unsigned long v1; // d0 | stack - 0x160 | stack - 0xe0 | x8
  unsigned long v2; // d0 | stack - 0x108 | stack - 0x118 | stack - 0x78 | x22 | x8
  char v3 [16]; // d0 | q0 | ram 0x106fe7200 | stack - 0x118 | stack - 0x120 | stack - 0x80 | x1 | x25 | x8
  char v4 [16]; // q0 | stack - 0x100 | stack - 0xb8 | stack - 0xf8 | x1 | x8
  unsigned long *v5; // stack - 0x110 | x0 | x23 | x24 | x8
  long *v6; // d1 | stack - 0x150 | stack - 0xd0 | x0 | x25 | x8
  long *v7; // q0 | stack - 0x130 | x8
  char v8 [16]; // q1 | stack - 0xf0 | x8
  char v9 [16]; // q0 | q1 | stack - 0x108 | stack - 0x148 | stack - 0x68 | stack - 0xc8 | stack - 0xd0 | x22 | x8
  long *v10; // d1 | stack - 0xb0 | x8
  long *v11 [2]; // stack - 0x150 | stack - 0x90 | x0 | x8
  long *v12; // stack - 0x150 | x0 | x25
  unsigned long *v13; // stack - 0x110 | x0 | x23 | x24
  unsigned long *v14; // sp | x0 | x2 | x23 | x26
  long **v15; // x0
  long *v16; // x23 | x4
  unsigned long v17; // x21 | x5
  unsigned int *v18; // x8
  unsigned long v19; // q0 | stack - 0x108 | stack - 0x158 | stack - 0x98 | x1 | x21 | x22 | x5 | x8 | x9
  long v20; // x9
  char *v21; // x26
  undefined8 v22; // stack - 0x120 | stack - 0x80 | x25 | x27
  unsigned __int128 v23; // x1:x0
  unsigned long v24; // q0 | stack - 0x148 | stack - 0x158 | stack - 0xd8 | x1 | x22 | x3
  unsigned long v25; // q1 | stack - 0x148 | stack - 0x158 | stack - 0xc8 | x22 | x3
  unsigned long v26; // stack - 0x140 | x8
  long v27; // d0 | stack - 0x138 | x1
  long v28; // stack - 0x128 | x8
  unsigned long v29; // stack - 0x108 | x22 | x8
  char v30 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x118 | stack - 0x120 | stack - 0x158 | stack - 0x160 | stack - 0x78 | stack - 0x80 | stack - 0xd8 | stack - 0xe0 | x1 | x22 | x25 | x8
  unsigned long v31; // d0 | stack - 0xc0 | x8
  unsigned long v32; // q0 | stack - 0xb8 | stack - 0xf8 | x1 | x8
  unsigned long v33; // q1 | stack - 0xa8
  unsigned long v34; // stack - 0xa0 | x8
  unsigned long v35; // stack - 0x98 | x1 | x8
  long v36; // stack - 0x120 | stack - 0x80 | x25
  unsigned long *v37; // stack - 0x110 | stack - 0x70 | x0 | x23 | x24
  unsigned long v38; // stack - 0x108 | stack - 0x68 | x22 | x8
  
  v19 = a6;
  v14 = (unsigned long *)a3;
  v16 = a5;
  v17 = v19;
  if (0 <= (long)a4) goto label_1007dd040;
  v22 = 0;
  do {
    v23 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,a4);
    a2 = SUB168(v23,8);
    a1 = SUB168(v23,0);
    v14 = (unsigned long *)a3;
    v16 = a5;
    v17 = v19;
    a0 = v18;
label_1007dd040:
    if (!a4) {
      v12 = (long *)0x1;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
      v14 = (unsigned long *)v21;
      goto label_1007dd170;
    }
    a3 = (char *)v14;
    a5 = v16;
    v19 = v17;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = 1;
    v12 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1);
    v21 = (char *)v14;
  } while (!v12);
  memcpy(v12,v14,a4);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
label_1007dd170:
  if (v13) { // branch-flip
    v19 = a2[1];
    *v13 = *a2;
    v13[1] = v19;
    v1 = 3;
    v26 = 4;
    v27 = *v16;
    v7 = (long *)v16[1];
    v28 = v16[2];
    v29 = 0x10;
    v24 = a4;
    v6 = v12;
    v25 = a4;
    memcpy(&v3,&dat_106fe7200,0x10);
    v5 = v13;
    v23 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10778313d,0x30,&v1,3);
    if (SUB168(v23,0) != 1) { // branch-flip
      v19 = v29;
      v13 = v5;
      v14 = &v1;
      if (!SUB168(v23,8)) goto label_1007dd180;
      v22 = *(unsigned long *)v3;
      if (2 <= (long)*(unsigned long *)v3) { // branch-flip
        if (*(unsigned long *)v3 != 2) { // branch-flip
          if (*(unsigned long *)v3 != 3) { // branch-flip
            v38 = v19;
            if (*(unsigned long *)&v3[8] != 0xffffffffffffffff) { // branch-flip
              v2 = v19; // branch-flip
              if (v29) {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1);
                if (!v14)
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v19); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                memcpy(v14,v13,v19);
                v37 = v14;
              }
              else {
                v38 = 0;
                v37 = (unsigned long *)0x1;
              }
            }
            else {
              v19 = *v5;
              *v5 = v19 + 1;
              if (0xffffffffffffffff <= v19) {
                (*(void *)SoftwareBreakpoint(1,0x1007dd8e4))(); // jump-as-call
                return;
              }
              v2 = 0xffffffffffffffff;
              v37 = v5;
            }
          }
          else {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v2,&v3[8]);
          }
        }
        else {
          v2 = *(unsigned long *)&v3[8];
        }
      }
      else if (*(unsigned long *)v3)
        v2 = *(unsigned long *)&v3[8];
      v36 = v22;
      v32 = v17 & 0xffffffff;
      *(unsigned long *)&v4[8] = v32;
      *(unsigned long *)v4 = 1;
      *(unsigned long *)&v30[8] = v2;
      *(unsigned long *)v30 = v22;
      *(unsigned long *)&v9[8] = v38;
      *(unsigned long *)v9 = (unsigned long)v37;
      v31 = 1;
      v23 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x1077831aa,0x36,v4,3);
      if (SUB168(v23,0) & 1) {
        *a0 = 10;
        *(long *)&a0[2] = SUB168(v23,8);
        if (3 <= (unsigned long)*(unsigned long *)v4) {
          if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
            v20 = *(long *)*(unsigned long *)v8;
            *(long *)*(unsigned long *)v8 = v20 + -1;
            if (!(v20 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
          }
          else if (*(unsigned long *)&v4[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8,*(unsigned long *)&v4[8],1);
        }
        if (3 <= (unsigned long)*(unsigned long *)v30) {
          if ((*(unsigned long *)v30 != 3) && (*(unsigned long *)&v30[8] == -1)) {
            v20 = *(long *)*(unsigned long *)v9;
            *(long *)*(unsigned long *)v9 = v20 + -1;
            if (!(v20 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
          }
          else if (*(unsigned long *)&v30[8])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v30[8],1);
        }
        if (3 <= v31) {
          if ((v31 != 3) && (v32 == 0xffffffffffffffff)) {
            v20 = *v10;
            *v10 = v20 + -1;
            if (!(v20 + -1))
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
          }
          else if (v32)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v32,1);
        }
        goto label_1007dd10c;
      }
      if (3 <= (unsigned long)*(unsigned long *)v4) {
        if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
          v20 = *(long *)*(unsigned long *)v8;
          *(long *)*(unsigned long *)v8 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
        }
        else if (*(unsigned long *)&v4[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8,*(unsigned long *)&v4[8],1);
      }
      if (3 <= (unsigned long)*(unsigned long *)v30) {
        if ((*(unsigned long *)v30 != 3) && (*(unsigned long *)&v30[8] == -1)) {
          v20 = *(long *)*(unsigned long *)v9;
          *(long *)*(unsigned long *)v9 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
        }
        else if (*(unsigned long *)&v30[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v30[8],1);
      }
      if (3 <= v31) {
        if ((v31 != 3) && (v32 == 0xffffffffffffffff)) {
          v20 = *v10;
          *v10 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
        }
        else if (v32)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v32,1);
      }
      *a0 = 0xffffffff;
    }
    else {
      *a0 = 10;
      *(long *)&a0[2] = SUB168(v23,8);
label_1007dd10c:
      ;
    }
    if (3 <= *(unsigned long *)v3) {
      if ((*(unsigned long *)v3 != 3) && (*(unsigned long *)&v3[8] == -1)) {
        v19 = *v5;
        *v5 = v19 - 1;
        if (!(v19 - 1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v5);
      }
      else if (*(unsigned long *)&v3[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,*(unsigned long *)&v3[8],1);
    }
    if (3 <= v26) {
      if ((v26 != 3) && (v27 == -1)) {
        v20 = *v7;
        *v7 = v20 + -1;
        if (!(v20 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (v27)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v27,1);
    }
    if (v1 <= 2)
      return;
    if (v1 != 3) { // branch-flip
      if (v24 == 0xffffffffffffffff) {
        v20 = *v6;
        *v6 = v20 + -1;
        if (v20 + -1)
          return;
        v15 = &v6;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15); // return-dupe
        return;
      }
      if (!v24)
        return;
    }
    else if (!v24)
      return;
    v11[0] = v6;
    v19 = v24;
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
label_1007dd180:
    *(unsigned long *)&v30[8] = v24;
    *(unsigned long *)v30 = v1;
    *(unsigned long *)&v9[8] = v25;
    *(unsigned long *)v9 = (unsigned long)v6;
    v31 = ((unsigned long *)v14)[4];
    v32 = ((unsigned long *)v14)[5];
    v10 = ((long **)v14)[6];
    v33 = ((unsigned long *)v14)[7];
    *(unsigned __int128 *)v4 = *(char (*)[16])((long)v14 + 0x40);
    *(unsigned __int128 *)v8 = *(char (*)[16])((long)v14 + 0x50);
    v35 = v17 & 0xffffffff;
    v34 = 1;
    v23 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,0x10778316d,0x3d,v4,4);
    if (!(SUB168(v23,0) & 1)) {
      if (3 <= (unsigned long)*(unsigned long *)v4) {
        if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
          v20 = *(long *)*(unsigned long *)v8;
          *(long *)*(unsigned long *)v8 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
        }
        else if (*(unsigned long *)&v4[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8,*(unsigned long *)&v4[8],1);
      }
      if (3 <= (unsigned long)*(unsigned long *)v30) {
        if ((*(unsigned long *)v30 != 3) && (*(unsigned long *)&v30[8] == -1)) {
          v20 = *(long *)*(unsigned long *)v9;
          *(long *)*(unsigned long *)v9 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
        }
        else if (*(unsigned long *)&v30[8])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v30[8],1);
      }
      if (3 <= v31) {
        if ((v31 != 3) && (v32 == 0xffffffffffffffff)) {
          v20 = *v10;
          *v10 = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
        }
        else if (v32)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v32,1);
      }
      if (3 <= v34) {
        if ((v34 != 3) && (v35 == 0xffffffffffffffff)) {
          v20 = *v11[0];
          *v11[0] = v20 + -1;
          if (!(v20 + -1))
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v11);
        }
        else if (v35)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v35,1);
      }
      *a0 = 0xffffffff;
      return;
    }
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v23,8);
    if (3 <= (unsigned long)*(unsigned long *)v4) {
      if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
        v20 = *(long *)*(unsigned long *)v8;
        *(long *)*(unsigned long *)v8 = v20 + -1;
        if (!(v20 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v8);
      }
      else if (*(unsigned long *)&v4[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v8,*(unsigned long *)&v4[8],1);
    }
    if (3 <= (unsigned long)*(unsigned long *)v30) {
      if ((*(unsigned long *)v30 != 3) && (*(unsigned long *)&v30[8] == -1)) {
        v20 = *(long *)*(unsigned long *)v9;
        *(long *)*(unsigned long *)v9 = v20 + -1;
        if (!(v20 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v9);
      }
      else if (*(unsigned long *)&v30[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v9,*(unsigned long *)&v30[8],1);
    }
    if (3 <= v31) {
      if ((v31 != 3) && (v32 == 0xffffffffffffffff)) {
        v20 = *v10;
        *v10 = v20 + -1;
        if (!(v20 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v10);
      }
      else if (v32)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v32,1);
    }
    if (v34 <= 2)
      return;
    if (v34 != 3) { // branch-flip
      if (v35 == 0xffffffffffffffff) {
        v20 = *v11[0];
        *v11[0] = v20 + -1;
        if (v20 + -1)
          return;
        v15 = v11;
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(v15);
        return;
      }
      if (!v35)
        return;
    }
    else if (!v35)
      return;
    v19 = v35;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[0],v19,1);
  return;
}
