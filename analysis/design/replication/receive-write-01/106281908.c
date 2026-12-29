// Generated c pseudocode; not original source.
// Address: 0x106281908; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNSNvYNCNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBf_20TransactionalStorage13enqueue_writeTTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtBh_6client9timelines15HistoryTimelineEbEIB1v_NtNtBh_7history9HistoryIdEIB1v_NtBf_32HistoryCheckpointBoundaryInstallEENCINvMsY_B25_NtB25_6Client5writeB1s_NCNCNvB45_31fetch_and_insert_history_deltas0s0_0E0E00INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtBf_18StorageTransactionEE9call_once6vtableBh_(long *a0,char (*a1)[16],unsigned long *a2) // return-dupe
{
  unsigned long v1; // x20
  unsigned long v2; // stack - 0xd8 | stack - 0xe8 | x23 | x27
  long v3; // stack - 0x140 | x25
  long *v4; // stack - 0xb0 | x8
  char v5 [16]; // q0 | stack - 0x98 | stack - 0xa0 | x11 | x12 | x9
  unsigned long v6; // q0 | stack - 0xd8 | x23 | x27
  char v7 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x128 | stack - 0x130 | x22
  long *v8; // stack - 0xb0 | stack - 0xc0 | x8
  long v9; // d0 | stack - 0x100
  long v10; // stack - 0x138 | stack - 0xa8 | tmp_ldxn | x24 | x8
  void *v11; // stack - 0xe0 | x0 | x22
  long v12; // x21
  void *v13; // x21
  undefined8 v14; // stack - 0x110 | x22 | x23
  long v15; // x23
  unsigned long *v16; // x26
  long *v17; // x0 | x26
  unsigned long v18; // stack - 0xd8 | x23 | x27
  long v19; // x27
  long v20; // d0 | stack - 0x118 | x20
  long v21; // stack - 0x138 | x24
  unsigned long v22; // d0 | stack - 0x110 | stack - 0x130
  unsigned long v23; // q0 | stack - 0x108 | stack - 0x128
  long v24; // d0 | d1 | stack - 0x120 | stack - 0x140 | x25 | x8
  long v25; // q0 | q1 | stack - 0x118 | stack - 0x138 | x20 | x24
  long v26; // q0 | stack - 0xf8
  long v27; // d1 | stack - 0xf0
  unsigned long v28; // q1 | stack - 0xd8 | stack - 0xe8 | x23 | x27 | x9
  void *v29; // d0 | stack - 0xe0 | x0 | x11 | x22
  unsigned long v30; // stack - 0xd0 | x8
  long v31; // stack - 0xa8 | stack - 0xb8 | x24
  long v32; // stack - 0xa8 | x24
  long *v33; // stack - 0x90 | x11 | x9
  char *v34; // stack - 0x88 | x10 | x8
  unsigned long *v35; // stack - 0x80 | x10 | x13
  unsigned long v36; // stack - 0x78 | stack - 0xe8 | x9
  void *v37; // stack - 0x70 | stack - 0xe0 | x11
  
  v9 = *(long *)a1[2];
  v26 = *(long *)&a1[2][8];
  v27 = *(long *)a1[3];
  v28 = *(unsigned long *)&a1[3][8];
  v29 = *(void **)a1[4];
  v6 = *(unsigned long *)&a1[4][8];
  v30 = *(unsigned long *)a1[5];
  v24 = *(long *)*a1;
  v25 = ((long *)*a1)[1];
  *(unsigned __int128 *)v7 = a1[1];
  *(unsigned __int128 *)v5 = *(char (*)[16])&a1[4][8];
  __RNvNtCs3D23YHuNlAj_7deltadb7history12load_history(&v4,a2,v5);
  v10 = v32;
  if (v4) {
    v35 = &v6;
    v8 = v4;
    v31 = v32;
    v34 = &v7[8];
    v36 = v28;
    v37 = v29;
    *(unsigned __int128 *)v5 = *a1;
    v33 = *(long **)a1[1];
    __RINvMsl_NtCs3D23YHuNlAj_7deltadb7storageINtB6_14StorageRootMutNtNtB8_7history13StoredHistoryE6updateINtNtCs8Mbv00yxnRz_4core6result6ResultTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbENtCs6SvTSpOxgPN_6anyhow5ErrorENCNCNCNvMsY_B2P_NtB2P_6Client31fetch_and_insert_history_deltas0s0_00EB8_(&v3,&v8,v5);
    v10 = *v8;
    *v8 = v10 + -1;
    LORelease();
    if (v10 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v8);
    }
    v10 = v21;
    if (v3 == -1) goto label_106281b10;
    *(unsigned long *)&v7[8] = v23;
    *(unsigned long *)v7 = v22;
    *(long **)v5 = (long *)a2[5];
    v34 = &((char *)*(long **)v5)[a2[6] + 1];
    v33 = &(*(long **)v5)[1];
    v20 = **(long **)v5;
    v35 = (unsigned long)a2[8];
    *(unsigned long *)&v5[8] = CONCAT17(-(0 <= v20),CONCAT16(-('\0' <= (char)((unsigned long)v20 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v20 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v20 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v20 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v20 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v20 >> 8)),-('\0' <= (char)v20)))))))) & 0x8080808080808080;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EEE9from_iterB15_(&v9,v5);
    v16 = (unsigned long *)*a2;
    if (0x7fffffffffffffff <= *v16) {
      __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e238);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v16 = *v16 + 1;
    v18 = v16[3];
    v1 = v18 * 0x38;
    if (v18 <= 0x249249249249249) {
      v13 = (void *)v16[2];
      if (v1) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 8;
        v11 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,8);
        v2 = v18;
        if (!v11) goto label_106281a68;
      }
      else {
        v11 = (void *)0x8;
        v2 = 0;
      }
      if (v18)
        memcpy(v11,v13,v1);
      *v16 = *v16 - 1;
      v24 = v3;
      v25 = v21;
      v28 = v2;
      v29 = v11;
      v6 = v18;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
      if (v17) {
        v17[4] = v9;
        v17[5] = v26;
        v17[6] = v27;
        v17[7] = v28;
        v17[8] = (long)v29;
        v17[9] = v6;
        *v17 = v24;
        v17[1] = v25;
        v17[2] = *(unsigned long *)v7;
        v17[3] = *(unsigned long *)&v7[8];
        *a0 = (long)v17;
        a0[1] = 0x109949e60;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
    }
    v14 = 0;
label_106281a68:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,v1);
  }
  v20 = v25;
  v14 = *(unsigned long *)v7;
  if (*(unsigned long *)v7) {
    v15 = 0;
    do {
      v17 = (long *)(v20 + v15 * 0x60);
      if (2 <= (unsigned long)v17[0xb])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[7],v17[0xb] << 5,8);
      v19 = v17[2];
      if (v19) {
        v12 = v17[1];
        do {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v12);
          v12 += 0x110;
          v19 -= 1;
        } while (v19);
      }
      if (*v17)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],*v17 * 0x110,8);
      v15 += 1;
    } while (v15 != v14);
  }
  if (v24)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v24 * 0x60,8);
label_106281b10:
  *a0 = 0;
  a0[1] = v10;
  return;
}
