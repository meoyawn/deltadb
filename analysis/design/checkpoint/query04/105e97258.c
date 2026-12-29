// Generated c pseudocode; not original source.
// Address: 0x105e97258; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend33append_checkpoint_replay_scheduleB9_(unsigned int *a0,long a1,unsigned long *a2,unsigned long a3,void *a4,void *a5) // return-dupe x2
{
  char (*v1)[16]; // x8
  long v2; // stack - 0x88 | x1
  void *v3; // stack - 0xa0 | x25
  unsigned long *v4; // stack - 0xd8 | x20 | x8
  char v5 [16]; // q0 | stack - 0x88 | stack - 0xc0 | x1
  char (*v6)[16]; // x0 | x19 | x28
  long v7; // x0 | x21 | x8
  char (*v8)[16]; // x0 | x19 | x27 | x28
  void *v9; // x0 | x28
  unsigned long v10; // q0 | x0 | x1
  unsigned long *v11; // x0 | x10 | x20 | x23
  unsigned long v12; // x1
  void *v13; // stack - 0x100 | x25 | x8
  unsigned long v14; // x8
  void *v15; // stack - 0xf8 | x27 | x9
  void *v16; // x9
  unsigned long *v17; // x0 | x10 | x23
  unsigned long *v18; // stack - 0xc8 | x0 | x10 | x23 | x27 | x8
  void *v19; // x23
  void *v20; // stack - 0x100 | stack - 0x80 | stack - 0x98 | x21 | x25 | x26 | x4 | x8
  char v21 [16]; // q0 | ram 0x106fe7200 | stack - 0xf0 | x1:x0
  unsigned __int128 v22; // x1:x0
  long v23; // stack - 0xd0 | x0 | x3 | x8
  unsigned long *v24; // stack - 0xc8 | x23 | x27 | x4 | x8
  char *v25; // stack - 0x78 | stack - 0xb0 | x8
  void *v26; // stack - 0x98 | x26
  unsigned long v27; // stack - 0x90
  void *v28; // stack - 0x80 | x21
  char *v29; // stack - 0x78 | x2 | x8
  void *v30; // stack - 0x70
  
  if (!a5) {
    *a0 = 0xffffffff;
    return;
  }
  v3 = (void *)0x10993d908;
  v26 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x10935a033,&v3);
  v20 = v28;
  v21 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,v28,v29,8,0);
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v2,1);
  if (SUB168(v21,0) & 1) {
    *a0 = 10;
    *(long *)&a0[2] = SUB168(v21,8);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  v21 = dat_106fe7200;
  if (!v6) {
label_105e97740:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
label_105e9774c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a2);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v10 = a2[1];
  if (0x7fffffffffffffff <= a3)
    a3 = 0x7fffffffffffffff;
  *(unsigned long *)*v6 = *a2;
  *(unsigned long *)&(*v6)[8] = v10;
  while( true ) {
    v20 = a5;
    if ((void *)0x21 <= a5)
      v20 = (void *)0x21;
    a2 = (unsigned long *)((long)v20 * 0x60);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,8);
    if (!v7) goto label_105e9774c;
    v15 = &((char *)a4)[(long)v20 * 0x18];
    v13 = &a5[-(long)v20];
    v23 = v7;
    v7 = (long)v20 * 0x18;
    v11 = &((unsigned long *)a4)[2];
    v24 = NULL;
    v4 = (unsigned long *)((long)v20 * 3);
    do {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
      if (!v8) goto label_105e97740;
      a2 = v24;
      *v8 = *v6;
      if (v24 == v4)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v4);
      v1 = (char (*)[16])(v23 + (long)a2 * 0x20);
      *v1 = v21;
      *(char (**)[16])v1[1] = v8;
      *(unsigned long *)&v1[1][8] = 0x10;
      v18 = (unsigned long *)((long)a2 + 1);
      if (v18 == v4) {
        v24 = v18;
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v4);
      }
      v18 = (unsigned long *)(v23 + (long)v18 * 0x20);
      *v18 = 1;
      v18[1] = a3;
      a2 = (unsigned long *)((long)a2 + 2);
      a4 = (void *)*v11;
      v24 = a2;
      if ((long)a4 < 0) {
        v10 = 0;
        v8 = v6;
label_105e976cc:
        v6 = v8;
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a4);
        v10 = v12;
        goto label_105e976d4;
      }
      if (a4) { // branch-flip
        v19 = (void *)v11[-1];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1);
        v10 = 1;
        v8 = NULL;
        if (!v9) goto label_105e976cc;
        memcpy(v9,v19,(unsigned long)a4);
        a2 = v24;
        if (v24 == v4) goto label_105e97488;
      }
      else {
        v9 = (void *)0x1;
        if (a2 == v4) {
label_105e97488:
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb6client13AdvanceSourceyEE8grow_oneB1U_(&v4);
        }
      }
      v11 = &v11[3];
      v18 = (unsigned long *)(v23 + (long)a2 * 0x20);
      *v18 = 4;
      v18[1] = (unsigned long)a4;
      v18[2] = (unsigned long)v9;
      v18[3] = (unsigned long)a4;
      v24 = (unsigned long *)((long)a2 + 1);
      a3 += 1;
      v7 -= 0x18;
    } while (v7);
    a4 = (void *)((long)v20 << 4);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,8);
    if (!v11) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4);
    }
    v18 = v11;
    if ((void *)0x2 <= a5) {
      if (9 <= a5) { // branch-flip
        v16 = (void *)((unsigned long)&v20[-1] & 0xfffffffffffffff8);
        *v11 = 0x1091e140c;
        v11[1] = 9;
        v11[2] = 0x1091e140c;
        v11[3] = 9;
        v11[4] = 0x1091e140c;
        v11[5] = 9;
        v11[6] = 0x1091e140c;
        v11[7] = 9;
        v11[8] = 0x1091e140c;
        v11[9] = 9;
        v11[10] = 0x1091e140c;
        v11[0xb] = 9;
        v11[0xc] = 0x1091e140c;
        v11[0xd] = 9;
        v11[0xe] = 0x1091e140c;
        v11[0xf] = 9;
        if (v16 != (void *)0x8) {
          v11[0x10] = 0x1091e140c;
          v11[0x11] = 9;
          v11[0x12] = 0x1091e140c;
          v11[0x13] = 9;
          v11[0x14] = 0x1091e140c;
          v11[0x15] = 9;
          v11[0x16] = 0x1091e140c;
          v11[0x17] = 9;
          v11[0x18] = 0x1091e140c;
          v11[0x19] = 9;
          v11[0x1a] = 0x1091e140c;
          v11[0x1b] = 9;
          v11[0x1c] = 0x1091e140c;
          v11[0x1d] = 9;
          v11[0x1e] = 0x1091e140c;
          v11[0x1f] = 9;
          if (v16 != (void *)0x10) {
            v11[0x20] = 0x1091e140c;
            v11[0x21] = 9;
            v11[0x22] = 0x1091e140c;
            v11[0x23] = 9;
            v11[0x24] = 0x1091e140c;
            v11[0x25] = 9;
            v11[0x26] = 0x1091e140c;
            v11[0x27] = 9;
            v11[0x28] = 0x1091e140c;
            v11[0x29] = 9;
            v11[0x2a] = 0x1091e140c;
            v11[0x2b] = 9;
            v11[0x2c] = 0x1091e140c;
            v11[0x2d] = 9;
            v11[0x2e] = 0x1091e140c;
            v11[0x2f] = 9;
            if (v16 != (void *)0x18) {
              v11[0x30] = 0x1091e140c;
              v11[0x31] = 9;
              v11[0x32] = 0x1091e140c;
              v11[0x33] = 9;
              v11[0x34] = 0x1091e140c;
              v11[0x35] = 9;
              v11[0x36] = 0x1091e140c;
              v11[0x37] = 9;
              v11[0x38] = 0x1091e140c;
              v11[0x39] = 9;
              v11[0x3a] = 0x1091e140c;
              v11[0x3b] = 9;
              v11[0x3c] = 0x1091e140c;
              v11[0x3d] = 9;
              v11[0x3e] = 0x1091e140c;
              v11[0x3f] = 9;
            }
          }
        }
        v18 = &v11[(long)v16 * 2];
        if (&v20[-1] == v16) goto label_105e975c4;
        v14 = (unsigned long)v16 | 1;
      }
      else {
        v14 = 1;
      }
      v7 = (long)v20 - v14;
      v17 = v18;
      do {
        v18 = &v17[2];
        *v17 = 0x1091e140c;
        v17[1] = 9;
        v7 -= 1;
        v17 = v18;
      } while (v7);
    }
