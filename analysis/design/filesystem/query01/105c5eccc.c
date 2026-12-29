// Generated c pseudocode; not original source.
// Address: 0x105c5eccc; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE22materialize_path_ownerB7_(char (*a0)[16],void *a1,char (*a2)[16],char (*a3)[16],unsigned long *a4,unsigned long a5) // return-dupe x3, ite-dedupe
{
  long *v1; // x0
  bool v2; // w19
  int v3; // w28
  unsigned long *v4; // x0 | x9
  char v5 [16]; // q0 | q1 | stack - 0x210 | stack - 0x348 | stack - 0x350 | stack - 0xd0 | x1:x0
  unsigned long v6; // x9
  char v7 [16]; // d1 | q0 | stack - 0x2a0 | stack - 0xd1 | stack - 0xd8 | stack - 0xdf | stack - 0xe0
  char v8 [16]; // q0 | q1 | stack - 0x220 | stack - 0x290 | stack - 0xc1 | stack - 0xc8 | stack - 0xd1 | stack - 0xe0 | x1:x0
  char v9; // stack - 0x1f8
  undefined6 v10; // stack - 0x1f7
  char v11; // stack - 0x1f1
  char (*v12)[16]; // d0 | stack - 0x220 | stack - 0x338 | x8
  char (*v13)[16]; // d0 | stack - 0x220 | stack - 0x338 | stack - 0x368 | x1 | x11 | x2 | x21 | x24 | x8 | x9
  char v14 [16]; // q0 | ram 0x1099311b0 | stack - 0x320 | x10 | x8 | x9
  char v15 [32]; // stack - 0x300
  char v16 [8]; // q0 | stack - 0x110 | stack - 0x1a0
  char v17 [16]; // q0 | stack - 0x110 | stack - 0x1a0 | stack - 0xa8 | stack - 0xb0 | x8
  long *v18; // stack - 0x108 | x0 | x28
  char (*v19)[16]; // stack - 0x138 | x27
  char v20 [16]; // q0 | stack - 0x160
  unsigned char v21; // stack - 0xe0 | w8
  char v22; // stack - 0x200 | stack - 0x280
  long v23; // stack - 0x350 | x8
  char v24 [16]; // q0 | stack - 0x110 | stack - 0x1a0 | stack - 0xe0
  unsigned long v25; // stack - 0x178 | x8
  long *v26; // q0 | stack - 0x218 | stack - 0x330 | x8
  unsigned int v27; // w0
  unsigned long *v28; // x0 | x28 | x9
  long *v29; // stack - 0x108 | x0 | x28 | x8 | x9
  unsigned long v30; // stack - 0x130 | stack - 0x210 | stack - 0x3a0 | x0 | x10 | x11 | x26 | x9
  long v31; // stack - 0xa8 | stack - 0xb0 | x0 | x25 | x8
  long v32; // x0
  long **v33; // x0 | x24
  undefined8 v34; // stack - 0x200 | stack - 0x308 | x0 | x1 | x19 | x8
  long *v35; // stack - 0x358 | x10 | x8
  unsigned long v36; // stack - 0x1d0 | stack - 0x218 | stack - 0x278 | x1 | x10 | x11 | x12 | x26 | x8 | x9
  bool v37; // w19
  int *v38; // x19 | x20
  unsigned long *v39; // x0 | x20 | x28 | x9
  unsigned long v40; // stack - 0x1c8 | stack - 0x1f8 | stack - 0x208 | stack - 0x318 | stack - 0x370 | stack - 0x378 | tmp_ldxn | x0 | x1 | x10 | x20 | x22 | x27 | x8 | x9
  unsigned char v41; // stack - 0x218 | stack - 0x378 | w22 | w8 | w9
  long *v42; // stack - 0x388 | x0 | x22
  long v43; // x22
  unsigned long v44; // x1 | x20 | x24
  char (*v45)[16]; // stack - 0x270 | stack - 0x368 | x1 | x11 | x24
  char (*v46)[16]; // stack - 0x270 | stack - 0x380 | x0 | x10 | x11 | x25 | x27 | x8
  unsigned long v47; // x24 | x27
  char (*v48)[16]; // stack - 0x138 | stack - 0x1d8 | x0 | x19 | x20 | x25 | x27
  char *v49; // x10 | x27 | x8
  long v50; // d0 | stack - 0x398 | tmp_ldxn | x0 | x10 | x8
  unsigned long v51; // stack - 0x348
  unsigned long v52; // stack - 0x340 | x8
  unsigned long v53; // stack - 0x210 | stack - 0x328 | x2 | x8
  char v54 [16]; // q1 | ram 0x1099311c0 | stack - 0x310 | x8
  unsigned long v55; // d0 | d1 | stack - 0x217 | stack - 0x220 | stack - 0x2e0
  unsigned long v56; // q0 | q1 | stack - 0x20f | stack - 0x2d8
  unsigned long v57; // d1 | d2 | stack - 0x207 | stack - 0x2d0
  unsigned long v58; // q1 | q2 | stack - 0x1ff | stack - 0x2c8
  unsigned long v59; // d0 | d3 | stack - 0x1f7 | stack - 0x2c0
  undefined7 v60; // stack - 0x2b8
  char v61; // stack - 0x1f1 | stack - 0x2b1
  undefined7 v62; // stack - 0x2b0
  unsigned long v63; // q0 | stack - 0x2a9
  char v64; // stack - 0x290 | w8
  undefined7 v65; // stack - 0x28f
  char v66; // stack - 0x208 | stack - 0x288
  undefined7 v67; // stack - 0x287
  char v68; // stack - 0x280
  undefined7 v69; // stack - 0x27f
  unsigned long v70; // stack - 0x278 | x11 | x8
  char (*v71)[16]; // d1 | stack - 0x1f0 | stack - 0x270 | x11
  unsigned long v72; // q1 | stack - 0x1e8 | stack - 0x268
  unsigned long v73; // d0 | stack - 0x260
  char (*v74)[16]; // q0 | stack - 0x258
  unsigned long v75; // d1 | stack - 0x250
  long v76; // q1 | stack - 0x248
  unsigned long v77; // d0 | stack - 0x240
  unsigned long v78; // q0 | stack - 0x238
  unsigned long v79; // stack - 0x230 | x8
  unsigned char v80; // stack - 0x218 | w22
  undefined6 v81; // stack - 0x217
  char v82; // stack - 0x211
  char v83; // stack - 0x210 | stack - 0x290
  undefined6 v84; // stack - 0x20f
  char v85; // stack - 0x209
  char v86; // stack - 0x208 | stack - 0x288
  undefined6 v87; // stack - 0x207
  char v88; // stack - 0x201
  undefined6 v89; // stack - 0x1ff
  char v90; // stack - 0x1f9
  char v91; // stack - 0x1f8
  undefined6 v92; // stack - 0x1f7
  char v93; // stack - 0x1f1
  char v94; // stack - 0x1f0
  undefined6 v95; // stack - 0x1ef
  char v96; // stack - 0x1e9
  char v97; // stack - 0x1e8 | stack - 0x1f1 | stack - 0x2b1
  undefined6 v98; // stack - 0x1e7
  char v99; // stack - 0x1e1
  unsigned long v100; // d0 | q0 | stack - 0x1e0 | stack - 0x260 | stack - 0x2a9
  char (*v101)[16]; // q0 | stack - 0x138 | stack - 0x1d8 | stack - 0x258 | x0 | x25 | x27
  unsigned long v102; // d1 | stack - 0x1d0 | stack - 0x250 | x1 | x26
  long v103; // q1 | stack - 0x1c8 | stack - 0x248 | stack - 0x378 | x20 | x8
  unsigned long v104; // d0 | stack - 0x1c0 | stack - 0x240
  unsigned long v105; // q0 | stack - 0x1b8 | stack - 0x238
  unsigned long v106; // stack - 0x1b0 | stack - 0x230 | x8
  char v107 [16]; // q1 | stack - 0x100 | stack - 0x190 | stack - 0xd0
  unsigned long v108; // stack - 0x180 | stack - 0xf0 | x8
  unsigned long v109; // stack - 0x170 | x10
  unsigned long v110; // stack - 0x168 | x9
  char v111 [16]; // q1 | stack - 0x150
  unsigned long v112; // stack - 0x140 | x8
  long v113; // stack - 0x130 | x26
  char v114 [16]; // q1 | stack - 0x100 | stack - 0x190 | x1
  unsigned long v115; // stack - 0x180 | stack - 0xf0 | x8
  undefined7 v116; // stack - 0xdf
  undefined7 v117; // stack - 0xd8
  char v118; // stack - 0x211 | stack - 0xd1
  undefined7 v119; // stack - 0xd0
  char v120; // stack - 0x209 | stack - 0xc9
  undefined7 v121; // stack - 0xc8
  char v122; // stack - 0xc1
  unsigned long v123; // stack - 0x180 | stack - 0x280 | stack - 0xc0 | x8
  char v124 [16]; // q1 | stack - 0x100 | stack - 0x190 | stack - 0x98 | stack - 0xa0 | w8 | x10 | x9
  unsigned long v125; // stack - 0x180 | stack - 0x90 | stack - 0xf0 | x8
  long v126; // stack - 0x88 | x8
  long v127; // stack - 0x80 | x8
  
  v23 = 0;
  v51 = 8;
  v52 = 0;
  *(unsigned __int128 *)v8 = *a3;
  *(unsigned __int128 *)v5 = a3[1];
  v82 = SUB161(*(unsigned __int128 *)v8,0xf);
  v81 = SUB166(*(unsigned __int128 *)v8,9);
  v80 = SUB161(*(unsigned __int128 *)v8,8);
  v13 = SUB168(*(unsigned __int128 *)v8,0);
  v88 = SUB161(*(unsigned __int128 *)v5,0xf);
  v87 = SUB166(*(unsigned __int128 *)v5,9);
  v86 = SUB161(*(unsigned __int128 *)v5,8);
  v85 = SUB161(*(unsigned __int128 *)v5,7);
  v84 = SUB166(*(unsigned __int128 *)v5,1);
  v83 = SUB161(*(unsigned __int128 *)v5,0);
  v34 = *(unsigned long *)a3[2];
  v90 = (char)((unsigned long)v34 >> 0x38);
  v89 = (undefined6)((unsigned long)v34 >> 8);
  v22 = (char)v34;
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&v12,a1,&v13);
  memcpy(&v14,&dat_1099311b0,0x10);
  memcpy(&v54,&dat_1099311c0,0x10);
  if (a5 & 1) { // branch-flip
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE19collect_descendantsB7_(a1,a3,v14);
    v34 = *(unsigned long *)&v54[8];
    v13 = (char (*)[16])*(unsigned long *)v14;
    v40 = *(unsigned long *)&v14[8];
  }
  else {
    v34 = 0;
    v40 = 0;
    v13 = &dat_106fed2e0;
  }
  v30 = (long)*v13 + 8;
  v50 = *(long *)*v13;
  v36 = CONCAT17(-(0 <= v50),CONCAT16(-('\0' <= (char)((unsigned long)v50 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v50 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v50 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v50 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v50 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v50 >> 8)),-('\0' <= (char)v50)))))))) & 0x8080808080808080;
  v82 = (char)(v36 >> 0x38);
  v81 = (undefined6)(v36 >> 8);
  v80 = v36;
  v40 = (long)*v13 + v40 + 1;
  v85 = (char)(v30 >> 0x38);
  v84 = (undefined6)(v30 >> 8);
  v83 = v30;
  v88 = (char)(v40 >> 0x38);
  v87 = (undefined6)(v40 >> 8);
  v86 = (char)v40;
  v90 = (char)((unsigned long)v34 >> 0x38);
  v89 = (undefined6)((unsigned long)v34 >> 8);
  v22 = (char)v34;
  v93 = (char)((unsigned long)a1 >> 0x38);
  v11 = v93;
  v92 = (undefined6)((unsigned long)a1 >> 8);
  v10 = v92;
  v91 = SUB81(a1,0);
  v9 = v91;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v15,&v13);
  *(unsigned __int128 *)v7 = *a3;
  *(unsigned __int128 *)v8 = a3[1];
  v67 = SUB167(*(unsigned __int128 *)v8,9);
  v66 = SUB161(*(unsigned __int128 *)v8,8);
  v65 = SUB167(*(unsigned __int128 *)v8,1);
  v64 = SUB161(*(unsigned __int128 *)v8,0);
  v35 = &((long *)a1)[5];
  v69 = (undefined7)((unsigned long)*(unsigned long *)a3[2] >> 8);
  v68 = (char)*(unsigned long *)a3[2];
  v40 = *v35 + 0x10;
  v93 = (char)(v40 >> 0x38);
  v92 = (undefined6)(v40 >> 8);
  v91 = (char)v40;
  v96 = 0;
  v95 = 0;
  v94 = 0;
  v80 = 2;
  v28 = (unsigned long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v13,v7);
  if (!v28) {
    v82 = 0;
    v81 = 0x1062bf5;
    v80 = 0xb8;
    v13 = a3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10943c3de,&v13);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v13);
    v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v7,&v13);
    goto label_105c5f95c;
  }
  v36 = v28[1];
  v4 = (unsigned long *)*v28;
  if ((unsigned long)v28[0xc] <= 1) {
    v36 = v28[0xc];
    v4 = v28;
  }
  if (!v36) {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330);
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v47,v36,0x109931318); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (v36 != 1) { // branch-flip
    v47 = 0;
    v40 = (v36 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
    v44 = 1;
    v39 = v4;
    v28 = v4;
    do {
      v28 = &v28[0xc];
      if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v39,v28) <= '\0') {
        v47 = v44;
        v39 = v28;
      }
      v44 += 1;
      v40 -= 1;
    } while (v40);
  }
  else {
    v47 = 0;
  }
  if (v36 <= v47) {
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v47,v36,0x109931318);
  }
  if (*(char *)&v4[v47 * 0xc + 1] != '\x02') // branch-flip
    v40 = v4[v47 * 0xc + 0xb] + 1;
  else {
    v40 = 1;
  }
  v30 = *(long *)a2[1];
  v48 = (char (*)[16])(((long *)*a2)[1] + 0x10);
  v19 = v48; // branch-flip
  v113 = v30;
  if (v30) {
    *(unsigned __int128 *)v8 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(v48,v30);
    if (SUB168(*(unsigned __int128 *)v8,0)) { // branch-flip
      *(unsigned __int128 *)v8 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(SUB168(*(unsigned __int128 *)v8,0),SUB168(*(unsigned __int128 *)v8,8));
      v29 = SUB168(*(unsigned __int128 *)v8,0);
      *(unsigned long *)v114 = SUB168(*(unsigned __int128 *)v8,8);
      v18 = v29;
      *(unsigned long *)v16 = 1;
      v50 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,v16);
      if (v50) {
        v36 = *(unsigned long *)(v50 + 0x28);
        v42 = (long *)*(long *)(v50 + 0x20);
        if (*(unsigned long *)(v50 + 0x18) <= 1) {
          v36 = *(unsigned long *)(v50 + 0x18);
          v42 = (long *)(v50 + 0x20);
        }
        v50 = v36 * 0x58;
        v45 = (char (*)[16])&v42[-0xb];
        do {
          v46 = v45;
          if (!v50) goto label_105c5f2c4;
          v45 = (char (*)[16])&v46[5][8];
          v50 -= 0x58;
        } while (v46[10][8] != '\x01');
        if (v46[6][8] != '\x02') {
          v70 = SUB168(*(char (*)[16])&v46[7][8],8);
          v69 = SUB167(*(char (*)[16])&v46[7][8],1);
          v66 = (char)((unsigned long)*(unsigned long *)&v46[6][9] >> 0x38);
          v65 = (undefined7)*(unsigned long *)&v46[6][9];
          v68 = (char)((unsigned long)*(unsigned long *)&v46[7][1] >> 0x38);
          v67 = (undefined7)*(unsigned long *)&v46[7][1];
          *(unsigned __int128 *)v7 = *v45;
          v64 = v46[6][8];
          v71 = v45;
          __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v17,&v46[0xb],&v42[v36 * 0xb],v7);
          if (v124[0] != '\x02') {
            v41 = *(unsigned char *)(v127 + 0x10);
            v42 = (long *)(unsigned long)v41;
            if (v41 != 2) {
              v45 = *(char (**)[16])(v127 + 8);
              v116 = (undefined7)((unsigned long)*(unsigned long *)(v127 + 0x11) >> 8);
              v21 = (unsigned char)*(unsigned long *)(v127 + 0x11);
              v117 = (undefined7)*(unsigned long *)(v127 + 0x19);
              *(unsigned __int128 *)v8 = *(char (*)[16])(v127 + 0x20);
              v121 = SUB167(*(unsigned __int128 *)v8,9);
              v120 = SUB161(*(unsigned __int128 *)v8,8);
              v119 = SUB167(*(unsigned __int128 *)v8,1);
              v118 = SUB161(*(unsigned __int128 *)v8,0);
              v50 = *v29;
              *v29 = v50 + -1;
              LORelease();
              if (v50 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v18);
              }
              *(unsigned __int128 *)v8 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v48,v30);
              v36 = SUB168(*(unsigned __int128 *)v8,8);
              if (!SUB168(*(unsigned __int128 *)v8,0)) {
                __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
                v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("non-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x23,v7);
                goto label_105c5f95c;
              }
              *(unsigned __int128 *)v5 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v36);
              v44 = SUB168(*(unsigned __int128 *)v5,8);
              v46 = SUB168(*(unsigned __int128 *)v5,0);
              v48 = v46;
              if (v44) {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v48 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v44,v46);
              }
              if (v48) {
                *(unsigned long *)*v48 = 1;
                *(unsigned long *)&(*v48)[8] = 1;
                memcpy(&v48[1],SUB168(*(unsigned __int128 *)v8,0),v36);
                v55 = CONCAT71(v116,v21);
                v63 = a4[3];
                v93 = (char)a4[2];
                v88 = (char)*a4;
                v90 = (char)a4[1];
                v56 = CONCAT17(v118,v117);
                v57 = CONCAT17(v120,v119);
                v58 = CONCAT17(v88,v121);
                v59 = CONCAT17(v90,(undefined7)((unsigned long)*a4 >> 8));
                v60 = (undefined7)((unsigned long)a4[1] >> 8);
                v62 = (undefined7)((unsigned long)a4[2] >> 8);
                v61 = v93;
                v13 = v45;
                goto label_105c5f068;
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v46,v44);
              goto label_105c5f2ac;
            }
          }
        }
      }
