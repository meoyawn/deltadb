// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::worktree_file_assets::available_asset_name
// Address: 0x1005c572c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app20worktree_file_assets20available_asset_name(long *a0,unsigned long a1,unsigned long a2,unsigned long a3,void *a4,unsigned long *******a5,unsigned long a6) // return-dupe
{
  char v1 [16]; // q0 | stack - 0xa8 | stack - 0xb0 | stack - 0xd0
  unsigned long *******v2; // stack - 0xa0 | x0 | x1 | x26 | x27 | x8
  long v3; // stack - 0xb8 | x1 | x20 | x8
  unsigned long *******v4; // stack - 0x90 | stack - 0xa0 | stack - 0xe8 | x1 | x20
  int v5; // stack - 0xbc | w19
  long v6; // stack - 0x80 | x1
  void *v7; // stack - 0x98 | x0 | x25 | x8
  long v8; // stack - 0xb0 | tmp_ldxn | x28 | x8
  void *v9; // stack - 0x98 | stack - 0xe0 | x0 | x27
  void *v10; // stack - 0x98 | x0 | x25 | x26 | x3
  int v11; // stack - 0xbc | w19
  unsigned long *******v12; // stack - 0x90 | stack - 0xd8 | x1 | x20
  long v13; // stack - 0xa8 | stack - 0xb8 | x20
  unsigned long *******v14; // stack - 0x90 | stack - 0xa0 | stack - 0xe8 | x1 | x20 | x24 | x26 | x4
  unsigned long v15; // x27
  long *v16; // stack - 0x100 | x19 | x8
  void *v17; // stack - 0x98 | stack - 0xe0 | x0 | x27
  unsigned long *******v18; // stack - 0x90 | stack - 0xd8 | x1 | x20
  long v19; // stack - 0xb0 | x28
  long v20; // stack - 0xa8 | x20
  unsigned long *******v21; // stack - 0x90 | x1 | x20 | x24 | x8
  void *v22; // stack - 0x88
  unsigned long v23; // stack - 0x78 | x1
  unsigned long v24; // stack - 0x70 | x2
  
  if ((__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_stem(a4,a5)) && (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v2), v2 != (unsigned long *******)0x1)) {
    __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&v2,v7,v21);
    if (v2 == (unsigned long *******)0xffffffffffffffff) {
      v10 = v7;
      v14 = v21;
      if (0 <= (long)v21) goto label_1005c5ab4;
      v15 = 0;
      goto label_1005c5a94;
    }
    v9 = v7;
    v14 = v2;
    v12 = v21;
    if (v21) goto label_1005c57b8;
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
  }
label_1005c5788:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
  if (!v9)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v9[4] = 0x65;
  *(unsigned int *)v9 = 0x67616d69;
  v14 = (unsigned long *******)0x5;
  v12 = (unsigned long *******)0x5;
label_1005c57b8:
  while( true ) {
    v4 = v14;
    v17 = v9;
    v18 = v12;
    v16 = a0;
    if ((!__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9extension(a4,a5)) || (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&v2), v2 == (unsigned long *******)0x1)) break;
    __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&v2,v7,v21);
    a5 = v21;
    v10 = v7;
    a4 = v7;
    v14 = v2;
    if (v2 != (unsigned long *******)0xffffffffffffffff) goto label_1005c583c;
    while( true ) {
      if (0 <= (long)a5) { // branch-flip
        if (!a5) {
          v14 = NULL;
          v10 = (void *)0x1;
          goto label_1005c583c;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = (unsigned long *******)0x1;
        v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5,1);
        if (v10) {
          memcpy(v10,a4,(unsigned long)a5);
          v14 = a5;
          goto label_1005c583c;
        }
      }
      else {
        v14 = NULL;
      }
      v10 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,a5);
label_1005c5ab4:
      if (!v14) goto label_1005c5788;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1);
      if (v9) break;
label_1005c5a94:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v14);
    }
    memcpy(v9,v10,(unsigned long)v14);
    v12 = v14;
  }
  v10 = a4;
  v14 = (unsigned long *******)0xffffffffffffffff;
label_1005c583c:
  v11 = 1;
  while( true ) {
    v5 = v11;
    if (v11 != 1) { // branch-flip
      v2 = (unsigned long *******)&v4;
      v21 = (unsigned long *******)&v5;
      v7 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v22 = __RNvXs9_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3implNtB9_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x109351afe,&v2);
      if (v14 != (unsigned long *******)0xffffffffffffffff) goto label_1005c5874;
label_1005c5900:
      v13 = v20;
      v8 = v19;
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,&v4);
      if (v14 == (unsigned long *******)0xffffffffffffffff) goto label_1005c5900;
label_1005c5874:
      v13 = v20;
      if (v3 == v20)
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v3,v20,1,1,1);
      *(char *)(v19 + v13) = 0x2e;
      v13 += 1;
      v20 = v13; // branch-flip
      if (a5 <= (unsigned long *******)(v3 - v13)) {
        v8 = v19;
        if (a5) goto label_1005c58a4;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&v3,v13,a5,1,1);
        v13 = v20;
label_1005c58a4:
        v8 = v19;
        memcpy((void *)(v19 + v13),v10,(unsigned long)a5);
      }
      v20 = v13 + (long)a5;
      v13 = v20;
    }
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&v6,a2,a3);
    v2 = (unsigned long *******)__RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v6,v8,v13);
    if (v2) { // branch-flip
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v2);
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6,1);
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
    }
    else {
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8Worktree10entry_path(&v2,a1,v23,v24,a6);
      if (v2 != (unsigned long *******)0xffffffffffffffff) { // branch-flip
        if (v3)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
        v13 = -1;
        v8 = *(long *)v7;
        *(long *)v7 = v8 + -1;
        LORelease();
        if (v8 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v7);
        }
      }
      else {
        *(unsigned long *)&v1[8] = v20;
        *(unsigned long *)v1 = v19;
        v13 = v3;
      }
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6,1);
      if (v13 != -1) {
        *v16 = v13;
        *(char (*)[16])&v16[1] = *(unsigned __int128 *)v1;
        if (1 <= (long)v14)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v14,1);
        if (!v4)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v4,1);
        return;
      }
    }
    v11 += 1;
  }
}
