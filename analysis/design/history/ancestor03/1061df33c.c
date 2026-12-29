// Generated c pseudocode; not original source.
// Address: 0x1061df33c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB6_10HistoryDag15common_ancestorINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtNtB1n_7sources4once4OnceNtB8_14HistoryVersionEINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB2B_EEEBa_(unsigned long *a0,void *a1,char (*a2)[16])
{
  unsigned long *v1; // stack - 0x140 | x10 | x13 | x21 | x8 | x9
  char v2 [8]; // q0 | q1 | stack - 0x110 | stack - 0xb4 | stack - 0xb8 | w20 | w8
  unsigned long *v3; // stack - 0x140 | x21 | x22 | x8
  undefined4 v4; // stack - 0x110 | w20
  long v5; // x8
  unsigned long v6; // stack - 0x148 | x8
  char v7 [8]; // stack - 0x168
  int v8; // stack - 0xb8 | w8
  void *v9; // d0 | stack - 0x108 | stack - 0xb0 | x0 | x1 | x19 | x23
  void *v10; // stack - 0x108 | x0 | x22 | x23
  unsigned long v11; // stack - 0x138 | x10 | x19 | x2 | x23 | x8
  unsigned long v12; // x8
  long v13; // x22 | x8
  unsigned long *v14; // stack - 0x140 | x10 | x11 | x21 | x26 | x8 | x9
  unsigned long v15; // stack - 0x138 | x11 | x19 | x2 | x23 | x8
  unsigned long v16; // x12 | x14
  long v17; // stack - 0xa0 | stack - 0xa8 | stack - 0xb8 | x19 | x8
  void **v18; // x20
  unsigned long *v19; // stack - 0x140 | x20 | x21 | x22 | x8
  void *v20; // stack - 0x108 | stack - 0xe8 | x0 | x10 | x19 | x22 | x23 | x24 | x8
  unsigned long v21; // stack - 0x138 | x10 | x12 | x23 | x25
  char v22; // stack - 0x160
  unsigned long *v23; // stack - 0x140 | x21 | x22 | x8
  unsigned long v24; // stack - 0x138 | x19 | x2 | x23 | x8
  char v25 [16]; // q0 | stack - 0x100 | stack - 0x130
  char v26 [16]; // d1 | q1 | stack - 0x120 | stack - 0xf0
  char v27 [16]; // d1 | q0 | stack - 0x100 | stack - 0xa0 | stack - 0xa8 | x0 | x19
  char v28 [16]; // q1 | q2 | stack - 0x98 | stack - 0xf0 | x8
  unsigned long v29; // d1 | stack - 0x88 | stack - 0xe0
  unsigned long v30; // q1 | stack - 0x80 | stack - 0xd8
  unsigned long v31; // d0 | stack - 0x78 | stack - 0xd0 | x8
  unsigned long v32; // q0 | stack - 0xc8
  unsigned int v33; // stack - 0xb4
  void *v34; // stack - 0xb0 | x0 | x1 | x22 | x23
  long v35; // stack - 0xa8 | stack - 0xb8 | x0 | x19
  long v36; // stack - 0xa0 | x19
  char v37 [16]; // q2 | stack - 0x98
  unsigned long v38; // d1 | stack - 0x88
  unsigned long v39; // q1 | stack - 0x80
  unsigned long v40; // stack - 0x78 | x8
  
  v22 = 2;
  *(unsigned __int128 *)v28 = a2[2];
  v29 = *(unsigned long *)a2[3];
  v30 = *(unsigned long *)&a2[3][8];
  v31 = *(unsigned long *)a2[4];
  v32 = *(unsigned long *)&a2[4][8];
  *(unsigned __int128 *)v2 = *a2;
  *(unsigned __int128 *)v27 = a2[1];
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chain5ChainINtNtNtB2d_7sources4once4OnceBU_EINtNtB4_9into_iter8IntoIterBU_EEE9from_iterBY_(&v6,v2);
  v11 = v24;
  if (0x41 <= v24) {
    v17 = v24 - 0x3f;
    v19 = (unsigned long *)0x8;
    do {
      v20 = (void *)(v17 * 0x28);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v20,8);
      if (!v10) goto label_1061df480;
      v33 = (unsigned int)((unsigned long)v17 >> 0x20);
      v8 = v17;
      v34 = v10;
      v24 = 0x3f;
      v35 = v17;
      memcpy(v10,&v23[0x13b],(unsigned long)v20);
      __RINvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB6_10HistoryDag29common_ancestor_with_timelineINtNtCshxvaOLs88l5_5alloc3vec3VecNtB8_14HistoryVersionEEBa_(v2,a1,v7,&v8);
      if (*(unsigned int *)v2 & 1) goto label_1061df888;
      v21 = v24;
      v20 = v9;
      memcpy(&v25,&v27,0x10);
      memcpy(&v26,&v28,0x10);
      if (v24 == v6)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(&v6);
      v14 = &v23[v21 * 5];
      *v14 = (unsigned long)v20;
      *(char (*)[16])&v14[1] = *(unsigned __int128 *)v25;
      v14[3] = *(unsigned long *)v26;
      v14[4] = *(unsigned long *)&v26[8];
      v11 = v21 + 1;
      v24 = v11;
      if ((long)v21 <= 0x3f) goto label_1061df494;
      v17 = v21 - 0x3e;
    } while ((long)v21 <= 0x333333333333371);
    v19 = NULL;
    v20 = v10;
label_1061df480:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v19,v20);
    v11 = v12;
  }