label_105c5f2c4:
      *(unsigned long *)&v7[8] = (unsigned long)__RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
      *(unsigned long *)v7 = (unsigned long)&v19;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x10943c39e,v7);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
      v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v17,v7);
      v40 = *v29;
      *v29 = v40 + -1;
      LORelease();
      if (v40 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v18);
      }
    }
    else {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v7);
      v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("non-root entry path has no parentnon-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x21,v7);
    }
  }
  else {
    v40 = 0;
    v41 = 2;
    v36 = 0;
    v13 = a2;
label_105c5f068:
    v83 = (unsigned long)v55 >> 0x38;
    v82 = (char)((unsigned long)v55 >> 0x30);
    v81 = (undefined6)v55;
    v86 = (char)((unsigned long)v56 >> 0x38);
    v85 = (char)((unsigned long)v56 >> 0x30);
    v84 = (undefined6)v56;
    v22 = (char)((unsigned long)v57 >> 0x38);
    v88 = (char)((unsigned long)v57 >> 0x30);
    v87 = (undefined6)v57;
    v91 = (char)((unsigned long)v58 >> 0x38);
    v90 = (char)((unsigned long)v58 >> 0x30);
    v89 = (undefined6)v58;
    v94 = (char)((unsigned long)v59 >> 0x38);
    v93 = (char)((unsigned long)v59 >> 0x30);
    v92 = (undefined6)v59;
    v96 = (char)((undefined7)v60 >> 0x30);
    v95 = (undefined6)v60;
    v99 = (char)((undefined7)v62 >> 0x30);
    v98 = (undefined6)v62;
    v97 = v61;
    v100 = v63;
    *(unsigned __int128 *)v20 = *a3;
    *(unsigned __int128 *)v111 = a3[1];
    v112 = *(unsigned long *)a3[2];
    v80 = v41;
    v101 = v48;
    v102 = v36;
    v103 = v40;
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(&v19,a1,a3);
    v42 = &((long *)a1)[0xf];
    v70 = *v42 + 0x10;
    v71 = NULL;
    v7[8] = 2;
    v40 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v7,v20);
    if (__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E22materialize_path_owners_0EB12_(v35,v20,&v13)) {
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v16,a1,a3);
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a1,a3,&v19,v16);
      *(unsigned __int128 *)v17 = *a3;
      *(unsigned __int128 *)v124 = a3[1];
      v125 = *(unsigned long *)a3[2];
      v70 = ((long *)a1)[5] + 0x10;
      v71 = NULL;
      v7[8] = 2;
      v30 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v7,v17);
      if (v30) { // branch-flip
        v27 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v30);
        *(unsigned __int128 *)v8 = *a3;
        *(unsigned __int128 *)v5 = a3[1];
        v118 = SUB161(*(unsigned __int128 *)v8,0xf);
        v117 = SUB167(*(unsigned __int128 *)v8,8);
        v116 = SUB167(*(unsigned __int128 *)v8,1);
        v21 = SUB161(*(unsigned __int128 *)v8,0);
        v122 = SUB161(*(unsigned __int128 *)v5,0xf);
        v121 = SUB167(*(unsigned __int128 *)v5,8);
        v120 = SUB161(*(unsigned __int128 *)v5,7);
        v119 = SUB167(*(unsigned __int128 *)v5,0);
        v123 = *(unsigned long *)a3[2];
        if ((v40 != 0) != v27) {
          if (!(v27 & 1)) goto label_105c5f1a8;
          __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v7,v42,&v21);
        }
      }
      else {
        *(unsigned __int128 *)v8 = *a3;
        v118 = SUB161(*(unsigned __int128 *)v8,0xf);
        v117 = SUB167(*(unsigned __int128 *)v8,8);
        v116 = SUB167(*(unsigned __int128 *)v8,1);
        v21 = SUB161(*(unsigned __int128 *)v8,0);
        v120 = (char)((unsigned long)*(unsigned long *)a3[1] >> 0x38);
        v119 = (undefined7)*(unsigned long *)a3[1];
        v122 = (char)((unsigned long)*(unsigned long *)&a3[1][8] >> 0x38);
        v121 = (undefined7)*(unsigned long *)&a3[1][8];
        v123 = *(unsigned long *)a3[2];
        if (v40) {
label_105c5f1a8:
          memcpy(&v7[1],&v116,7);
          v7[0] = v21;
          memcpy(&v7[8],&v117,7);
          v7[0xf] = v118;
          memcpy(&v8[8],&v121,7);
          *(unsigned long *)v8 = CONCAT17(v120,v119);
          v8[0xf] = v122;
          v67 = SUB167(*(unsigned __int128 *)v8,9);
          v66 = (char)v121;
          v65 = (undefined7)(CONCAT17(v120,v119) >> 8);
          v64 = (char)v119;
          v69 = (undefined7)((unsigned long)v123 >> 8);
          v68 = (char)v123;
          __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v17,v42,v7);
        }
      }
      v44 = a5 & 0xffffffff;
      if (a5 & 1) { // branch-flip
        v40 = (long)(void *)*(unsigned long *)v14 + *(unsigned long *)&v14[8] + 1;
        v30 = (long)(void *)*(unsigned long *)v14 + 8;
        v50 = *(long *)(void *)*(unsigned long *)v14;
        v36 = CONCAT17(-(0 <= v50),CONCAT16(-('\0' <= (char)((unsigned long)v50 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v50 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v50 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v50 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v50 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v50 >> 8)),-('\0' <= (char)v50)))))))) & 0x8080808080808080;
        v13 = (char (*)[16])*(unsigned long *)v14;
        v82 = (char)(v36 >> 0x38);
        v81 = (undefined6)(v36 >> 8);
        v80 = v36;
        v85 = (char)(v30 >> 0x38);
        v84 = (undefined6)(v30 >> 8);
        v83 = v30;
        v88 = (char)(v40 >> 0x38);
        v87 = (undefined6)(v40 >> 8);
        v86 = (char)v40;
        v90 = SUB161(*(unsigned __int128 *)v54,0xf);
        v89 = SUB166(*(unsigned __int128 *)v54,9);
        v22 = SUB161(*(unsigned __int128 *)v54,8);
        v91 = v9;
        v92 = v10;
        v93 = v11;
        __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v7,&v13);
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE16apply_entry_diffB7_(a1,v14,v15,v7,a4);
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v7);
        *(unsigned __int128 *)v8 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,a2);
        v34 = SUB168(*(unsigned __int128 *)v8,8);
        v40 = SUB168(*(unsigned __int128 *)v8,0);
        v45 = a2;
        v46 = a0;
