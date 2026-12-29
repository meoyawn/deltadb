// Generated c pseudocode; not original source.
// Address: 0x1061df8d0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB6_10HistoryDag15common_ancestorINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB1p_5slice4iter4IterNtB8_14HistoryVersionEEEBa_(unsigned long *a0,void *a1,unsigned long a2,unsigned long a3)
{
  unsigned long *v1; // stack - 0x140 | x10 | x13 | x21 | x8 | x9
  char v2 [8]; // q0 | q1 | stack - 0x104 | stack - 0x108 | stack - 0xc0 | w20 | w8
  unsigned long *v3; // stack - 0x140 | x21 | x22 | x8
  undefined4 v4; // stack - 0xc0 | w20
  long v5; // x8
  unsigned long v6; // stack - 0x148 | x8
  char v7 [8]; // stack - 0x168
  int v8; // stack - 0x108 | w8
  void *v9; // d0 | stack - 0x100 | stack - 0xb8 | x0 | x1 | x23 | x28
  void *v10; // stack - 0xb8 | x0 | x22 | x23
  unsigned long v11; // stack - 0x138 | x10 | x2 | x20 | x21 | x23 | x8
  unsigned long v12; // x8
  long v13; // x23 | x8
  unsigned long *v14; // stack - 0x140 | x10 | x11 | x21 | x26 | x8 | x9
  unsigned long v15; // stack - 0x138 | x11 | x2 | x20 | x23 | x8
  unsigned long v16; // x12 | x14
  void **v17; // x20
  unsigned long *v18; // stack - 0x140 | x21 | x8
  unsigned long *v19; // x21 | x22
  void *v20; // stack - 0x98 | stack - 0xb8 | x0 | x10 | x22 | x23 | x25 | x28 | x8
  unsigned long v21; // stack - 0x138 | x10 | x12 | x23 | x25
  long v22; // stack - 0x108 | stack - 0xf0 | stack - 0xf8 | x22 | x28 | x8
  char v23; // stack - 0x160
  unsigned long *v24; // stack - 0x140 | x21 | x22 | x8
  unsigned long v25; // stack - 0x138 | x2 | x20 | x21 | x23 | x8
  char v26 [16]; // q0 | stack - 0x130 | stack - 0xb0
  unsigned long v27; // d1 | stack - 0x120 | stack - 0xa0
  void *v28; // q1 | stack - 0x118 | stack - 0x98
  unsigned int v29; // stack - 0x104
  void *v30; // stack - 0x100 | x0 | x1 | x22 | x23
  long v31; // stack - 0x108 | stack - 0xf8 | x0 | x28
  long v32; // stack - 0xf0 | x22
  unsigned long v33; // d0 | stack - 0xe8
  void *v34; // q0 | stack - 0xe0
  unsigned long v35; // d1 | stack - 0xd8
  unsigned long v36; // q1 | stack - 0xd0
  unsigned long v37; // stack - 0xc8 | x8
  char v38 [16]; // d1 | q0 | stack - 0xb0 | stack - 0xf0 | stack - 0xf8 | x0 | x22
  unsigned long v39; // d0 | q1 | stack - 0xa0 | stack - 0xe8
  void *v40; // q0 | stack - 0x98 | stack - 0xe0 | x10 | x25 | x8
  unsigned long v41; // d1 | stack - 0x90 | stack - 0xd8
  unsigned long v42; // q1 | stack - 0x88 | stack - 0xd0
  unsigned long v43; // stack - 0x80 | stack - 0xc8 | x8
  
  v23 = 2;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtNtB2f_5slice4iter4IterBU_EEE9from_iterBY_(&v6,a2,a3);
  v11 = v25;
  if (0x41 <= v25) {
    v22 = v25 - 0x3f;
    v18 = (unsigned long *)0x8;
    do {
      v20 = (void *)(v22 * 0x28);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
      if (!v10) goto label_1061df9f8;
      v29 = (unsigned int)((unsigned long)v22 >> 0x20);
      v8 = v22;
      v30 = v10;
      v25 = 0x3f;
      v31 = v22;
      memcpy(v10,&v24[0x13b],(unsigned long)v20);
      __RINvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB6_10HistoryDag29common_ancestor_with_timelineINtNtCshxvaOLs88l5_5alloc3vec3VecNtB8_14HistoryVersionEEBa_(v2,a1,v7,&v8);
      if (*(unsigned int *)v2 & 1) goto label_1061dfdf4;
      v21 = v25;
      v20 = v9;
      v27 = v39;
      v28 = v40;
      memcpy(&v26,&v38,0x10);
      if (v25 == v6)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&v6);
      v14 = &v24[v21 * 5];
      *v14 = (unsigned long)v20;
      *(char (*)[16])&v14[1] = *(unsigned __int128 *)v26;
      v14[3] = v27;
      v14[4] = (unsigned long)v28;
      v11 = v21 + 1;
      v25 = v11;
      if ((long)v21 <= 0x3f) goto label_1061dfa04;
      v22 = v21 - 0x3e;
    } while ((long)v21 <= 0x333333333333371);
    v18 = NULL;
    v20 = v10;
label_1061df9f8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v18,v20);
    v11 = v12;
  }
