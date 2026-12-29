// Generated c pseudocode; not original source.
// Address: 0x1062929ec; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
int __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag18install_checkpoint(long a0,char (*a1)[16],char (*a2)[16])
{
  char (*v1)[16]; // x10 | x14 | x8
  unsigned long v2; // stack - 0xd8 | x10 | x22 | x9
  char (*v3)[16]; // stack - 0x150 | stack - 0x168 | x2 | x21 | x23 | x9
  char (*v4)[16]; // stack - 0x140 | stack - 0x90 | x10 | x28 | x8
  char v5; // w15
  unsigned long *v6; // x0 | x9
  char (*v7)[16]; // stack - 0x150 | x2 | x21 | x9
  unsigned char v8; // stack - 0xac | w22
  unsigned long v9; // stack - 0xd8 | x10 | x22 | x8 | x9
  void *v10; // stack - 0xf8 | x0 | x27
  unsigned long v11 [2]; // stack - 0xf0
  char v12 [8]; // d0 | q0 | q1 | stack - 0xb0 | w22 | w8
  char v13 [8]; // q0 | q1 | q2 | stack - 0x160 | stack - 0xb0 | x8
  char (*v14)[16]; // d0 | stack - 0x140 | stack - 0x90 | x10 | x28 | x8
  char (*v15)[16]; // d0 | stack - 0x140 | stack - 0x90 | x10 | x28 | x8
  unsigned long *v16; // stack - 0x158 | x1 | x20
  unsigned long v17; // d0 | stack - 0xd0
  unsigned long *v18; // stack - 0xb0 | x0 | x25 | x8
  void *v19; // stack - 0x160 | x0 | x25 | x26 | x27
  unsigned long v20; // x1
  char (*v21)[16]; // x8
  char (*v22)[16]; // x10 | x12 | x8
  long v23; // x0 | x14 | x8
  char (**v24)[16]; // x22
  unsigned long *v25; // x23
  unsigned long v26; // x24
  unsigned long *v27; // stack - 0x158 | stack - 0xb0 | x0 | x25
  int v28; // stack - 0x16c | w27
  char v29 [16]; // d0 | q0 | ram 0x106fe71f0 | ram 0x106fe71f8 | stack - 0x148 | stack - 0x150 | stack - 0xa0
  unsigned long v30; // q0 | stack - 0x138 | stack - 0x88 | x8
  unsigned long v31; // d0 | d1 | stack - 0x130 | stack - 0x80 | stack - 0xb0
  unsigned long v32; // q1 | stack - 0x128 | stack - 0x78
  unsigned long v33; // d1 | stack - 0x120 | stack - 0x70 | stack - 0xa0 | x8
  unsigned long v34; // q1 | stack - 0x118 | stack - 0x98
  char (*v35)[16]; // stack - 0x110 | stack - 0x90 | x8
  unsigned int v36; // stack - 0x108
  unsigned short v37; // stack - 0xe0
  unsigned int v38; // stack - 0xde
  unsigned long v39; // q0 | stack - 0xc8
  unsigned long v40; // d1 | stack - 0xc0
  unsigned long v41; // q1 | stack - 0xb8
  char (*v42)[16]; // q0 | stack - 0xa8
  char v43 [16]; // d1 | q0 | q1 | stack - 0xa0
  unsigned long v44; // q0 | stack - 0x88
  unsigned long v45; // d1 | stack - 0x80
  unsigned long v46; // q1 | stack - 0x78
  unsigned long v47; // stack - 0x70 | x8
  
  if (*(long *)(a0 + 0x90)) { // branch-flip
    v18 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(long *)(a0 + 0x90) + 0x90);
    if (v18) { // branch-flip
      v22 = (char (*)[16])v18[1];
      v6 = (unsigned long *)*v18;
      if ((char (*)[16])v18[4] <= (char (*)[16])0x1) {
        v22 = (char (*)[16])v18[4];
        v6 = v18;
      }
      v21 = *(char (**)[16])a2[2];
      v3 = *(char (**)[16])*a2;
      v4 = *(char (**)[16])&(*a2)[8];
      v1 = v4;
      v7 = v3;
      if (v21 <= (char (*)[16])0x1) {
        v1 = v21;
        v7 = a2;
      }
      if (v22 != v1) {
label_106292af4:
        if (v21 <= (char (*)[16])0x1) {
          v4 = v21;
          v3 = a2;
        }
        goto label_106292b2c;
      }
      if (v22) {
        v23 = 0;
        do {
          if ((*(long *)((long)v6 + v23) != *(long *)&(*v7)[v23]) || (v5 = ((char *)v6)[v23 + 8], v5 != (*v7)[v23 + 8])) goto label_106292af4;
          if (v5) { // branch-flip
            if (*(long *)((long)v6 + v23 + 0x11) != *(long *)&v7[1][v23 + 1] || *(long *)((long)v6 + v23 + 9) != *(long *)&(*v7)[v23 + 9]) goto label_106292af4;
          }
          else if ((*(long *)((long)v6 + v23 + 9) != *(long *)&(*v7)[v23 + 9] || *(long *)((long)v6 + v23 + 0x11) != *(long *)&v7[1][v23 + 1]) || *(int *)((long)v6 + v23 + 0x19) != *(int *)&v7[1][v23 + 9]) goto label_106292af4;
          v23 += 0x20;
          v22 = (char (*)[16])&v22[-1][0xf];
        } while (v22);
      }
      v28 = 0;
      if (v21 <= (char (*)[16])0x1) {
        v4 = v21;
        v3 = a2;
      }
    }
    else {
      v4 = *(char (**)[16])&(*a2)[8];
      v3 = *(char (**)[16])*a2;
      if (*(char (**)[16])a2[2] <= (char (*)[16])0x1) {
        v4 = *(char (**)[16])a2[2];
        v3 = a2;
      }
label_106292b2c:
      v28 = 1;
    }
    v20 = 0;
    if (v4) {
      v20 = 0;
      if (&v3[(long)v4 * 2 + -2])
        v20 = *(unsigned long *)v3[(long)v4 * 2 + -2];
    }
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(a0,v20);
    if (!*(long *)(a0 + 0x90)) goto label_106292ebc;
    v23 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(long *)(a0 + 0x90) + 0x10,a1);
    v26 = (long)v4 << 5;
    if ((!v23) || (*(long *)(v23 + 0x30) == -1)) {
label_106292c80:
      if (v4 <= (char (*)[16])0x1) {
        v24 = &v14;
        memcpy(v12,v3,v26);
        v18 = v27;
label_106292cd4:
        *v24 = v4;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v27 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
        if (v27) {
          if (2 <= v4) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,8);
            if (!v19) goto label_106292f34;
            memcpy(v19,v3,v26);
            v27[4] = (unsigned long)v4;
            *v27 = (unsigned long)v19;
            v23 = 8;
          }
          else {
            memcpy(v27,v3,v26);
            v23 = 0x20;
          }
          *(char (**)[16])((long)v27 + v23) = v4;
          v31 = *(unsigned long *)v12;
          v32 = (unsigned long)v42;
          v33 = *(unsigned long *)v43;
          v34 = *(unsigned long *)&v43[8];
          v35 = v14;
          v16 = (char (*)[16])v27;
          *(unsigned long *)v13 = 1;
          *(unsigned long *)&v29[8] = dat_106fe71f8;
          *(unsigned long *)v29 = dat_106fe71f0;
          v15 = (char (*)[16])0x8;
          v30 = 0;
          v36 = 0;
          *(unsigned __int128 *)v12 = *a1;
          *(unsigned __int128 *)v43 = a1[1];
          __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag28set_timeline_materialization(a0,v12,v13);
label_106292d8c:
          if (!v28) goto label_106292e10;
          if (2 <= v4) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,8);
            if (!v19) goto label_106292f34;
            v24 = &v16;
            memcpy(v19,v3,v26);
            *(unsigned long *)v13 = (char[8])v19;
            v15 = v4;
          }
          else {
            v24 = &v15;
            memcpy(v13,v3,v26);
          }
          *v24 = v4;
          *(unsigned __int128 *)v12 = *a1;
          *(unsigned __int128 *)v43 = a1[1];
          __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag11stage_epoch(a0,v12,v13);
          v16 = a1;
          *(unsigned long *)v13 = (char[8])a0;
          *(unsigned long *)v29 = (unsigned long)a2;
          __RINvNtCs3D23YHuNlAj_7deltadb7storage27try_with_active_transactionuNCNvMsj_NtNtB4_7history3dagNtB1a_10HistoryDag18install_checkpoints0_0EB4_(v13);
