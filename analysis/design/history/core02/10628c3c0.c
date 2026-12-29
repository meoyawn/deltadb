// Generated c pseudocode; not original source.
// Address: 0x10628c3c0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag14reset_timeline(unsigned short *a0,void *a1,char (*a2)[16],char (*a3)[16]) // return-dupe x3
{
  void *v1; // stack - 0xa0 | stack - 0xb8 | x10 | x12 | x20
  char v2; // w11
  unsigned long *v3; // x0 | x8
  char (*v4)[16]; // x11 | x2 | x23
  char v5 [16]; // q0
  char v6 [16]; // q1 | stack - 0xa8 | stack - 0xb0
  char v7 [16]; // q0 | stack - 0xa8 | stack - 0xf0
  void *v8 [3]; // stack - 0x118 | stack - 0xa0 | stack - 0xb8 | stack - 0xe8 | x10 | x12 | x17 | x20 | x22 | x8 | x9
  void *v9; // stack - 0x100 | stack - 0xa0 | stack - 0xb8 | x10 | x12 | x20 | x9
  char (*v10)[16]; // stack - 0xc0 | x0 | x1 | x22 | x27 | x28
  char (*v11 [3])[16]; // stack - 0x108 | stack - 0x110 | stack - 0xc0 | x0 | x27 | x28
  char v12 [16]; // q0 | stack - 0xe0
  unsigned long v13; // stack - 0x88
  long v14; // x0 | x10 | x19 | x21 | x8
  long *v15; // x0 | x24
  char (*v16)[16]; // stack - 0x110 | stack - 0xc0 | x0 | x25 | x27 | x28 | x8
  char (*v17)[16]; // stack - 0x110 | stack - 0xc0 | x0 | x27 | x28
  unsigned long v18; // d1 | x0 | x1
  void **v19; // x19 | x27 | x8
  unsigned long v20; // x8
  void *v21; // stack - 0x118 | stack - 0xa0 | stack - 0xe8 | x10 | x17 | x20 | x22 | x8 | x9
  void *v22; // stack - 0x100 | stack - 0x118 | stack - 0xa0 | stack - 0xb8 | stack - 0xe8 | x10 | x17 | x20 | x22 | x9
  long v23; // x19
  unsigned long *v24; // x20
  long *v25; // x0 | x24
  unsigned short *v26; // x26 | x28 | x8
  unsigned long v27; // q1
  char v28 [16]; // q1 | stack - 0xd0
  unsigned long v29; // stack - 0xb0
  unsigned long v30; // stack - 0xa8
  unsigned long v31; // stack - 0x80
  unsigned long v32; // stack - 0x78
  char v33; // stack - 0x70
  unsigned int v34; // stack - 0x6f
  char v35; // stack - 0x6b
  
  v26 = a0; // branch-flip
  if (__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16contains_version(a1,a3)) {
    if (!((long *)a1)[0x12]) {
label_10628c860:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
label_10628c878:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      goto label_10628c884;
    }
    v14 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x10,a2);
    if ((!v14) || (*(long *)(v14 + 0x30) == -1)) {
      v9 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      v10 = a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v13,0x10943b3c0,&v10);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v10);
      v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(&v13,&v10);
      goto label_10628c818;
    }
    v19 = &v9;
    v22 = *(void **)(v14 + 0x68);
    v3 = *(void **)(unsigned long *)(v14 + 0x60);
    if (*(void **)(v14 + 0x80) <= (void *)0x1) {
      v22 = *(void **)(v14 + 0x80);
      v3 = (unsigned long *)(v14 + 0x60);
    }
    v25 = (long *)((long)v22 << 5);
    if ((void *)0x2 <= v22) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v25,8);
      if (v17) {
        memcpy(v17,v3,(unsigned long)v25);
        v8[0] = v22;
        goto label_10628c498;
      }
label_10628c8d4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v25);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v26); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    memcpy(&v10,v3,(unsigned long)v25);
    v19 = v8;
    v17 = v10;