label_1061dfa04:
  if (v11) { // branch-flip
    v18 = v24;
    if (v11 != 1) {
      v21 = v24[1];
      v14 = (unsigned long *)*v24;
      if ((unsigned long)v24[4] <= 1) {
        v21 = v24[4];
        v14 = v24;
      }
      if (v21 && &v14[v21 * 4 + -4]) { // branch-flip
        v21 = v14[v21 * 4 + -4];
        if (v11 != 1) goto label_1061dfa88;
label_1061dfaf8:
        v14 = &v24[v11 * 5];
        do {
          v15 = v25;
          v3 = v24;
          v11 = v18[1];
          v1 = (unsigned long *)*v18;
          if ((unsigned long)v18[4] <= 1) {
            v11 = v18[4];
            v1 = v18;
          }
          if (v11 && &v1[v11 * 4 + -4]) {
            if (v1[v11 * 4 + -4] != v21) goto label_1061dfb08;
label_1061dfb58:
            if (((unsigned char *)a1)[0xdc] & 1) { // branch-flip
              v22 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
              if (v22) {
                *(unsigned __int128 *)v2 = *(char (*)[16])((long)a1 + 0xdd);
                (**(void **)(*(long *)(v22 + 0x38) + 0x3f0))(&v8,*(unsigned long *)(v22 + 0x30),v2,v3,v15,v18);
                if (v8 != -1) goto label_1061dfd98;
                v22 = v32;
                if (v30 != (void *)0xffffffffffffffff) {
                  v5 = 0;
                  do {
                    v13 = v5;
                    if (v32 == v13) break;
                    v5 = v13 + 1;
                  } while (*(unsigned char *)(v31 + v13) & 1);
                  if (v30)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v30,1);
                  if (v22 != v13) goto label_1061dfb08;
                  v17 = (void **)((unsigned long)v2 | 8);
                  goto label_1061dfbf4;
                }
              }
            }
            else {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
label_1061dfd98:
              v39 = v33;
              v40 = v34;
              v41 = v35;
              v42 = v36;
              v43 = v37;
              *(unsigned long *)&v38[8] = v32;
              *(unsigned long *)v38 = v31;
              *(unsigned int *)&v2[4] = v29;
              *(unsigned int *)v2 = v8;
              v9 = v30;
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d248);
            }
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
label_1061dfdf4:
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v6);
            if (v6)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v6 * 0x28,8);
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: timeline-free common ancestor does not access storage",0xbf,0x1099487e8); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if (!v21) goto label_1061dfb58;
label_1061dfb08:
          v18 = &v18[5];
        } while (v18 != v14);
        v11 = v25;
      }
      else {
        v21 = 0;
        if (v11 == 1) goto label_1061dfaf8;
label_1061dfa88:
        v14 = &v24[5];
        v15 = (v11 * 0x28 - 0x28) / 0x28;
        do {
          while( true ) {
            v16 = v14[1];
            v1 = (unsigned long *)*v14;
            if ((unsigned long)v14[4] <= 1) {
              v16 = v14[4];
              v1 = v14;
            }
            if (v16 && &v1[v16 * 4 + -4]) break;
            v21 = 0;
            v14 = &v14[5];
            v15 -= 1;
            if (!v15) goto label_1061dfaf4;
          }
          v16 = v1[v16 * 4 + -4];
          if (v16 <= v21)
            v21 = v16;
          v14 = &v14[5];
          v15 -= 1;
        } while (v15);
label_1061dfaf4:
        if (v11) goto label_1061dfaf8;
        v11 = 0;
      }
      __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag27common_ancestor_since_epoch(v2,a1,v24,v11,v7,0);
      v4 = *(unsigned int *)v2;
      if (v25) {
        v19 = &v24[4];
        v11 = v25;
        do {
          if (2 <= *v19)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[-4],*v19 << 5,8);
          v19 = &v19[5];
          v11 -= 1;
        } while (v11);
      }
      v18 = NULL;
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v6 * 0x28,8);
      if (v4 & 1) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: timeline-free common ancestor does not access storage",0xbf,0x1099487e8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v18);
      }
      goto label_1061dfd4c;
    }
    v17 = &v9;
label_1061dfbf4:
    v20 = (void *)v18[1];
    v14 = (unsigned long *)*v18;
    if ((void *)v18[4] <= (void *)0x1) {
      v20 = (void *)v18[4];
      v14 = v18;
    }
    v18 = (unsigned long *)((long)v20 << 5);
    if (2 <= v20) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,8);
      if (!v10) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v18);
      }
      memcpy(v10,v14,(unsigned long)v18);
      v9 = v10;
      v17[1] = v20;
      v40 = v20;
      v11 = v25;
    }
    else {
      memcpy(v17,v14,(unsigned long)v18);
      v17[4] = v20;
      v11 = v25;
    }
  }
  else {
    *(unsigned __int128 *)v38 = ZEXT816(0);
    v39 = 0;
    v40 = NULL;
    *(unsigned __int128 *)v2 = ZEXT816(0);
    v11 = v25;
  }
  v25 = v11;
  if (v11) {
    v19 = &v24[4];
    do {
      if (2 <= *v19)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[-4],*v19 << 5,8);
      v19 = &v19[5];
      v11 -= 1;
    } while (v11);
  }
  if (v6)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v6 * 0x28,8);
label_1061dfd4c:
  *a0 = (unsigned long)v9;
  a0[1] = *(unsigned long *)v38;
  a0[2] = *(unsigned long *)&v38[8];
  a0[3] = v39;
  a0[4] = (unsigned long)v40;
  return;
}