label_106292e10:
          v17 = *(unsigned long *)*a1;
          v39 = *(unsigned long *)&(*a1)[8];
          v40 = *(unsigned long *)a1[1];
          v41 = *(unsigned long *)&a1[1][8];
          *(unsigned __int128 *)v12 = *a2;
          *(unsigned __int128 *)v43 = a2[1];
          v14 = *(char (**)[16])a2[2];
          v37 = 0x100;
          v38 = 0;
          v10 = NULL;
          v11[0] = 8;
          v11[1] = 0;
          *(unsigned __int128 *)v13 = *a1;
          *(unsigned __int128 *)v29 = a1[1];
          __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(a0,v13,&v10);
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBR_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBR_(v13,__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(a0) + 0x80,&v17,v12);
          if ((*(unsigned long *)v13) && (2 <= v30))
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v30 << 5,8);
          return v28;
        }
        goto label_106292ed4;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,8);
      if (v18) {
        v24 = (char (**)[16])&v12[8];
        memcpy(v18,v3,v26);
        *(unsigned long *)v12 = (char[8])v18;
        v14 = v4;
        goto label_106292cd4;
      }
      goto label_106292f34;
    }
    v2 = *(unsigned long *)(v23 + 0x68);
    v18 = *(void **)(unsigned long *)(v23 + 0x60);
    if (*(unsigned long *)(v23 + 0x80) <= 1) {
      v2 = *(unsigned long *)(v23 + 0x80);
      v18 = (unsigned long *)(v23 + 0x60);
    }
    v27 = (unsigned long *)(v2 << 5);
    if (2 <= v2) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v27,8);
      if (!v19) {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v27); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v25 = v11;
      memcpy(v19,v18,(unsigned long)v27);
      v10 = v19;
      v9 = v2;
    }
    else {
      v25 = &v9;
      memcpy(&v10,v18,(unsigned long)v27);
    }
    *v25 = v2;
    if (!(*(unsigned char *)(a0 + 0xdc) & 1)) goto label_106292ee0;
    v23 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (v23) {
      *(unsigned __int128 *)v13 = *(char (*)[16])(a0 + 0xdd);
      (**(void **)(*(long *)(v23 + 0x38) + 0x3e0))(v12,*(unsigned long *)(v23 + 0x30),v13,&v10,a2);
      if (*(unsigned int *)v12 == -1) {
        v8 = v12[4];
        if (2 <= v9)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v9 << 5,8);
        if (!(v8 & 1)) goto label_106292c80;
        goto label_106292d8c;
      }
      goto label_106292ef8;
    }
  }
  else {
label_106292ebc:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
    v18 = v27;
label_106292ed4:
    v27 = v18;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
label_106292ee0:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
label_106292ef8:
    v15 = v14;
    v30 = v44;
    v31 = v45;
    v32 = v46;
    v33 = v47;
    memcpy(&v13,&v12,0x10);
    memcpy(&v29,&v43,0x10);
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once state",0x2b,v13,0x10994d440,0x10994d1e8);
label_106292f34:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v26);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994bac8);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v27);
}
