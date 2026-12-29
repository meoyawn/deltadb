// Generated c pseudocode; not original source.
// Address: 0x10628f8dc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag17ancestor_versions(unsigned long *a0,unsigned long *a1,char (*a2)[16],unsigned long *a3) // return-dupe x2
{
  int v1; // w26 | w27
  char v2; // w13
  unsigned long *v3; // x2 | x21 | x9
  unsigned long *v4; // x11
  unsigned long *v5; // stack - 0x158 | w23 | w8 | x8
  char v6 [16]; // q0 | stack - 0x88 | stack - 0xc8 | stack - 0xd0 | x0 | x23 | x8 | x9
  unsigned int v7; // stack - 0x154 | stack - 0x15c | w23 | w8
  unsigned long v8; // d0 | stack - 0x90 | stack - 0xc0 | x8
  char v9 [17]; // stack - 0x71
  unsigned long v10; // stack - 0xf8 | x28 | x8 | x9
  void *v11; // d0 | stack - 0x118 | x0 | x23
  unsigned long v12; // q0 | stack - 0x110
  void *v13; // x0 | x23
  char (*v14)[16]; // x8
  unsigned long v15; // d0 | stack - 0x150 | stack - 0x90 | stack - 0xa8 | stack - 0xc0 | stack - 0xf0 | x12 | x8
  long v16; // x0 | x12 | x27 | x8
  unsigned long v17; // d1 | x22
  unsigned long v18; // stack - 0x88 | stack - 0xc8 | stack - 0xd0 | x23
  unsigned long v19; // stack - 0x80 | x24 | x26
  char (*v20)[16]; // x24
  unsigned long v21; // stack - 0xf8 | x10 | x11 | x26 | x28 | x8 | x9
  unsigned long *v22; // x26
  unsigned int v23; // stack - 0x154 | stack - 0x160 | w23 | w27
  long v24; // x27
  long v25; // x28
  char v26 [16]; // q0
  unsigned long v27; // q0 | q1
  unsigned long v28; // d1 | d2
  unsigned long v29; // q1 | q2
  char v30 [16]; // d0 | q0 | stack - 0x150 | stack - 0x88 | stack - 0x90 | stack - 0xb8 | stack - 0xc0 | stack - 0xe8 | stack - 0xf0 | x10 | x12 | x8 | x9
  unsigned long v31; // stack - 0x140 | stack - 0x80 | stack - 0xb0 | stack - 0xe0 | x9
  unsigned long v32; // stack - 0x138 | stack - 0xa8 | x8
  char v33 [16]; // d0 | q0 | stack - 0x130
  unsigned long v34; // d1 | stack - 0x108
  unsigned long v35; // q1 | stack - 0x100
  unsigned long v36; // d0 | stack - 0x150 | stack - 0x90 | stack - 0xc0 | stack - 0xf0 | x12
  unsigned long v37; // q0 | stack - 0x88 | stack - 0xb8 | stack - 0xe8
  unsigned long v38; // stack - 0x80 | stack - 0xb0 | stack - 0xe0 | x9
  char v39 [16]; // d0 | q0 | q1 | stack - 0x88 | stack - 0x90 | stack - 0xb8 | stack - 0xc0 | x8 | x9
  unsigned long v40; // stack - 0x80 | stack - 0xb0 | x9
  unsigned long v41; // stack - 0xa8 | x8
  unsigned long v42; // q0 | stack - 0x88 | stack - 0xb8 | x23
  unsigned long v43; // stack - 0x80 | stack - 0xb0 | x24 | x26 | x9
  
  *(unsigned __int128 *)v6 = *a2;
  *(unsigned __int128 *)v39 = a2[1];
  __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag16epoch_of_version(&v5,a1,v6);
  if ((int)v5 == 1) {
    *a0 = 2;
    a0[1] = *(unsigned long *)v30;
    return;
  }
  v23 = ((unsigned int *)&v5)[1];
  v18 = (unsigned long)((unsigned int *)&v5)[1];
  v7 = ((unsigned int *)&v5)[1];
  if (((unsigned int *)&v5)[1]) {
    __RNvMsj_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB5_10HistoryDag13epoch_version(v6,a1,a2,v18);
    if (*(unsigned long *)v6 == 2) {
      *a0 = 2;
      a0[1] = *(unsigned long *)&v6[8];
      return;
    }
    v8 = *(unsigned long *)v39;
    v42 = *(unsigned long *)&v39[8];
    v43 = v40;
    if (*(unsigned long *)v6 != 1) { // branch-flip
      v41 = 0;
      v36 = 0;
      v37 = 0;
      v38 = 0;
    }
    else {
      v36 = *(unsigned long *)v39;
      v37 = *(unsigned long *)&v39[8];
      v38 = v40;
    }
    v5 = (unsigned long *)*(unsigned long *)&v6[8];
    *(unsigned long *)&v30[8] = v37;
    *(unsigned long *)v30 = v36;
    v31 = v38;
    v32 = v41;
    v21 = a3[1];
    v3 = (unsigned long *)*a3;
    if ((unsigned long)a3[4] <= 1) {
      v21 = a3[4];
      v3 = a3;
    }
    v15 = v36;
    v4 = (unsigned long *)*(unsigned long *)&v6[8];
    if (v41 <= 1) {
      v15 = v41;
      v4 = &v5;
    }
    if (v21 != v15) { // branch-flip
label_10628fa8c:
      if (2 <= v41)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v6[8],v41 << 5,8);
    }
    else {
      if (v21) {
        v16 = 0;
        do {
          if ((*(long *)((long)v3 + v16) != *(long *)((long)v4 + v16)) || (v2 = ((char *)v3)[v16 + 8], v2 != ((char *)v4)[v16 + 8])) goto label_10628fa8c;
          if (v2) { // branch-flip
            if (*(long *)((long)v3 + v16 + 0x11) != *(long *)((long)v4 + v16 + 0x11) || *(long *)((long)v3 + v16 + 9) != *(long *)((long)v4 + v16 + 9)) goto label_10628fa8c;
          }
          else if ((*(long *)((long)v3 + v16 + 9) != *(long *)((long)v4 + v16 + 9) || *(long *)((long)v3 + v16 + 0x11) != *(long *)((long)v4 + v16 + 0x11)) || *(int *)((long)v3 + v16 + 0x19) != *(int *)((long)v4 + v16 + 0x19)) goto label_10628fa8c;
          v16 += 0x20;
          v21 -= 1;
        } while (v21);
      }
      if (2 <= v41)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v6[8],v41 << 5,8);
      v7 = v23 - 1;
    }
  }
  if (((long *)a1)[0x12]) { // branch-flip
    v21 = ((unsigned long *)a1)[0x15];
    if (v21 <= 0x7ffffffffffffffe) {
      ((long *)a1)[0x15] = v21 + 1;
      v16 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta10TimelineIdNtNtNtBS_7history3dag18DirtyTimelineStateINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_((long)a1 + 0xb0,a2);
      if (!v16) {
        v19 = 0;
        v18 = 8;
        v8 = 0;
        v42 = 8;
        v43 = 0;
        ((unsigned long *)a1)[0x15] = v21;
        goto label_10628fb98;
      }
      *(long *)v6 = *(long *)(v16 + 8);
      *(long *)&v6[8] = *(long *)v6 + *(long *)(v16 + 0x10) * 0x38;
      *(unsigned long *)v39 = (unsigned long)&v7;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2t_6filter6FilterINtNtNtB2x_5slice4iter4IterB11_ENCNCNvMsj_B13_NtB13_10HistoryDag17ancestor_versions00EEE9from_iterB17_(&v8,v6);
      v19 = v43;
      v18 = v42;
      ((long *)a1)[0x15] = ((long *)a1)[0x15] + -1;
      *(unsigned long *)v6 = (long)v9;
      if (v43 <= 1) goto label_10628fb98;
      if (0x15 <= v43) goto label_10628fe04;
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionNCINvMB8_SB1m_20sort_unstable_by_keyINtNtBa_3cmp7ReversemENCNvMsj_B1o_NtB1o_10HistoryDag17ancestor_versionss_0E0EB1s_(v42,v43,1,v6);
      goto label_10628fb50;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("history dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x29,0x10994baf8);
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994bb10);
label_10628fbdc:
  v21 = v24 + 1;
  if (2 <= *(unsigned long *)(v25 + 0x58))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v25 + 0x38),*(unsigned long *)(v25 + 0x58) << 5,8);
  if (v24 + 2U < v19) {
    v20 = (char (*)[16])(v25 + 0x70);
    v16 = (v19 - v24) + -2;
    do {
      v14 = (char (*)[16])(v18 + v21 * 0x38);
      if (*(int *)v20[3] != *(int *)&v14[-1][8]) { // branch-flip
        v26 = *v20;
        v17 = *(unsigned long *)v20[1];
        v27 = *(unsigned long *)&v20[1][8];
        v28 = *(unsigned long *)v20[2];
        v29 = *(unsigned long *)&v20[2][8];
        *(unsigned long *)v14[3] = *(unsigned long *)v20[3];
        *(unsigned long *)v14[1] = v17;
        *(unsigned long *)&v14[1][8] = v27;
        *(unsigned long *)v14[2] = v28;
        *(unsigned long *)&v14[2][8] = v29;
        *v14 = v26;
        v21 += 1;
      }
      else if (2 <= *(unsigned long *)v20[2])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)*v20,*(unsigned long *)v20[2] << 5,8);
      v20 = (char (*)[16])&v20[3][8];
      v16 -= 1;
    } while (v16);
  }
  v19 = v21;
  v18 = v42;
  v43 = v19;
  if (v19) goto label_10628fb9c;
