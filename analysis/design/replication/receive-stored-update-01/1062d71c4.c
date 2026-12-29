// Generated c pseudocode; not original source.
// Address: 0x1062d71c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvMsl_NtCs3D23YHuNlAj_7deltadb7storageINtB6_14StorageRootMutNtNtB8_7history13StoredHistoryE6updateINtNtCs8Mbv00yxnRz_4core6result6ResultTbINtNtCshxvaOLs88l5_5alloc3vec3VecNtNtNtB8_6client9timelines15HistoryTimelineEbENtCs6SvTSpOxgPN_6anyhow5ErrorENCNCNCNvMsY_B2P_NtB2P_6Client31fetch_and_insert_history_deltas0s0_00EB8_(long *a0,unsigned long *a1,unsigned long *a2)
{
  char v1; // w12
  unsigned long *v2; // x11 | x8 | x9
  unsigned long *****v3; // stack - 0x128 | x12
  char v4 [16]; // q0 | stack - 0x100 | stack - 0x90 | stack - 0xf8
  bool v5; // tmp
  char v6 [8]; // q2 | stack - 0x130
  void *v7; // stack - 0x128 | x0 | x12 | x27
  long v8; // stack - 0xd8 | x23
  unsigned long v9; // d1 | stack - 0xc0
  unsigned long v10; // d0 | stack - 0xb0
  unsigned long v11; // d0 | stack - 0x100
  long v12; // stack - 0x130 | tmp_ldxn | x0 | x26 | x8
  char v13; // w0
  void *v14; // stack - 0x128 | x0 | x27
  long v15; // x0 | x11
  char (*v16)[16]; // x8
  unsigned long *v17; // x0 | x8 | x9
  unsigned long v18; // stack - 0x108 | x10 | x12 | x28 | x9
  long *v19; // x19
  long v20; // x21
  long *v21; // x22
  unsigned long v22; // stack - 0x108 | stack - 0x120 | x11 | x13 | x25
  char v23 [16]; // q0 | stack - 0x120 | x13
  unsigned long v24; // stack - 0x108 | x10 | x11 | x28 | x8 | x9
  unsigned long v25; // q0 | stack - 0xf8
  char v26 [16]; // q1 | stack - 0xf0
  long v27; // stack - 0xd0 | x22
  long v28; // stack - 0xc8 | x24
  unsigned long v29; // q1 | stack - 0xb8
  unsigned long v30; // q0 | stack - 0xa8
  unsigned long v31; // stack - 0xa0 | x8
  char v32 [16]; // q1 | stack - 0x80 | stack - 0xf0
  
  v21 = (long *)a1[1];
  v20 = *v21;
  if (*(long *)(v20 + 0x68)) {
label_1062d7514:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994cb98);
label_1062d7520:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10994d680);
    (*(void *)SoftwareBreakpoint(1,0x1062d7530))(); // jump-as-call, return-dupe
    return;
  }
  *(unsigned long *)(v20 + 0x68) = 0xffffffffffffffff;
  v19 = (long *)*a1;
  v12 = *v19;
  *v19 = v12 + 1;
  if (v12 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x1062d7530))();
    return;
  }
  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCs3D23YHuNlAj_7deltadb7storage5state13ArcRootHandleuINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBT_(v20 + 0x70,v19);
  *(long *)(v20 + 0x68) = *(long *)(v20 + 0x68) + 1;
  if (v19[2]) goto label_1062d7520;
  v19[2] = -1;
  v20 = v19[3];
  v16 = (char (*)[16])a2[3];
  v11 = *(unsigned long *)*v16;
  v25 = *(unsigned long *)&(*v16)[8];
  *(unsigned __int128 *)v26 = v16[1];
  *(unsigned __int128 *)v6 = *v16;
  *(unsigned __int128 *)v23 = v16[1];
  if (!*(long *)(v20 + 0x1e8)) {
label_1062d74fc:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
    goto label_1062d7514;
  }
  v12 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(long *)(v20 + 0x1e8) + 0x10,v6);
  if ((v12) && (*(long *)(v12 + 0x30) != -1)) {
    v18 = *(unsigned long *)(v12 + 0x68);
    v17 = *(void **)(unsigned long *)(v12 + 0x60);
    if (*(unsigned long *)(v12 + 0x80) <= 1) {
      v18 = *(unsigned long *)(v12 + 0x80);
      v17 = (unsigned long *)(v12 + 0x60);
    }
    v22 = v18 << 5;
    if (2 <= v18) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v22,8);
      if (!v14)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v22); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      memcpy(v14,v17,v22);
      v7 = v14;
      v12 = 8;
      v24 = v18;
    }
    else {
      memcpy(&v7,v17,v22);
      v12 = 0x20;
    }
    v5 = 0;
    *(unsigned long *)((long)&v7 + v12) = v18;
    v12 = 1;
  }
  else {
    v12 = 0;
    v5 = 1;
  }
  *(unsigned long *)v6 = (char[8])v12;
  v9 = *(unsigned long *)a2[4];
  v29 = ((unsigned long *)a2[4])[1];
  v10 = *a2;
  v30 = a2[1];
  v31 = a2[2];
  *(unsigned long *)&v4[8] = v25;
  *(unsigned long *)v4 = v11;
  memcpy(&v32,&v26,0x10);
  __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client21insert_history_deltas(&v8,v21,&v9,v4,a2[5],a2[6],v20,&v10);
  if (v8 == -1) {
    *a0 = -1;
    a0[1] = v27;
    goto label_1062d73dc;
  }
  *(unsigned long *)&v4[8] = v25;
  *(unsigned long *)v4 = v11;
  memcpy(&v32,&v26,0x10);
  if (!*(long *)(v20 + 0x1e8)) goto label_1062d74fc;
  v15 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(*(long *)(v20 + 0x1e8) + 0x10,v4);
  if (v15) { // branch-flip
    v17 = NULL;
    if (*(long *)(v15 + 0x30) != -1)
      v17 = (unsigned long *)(v15 + 0x60);
    if (!v12) goto label_1062d7480;
label_1062d738c:
    if (v17) {
      v18 = v17[1];
      v2 = (unsigned long *)*v17;
      if ((unsigned long)v17[4] <= 1) {
        v18 = v17[4];
        v2 = v17;
      }
      v22 = *(unsigned long *)v23;
      v3 = v7;
      if (v24 <= 1) {
        v22 = v24;
        v3 = (unsigned long *****)&v7;
      }
      if (v18 == v22) {
        if (v18) { // branch-flip
          v15 = 0;
          do {
            if ((*(long *)((long)v2 + v15) != *(long *)((long)v3 + v15)) || (v1 = ((char *)v2)[v15 + 8], v1 != ((char *)v3)[v15 + 8])) goto label_1062d7484;
            if (v1) { // branch-flip
              if (*(long *)((long)v2 + v15 + 0x11) != *(long *)((long)v3 + v15 + 0x11) || *(long *)((long)v2 + v15 + 9) != *(long *)((long)v3 + v15 + 9)) goto label_1062d7484;
            }
            else if ((*(long *)((long)v2 + v15 + 9) != *(long *)((long)v3 + v15 + 9) || *(long *)((long)v2 + v15 + 0x11) != *(long *)((long)v3 + v15 + 0x11)) || *(int *)((long)v2 + v15 + 0x19) != *(int *)((long)v3 + v15 + 0x19)) goto label_1062d7484;
            v12 = 0;
            v15 += 0x20;
            v18 -= 1;
          } while (v18);
        }
        else {
          v12 = 0;
        }
        goto label_1062d7488;
      }
      v12 = 1; // crossjump-dupe
    }
  }
  else {
    v17 = NULL;
    if (v12) goto label_1062d738c;
label_1062d7480:
    if (v17) {
label_1062d7484:
      v12 = 1;
    }
  }
label_1062d7488:
  v13 = __RNvMsD_NtCs3D23YHuNlAj_7deltadb7historyNtB5_13StoredHistory23local_checkpoint_is_due(v20,&v11,0x200);
  *a0 = v8;
  a0[1] = v27;
  a0[2] = v28;
  *(char *)&a0[3] = v12;
  ((char *)a0)[0x19] = v13;
label_1062d73dc:
  if ((!v5) && (2 <= v24))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v24 << 5,8);
  v19[2] = v19[2] + 1;
  return;
}
