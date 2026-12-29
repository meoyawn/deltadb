// Generated c pseudocode; not original source.
// Address: 0x10628f2c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16timeline_lineage(char (*a0)[16],void *a1,char (*a2)[16],unsigned long *a3) // return-dupe
{
  unsigned long v1; // stack - 0x120 | stack - 0x138 | stack - 0xa0 | x10 | x19 | x8 | x9
  char v2 [16]; // q0 | stack - 0x190 | stack - 0x198
  unsigned long v3 [2]; // stack - 0x120 | stack - 0xa0 | x10 | x19 | x8
  char (*v4)[16]; // stack - 0x140 | x0 | x24 | x9
  unsigned long v5; // stack - 0x138 | x10
  long v6; // d0 | ram 0x109948800 | stack - 0x180 | x9
  char v7 [8]; // d0 | q0 | q1 | stack - 0x110 | stack - 0x160 | stack - 0xc0
  char v8 [16]; // d0 | q0 | stack - 0x138 | stack - 0x98 | stack - 0xa0 | stack - 0xe8 | stack - 0xf0 | x10 | x19 | x8 | x9
  char v9 [16]; // q0 | stack - 0x160
  char v10 [16]; // q0 | q1 | stack - 0x110 | w8
  long v11; // stack - 0x198 | x8
  long v12; // stack - 0x190 | x0 | x23 | x8
  char (*v13)[16]; // stack - 0x140 | x0 | x11 | x19 | x22 | x24 | x8 | x9
  void *v14; // stack - 0xc0 | x0 | x24
  unsigned long v15; // x0
  unsigned long *v16; // x20 | x26 | x8
  unsigned long *v17; // x2 | x8 | x9
  long v18; // stack - 0x188 | x0 | x1 | x19 | x22 | x23 | x8
  unsigned long v19; // x22
  char (*v20)[16]; // x0 | x22 | x8
  long v21; // stack - 0x190 | x0 | x8
  long v22; // stack - 0x188 | x19 | x8
  long v23; // q0 | ram 0x109948808 | stack - 0x178 | x9
  unsigned long v24; // d1 | ram 0x109948810 | stack - 0x170
  unsigned long v25; // q1 | ram 0x109948818 | stack - 0x168
  char v26 [16]; // q1 | stack - 0x150
  unsigned long v27; // d1 | stack - 0x130 | stack - 0xb0
  unsigned long v28; // q1 | stack - 0x128 | stack - 0xa8
  char v29 [16]; // q0 | stack - 0x100
  unsigned long v30; // d0 | stack - 0xa0 | stack - 0xf0
  unsigned long v31; // q0 | stack - 0x98 | stack - 0xe8
  unsigned long v32; // d1 | stack - 0x90 | stack - 0xe0
  unsigned long v33; // q1 | stack - 0x88 | stack - 0xd8
  unsigned long v34; // stack - 0xd0 | x8
  void *v35; // q0 | stack - 0xb8
  char v36 [16]; // d0 | d1 | q0 | q1 | stack - 0x100 | stack - 0x150 | stack - 0xb0
  char v37 [16]; // d1 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x88 | stack - 0x90 | stack - 0xd8 | stack - 0xe0
  unsigned long v38; // stack - 0x120 | stack - 0x80 | stack - 0xd0 | x8 | x9
  
  v11 = 0;
  v21 = 8;
  v22 = 0;
  v6 = dat_109948800;
  v23 = dat_109948808;
  v24 = dat_109948810;
  v25 = dat_109948818;
  *(unsigned __int128 *)v9 = *a2;
  *(unsigned __int128 *)v26 = a2[1];
  v1 = a3[1];
  v17 = (unsigned long *)*a3;
  if ((unsigned long)a3[4] <= 1) {
    v1 = a3[4];
    v17 = a3;
  }
  v19 = v1 << 5;
  if (2 <= v1) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,8);
    if (!v13) {
label_10628f86c:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v19);
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v16 = &v5;
    memcpy(v13,v17,v19);
    v4 = v13;
    v3[0] = v1;
  }
  else {
    v16 = v3;
    memcpy(&v4,v17,v19);
  }
  *v16 = v1;
  *(unsigned __int128 *)v7 = *a2;
  *(unsigned __int128 *)v36 = a2[1];
  if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v6,v7) & 1) {
label_10628f7d8:
    v15 = 0x10943ca5b;
label_10628f7f0:
    v35 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v7 = (char[8])v9;
    v15 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(v15,v7);
label_10628f7f8:
    *(unsigned long *)*a0 = 0xfffffffffffffffe;
    *(unsigned long *)&(*a0)[8] = v15;
label_10628f6b0:
    if (2 <= v3[0])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3[0] << 5,8);
    if ((v23) && (v18 = v23 * 0x21 + 0x29, v18))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6 + v23 * -0x20 + -0x20,v18,8);
    if (v22) {
      v16 = (unsigned long *)(v21 + 0x40);
      v18 = v22;
      do {
        if (2 <= *v16)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[-4],*v16 << 5,8);
        v16 = &v16[9];
        v18 -= 1;
      } while (v18);
    }
    if (!v11)
      return;
    v18 = v11 * 0x48;
    v12 = v21;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v18,8); // return-dupe
    return;
  }