label_1061df494:
  if (v11) { // branch-flip
    v19 = v23;
    if (v11 != 1) {
      v21 = v23[1];
      v14 = (unsigned long *)*v23;
      if (v23[4] <= 1) {
        v21 = v23[4];
        v14 = v23;
      }
      if (v21 && &v14[v21 * 4 + -4]) { // branch-flip
        v21 = v14[v21 * 4 + -4];
        if (v11 == 1) goto label_1061df588;
label_1061df518:
        v14 = &v23[5];
        v15 = (v11 * 0x28 - 0x28) / 0x28;
        do {
          while( true ) {
            v16 = v14[1];
            v1 = (unsigned long *)*v14;
            if (v14[4] <= 1) {
              v16 = v14[4];
              v1 = v14;
            }
            if (v16 && &v1[v16 * 4 + -4]) break;
            v21 = 0;
            v14 = &v14[5];
            v15 -= 1;
            if (!v15) goto label_1061df584;
          }
          v16 = v1[v16 * 4 + -4];
          if (v16 <= v21)
            v21 = v16;
          v14 = &v14[5];
          v15 -= 1;
        } while (v15);
label_1061df584:
        if (v11) goto label_1061df588;
        v11 = 0;
      }
      else {
        v21 = 0;
        if (v11 != 1) goto label_1061df518;
label_1061df588:
        v14 = &v23[v11 * 5];
        do {
          v15 = v24;
          v3 = v23;
          v11 = v19[1];
          v1 = (unsigned long *)*v19;
          if (v19[4] <= 1) {
            v11 = v19[4];
            v1 = v19;
          }
          if (!(v11 && &v1[v11 * 4 + -4])) {
            if (v21) goto label_1061df598;
label_1061df5e8:
            if (((unsigned char *)a1)[0xdc] & 1) { // branch-flip
              v17 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
              if (v17) {
                *(unsigned __int128 *)v2 = *(char (*)[16])((long)a1 + 0xdd);
                (**(void **)(*(long *)(v17 + 0x38) + 0x3f0))(&v8,*(unsigned long *)(v17 + 0x30),v2,v3,v15,v19);
                if (v8 != -1) goto label_1061df828;
                v17 = v36;
                if (v34 != (void *)0xffffffffffffffff) {
                  v5 = 0;
                  do {
                    v13 = v5;
                    if (v36 == v13) break;
                    v5 = v13 + 1;
                  } while (*(unsigned char *)(v35 + v13) & 1);
                  if (v34)
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v34,1);
                  if (v17 != v13) goto label_1061df598;
                  v18 = (void **)((unsigned long)v2 | 8);
                  goto label_1061df684;
                }
              }
            }
            else {
              __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
label_1061df828:
              v29 = v38;
              v30 = v39;
              v31 = v40;
              *(unsigned long *)&v27[8] = v36;
              *(unsigned long *)v27 = v35;
              *(unsigned int *)&v2[4] = v33;
              *(unsigned int *)v2 = v8;
              v9 = v34;
              memcpy(&v28,&v37,0x10);
              __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v2,0x10994d440,0x10994d248);
            }
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bc48);
label_1061df888:
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&v6);
            if (v6)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6 * 0x28,8);
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: timeline-free common ancestor does not access storage",0xbf,0x1099487e8); // return-dupe
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v19); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if (v1[v11 * 4 + -4] == v21) goto label_1061df5e8;
label_1061df598:
          v19 = &v19[5];
        } while (v19 != v14);
        v11 = v24;
      }
      v19 = v23;
      __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag27common_ancestor_since_epoch(v2,a1,v23,v11,v7,0);
      v4 = *(unsigned int *)v2;
      if (v24) {
        v19 = &v23[4];
        v11 = v24;
        do {
          if (2 <= *v19)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[-4],*v19 << 5,8);
          v19 = &v19[5];
          v11 -= 1;
        } while (v11);
      }
      if (v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6 * 0x28,8);
      if (v4 & 1) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: timeline-free common ancestor does not access storage",0xbf,0x1099487e8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v19);
      }
      goto label_1061df7dc;
    }
    v18 = &v9;
label_1061df684:
    v20 = (void *)v19[1];
    v14 = (unsigned long *)*v19;
    if ((void *)v19[4] <= (void *)0x1) {
      v20 = (void *)v19[4];
      v14 = v19;
    }
    v19 = (unsigned long *)((long)v20 << 5);
    if (2 <= v20) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,8);
      if (!v10) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v19);
      }
      memcpy(v10,v14,(unsigned long)v19);
      *(unsigned long *)&v28[8] = (unsigned long)v20;
      v9 = v10;
      v18[1] = v20;
      v11 = v24;
    }
    else {
      memcpy(v18,v14,(unsigned long)v19);
      v18[4] = v20;
      v11 = v24;
    }
  }
  else {
    *(unsigned __int128 *)v27 = ZEXT816(0);
    *(unsigned __int128 *)v28 = ZEXT816(0);
    *(unsigned __int128 *)v2 = ZEXT816(0);
    v11 = v24;
  }
  v24 = v11;
  if (v11) {
    v19 = &v23[4];
    do {
      if (2 <= *v19)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[-4],*v19 << 5,8);
      v19 = &v19[5];
      v11 -= 1;
    } while (v11);
  }
  if (v6)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6 * 0x28,8);
label_1061df7dc:
  *a0 = (unsigned long)v9;
  a0[1] = *(unsigned long *)v27;
  a0[2] = *(unsigned long *)&v27[8];
  a0[3] = *(unsigned long *)v28;
  a0[4] = *(unsigned long *)&v28[8];
  return;
}