label_10628c498:
    v21 = v8[0];
    *v19 = v22;
    *(unsigned long *)&v7[8] = (unsigned long)v8[0];
    *(unsigned long *)v7 = v30;
    v11[0] = v17;
    v22 = v9;
    v16 = v17;
    if (v8[0] <= (void *)0x1) {
      v22 = v8[0];
      v16 = (char (*)[16])v11;
    }
    v1 = ((void **)*a3)[1];
    v4 = *(char (**)[16])*a3;
    if (*(void **)a3[2] <= (void *)0x1) {
      v1 = *(void **)a3[2];
      v4 = a3;
    }
    if (v22 != v1) {
label_10628c574:
      v18 = 0;
      if ((v1) && (&v4[(long)v1 * 2 + -2]))
        v18 = *(unsigned long *)v4[(long)v1 * 2 + -2];
      __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(a1,v18);
      v9 = SUB168(*a2,8);
      v10 = SUB168(*a2,0);
      v30 = SUB168(a2[1],8);
      v29 = SUB168(a2[1],0);
      v15 = (long *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22timeline_ancestors_mut(a1,&v10);
      if (v15) { // branch-flip
        v26 = (unsigned short *)((long)v1 << 5);
        if (2 <= v1) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v16 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,8);
          if (!v16) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v26);
          }
          memcpy(v16,v4,(unsigned long)v26);
          v10 = v16;
          v20 = v15[10];
          v9 = v1;
          v16 = v10;
        }
        else {
          memcpy(&v10,v4,(unsigned long)v26);
          v20 = v15[10];
          v16 = v10;
        }
        v8[0] = v1;
        if (2 <= v20) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[6],v20 << 5,8);
          v16 = v10;
        }
        v10 = v16;
        *(unsigned long *)&v5[8] = (unsigned long)v9;
        *(unsigned long *)v5 = (unsigned long)v10;
        *(unsigned long *)&v6[8] = v30;
        *(unsigned long *)v6 = v29;
        *(char (*)[16])&v15[6] = *(unsigned __int128 *)v5;
        *(char (*)[16])&v15[8] = *(unsigned __int128 *)v6;
        v15[10] = (long)v8[0];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
        if (!v16) goto label_10628c878;
        v18 = *(unsigned long *)a3[1];
        v27 = *(unsigned long *)&a3[1][8];
        *v16 = *a3;
        *(unsigned long *)v16[1] = v18;
        *(unsigned long *)&v16[1][8] = v27;
        *(unsigned long *)v16[2] = *(unsigned long *)a3[2];
        v14 = v15[2];
        if (v14) {
          v24 = (unsigned long *)(v15[1] + 0x20);
          do {
            if (2 <= *v24)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24[-4],*v24 << 5,8);
            v24 = &v24[5];
            v14 -= 1;
          } while (v14);
        }
        if (*v15)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[1],*v15 * 0x28,8);
        *v15 = 1;
        v15[1] = (long)v16;
        v15[2] = 1;
        *(unsigned __int128 *)v12 = *a2;
        *(unsigned __int128 *)v28 = a2[1];
        v14 = ((long *)a1)[0x12];
        if (!v14) goto label_10628c860;
        v25 = v15;
        if (__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBS_(v14 + 0x10,v12)) {
          v33 = 1;
          v34 = 0;
          v35 = 1;
          v13 = 0;
          v31 = 8;
          v32 = 0;
          v9 = SUB168(*a2,8);
          v10 = SUB168(*a2,0);
          v30 = SUB168(a2[1],8);
          v29 = SUB168(a2[1],0);
          __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag19mark_timeline_dirty(a1,&v10,&v13);
          v14 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBS_(__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag9cache_mut(a1),v12);
          if ((v14) && (*(long *)(v14 + 0x30) != -1)) {
            v23 = *(long *)(v14 + 0x58);
            *(unsigned long *)(v14 + 0x58) = 0;
            if (v23) {
              v24 = (unsigned long *)(*(long *)(v14 + 0x50) + 0x20);
              do {
                if (2 <= *v24)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24[-4],*v24 << 5,8);
                v24 = &v24[7];
                v23 -= 1;
              } while (v23);
            }
            *(unsigned int *)(v14 + 0x88) = 0;
            *a0 = 0x100;
            if (v21 <= (void *)0x1)
              return;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,(long)v21 << 5,8); // return-dupe
            return;
          }
        }
      }
      else {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("timeline existence was checked abovetimeline entry was retained while rebuilding its ancestors",0x24,0x10994ba80);
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("timeline existence was checked abovetimeline entry was retained while rebuilding its ancestors",0x24,0x10994ba98);
      goto label_10628c8d4;
    }
    if (v22) {
      v14 = 0;
      do {
        if ((*(long *)((long)*v16 + v14) != *(long *)((long)*v4 + v14)) || (v2 = ((char *)*v16)[v14 + 8], v2 != ((char *)*v4)[v14 + 8])) goto label_10628c574;
        if (v2) { // branch-flip
          if (*(long *)((long)v16[1] + v14 + 1) != *(long *)&v4[1][v14 + 1] || *(long *)((long)*v16 + v14 + 9) != *(long *)((long)*v4 + v14 + 9)) goto label_10628c574;
        }
        else if ((*(long *)((long)*v16 + v14 + 9) != *(long *)((long)*v4 + v14 + 9) || *(long *)((long)v16[1] + v14 + 1) != *(long *)&v4[1][v14 + 1]) || *(int *)((long)v16[1] + v14 + 9) != *(int *)&v4[1][v14 + 9]) goto label_10628c574;
        v14 += 0x20;
        v22 = &v22[-1];
      } while (v22);
    }
    *a0 = 0;
    if ((void *)0x2 <= v8[0])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,(long)v8[0] << 5,8);
    v21 = *(void **)a3[2];
    if (v21 <= (void *)0x1)
      return;
  }
  else {
label_10628c884:
    v9 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v10 = a2;
    v18 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943c919,&v10);
    a0 = v26;
label_10628c818:
    *(unsigned long *)&a0[4] = v18;
    *(char *)a0 = 1;
    v21 = *(void **)a3[2];
    if (v21 <= (void *)0x1)
      return;
  }
  v17 = *(char (**)[16])*a3;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,(long)v21 << 5,8);
  return;
}
