// Generated c pseudocode; not original source.
// Address: 0x105e950e0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsd_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionENtB5_14StorageBackend32checkpoint_replay_schedule_countB9_(int *a0,long a1,long *a2) // return-dupe x2
{
  char v1 [8]; // q0 | stack - 0x90 | stack - 0xcb | stack - 0xd3 | stack - 0xd8 | x8
  int v2; // stack - 0xe8 | w9
  long v3; // stack - 0x78 | x1
  char v4 [16]; // q0 | ram 0x106fe7200 | stack - 0x58 | stack - 0x60 | x1 | x8
  long *v5 [2]; // stack - 0x88 | x8
  long v6; // stack - 0xa0 | x8
  long *v7; // stack - 0x50 | x0 | x8
  long v8; // x1
  unsigned long v9; // stack - 0x98 | x2 | x21
  long v10; // q0 | x9
  unsigned __int128 v11; // x1:x0
  unsigned int v12; // stack - 0xe4 | w8
  undefined5 v13; // stack - 0xe0
  undefined3 v14; // stack - 0xdb
  undefined5 v15; // stack - 0xd8
  unsigned long v16; // d0 | stack - 0xd3
  undefined3 v17; // stack - 0xcb
  undefined5 v18; // stack - 0xc8
  undefined3 v19; // stack - 0xc3
  undefined5 v20; // stack - 0xc0
  unsigned long v21; // q0 | stack - 0xbb
  unsigned long v22; // d0 | stack - 0xb3
  undefined7 v23; // stack - 0xab
  int v24; // stack - 0xa4 | w10
  unsigned long v25; // stack - 0x70 | stack - 0x98 | x0 | x20 | x21
  unsigned long v26; // stack - 0x70 | x0 | x20
  unsigned long v27; // stack - 0x68 | x23
  unsigned long v28; // stack - 0x48
  
  __RNvMs2_NtNtCs3D23YHuNlAj_7deltadb7storage7backendINtB5_20SqliteStorageBackendNtNtB7_19rusqlite_connection18RusqliteConnectionE38has_checkpoint_replay_schedule_storageB9_(&v2,a1);
  if (v2 != -1) {
    *(unsigned long *)((long)a0 + 0x15) = v16;
    *(unsigned long *)((long)a0 + 0x1d) = CONCAT53(v18,v17);
    *(unsigned long *)((long)a0 + 0x25) = CONCAT53(v20,v19);
    *(unsigned long *)((long)a0 + 0x2d) = v21;
    *(unsigned long *)((long)a0 + 0x35) = v22;
    *(unsigned long *)((long)a0 + 0x3d) = CONCAT17((char)v24,v23);
    a0[0x11] = v24;
    *(unsigned long *)((long)a0 + 5) = CONCAT53(v13,SUB43(v12,1));
    *(unsigned long *)((long)a0 + 0xd) = CONCAT53(v15,v14);
    *a0 = v2;
    *(char *)&a0[1] = (char)v12;
    return;
  }
  if (!(v12 & 1)) {
    a0[2] = 0;
    a0[3] = 0;
    *a0 = -1;
    return;
  }
  *(unsigned long *)&v4[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs3D23YHuNlAj_7deltadb;
  *(unsigned long *)v4 = 0x10993d908;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10935ca74,v4);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1);
  if (!v7)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v10 = a2[1];
  *v7 = *a2;
  v7[1] = v10;
  memcpy(&v4,&dat_106fe7200,0x10);
  v28 = 0x10;
  __RNvMs1_NtNtCs3D23YHuNlAj_7deltadb7storage19rusqlite_connectionNtB5_18RusqliteConnection10query_rows(&v2,a1 + 0x88,v26,v27,v4,1,1);
  v6 = CONCAT44(v12,v2);
  v9 = CONCAT35(v14,v13);
  if (v6 == -1) {
    *a0 = 10;
    *(unsigned long *)&a0[2] = v9;
    if (3 <= (unsigned long)*(unsigned long *)v4) {
      if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
        v10 = *v7;
        *v7 = v10 + -1;
        if (!(v10 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
      }
      else if (*(unsigned long *)&v4[8])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)&v4[8],1);
    }
    if (!v3)
      return;
    v9 = 1;
    v25 = v26;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v3,v9); // return-dupe
    return;
  }
  *(unsigned long *)&v1[5] = v16;
  memcpy(&v1,&v15,5);
  memcpy(&v1[0xd],&v17,3);
  v25 = v9;
  if (3 <= (unsigned long)*(unsigned long *)v4) {
    if ((*(unsigned long *)v4 != 3) && (*(unsigned long *)&v4[8] == -1)) {
      v10 = *v7;
      *v7 = v10 + -1;
      if (!(v10 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&v7);
    }
    else if (*(unsigned long *)&v4[8])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,*(unsigned long *)&v4[8],1);
  }
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v3,1);
  if (*(unsigned long *)v1) { // branch-flip
    v11 = __RINvMsk_NtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connectionNtB6_3Row3getxEBa_(v9,"op_count$",8);
    v8 = SUB168(v11,8);
    if (!(SUB168(v11,0) & 1)) {
      *(unsigned long *)&a0[2] = v8 & (v8 >> 0x3f ^ 0xffffffffffffffffU);
      goto label_105e952f8;
    }
    *a0 = 10;
    *(unsigned long *)&a0[2] = v8;
    v10 = *v5[0] + -1;
    *v5[0] = v10;
  }
  else {
    a0[2] = 0;
    a0[3] = 0;
label_105e952f8:
    *a0 = -1;
    v10 = *v5[0] + -1;
    *v5[0] = v10;
  }
  if (!v10)
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcSNtNtB7_6string6StringE9drop_slowCs3D23YHuNlAj_7deltadb(v5);
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection3RowENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBL_(&v6);
  if (!v6)
    return;
  v3 = v6 * 0x28;
  v9 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v3,v9);
  return;
}