label_105c5f2bc:
        v2 = 1;
        v37 = 1;
      }
      else {
        v45 = a2;
        v46 = a0;
        if (v12 == (char (*)[16])0xffffffffffffffff) {
label_105c5f2ac:
          *(unsigned __int128 *)v8 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,v45);
          v34 = SUB168(*(unsigned __int128 *)v8,8);
          v40 = SUB168(*(unsigned __int128 *)v8,0);
          goto label_105c5f2bc;
        }
        v13 = v12;
        v82 = (char)((unsigned long)v26 >> 0x38);
        v81 = (undefined6)((unsigned long)v26 >> 8);
        v80 = (unsigned char)v26;
        v85 = (char)(v53 >> 0x38);
        v84 = (undefined6)(v53 >> 8);
        v83 = v53;
        if (v12 != *(char (**)[16])*a2) { // branch-flip
label_105c5f340:
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17remove_path_ownerB7_(a1,&v13,a3);
          v29 = (long *)CONCAT17(v82,CONCAT61(v81,v80));
          v40 = *v29;
          *v29 = v40 + -1;
          LORelease();
          if (v40 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((unsigned long)&v13 | 8);
          }
        }
        else {
          v29 = ((long **)*a2)[1];
          if ((v26 != v29) && (v53 == *(unsigned long *)a2[1])) {
            v1 = &v26[2];
            if (memcmp(v1,&v29[2],v53)) goto label_105c5f340;
          }
          else if ((v26 != v29) || (v53 != *(unsigned long *)a2[1])) goto label_105c5f340;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb9file_tree9EntryPathEBF_(&v13);
        }
        v37 = 0;
        v2 = 0;
        *(unsigned __int128 *)v8 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,a2);
        v34 = SUB168(*(unsigned __int128 *)v8,8);
        v40 = SUB168(*(unsigned __int128 *)v8,0);
      }
      if (v40) {
        v38 = (int *)&v49[0x28];
        __RNvXsi_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v7,v40,v34);
        v100 = v73;
        v101 = v74;
        v102 = v75;
        v103 = v76;
        v104 = v77;
        v105 = v78;
        v106 = v79;
        v13 = (char (*)[16])*(unsigned long *)v7;
        v82 = SUB161(*(unsigned __int128 *)v7,0xf);
        v81 = SUB166(*(unsigned __int128 *)v7,9);
        v80 = SUB161(*(unsigned __int128 *)v7,8);
        v85 = (char)((undefined7)v65 >> 0x30);
        v84 = (undefined6)v65;
        v83 = v64;
        v88 = (char)((undefined7)v67 >> 0x30);
        v87 = (undefined6)v67;
        v86 = v66;
        v93 = (char)(v70 >> 0x38);
        v92 = (undefined6)(v70 >> 8);
        v91 = (char)v70;
        v90 = (char)((undefined7)v69 >> 0x30);
        v89 = (undefined6)v69;
        v22 = v68;
        v96 = (char)((unsigned long)v71 >> 0x38);
        v95 = (undefined6)((unsigned long)v71 >> 8);
        v94 = SUB81(v71,0);
        v99 = (char)((unsigned long)v72 >> 0x38);
        v98 = (undefined6)((unsigned long)v72 >> 8);
        v97 = (char)v72;
        v6 = CONCAT17(v88,CONCAT61(v87,v66));
        v36 = v70;
        v49 = (char *)CONCAT71(v69,v68);
        if (v6 <= 1) {
          v36 = v6;
          v49 = &v22;
        }
        v3 = *(int *)a3[2];
        v40 = *(long *)*a3;
        v41 = ((unsigned char *)*a3)[8];
        v50 = *(long *)&a3[1][1];
        v30 = *(long *)((long)*a3 + 9);
        if (v44 & 1) { // branch-flip
          for (v43 = v36 * 0x58; v43; v43 = v43 + -0x58) {
            if (!(v49[0x50] & 1)) goto label_105c5f44c;
            v48 = (char (*)[16])&v38[-8];
            if (((*v38 != v3) || (*(long *)*v48 != v40)) || (*(unsigned char *)&v38[-6] != v41)) {
label_105c5f4e4:
              *(unsigned __int128 *)v8 = *v48;
              *(unsigned __int128 *)v5 = *(char (*)[16])&v38[-4];
              v123 = *(unsigned long *)v38;
              v118 = SUB161(*(unsigned __int128 *)v8,0xf);
              v117 = SUB167(*(unsigned __int128 *)v8,8);
              v116 = SUB167(*(unsigned __int128 *)v8,1);
              v21 = SUB161(*(unsigned __int128 *)v8,0);
              v122 = SUB161(*(unsigned __int128 *)v5,0xf);
              v121 = SUB167(*(unsigned __int128 *)v5,8);
              v120 = SUB161(*(unsigned __int128 *)v5,7);
              v119 = SUB167(*(unsigned __int128 *)v5,0);
              v126 = *v35 + 0x10;
              v127 = 0;
              v17[8] = 2;
              v31 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v17,&v21);
              if ((v31) && (*(char *)(v31 + 0x70) == '\x02')) {
                *(unsigned __int128 *)v8 = *a3;
                *(unsigned __int128 *)v5 = a3[1];
                v118 = SUB161(*(unsigned __int128 *)v8,0xf);
                v117 = SUB167(*(unsigned __int128 *)v8,8);
                v116 = SUB167(*(unsigned __int128 *)v8,1);
                v21 = SUB161(*(unsigned __int128 *)v8,0);
                v122 = SUB161(*(unsigned __int128 *)v5,0xf);
                v121 = SUB167(*(unsigned __int128 *)v5,8);
                v120 = SUB161(*(unsigned __int128 *)v5,7);
                v119 = SUB167(*(unsigned __int128 *)v5,0);
                v123 = *(unsigned long *)a3[2];
                v126 = *v35 + 0x10;
                v127 = 0;
                v17[8] = 2;
                v31 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v17,&v21);
                if ((!v31) || (*(char *)(v31 + 0x70) != '\x02')) goto label_105c5f420;
                *(unsigned __int128 *)v17 = *v48;
                *(unsigned __int128 *)v124 = *(char (*)[16])&v38[-4];
                v125 = *(unsigned long *)v38;
                __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE18coalesce_directoryB7_(&v21,a1,v17,a3,a4);
                v31 = CONCAT17(v118,v117);
                if (CONCAT71(v116,v21) != -1) {
                  *(unsigned long *)&v17[8] = v31;
                  *(unsigned long *)v17 = v31;
                  *(unsigned long *)&v124[8] = v31 + CONCAT17(v120,v119) * 0x28;
                  *(unsigned long *)v124 = CONCAT71(v116,v21);
                  __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendBY_(&v23,v17);
                  goto label_105c5f44c;
                }
              }
              else {
label_105c5f420:
                *(unsigned __int128 *)v17 = *v48;
                *(unsigned __int128 *)v124 = *(char (*)[16])&v38[-4];
                v125 = *(unsigned long *)v38;
                __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12delete_inodeB7_(&v21,a1,v17,a4);
                if (!(v21 & 1)) goto label_105c5f44c;
                v31 = CONCAT17(v118,v117);
              }
              *(unsigned long *)*a0 = 0xffffffffffffffff;
              *(long *)&(*a0)[8] = v31;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb15file_tree_state13FileTreeEntryNtNtBG_5delta7DeltaIdEEBG_(&v13);
              __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v15);
              __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTReNtNtCs3D23YHuNlAj_7deltadb3git9CommitOidEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBV_(v14);
              v37 = 0;
              if (v12 != (char (*)[16])0xffffffffffffffff)
                v37 = v2;
              a2 = v45;
              if (!v37) goto label_105c5f9d4;
              goto label_105c5f9a8;
            }
            if (v41 & 1) { // branch-flip
              if (*(long *)((long)v38 + -0xf) != v50 || *(long *)((long)v38 + -0x17) != v30) goto label_105c5f4e4;
            }
            else if ((*(long *)((long)v38 + -0x17) != *(long *)((long)*a3 + 9) || *(long *)((long)v38 + -0xf) != *(long *)&a3[1][1]) || *(int *)((long)v38 + -7) != *(int *)&a3[1][9]) goto label_105c5f4e4;
