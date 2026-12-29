// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::get_or_allocate_record
// Address: 0x102f2e1e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs22YO9kUvf1T_14worktree_mount22get_or_allocate_record(struct_16 *a0,struct_114 *a1,long *a2,long *a3,long *a4,unsigned long a5,unsigned long a6,char *a7,unsigned long *a8,long *a9) // return-dupe x4
{
  long *v1; // stack - 0x1a0 | stack - 0x1b0 | stack - 0x500 | x21 | x24
  unsigned char v2; // w8
  unsigned long v3; // tmp
  int v4; // tmp
  long *v5; // stack + 0x0 | x24 | x26
  undefined8 v6; // stack - 0x338 | x27
  char v7 [16]; // d0 | q0 | stack - 0x1c0 | stack - 0x340 | stack - 0x4a0 | x1 | x27
  char v8 [16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x488 | stack - 0x498 | stack - 0x4d0 | stack - 0x4f0 | x0 | x1 | x20 | x25 | x26 | x27 | x9
  char v9 [16]; // q0 | stack - 0x1c0 | stack - 0x340 | x0 | x1 | x27 | x8
  long v10; // stack - 0x488 | x0
  long v11; // d0 | stack - 0x1f0 | x0
  long v12 [3]; // stack - 0x4f8 | stack - 0x78 | x25
  char v13 [24]; // stack - 0x4b8
  bool v14; // tmpzr | zr
  long v15; // stack - 0x1c0 | stack - 0x340 | stack - 0x4f0 | tmp_ldxn | x0 | x1 | x25 | x26 | x8
  void *v16; // x0
  undefined8 v17; // x0 | x27
  unsigned long v18; // x1 | x24
  long *v19; // x20 | x23
  long *v20; // x23
  long *v21; // x23
  long v22; // stack - 0x1c0 | x0 | x25
  void *v23; // q0 | stack - 0x1b8 | stack - 0x498 | x27
  long *v24; // stack - 0x1b0 | stack - 0x478 | stack - 0x490 | x28 | x8
  long v25; // d0
  unsigned __int128 v26; // x1:x0
  long v27; // stack - 0x4f8 | x25
  long *v28; // stack - 0x1b0 | stack - 0x330 | stack - 0x478 | stack - 0x490 | x28 | x8
  unsigned long v29; // stack - 0x480
  long *v30; // stack - 0x478 | x8
  unsigned long v31; // d0 | stack - 0x458 | stack - 0x4a0
  unsigned long v32; // q0 | stack - 0x450 | stack - 0x498
  long *v33; // stack - 0x1b0 | stack - 0x448 | stack - 0x478 | stack - 0x490 | x28 | x8
  unsigned long v34; // stack - 0x440
  unsigned long v35; // stack - 0x438
  unsigned long v36; // stack - 0x430
  long v37; // d0 | stack - 0x428
  long v38; // q0 | stack - 0x420
  long v39; // stack - 0x418 | x9
  unsigned long v40; // stack - 0x410
  unsigned long v41; // d0 | stack - 0x3e0
  unsigned long v42; // q0 | stack - 0x3d8
  unsigned long v43; // stack - 0x3d0 | x10
  long v44; // d0 | stack - 0x3c8
  long v45; // q0 | stack - 0x3c0
  long v46; // d1 | stack - 0x3b8
  long v47; // q1 | stack - 0x3b0
  long v48; // d0 | stack - 0x3a8
  long v49; // q0 | stack - 0x3a0
  long v50; // d1 | stack - 0x398
  long v51; // q1 | stack - 0x390
  long v52; // d0 | stack - 0x388
  long v53; // q0 | stack - 0x380
  long v54; // d1 | stack - 0x378
  long v55; // q1 | stack - 0x370
  long v56; // d0 | stack - 0x368
  long v57; // q0 | stack - 0x360
  long v58; // stack - 0x358 | x8
  long v59; // d0 | stack - 0x350
  long v60; // q0 | stack - 0x348
  long *v61; // stack - 0x1b0 | stack - 0x330 | x2 | x8
  long v62; // q0 | stack - 0x1e8 | x1
  char v63 [16]; // q1 | stack - 0x1e0
  char v64 [16]; // q0 | stack - 0x1d0
  long *v65; // d1 | stack - 0x1b0 | stack - 0x478 | stack - 0x490 | stack - 0x500 | x10 | x21 | x28 | x8
  void *v66; // q1 | stack - 0x1a8
  char v67 [16]; // q0 | stack - 0x1a0
  char v68 [16]; // q1 | stack - 0x190
  long *v69; // d0 | stack - 0x180 | stack - 0x4c0 | x10 | x11 | x3 | x9
  void *v70; // q0 | stack - 0x178
  long *v71; // d1 | stack - 0x170 | x2 | x22
  void *v72; // q1 | stack - 0x168
  long v73; // d0 | stack - 0x160
  long v74; // q0 | stack - 0x158
  long v75; // stack - 0x150 | x8
  
  v5 = a9;
  v15 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBQ_();
  if (!v15) {
    if (0xfffffffffffffffe <= *a8) { // branch-flip
      if (*a7 != '\x01') { // branch-flip
        *(unsigned __int128 *)v8 = ZEXT816(1) << 0x40;
        v65 = NULL;
        v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v8,a2[4] + 0x10,a2[5]);
        if (v15) goto label_102f2e948;
        memcpy(&v9,&v8,0x10);
        v61 = v65;
      }
      else {
        *(unsigned __int128 *)v9 = ZEXT816(1) << 0x40;
        v61 = NULL;
      }
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(v8,a5,a6);
      v17 = (unsigned long)*(unsigned long *)&v8[8];
      v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v9,*(unsigned long *)&v8[8],v65);
      if (v15) {
        v10 = v15;
        v15 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&v10,0x10967f9b0,0x10967f850);
label_102f2e948:
        *(unsigned long *)v9 = v15;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("namespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x28,v9,0x10967f9b0,0x10967f938);
label_102f2e970:
        v22 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("mount relative path has a leaf componentbumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x28,0x10967f8d8);
        *(unsigned long *)v8 = v22; // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("bumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x2b,v8,0x10967f9b0,0x10967f8f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (1 <= *(unsigned long *)v8)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,*(unsigned long *)v8,1);
      memcpy(&v7,&v9,0x10);
      v28 = v61;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = *(unsigned long *)v8;
      v17 = (unsigned long)*(unsigned long *)&v8[8];
      v22 = a1->field_0x18;
      if (v22) { // branch-flip
        v1 = v65;
        v27 = 2;
        v23 = (void *)*(unsigned long *)&v7[8];
        v24 = v28;
        do {
          v19 = a1->field_0x0;
          v20 = &v19[1];
          v25 = *v19;
          v18 = CONCAT17(-(0 <= v25),CONCAT16(-('\0' <= (char)((unsigned long)v25 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v25 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v25 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v25 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v25 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v25 >> 8)),-('\0' <= (char)v25)))))))) & 0x8080808080808080;
          while( true ) {
            while (!v18) {
              v21 = &v20[1];
              v25 = *v20;
              v19 = &v19[-0x178];
              v18 = CONCAT17(-(0 <= v25),CONCAT16(-('\0' <= (char)((unsigned long)v25 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v25 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v25 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v25 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v25 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v25 >> 8)),-('\0' <= (char)v25)))))))) & 0x8080808080808080;
              v20 = v21;
            }
            v3 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v4 = (unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3;
            if (((long *)v19[-v4 * 0x2fL + -0x21] == v24) && (v16 = (void *)v19[-v4 * 0x2fL + -0x22], !memcmp(v16,v23,(unsigned long)v24))) break;
            v18 = v18 - 1 & v18;
            v22 -= 1;
            if (!v22) goto label_102f2e6e0;
          }
          v12[0] = v27;
          v26 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v17,v1);
          if (!SUB168(v26,0)) goto label_102f2e970;
          v11 = SUB168(v26,0);
          v62 = SUB168(v26,8);
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&v10,v17,v1);
          __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf3pop(&v10);
          *(unsigned long *)&v8[8] = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
          *(unsigned long *)v8 = (long)&v11;
          v65 = v12;
          v66 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x109351afe,v8);
          v6 = *(unsigned long *)&v9[8];
          v22 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&v10,*(unsigned long *)&v9[8],v61);
          if (v22) {
            *(unsigned long *)v8 = v22;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("bumped mount name is a valid path componentJujutsu metadata component should be a valid relative pathgit common dir has no repository parentnamespace hash is a valid path componentcalled `Result::unwrap()` on an `Err` valuemount relative path has no repository namean existing relative path component remains validinternal error: entered unreachable code: replica preparation stops a stale mount slot",0x2b,v8,0x10967f9b0,0x10967f8f0);
          }
          if (*(unsigned long *)v9)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,*(unsigned long *)v9,1);
          *(unsigned long *)&v8[8] = (void *)v29;
          *(unsigned long *)v8 = v10;
          v65 = v30;
          if (*(unsigned long *)v7)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v7[8],*(unsigned long *)v7,1);
          memcpy(&v7,&v8,0x10);
          v28 = v65;
          v27 += 1;
          v22 = a1->field_0x18;
          v23 = *(unsigned long *)&v8[8];
          v24 = v65;
        } while (v22);
