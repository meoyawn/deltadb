// Generated c pseudocode; not original source.
// Address: 0x10628bf48; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag13epoch_version(unsigned long *a0,void *a1,char (*a2)[16],unsigned long a3) // return-dupe x3
{
  long v1; // x9
  long v2; // x27
  unsigned long *v3; // x8 | x9
  void *v4; // d0 | stack - 0xc0 | x0 | x13 | x25
  int v5 [2]; // stack - 0xc8 | w10
  unsigned long v6; // d0 | stack - 0x80
  char v7 [16]; // q0 | stack - 0xf0
  long v8; // x0 | x8
  unsigned int v9; // stack - 0x90 | w20 | w3
  unsigned long v10; // q0 | stack - 0x98 | stack - 0xa0 | x10 | x11 | x28 | x8
  unsigned long v11; // x23
  unsigned long v12; // x0 | x25
  long v13; // x26
  unsigned long v14; // d0 | d1 | stack - 0x120 | stack - 0x150 | stack - 0xb8 | stack - 0xf0
  unsigned long v15; // q0 | q1 | stack - 0x118 | stack - 0x148 | stack - 0xb0 | stack - 0xe8
  unsigned long v16; // d1 | d2 | stack - 0x110 | stack - 0x140 | stack - 0xa8 | stack - 0xe0
  unsigned long v17; // q1 | q2 | stack - 0x108 | stack - 0x138 | stack - 0xa0 | stack - 0xd8
  unsigned long v18; // stack - 0x100 | stack - 0x130 | stack - 0x98 | x10 | x14 | x9
  char v19 [16]; // q1 | stack - 0xe0
  char v20 [16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0xb8 | stack - 0xf0
  unsigned long v21; // d1 | q0 | q1 | stack - 0x118 | stack - 0xb0 | stack - 0xe8
  char v22 [16]; // d1 | d2 | q1 | q2 | stack - 0x110 | stack - 0xa8 | stack - 0xe0
  unsigned long v23; // d0 | q1 | q2 | stack - 0x108 | stack - 0xa0 | stack - 0xd8
  unsigned long v24; // stack - 0x100 | stack - 0x98 | x10 | x14 | x9
  unsigned long v25; // stack - 0x8c | stack - 0x90 | x8
  unsigned int v26; // stack - 0x88 | w9
  unsigned long v27; // q0 | stack - 0x78
  
  v9 = a3;
  if (!v9) {
label_10628bfac:
    *a0 = 0;
    return;
  }
  if (((long *)a1)[0x12]) { // branch-flip
    v8 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x10,a2);
    if (((!v8) || (*(long *)(v8 + 0x30) == -1)) || (*(unsigned int *)(v8 + 0x88) < v9)) goto label_10628bfac;
    v12 = ((unsigned long *)a1)[0x15];
    if (0x7fffffffffffffff <= v12) goto label_10628c1f4;
    ((long *)a1)[0x15] = v12 + 1;
    v8 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag18DirtyTimelineStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_((long)a1 + 0xb0,a2);
    if (v8) {
      v13 = 0;
      v2 = *(long *)(v8 + 8);
      do {
        if (*(long *)(v8 + 0x10) * 0x38 == v13) goto label_10628c06c;
        v1 = v2 + v13;
        v13 += 0x38;
      } while (*(unsigned int *)(v1 + 0x30) != v9);
      v8 = v2 + v13;
      v10 = *(unsigned long *)(v8 + -0x30);
      v3 = *(void **)(unsigned long *)(v8 + -0x38);
      if (*(unsigned long *)(v8 + -0x18) <= 1) {
        v10 = *(unsigned long *)(v8 + -0x18);
        v3 = (unsigned long *)(v8 + -0x38);
      }
      v11 = v10 << 5;
      if (v10 <= 1) {
        memcpy(&v4,v3,v11);
        v8 = 0x20;
label_10628bfb0:
        *(unsigned long *)((long)&v4 + v8) = v10;
        a0[1] = (unsigned long)v4;
        a0[2] = v20;
        v10 = *(unsigned long *)(v2 + v13 + -0x10);
        v25 = CONCAT44(((unsigned int *)&v25)[1],v9);
        a0[3] = v21;
        a0[4] = v22;
        a0[5] = v23;
        a0[6] = v10;
        a0[7] = v25;
        *a0 = 1;
        ((unsigned long *)a1)[0x15] = v12;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,8);
      if (v4) {
        memcpy(v4,v3,v11);
        v22 = CONCAT88(v10,v22);
        v12 = ((long *)a1)[0x15] - 1;
        v8 = 8;
        goto label_10628bfb0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
label_10628c06c:
    ((unsigned long *)a1)[0x15] = v12;
    v8 = *(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (v8) {
      if (!(((unsigned char *)a1)[0xdc] & 1)) goto label_10628c200;
      v6 = *(unsigned long *)((long)a1 + 0xdd);
      v27 = *(unsigned long *)((long)a1 + 0xe5);
      *(unsigned __int128 *)v7 = *a2;
      *(unsigned __int128 *)v19 = a2[1];
      (**(void **)(*(long *)(v8 + 0x38) + 0x60))(v5,*(unsigned long *)(v8 + 0x30),&v6,v7,a3);
      if (v5[0] != -2) {
        if (v5[0] == -1) {
          if (v4 == (void *)0x1) {
            v14 = v20;
            v15 = v21;
            v16 = v22;
            v17 = v23;
            v18 = v24;
          }
          *a0 = (unsigned long)(v4 == (void *)0x1);
          a0[1] = v14;
          a0[2] = v15;
          a0[3] = v16;
          a0[4] = v17;
          a0[5] = v18;
          a0[6] = v25;
          *(unsigned int *)&a0[7] = v26;
          return;
        }
        v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs3D23YHuNlAj_7deltadb7storage5error11SqliteErrorEBR_(v5);
        *a0 = 2;
        a0[1] = v12;
        return;
      }
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
label_10628c1f4:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994ba50);
label_10628c200:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x10994ba68);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v11);
}