label_10628f404:
  v18 = ((long *)a1)[0x12];
  if (!v18) goto label_10628f7c0;
  v12 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v18 + 0x10,v9);
  if ((v12) && (*(long *)(v12 + 0x30) != -1)) {
    if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v18 + 0x30,v9)) {
      if (!((long *)a1)[0x12]) goto label_10628f7c0;
      v18 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x30,v9);
      if ((v18) && (*(char *)(v18 + 8) != '\x02')) {
        v1 = v5;
        v13 = v4;
        if (v3[0] <= 1) {
          v1 = v3[0];
          v13 = (char (*)[16])&v4;
        }
        v12 = v1 << 5;
        do {
          if (!v12) {
            v20 = (char (*)[16])(v18 + 0x20);
            v1 = *(unsigned long *)(v18 + 0x28);
            v13 = *(char (**)[16])*v20;
            if (*(unsigned long *)(v18 + 0x40) <= 1) {
              v1 = *(unsigned long *)(v18 + 0x40);
              v13 = v20;
            }
            v18 = v1 << 5;
            goto label_10628f4dc;
          }
          *(unsigned __int128 *)v7 = *v13;
          *(unsigned __int128 *)v36 = v13[1];
          if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f7a8;
          v13 = &v13[2];
          *(unsigned __int128 *)v10 = *(char (*)[16])((long)a1 + 0xdd);
          v12 -= 0x20;
        } while (__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v10,v7,0x10994bd98) & 1);
      }
      goto label_10628f570;
    }
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    goto label_10628f6b0;
  }
  v35 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v7 = (char[8])v9;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x10943c44e,v7);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
  v15 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v10,v7);
  goto label_10628f7f8;
  while( true ) {
    *(unsigned __int128 *)v7 = *v13;
    *(unsigned __int128 *)v36 = v13[1];
    if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f7a8;
    v13 = &v13[2];
    *(unsigned __int128 *)v10 = *(char (*)[16])((long)a1 + 0xdd);
    v18 -= 0x20;
    if (!(__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionbNCNvMsj_NtNtB4_7history3dagNtB16_10HistoryDag8contains0EB4_(v10,v7,0x10994bd98) & 1)) break;
label_10628f4dc:
    if (!v18) {
      if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628f7a8;
      v18 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
      if (!v18) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
      }
      *(unsigned __int128 *)v7 = *(char (*)[16])((long)a1 + 0xdd);
      (**(void **)(*(long *)(v18 + 0x38) + 0x3e0))(v10,*(unsigned long *)(v18 + 0x30),v7,&v4,v20);
      if (*(unsigned int *)v10 != -1) { // branch-flip
        *(unsigned long *)&v8[8] = v31;
        *(unsigned long *)v8 = v30;
        *(unsigned long *)&v37[8] = v33;
        *(unsigned long *)v37 = v32;
        v38 = v34;
        memcpy(&v7,&v10,0x10);
        memcpy(&v36,&v29,0x10);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v7,0x10994d440,0x10994d1e8);
      }
      else if (v10[4] & 1) break;
      v15 = 0x10943ca8b;
      goto label_10628f7f0;
    }
  }
label_10628f570:
  v18 = v22;
  memcpy(&v7,&v9,0x10);
  memcpy(&v36,&v26,0x10);
  *(unsigned long *)&v8[8] = v5;
  *(unsigned long *)v8 = (unsigned long)v4;
  *(unsigned long *)&v37[8] = v28;
  *(unsigned long *)v37 = v27;
  v38 = v3[0];
  if (v22 == v11)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&v11);
  v17 = (unsigned long *)(v21 + v18 * 0x48);
  *v17 = *(unsigned long *)v7;
  v17[1] = (unsigned long)v35;
  v17[2] = *(unsigned long *)v36;
  v17[3] = *(unsigned long *)&v36[8];
  v17[4] = *(unsigned long *)v8;
  v17[5] = *(unsigned long *)&v8[8];
  *(char (*)[16])&v17[6] = *(unsigned __int128 *)v37;
  v17[8] = v38;
  v22 = v18 + 1;
  if (((long *)a1)[0x12]) {
    v13 = (char (*)[16])__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtBS_7history14TimelineOriginEINtNtB1B_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x30,v9);
    if ((!v13) || ((*v13)[8] == '\x02')) {
      *(unsigned long *)&v2[8] = v21;
      *(unsigned long *)v2 = v11;
      *a0 = *(unsigned __int128 *)v2;
      *(long *)a0[1] = v22;
      if (!v23)
        return;
      v18 = v23 * 0x21 + 0x29;
      if (!v18)
        return;
      v12 = v6 + v23 * -0x20 + -0x20;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v18,8);
      return;
    }
    *(unsigned __int128 *)v9 = *v13;
    *(unsigned __int128 *)v26 = v13[1];
    v1 = *(unsigned long *)&v13[2][8];
    v20 = *(char (**)[16])v13[2];
    if (*(unsigned long *)v13[4] <= 1) {
      v1 = *(unsigned long *)v13[4];
      v20 = &v13[2];
    }
    v19 = v1 << 5;
    if (2 <= v1) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,8);
      if (!v14) goto label_10628f86c;
      memcpy(v14,v20,v19);
      *(unsigned long *)v8 = v1;
      *(unsigned long *)v7 = (char[8])v14;
      v16 = (unsigned long *)&v7[8];
    }
    else {
      memcpy(v7,v20,v19);
      v16 = (unsigned long *)v8;
    }
    *v16 = v1;
    v4 = (char (*)[16])*(unsigned long *)v7;
    v5 = (unsigned long)v35;
    v27 = *(unsigned long *)v36;
    v28 = *(unsigned long *)&v36[8];
    v3[0] = *(unsigned long *)v8;
    memcpy(&v7,&v9,0x10);
    memcpy(&v36,&v26,0x10);
    if (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(&v6,v7) & 1) goto label_10628f7d8;
    goto label_10628f404;
  }
label_10628f7c0:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
  goto label_10628f7d8;
label_10628f7a8:
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  goto label_10628f7c0;
}