label_105c5f44c:
            v49 = &v49[0x58];
            v38 = &v38[0x16];
          }
        }
        else {
          for (v43 = v36 * 0x58; v43; v43 = v43 + -0x58) {
            if (!(v49[0x50] & 1)) goto label_105c5f608;
            v48 = (char (*)[16])&v38[-8];
            if (((*v38 != v3) || (*(long *)*v48 != v40)) || (*(unsigned char *)&v38[-6] != v41)) {
label_105c5f6a0:
              *(unsigned __int128 *)v24 = *v48;
              *(unsigned __int128 *)v107 = *(char (*)[16])&v38[-4];
              v108 = *(unsigned long *)v38;
              __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v20,a1,v24);
              v126 = ((long *)a1)[0xf] + 0x10;
              v127 = 0;
              v17[8] = 2;
              v31 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v17,v24);
              if (__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E22materialize_path_owners2_0EB12_(v35,v24)) {
                __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(&v19,a1,v24);
                __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a1,v24,v20,&v19);
                v118 = SUB161(*(unsigned __int128 *)v24,0xf);
                v117 = SUB167(*(unsigned __int128 *)v24,8);
                v116 = SUB167(*(unsigned __int128 *)v24,1);
                v21 = SUB161(*(unsigned __int128 *)v24,0);
                v122 = SUB161(*(unsigned __int128 *)v107,0xf);
                v121 = SUB167(*(unsigned __int128 *)v107,8);
                v120 = SUB161(*(unsigned __int128 *)v107,7);
                v119 = SUB167(*(unsigned __int128 *)v107,0);
                v123 = v108;
                v126 = ((long *)a1)[5] + 0x10;
                v127 = 0;
                v17[8] = 2;
                v32 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v17,&v21);
                if (v32) { // branch-flip
                  v27 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v32);
                  memcpy(&v16,&v24,0x10);
                  memcpy(&v114,&v107,0x10);
                  v115 = v108;
                  v45 = a2;
                  if ((v31 != 0) != v27) {
                    if (!(v27 & 1)) goto label_105c5f790;
                    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v17,v42,v16);
                  }
                }
                else {
                  memcpy(&v16,&v24,0x10);
                  memcpy(&v114,&v107,0x10);
                  v115 = v108;
                  if (v31) {
label_105c5f790:
                    memcpy(&v17,&v24,0x10);
                    memcpy(&v124,&v107,0x10);
                    v125 = v108;
                    memcpy(&v16,&v24,0x10);
                    memcpy(&v114,&v107,0x10);
                    v115 = v108;
                    __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(&v21,v42,v17);
                  }
                }
              }
              *(unsigned __int128 *)v17 = *v48;
              *(unsigned __int128 *)v124 = *(char (*)[16])&v38[-4];
              v125 = *(unsigned long *)v38;
              __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17remove_path_ownerB7_(a1,v45,v17);
            }
            else if (v41) { // branch-flip
              if (*(long *)((long)v38 + -0xf) != v50 || *(long *)((long)v38 + -0x17) != v30) goto label_105c5f6a0;
            }
            else if ((*(long *)((long)v38 + -0x17) != *(long *)((long)*a3 + 9) || *(long *)((long)v38 + -0xf) != *(long *)&a3[1][1]) || *(int *)((long)v38 + -7) != *(int *)&a3[1][9]) goto label_105c5f6a0;