label_105e975c4:
    *v18 = 0x1091e140c;
    v18[1] = 9;
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECs3D23YHuNlAj_7deltadb(&v2,v11,v20,0x1091e11c6,2);
    *(unsigned long *)&v5[8] = (unsigned long)v28;
    *(unsigned long *)v5 = v2;
    v25 = v29;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,a4,8);
    v2 = 0x10993d908;
    v28 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
    v29 = v5;
    v30 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10935cb2d,&v2);
    v20 = v26;
    a5 = v3;
    v22 = __RNvXs3_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnectionNtNtB7_17sqlite_connection16SqliteConnection7execute(a1 + 0x88,v26,v27,v23,v24);
    v10 = SUB168(v22,8);
    if (SUB168(v22,0) == 1) {
label_105e976d4:
      *a0 = 10;
      *(unsigned long *)&a0[2] = v10;
      if (a5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,a5,1);
      if (*(unsigned long *)v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v5[8],*(unsigned long *)v5,1);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v4);
      if (v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v4 << 5,8);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,0x10,1); // return-dupe
      return;
    }
    if (a5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,a5,1);
    if (*(unsigned long *)v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v5[8],*(unsigned long *)v5,1);
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v4);
    if (v4)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,(long)v4 << 5,8);
    a5 = v13;
    a4 = v15;
    if (!v13) {
      *a0 = 0xffffffff;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,0x10,1);
      return;
    }
  }
}