label_10628fc88:
  v23 = v7 != 0xffffffff;
  v1 = v7 + 1;
  while( true ) {
    if (((unsigned char *)a1)[0xdc] & 1) {
      *(unsigned __int128 *)v33 = *(char (*)[16])((long)a1 + 0xdd);
      v15 = a3[4];
      v21 = a3[1];
      if (v15 <= 1)
        v21 = v15;
      if (!v21) {
        v17 = 0;
        goto label_10628fd44;
      }
      a1 = (void *)*a3;
      if (v15 <= 1)
        a1 = a3;
      a3 = (unsigned long *)(v21 << 5);
      if (v21 != 1) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v13 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,8);
        if (!v13) goto label_10628fdf8;
        v22 = &v12;
        memcpy(v13,a1,(unsigned long)a3);
        v11 = v13;
        v18 = v42;
        v19 = v43;
        v10 = v21;
      }
      else {
        v22 = &v10;
        memcpy(&v11,a1,0x20);
      }
      *v22 = v21;
      v17 = 1;
label_10628fd44:
      *(unsigned long *)&v6[8] = v18;
      *(unsigned long *)v6 = v18;
      *(unsigned long *)&v39[8] = v18 + v19 * 0x38;
      *(unsigned long *)v39 = v8;
      __RINvNtNtCshxvaOLs88l5_5alloc3vec16in_place_collect18from_iter_in_placeINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1b_3map3MapINtNtB4_9into_iter8IntoIterNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionENCNvMsj_B2K_NtB2K_10HistoryDag17ancestor_versionss4_0ENCB3D_s5_0ENtB2M_14HistoryVersionEB2O_(&v5,v6);
      a0[1] = (unsigned long)v11;
      a0[2] = v12;
      a0[3] = v34;
      a0[4] = v35;
      v27 = ((unsigned long *)*a2)[1];
      v28 = *(unsigned long *)a2[1];
      v29 = *(unsigned long *)&a2[1][8];
      a0[0xf] = *(unsigned long *)*a2;
      a0[0x10] = v27;
      a0[7] = *(unsigned long *)v30;
      a0[8] = 0;
      *a0 = v17;
      a0[5] = v10;
      a0[6] = (unsigned long)v5;
      a0[9] = *(unsigned long *)&v30[8];
      a0[10] = 0;
      a0[0xc] = 0;
      a0[0xd] = 0;
      a0[0xb] = 8;
      *(unsigned int *)&a0[0xe] = v23;
      ((int *)a0)[0x1d] = v1;
      a0[0x11] = v28;
      a0[0x12] = v29;
      a0[0x13] = *(unsigned long *)v33;
      a0[0x14] = *(unsigned long *)&v33[8];
      *(bool *)&a0[0x15] = v21 != 0;
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("a loaded history dag stores its deltas in the history schema tablesinternal error: entered unreachable code: timeline existence was checked before staging the epochhistory dag latest state was not migratedthe timeline is trackedevery batch dependent has a dependency countevery ordered timeline has a recordtimeline record dependencies contain a cyclefork metadata requires a tracked timelineno entry found for keydelta payload timestamp overflowparent snapshot cut count exceeds u32staged delta count exceeds u32staged actor count exceeds u32staged actor was just insertedstaged delta ids are unique",0x43,0x10994ba08);
label_10628fdf8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,a3);
label_10628fe04:
    __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtNtCs3D23YHuNlAj_7deltadb7history3dag12EpochVersionNCINvMB6_SBT_20sort_unstable_by_keyINtNtB8_3cmp7ReversemENCNvMsj_BV_NtBV_10HistoryDag17ancestor_versionss_0E0EBZ_(v18,v19,v6);
label_10628fb50:
    v24 = 0;
    do {
      v25 = v18 + v24 * 0x38;
      if (*(int *)(v25 + 0x68) == *(int *)(v25 + 0x30)) goto label_10628fbdc;
      v24 += 1;
    } while (v19 - 1 != v24);
label_10628fb98:
    if (!v19) goto label_10628fc88;
label_10628fb9c:
    v16 = v18 + v19 * 0x38;
    if (v16 == 0x38) goto label_10628fc88;
    v1 = *(int *)(v16 + -8);
    v23 = 1;
  }
}
