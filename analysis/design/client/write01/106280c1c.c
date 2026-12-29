// Generated c pseudocode; not original source.
// Address: 0x106280c1c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNSNvYNCNCINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtBf_20TransactionalStorage13enqueue_writeTTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtBh_6client9timelines15HistoryTimelineEbEIB1u_NtNtBh_7history9HistoryIdEIB1u_NtBf_32HistoryCheckpointBoundaryInstallEENCINvMsY_B24_NtB24_6Client5writeB1s_NCNCNvB44_11save_deltas0s_0E0E00INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQNtBf_18StorageTransactionEE9call_once6vtableBh_(unsigned long *a0,char (*a1)[16],unsigned long *a2) // return-dupe
{
  unsigned long v1; // x20
  unsigned long v2; // stack - 0xd8 | stack - 0xe8 | x23 | x27
  long v3; // stack - 0x140
  long *v4; // stack - 0xb0 | x8
  char v5 [16]; // q0 | stack - 0x98 | stack - 0xa0 | x11 | x12 | x9
  char v6 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x128 | stack - 0x130 | x23 | x8
  long v7; // d1 | stack - 0xd0
  long v8; // d1 | stack - 0xf0
  long *v9; // stack - 0xb0 | stack - 0xc0 | x8
  long v10; // d0 | stack - 0x100 | x8
  long v11; // tmp_ldxn | x22 | x8
  void *v12; // stack - 0xe0 | x0 | x22
  long *v13; // x0 | x27
  void *v14; // x21
  unsigned long *v15; // x22
  undefined8 v16; // stack - 0x110 | x23
  long v17; // stack - 0x120 | stack - 0x140 | x25
  unsigned long *v18; // x26
  unsigned long v19; // stack - 0xd8 | x23 | x27
  long v20; // stack - 0x118 | stack - 0x138 | stack - 0xa8 | x24 | x28
  long v21; // d0 | stack - 0x118 | stack - 0xf8 | x21
  long v22; // stack - 0x138
  unsigned long v23; // d0 | stack - 0x110 | stack - 0x130
  unsigned long v24; // q0 | stack - 0x108 | stack - 0x128
  long v25; // d0 | d1 | stack - 0x120 | stack - 0x140 | x25 | x8
  long v26; // q0 | q1 | stack - 0x118 | stack - 0x138 | stack - 0xa8 | x21 | x24
  long v27; // q0 | stack - 0xf8 | x21
  unsigned long v28; // q1 | stack - 0xd8 | stack - 0xe8 | x23 | x27
  void *v29; // d0 | stack - 0xe0 | x0 | x22
  unsigned long v30; // q0 | stack - 0xd8 | x23 | x27
  unsigned long v31; // q1 | stack - 0xc8
  long v32; // stack - 0xa8 | stack - 0xb8 | x24
  long v33; // stack - 0xa8 | x24
  long *v34; // stack - 0x90 | x11 | x9
  long *v35; // stack - 0x88 | x10 | x11
  long *v36; // stack - 0x80 | x13 | x8
  char *v37; // stack - 0x78 | x10
  
  v10 = *(long *)a1[2];
  v27 = *(long *)&a1[2][8];
  v8 = *(long *)a1[3];
  v28 = *(unsigned long *)&a1[3][8];
  v29 = *(void **)a1[4];
  v30 = *(unsigned long *)&a1[4][8];
  v7 = *(long *)a1[5];
  v31 = *(unsigned long *)&a1[5][8];
  v25 = *(long *)*a1;
  v26 = ((long *)*a1)[1];
  *(unsigned __int128 *)v6 = a1[1];
  *(unsigned __int128 *)v5 = a1[5];
  __RNvNtCs3D23YHuNlAj_7deltadb7history12load_history(&v4,a2,v5);
  if (v4) { // branch-flip
    v37 = &v6[8];
    v35 = &v7;
    v9 = v4;
    v32 = v33;
    v36 = &v8;
    *(unsigned __int128 *)v5 = *a1;
    v34 = *(long **)a1[1];
    __RINvMsl_NtCs3D23YHuNlAj_7deltadb7storageINtB6_14StorageRootMutNtNtB8_7history13StoredHistoryE6updateINtNtCs8Mbv00yxnRz_4core6result6ResultTINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbENtCs6SvTSpOxgPN_6anyhow5ErrorENCNCNCNvMsY_B2O_NtB2O_6Client11save_deltas0s_00EB8_(&v3,&v9,v5);
    v11 = *v9;
    *v9 = v11 + -1;
    LORelease();
    v17 = v3;
    v21 = v27;
    v20 = v22;
    if (v11 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtNtCs3D23YHuNlAj_7deltadb7storage5state10RootHandleEE9drop_slowB1n_(&v9);
      v17 = v3;
      v21 = v27;
      v20 = v22;
    }
  }
  else {
    v21 = v26;
    v16 = *(unsigned long *)v6;
    if (*(unsigned long *)v6) {
      v17 = 0;
      do {
        v13 = (long *)(v21 + v17 * 0x60);
        if (2 <= (unsigned long)v13[0xb])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[7],v13[0xb] << 5,8);
        v20 = v13[2];
        if (v20) {
          v11 = v13[1];
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaEBF_(v11);
            v11 += 0x110;
            v20 -= 1;
          } while (v20);
        }
        if (*v13)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[1],*v13 * 0x110,8);
        v17 += 1;
      } while (v17 != v16);
    }
    if (v25)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v25 * 0x60,8);
    v17 = -1;
    v21 = v27;
    v20 = v33;
  }
  v27 = v21;
  if (v21) {
    v15 = (unsigned long *)(v10 + 0x60);
    do {
      if (2 <= (unsigned long)v15[-4])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[-8],v15[-4] << 5,8);
      if (v15[-3])
        (**(void **)(v15[-3] + 0x20))(*v15,v15[-2],v15[-1]);
      v15 = &v15[0xf];
      v21 -= 1;
    } while (v21);
  }
  if (*(unsigned long *)&v6[8])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,*(unsigned long *)&v6[8] * 0x78,8);
  if (v17 == -1) goto label_106280e9c;
  *(unsigned long *)&v6[8] = v24;
  *(unsigned long *)v6 = v23;
  *(long **)v5 = (long *)a2[5];
  v35 = (long)((long)*(long **)v5 + a2[6] + 1);
  v34 = &(*(long **)v5)[1];
  v21 = **(long **)v5;
  v36 = (unsigned long)a2[8];
  *(unsigned long *)&v5[8] = CONCAT17(-(0 <= v21),CONCAT16(-('\0' <= (char)((unsigned long)v21 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v21 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v21 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v21 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v21 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v21 >> 8)),-('\0' <= (char)v21)))))))) & 0x8080808080808080;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set4IterB11_EEE9from_iterB15_(&v10,v5);
  v18 = (unsigned long *)*a2;
  if (0x7fffffffffffffff <= *v18) {
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e238);
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v18 = *v18 + 1;
  v19 = v18[3];
  v1 = v19 * 0x38;
  if (0x24924924924924a <= v19) {
    v16 = 0;
label_106280e90:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v1);
label_106280e9c:
    *a0 = 0;
    a0[1] = v20;
    return;
  }
  v14 = (void *)v18[2];
  if (v1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = 8;
    v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v1,8);
    v2 = v19;
    if (!v12) goto label_106280e90;
  }
  else {
    v12 = (void *)0x8;
    v2 = 0;
  }
  if (v19)
    memcpy(v12,v14,v1);
  *v18 = *v18 - 1;
  v25 = v17;
  v26 = v20;
  v28 = v2;
  v29 = v12;
  v30 = v19;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8);
  if (v13) {
    v13[4] = v10;
    v13[5] = v27;
    v13[6] = v8;
    v13[7] = v28;
    v13[8] = (long)v29;
    v13[9] = v30;
    *v13 = v25;
    v13[1] = v26;
    v13[2] = *(unsigned long *)v6;
    v13[3] = *(unsigned long *)&v6[8];
    *a0 = (unsigned long)v13;
    a0[1] = 0x109949e18;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
}
