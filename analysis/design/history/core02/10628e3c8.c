// Generated c pseudocode; not original source.
// Address: 0x10628e3c8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16advance_timeline(unsigned short *a0,void *a1,char (*a2)[16],char (*a3)[16]) // return-dupe x3
{
  void *v1; // stack - 0x70 | stack - 0x88 | x10 | x12 | x20
  char v2; // w11
  unsigned long *v3; // x0 | x8
  char v4 [16]; // q0 | q1
  char v5 [16]; // q1 | stack - 0x78 | stack - 0x80
  char v6 [16]; // q0 | stack - 0x78 | stack - 0xb8
  void *v7 [2]; // stack - 0x70 | stack - 0x88 | stack - 0xb0 | x10 | x12 | x20 | x26 | x8 | x9
  void *v8; // stack - 0x70 | stack - 0x88 | stack - 0xc8 | x10 | x12 | x20 | x9
  char (*v9)[16]; // stack - 0x90 | x0 | x1 | x21 | x23 | x25
  char (*v10 [3])[16]; // stack - 0x90 | stack - 0xd0 | x0 | x21
  char v11 [24]; // stack - 0xa8
  long v12; // x0 | x10 | x20
  long *v13; // x0 | x22
  char (*v14)[16]; // stack - 0x90 | x0 | x21
  unsigned long v15; // x0 | x1
  void **v16; // x27 | x28 | x8
  unsigned long v17; // x8
  char (*v18)[16]; // stack - 0x90 | x0 | x21 | x25 | x8
  void *v19; // stack - 0x70 | stack - 0xb0 | x10 | x20 | x26 | x8 | x9
  void *v20; // stack - 0x70 | stack - 0x88 | stack - 0xb0 | stack - 0xc8 | x10 | x20 | x26 | x9
  char (*v21)[16]; // x11 | x19 | x2 | x24
  unsigned long v22; // stack - 0x80
  unsigned long v23; // stack - 0x78
  
  if (!__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16contains_version(a1,a3)) {
    v8 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v9 = a2;
    v15 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943ca29,&v9);
label_10628e714:
    *(unsigned long *)&a0[4] = v15;
    *(char *)a0 = 1;
    v19 = *(void **)a3[2];
    if (v19 <= (void *)0x1)
      return;
label_10628e72c:
    v14 = *(char (**)[16])*a3;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,(long)v19 << 5,8); // return-dupe
    return;
  }
  if (((long *)a1)[0x12]) { // branch-flip
    v12 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag15TrackedTimelineINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(((long *)a1)[0x12] + 0x10,a2);
    if ((!v12) || (*(long *)(v12 + 0x30) == -1)) {
      v8 = __RNvXs1u_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_10TimelineIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
      v9 = a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v11,0x10943b3c0,&v9);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v9);
      v15 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v11,&v9);
      goto label_10628e714;
    }
    v16 = &v8;
    v20 = *(void **)(v12 + 0x68);
    v3 = *(void **)(unsigned long *)(v12 + 0x60);
    if (*(void **)(v12 + 0x80) <= (void *)0x1) {
      v20 = *(void **)(v12 + 0x80);
      v3 = (unsigned long *)(v12 + 0x60);
    }
    v21 = (char (*)[16])((long)v20 << 5);
    if (v20 <= (void *)0x1) {
      memcpy(&v9,v3,(unsigned long)v21);
      v16 = v7;
      v14 = v9;
label_10628e4a4:
      v19 = v7[0];
      *v16 = v20;
      *(unsigned long *)&v6[8] = (unsigned long)v7[0];
      *(unsigned long *)v6 = v23;
      v10[0] = v14;
      v20 = v8;
      v18 = v14;
      if (v7[0] <= (void *)0x1) {
        v20 = v7[0];
        v18 = (char (*)[16])v10;
      }
      v1 = ((void **)*a3)[1];
      v21 = *(char (**)[16])*a3;
      if (*(void **)a3[2] <= (void *)0x1) {
        v1 = *(void **)a3[2];
        v21 = a3;
      }
      if (v20 == v1) {
        if (v20) {
          v12 = 0;
          do {
            if ((*(long *)((long)*v18 + v12) != *(long *)((long)*v21 + v12)) || (v2 = ((char *)*v18)[v12 + 8], v2 != ((char *)*v21)[v12 + 8])) goto label_10628e584;
            if (v2) { // branch-flip
              if (*(long *)((long)v18[1] + v12 + 1) != *(long *)&v21[1][v12 + 1] || *(long *)((long)*v18 + v12 + 9) != *(long *)((long)*v21 + v12 + 9)) goto label_10628e584;
            }
            else if ((*(long *)((long)*v18 + v12 + 9) != *(long *)((long)*v21 + v12 + 9) || *(long *)((long)v18[1] + v12 + 1) != *(long *)&v21[1][v12 + 1]) || *(int *)((long)v18[1] + v12 + 9) != *(int *)&v21[1][v12 + 9]) goto label_10628e584;
            v12 += 0x20;
            v20 = &v20[-1];
          } while (v20);
        }
        *a0 = 0;
        if ((void *)0x2 <= v7[0])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,(long)v7[0] << 5,8);
        v19 = *(void **)a3[2];
        if (v19 <= (void *)0x1)
          return;
        goto label_10628e72c;
      }