label_105c5f608:
            v49 = &v49[0x58];
            v38 = &v38[0x16];
          }
        }
        if (v13) { // branch-flip
          v35 = (long *)CONCAT17(v82,CONCAT61(v81,v80));
          v40 = *v35;
          *v35 = v40 + -1;
          LORelease();
        }
        else {
          v35 = (long *)CONCAT17(v82,CONCAT61(v81,v80));
          v40 = *v35;
          *v35 = v40 + -1;
          LORelease();
        }
        if (v40 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((unsigned long)&v13 | 8);
        }
        v36 = CONCAT17(v88,CONCAT61(v87,v86));
        v46 = a0;
        v37 = v2;
        if (2 <= v36)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT17(v90,CONCAT61(v89,v22)),v36 * 0x58,8);
      }
      v109 = ((unsigned long *)*v45)[1];
      v25 = *(unsigned long *)(*(long *)*v45 * 8 + 0x1091c3618);
      v110 = *(unsigned long *)v45[1];
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE28upsert_entry_owner_with_kindB7_(a1,&v25,a3,a4);
      *(unsigned long *)&v5[8] = v51;
      *(unsigned long *)v5 = v23;
      *v46 = *(unsigned __int128 *)v5;
      *(unsigned long *)v46[1] = v52;
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v15);
      if ((*(unsigned long *)&v14[8]) && (v40 = *(unsigned long *)&v14[8] * 0x29 + 0x31, v40))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14 + *(unsigned long *)&v14[8] * -0x28 + -0x28,v40,8);
      v2 = 0;
      if (v12 != (char (*)[16])0xffffffffffffffff)
        v2 = v37;
      if (!v2)
        return;
      v40 = *v26;
      *v26 = v40 + -1;
      LORelease();
      if (v40 != 1)
        return;
      DataMemoryBarrier(2,1);
      v33 = &v26;
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v33); // return-dupe
      return;
    }
    v82 = 0;
    v81 = 0x1062bf5;
    v80 = 0xb8;
    v13 = a3;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10943c3de,&v13);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v13);
    v34 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v7,&v13);
  }
label_105c5f95c:
  *(unsigned long *)*a0 = 0xffffffffffffffff;
  *(unsigned long *)&(*a0)[8] = v34;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v15);
  if ((*(unsigned long *)&v14[8]) && (v40 = *(unsigned long *)&v14[8] * 0x29 + 0x31, v40))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v14 + *(unsigned long *)&v14[8] * -0x28 + -0x28,v40,8);
  v45 = a2;
  if (v12 != (char (*)[16])0xffffffffffffffff) {
label_105c5f9a8:
    v40 = *v26;
    *v26 = v40 + -1;
    LORelease();
    v45 = a2;
    if (v40 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v26);
    }
  }
label_105c5f9d4:
  if (v23)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v23 * 0x28,8);
  v33 = &((long **)*v45)[1];
  v40 = **v33;
  **v33 = v40 + -1;
  LORelease();
  if (v40 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v33);
  return;
}
