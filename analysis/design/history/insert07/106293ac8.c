// Generated c pseudocode; not original source.
// Address: 0x106293ac8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20missing_parent_error(unsigned long *a0,void *a1,unsigned long *a2,unsigned long *a3,void *a4,unsigned long a5,void *a6,long a7)
{
  unsigned long v1; // stack - 0xd8 | x10 | x23 | x8
  long *v2; // stack - 0x70 | stack - 0x88 | x10 | x23 | x9
  void *v3 [4]; // d2 | d3 | q1 | q2 | stack - 0xf8 | x0 | x25
  long v4; // d1 | stack - 0x100 | x8
  long v5; // d0 | stack - 0xd0 | x8
  unsigned long *v6; // d1 | stack - 0x90 | x0 | x19 | x8 | x9
  unsigned long *v7; // d0 | stack - 0xb8 | x0 | x19
  unsigned long *v8; // stack - 0x90 | x0 | x8 | x9
  void *v9; // x0 | x25
  long v10; // x0
  long v11; // x28 | x8
  unsigned long v12; // q0 | x8
  unsigned long v13; // x9
  unsigned long *v14; // stack - 0x90 | stack - 0xb8 | x0 | x19 | x9
  unsigned long v15; // stack - 0x98 | stack - 0xb0 | x10 | x11 | x25
  void *v16; // x0 | x26
  unsigned long *v17; // stack - 0x120 | x2 | x22 | x28 | x8
  unsigned long v18; // d1
  unsigned long v19; // q1
  unsigned long v20; // q3 | stack - 0xd8 | x10 | x23 | x8
  unsigned long v21; // q0 | stack - 0xc8
  long v22; // stack - 0xc0 | x8
  unsigned long v23; // q0 | stack - 0x98 | stack - 0xb0 | x10 | x11 | x25
  unsigned long v24; // d1 | stack - 0xa8
  unsigned long v25; // q1 | stack - 0xa0
  unsigned long v26; // stack - 0x98 | stack - 0xb0 | x10 | x11 | x25
  long *v27; // q1 | stack - 0x70 | stack - 0x88 | x10 | x23 | x8 | x9
  void *v28; // d2 | stack - 0x80 | x26 | x3
  void *v29; // q2 | stack - 0x118 | stack - 0x78 | x0 | x24
  long *v30; // stack - 0x70 | stack - 0x88 | x10 | x23 | x8 | x9
  
  if (((long *)a1)[0x12]) { // branch-flip
    v8 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtBS_7history14HistoryVersionINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x90);
    if (v8) {
      v1 = v8[1];
      v14 = (unsigned long *)*v8;
      if ((unsigned long)v8[4] <= 1) {
        v1 = v8[4];
        v14 = v8;
      }
      v17 = (unsigned long *)(v1 << 5);
      if (v1 <= 1) {
        memcpy(v3,v14,(unsigned long)v17);
        v11 = 0x20;
label_106293ba0:
        *(unsigned long *)((long)v3 + v11) = v1;
        v4 = 1;
        goto label_106293bb8;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,8);
      if (v9) {
        memcpy(v9,v14,(unsigned long)v17);
        v3[0] = v9;
        v11 = 8;
        v20 = v1;
        goto label_106293ba0;
      }
      goto label_106293e30;
    }
    v4 = 0;
label_106293bb8:
    v15 = a3[5];
    v8 = (unsigned long *)a3[4];
    if ((unsigned long)a3[8] <= 1) {
      v15 = a3[8];
      v8 = &a3[4];
    }
    v27 = &v8[v15 * 4];
    v30 = &v4;
    v6 = v8;
    v28 = a4;
    v29 = a1;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB2n_6copied6CopiedINtNtNtB2r_5slice4iter4IterB11_EENCNvMsj_NtB13_3dagNtB4e_10HistoryDag20missing_parent_error0EE9from_iterB15_(&v5,&v6);
    if (!v22) {
      *a0 = 2;
      if (v5)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v5 << 5,8);
      if (!v4)
        return;
      if (v20 <= 1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3[0],v20 << 5,8);
      return;
    }
    a4 = (void *)(v15 << 5);
    if (v15 <= 1) {
      memcpy(&v7,v8,(unsigned long)a4);
      if (a7) goto label_106293c2c;
label_106293ce0:
      v16 = (void *)0x8;
      v11 = ((long *)a1)[0x12];
      v17 = NULL;
      v26 = v15;
      if (!v11) goto label_106293e0c;
label_106293cec:
      v10 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v11 + 0x10,a2);
      if ((!v10) || (*(long *)(v10 + 0x30) == -1)) {
        v12 = 0;
        goto label_106293d84;
      }
      v2 = *(long **)(v10 + 0x68);
      v8 = *(void **)(unsigned long *)(v10 + 0x60);
      if (*(long **)(v10 + 0x80) <= (long *)0x1) {
        v2 = *(long **)(v10 + 0x80);
        v8 = (unsigned long *)(v10 + 0x60);
      }
      v15 = (long)v2 << 5;
      if (2 <= v2) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v15,8);
        if (!v14) {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v15); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v14,v8,v15);
        v11 = ((long *)a1)[0x12];
        v6 = v14;
        v17 = NULL;
        v27 = v2;
        v30 = v2;
        if (!v11) goto label_106293e0c;
      }
      else {
        memcpy(&v6,v8,v15);
      }
      v12 = 1;
      v30 = v2;
label_106293d84:
      v13 = *(unsigned long *)(v11 + 0xb0);
      a0[0x1a] = (unsigned long)v7;
      a0[0x1b] = v23;
      a0[0x1c] = v24;
      a0[0x1d] = v25;
      a0[5] = (unsigned long)v30;
      *a0 = v12;
      a0[1] = (unsigned long)v6;
      a0[2] = (unsigned long)v27;
      a0[3] = (unsigned long)v28;
      a0[4] = (unsigned long)v29;
      a0[10] = (unsigned long)v3[3];
      a0[0xb] = v20;
      a0[0xc] = v5;
      a0[0xd] = v21;
      a0[6] = v4;
      a0[7] = (unsigned long)v3[0];
      a0[8] = (unsigned long)v3[1];
      a0[9] = (unsigned long)v3[2];
      a0[0xe] = v22;
      a0[0xf] = a7;
      a0[0x10] = (unsigned long)v16;
      a0[0x11] = a7;
      v12 = a3[1];
      v18 = a3[2];
      v19 = a3[3];
      a0[0x12] = *a3;
      a0[0x13] = v12;
      a0[0x14] = v18;
      a0[0x15] = v19;
      v12 = a2[1];
      v18 = a2[2];
      v19 = a2[3];
      a0[0x16] = *a2;
      a0[0x17] = v12;
      a0[0x18] = v18;
      a0[0x19] = v19;
      a0[0x1e] = v26;
      a0[0x1f] = a5;
      a0[0x20] = v13;
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,8);
    if (v14) {
      memcpy(v14,v8,(unsigned long)a4);
      v7 = v14;
      v23 = v15;
      if (!a7) goto label_106293ce0;
label_106293c2c:
      v14 = (unsigned long *)(a7 << 5);
      v26 = v15;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,8);
      v17 = a3;
      if (v16) {
        memcpy(v16,a6,(unsigned long)v14);
        v11 = ((long *)a1)[0x12];
        if (!v11) {
          v17 = NULL;
          goto label_106293e0c;
        }
        goto label_106293cec;
      }
      goto label_106293e24;
    }
  }
  else {
label_106293e0c:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
    a4 = v16;
label_106293e24:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v14);
label_106293e30:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v17);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a4);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v15);
}