label_10628e584:
      v15 = 0;
      if ((v1) && (&v21[(long)v1 * 2 + -2]))
        v15 = *(unsigned long *)v21[(long)v1 * 2 + -2];
      __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag20update_max_timestamp(a1,v15);
      v8 = SUB168(*a2,8);
      v9 = SUB168(*a2,0);
      v23 = SUB168(a2[1],8);
      v22 = SUB168(a2[1],0);
      v13 = (long *)__RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag22timeline_ancestors_mut(a1,&v9);
      if (v13) {
        a2 = (char (*)[16])((long)v1 << 5);
        if (2 <= v1) { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v18 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,8);
          if (!v18) {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memcpy(v18,v21,(unsigned long)a2);
          v9 = v18;
          v17 = v13[10];
          v8 = v1;
          v18 = v9;
        }
        else {
          memcpy(&v9,v21,(unsigned long)a2);
          v17 = v13[10];
          v18 = v9;
        }
        v7[0] = v1;
        if (2 <= v17) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[6],v17 << 5,8);
          v18 = v9;
        }
        v9 = v18;
        *(unsigned long *)&v4[8] = (unsigned long)v8;
        *(unsigned long *)v4 = (unsigned long)v9;
        *(unsigned long *)&v5[8] = v23;
        *(unsigned long *)v5 = v22;
        *(char (*)[16])&v13[6] = *(unsigned __int128 *)v4;
        *(char (*)[16])&v13[8] = *(unsigned __int128 *)v5;
        v13[10] = (long)v7[0];
        v12 = v13[2];
        if (v12 == *v13)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIduEE8grow_oneB1U_(v13);
        v18 = (char (*)[16])(v13[1] + v12 * 0x28);
        *(unsigned __int128 *)v4 = a3[1];
        *v18 = *a3;
        v18[1] = *(unsigned __int128 *)v4;
        *(unsigned long *)v18[2] = *(unsigned long *)a3[2];
        v13[2] = v12 + 1;
        __RNvNtNtCs3D23YHuNlAj_7deltadb7history3dag15prune_ancestors(v13);
        *a0 = 0x100;
        if (v19 <= (void *)0x1)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,(long)v19 << 5,8);
        return;
      }
      goto label_10628e794;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,8);
    if (v14) {
      memcpy(v14,v3,(unsigned long)v21);
      v7[0] = v20;
      goto label_10628e4a4;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994bd20);
label_10628e794:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("timeline existence was checked abovetimeline entry was retained while rebuilding its ancestors",0x24,0x10994bae0);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v21);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a2);
}