label_102f2e6e0:
        ;
      }
      else {
      }
    }
    else {
      __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(v7,a8[1],a8[2],a5,a6);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = *(unsigned long *)v8;
      v17 = (unsigned long)*(unsigned long *)&v8[8];
    }
    v31 = *(unsigned long *)v7;
    v32 = *(unsigned long *)&v7[8];
    v58 = a3[0xe];
    v37 = *v5;
    v38 = v5[1];
    v39 = v5[2];
    v52 = a3[8];
    v53 = a3[9];
    v54 = a3[10];
    v55 = a3[0xb];
    v56 = a3[0xc];
    v57 = a3[0xd];
    v44 = *a3;
    v45 = a3[1];
    v46 = a3[2];
    v47 = a3[3];
    v48 = a3[4];
    v49 = a3[5];
    v50 = a3[6];
    v51 = a3[7];
    v43 = a8[2];
    v41 = *a8;
    v42 = a8[1];
    v33 = v28;
    v34 = 0;
    v35 = 1;
    v36 = 0;
    v59 = *a4;
    v60 = a4[1];
    v10 = 0;
    v40 = 0xffffffffffffffff;
    v11 = *a2;
    v62 = a2[1];
    *(unsigned __int128 *)v63 = *(char (*)[16])&a2[2];
    *(unsigned __int128 *)v64 = *(char (*)[16])&a2[4];
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,&v10);
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v9,a1,&v11,v8);
    if (*(unsigned long *)v9 != 2)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount19WorktreeMountRecordEBD_(v9);
    memcpy(a0,&v10,0x148);
    if (!v15)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v15,1);
    return;
  }
  v1 = (long *)(v15 + 0xc0);
  v2 = *(unsigned char *)(v15 + 200);
  if (v2 != 2) { // branch-flip
    if (((*(long *)(v15 + 0x108) == a3[9] && *(long *)(v15 + 0x100) == a3[8]) && (*v1 == *a3)) && (v2 == *(unsigned char *)&a3[1])) {
      if (v2 & 1) // branch-flip
        v14 = *(long *)(v15 + 0xc9) == *(long *)((long)a3 + 9) && *(long *)(v15 + 0xd1) == *(long *)((long)a3 + 0x11);
      else {
        v14 = 0;
        if (*(long *)(v15 + 0xc9) == *(long *)((long)a3 + 9) && *(long *)(v15 + 0xd1) == *(long *)((long)a3 + 0x11))
          v14 = *(int *)(v15 + 0xd9) == *(int *)((long)a3 + 0x19);
      }
      if ((v14) && (*(long *)(v15 + 0x140) == a4[1] && *(long *)(v15 + 0x138) == *a4)) {
        v69 = (long *)a3[8];
        v70 = (void *)a3[9];
        v71 = (long *)a3[10];
        v72 = (void *)a3[0xb];
        v73 = a3[0xc];
        v74 = a3[0xd];
        v75 = a3[0xe];
        *(long *)v8 = *a3;
        *(void **)&v8[8] = (void *)a3[1];
        v65 = a3[2];
        v66 = (void *)a3[3];
        *(unsigned __int128 *)v67 = *(char (*)[16])&a3[4];
        *(unsigned __int128 *)v68 = *(char (*)[16])&a3[6];
        if (2 <= *(unsigned long *)(v15 + 0x130))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v15 + 0x110),*(unsigned long *)(v15 + 0x130) << 5,8);
        (**(void **)(*(long *)(v15 + 0xe0) + 0x20))(*(unsigned long *)(v15 + 0xf8),*(unsigned long *)(v15 + 0xe8),*(unsigned long *)(v15 + 0xf0));
        goto label_102f2e3f8;
      }
    }
  }
  else if (*(long *)(v15 + 0x140) == a4[1] && *(long *)(v15 + 0x138) == *a4) {
    v69 = (long *)a3[8];
    v70 = (void *)a3[9];
    v71 = (long *)a3[10];
    v72 = (void *)a3[0xb];
    v73 = a3[0xc];
    v74 = a3[0xd];
    v75 = a3[0xe];
    *(long *)v8 = *a3;
    *(void **)&v8[8] = (void *)a3[1];
    v65 = a3[2];
    v66 = (void *)a3[3];
    *(unsigned __int128 *)v67 = *(char (*)[16])&a3[4];
    *(unsigned __int128 *)v68 = *(char (*)[16])&a3[6];
label_102f2e3f8:
    *(long **)(v15 + 0x100) = v69;
    *(void **)(v15 + 0x108) = v70;
    *(long **)(v15 + 0x110) = v71;
    *(void **)(v15 + 0x118) = v72;
    *(long *)(v15 + 0x120) = v73;
    *(long *)(v15 + 0x128) = v74;
    *(long *)(v15 + 0x130) = v75;
    *v1 = *(unsigned long *)v8;
    *(void **)(v15 + 200) = *(unsigned long *)&v8[8];
    *(long **)(v15 + 0xd0) = v65;
    *(void **)(v15 + 0xd8) = v66;
    *(char (*)[16])(v15 + 0xe0) = *(unsigned __int128 *)v67;
    *(char (*)[16])(v15 + 0xf0) = *(unsigned __int128 *)v68;
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v15);
    v15 = *v5;
    if ((v15 != -1) && (v15))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],v15,1);
    v18 = *a8;
    if ((v18 <= 0xfffffffffffffffd) && (v18))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],v18,1);
    v15 = *(long *)a2[4];
    *(long *)a2[4] = v15 + -1;
    LORelease();
    if (v15 != 1)
      return;
    DataMemoryBarrier(2,1); // return-dupe
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a2[4]);
    return;
  }
  *(long *)v8 = v15 + 0x30;
  v65 = (long)(v15 + 0x138);
  *(void **)&v8[8] = __RNvXs4_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBufNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v66 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)&v67[8] = (unsigned long)__RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBP_8worktree8WorktreeEENtNtB7_3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount;
  *(unsigned long *)v67 = (unsigned long)v1;
  *(unsigned long *)&v68[8] = (unsigned long)__RNvXs3P_NtCs3D23YHuNlAj_7deltadb7historyNtB6_10WorktreeIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v68 = (unsigned long)a2;
  v70 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v72 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount;
  v69 = a4;
  v71 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v13,0x1093a2ea6,v8);
  v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs22YO9kUvf1T_14worktree_mount(v13);
  a0->field_0x0 = 2;
  a0->field_0x8 = v17;
  if (1 <= *v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],*v5,1);
  if (1 <= (long)*a8)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],*a8,1);
  if (2 <= (unsigned long)a3[0xe])
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[10],a3[0xe] << 5,8);
  (**(void **)(a3[4] + 0x20))(a3[7],a3[5],a3[6]);
  v15 = *(long *)a2[4];
  *(long *)a2[4] = v15 + -1;
  LORelease();
  if (v15 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&a2[4]);
  return;
}
