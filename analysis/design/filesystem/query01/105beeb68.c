// Generated c pseudocode; not original source.
// Address: 0x105beeb68; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB8_7history12WorktreeFileE12apply_renameB10_B1Z_EB8_(void *a0,char (*a1)[16],unsigned long *a2,unsigned long *a3) // early-return x2
{
  unsigned long *v1; // stack - 0x100 | stack - 0x1c0 | stack - 0x238 | x0 | x23 | x24 | x9
  char v2 [16]; // d0 | q0 | stack - 0x100 | stack - 0x1f0 | stack - 0xff | w8 | w9
  char v3 [16]; // q1 | stack - 0x1e0 | stack - 0xef | stack - 0xf0 | stack - 0xf7 | stack - 0xf8
  undefined7 v4; // stack - 0x168
  char v5; // stack - 0x161
  char (*v6)[16]; // stack - 0x160 | x11
  undefined7 v7; // stack - 0x168
  char v8; // stack - 0x161
  char v9; // stack - 0x171 | stack - 0xe0 | w8
  unsigned long *v10; // d0 | stack - 0x190 | stack - 0xff | x10 | x2 | x25
  long *v11; // stack - 0x1a8 | stack - 0x1b0 | x23 | x24 | x8
  unsigned long *v12; // stack - 0x100 | stack - 0x108 | stack - 0x1c0 | x10 | x23 | x24 | x9
  long *v13; // stack - 0x1a8 | stack - 0x1b0 | x0 | x19 | x21 | x23 | x24 | x8 | x9
  long v14; // stack - 0x1c8 | stack - 0xf8 | x25 | x8
  unsigned char v15 [8]; // stack - 0x80 | w8
  unsigned long v16; // stack - 0x218 | x10
  long v17; // tmp_ldxn | x0 | x10 | x27 | x8
  long v18; // stack - 0x168 | stack - 0x1a0 | tmp_ldxn | x0 | x10 | x21 | x25 | x26 | x27 | x8
  unsigned long *v19; // stack - 0x148 | stack - 0xf0 | x0 | x22 | x24 | x25
  long *v20; // stack - 0x1a8 | stack - 0x1b0 | x0 | x19 | x23 | x24
  unsigned long v21; // x1
  unsigned long v22; // x8
  unsigned long v23; // x8
  unsigned long v24; // x9
  char (*v25)[16]; // stack - 0x160 | x11
  unsigned long v26; // x1 | x10 | x11 | x21 | x8 | x9
  long *v27; // stack - 0x198 | x22
  long *v28; // stack - 0x1a8 | stack - 0x1b0 | x21 | x23 | x24 | x8 | x9
  long *v29; // stack - 0x1a8 | stack - 0x1b0 | x0 | x21 | x23 | x24 | x8 | x9
  unsigned long *v30; // stack - 0x100 | stack - 0x1c0 | stack - 0xf0 | x0 | x1 | x10 | x22 | x23 | x24 | x25 | x8 | x9
  unsigned long *v31; // stack - 0x238 | x0 | x25 | x26 | x9
  unsigned long *v32; // stack - 0x238 | x0 | x25 | x26 | x27 | x9
  unsigned long v33; // d0 | d1 | q0 | stack - 0x178 | stack - 0x17f | stack - 0x180 | stack - 0x187 | stack - 0x188 | x24
  unsigned long v34; // q0 | q1 | stack - 0x177 | stack - 0x178
  char v35 [16]; // q2 | stack - 0x170
  char v36 [16]; // q3 | stack - 0x160
  char v37 [16]; // q0 | stack - 0x168 | x1:x0
  char v38 [16]; // q0 | q1 | stack - 0x158 | stack - 0x170 | stack - 0x180 | stack - 0x190 | stack - 0x200 | x1:x0
  long v39; // stack - 0x138 | stack - 0x230 | x21 | x8
  char v40; // stack - 0x210 | w8
  undefined7 v41; // stack - 0x20f
  char v42; // stack - 0x208
  undefined7 v43; // stack - 0x207
  char v44; // stack - 0x200
  undefined7 v45; // stack - 0x1ff
  unsigned long v46; // stack - 0x1f8 | x8
  unsigned long v47; // q0 | stack - 0x170 | stack - 0x1d0 | stack - 0xe8 | x8
  unsigned long *v48; // stack - 0x100 | stack - 0x1c0 | x23 | x24
  long v49; // stack - 0x1b8 | x8
  long v50; // stack - 0x1a0 | x1 | x25
  long *v51; // stack - 0x198 | x22
  char v52; // stack - 0x188 | w8
  undefined6 v53; // stack - 0x187
  char v54; // stack - 0x181
  char v55; // stack - 0x180 | w8
  undefined6 v56; // stack - 0x17f
  char v57; // stack - 0x179
  char v58; // stack - 0x178
  undefined6 v59; // stack - 0x177
  char v60; // stack - 0x171
  char v61; // stack - 0x170
  undefined7 v62; // stack - 0x16f
  undefined7 v63; // stack - 0x168
  char v64; // stack - 0x161
  char (*v65)[16]; // d0 | stack - 0x160 | x11
  undefined7 v66; // stack - 0x158
  char v67; // stack - 0x151
  undefined7 v68; // stack - 0x150
  char v69; // stack - 0x149
  undefined7 v70; // stack - 0x148
  char v71; // stack - 0x141
  undefined7 v72; // stack - 0x140
  char v73; // stack - 0x139
  undefined7 v74; // stack - 0x138
  char v75; // stack - 0x131
  undefined7 v76; // stack - 0x130
  char v77; // stack - 0x129
  undefined7 v78; // stack - 0x128
  char v79; // stack - 0x121
  undefined7 v80; // stack - 0x120
  long v81; // q1 | q2 | stack - 0x119 | stack - 0x88
  char v82; // stack - 0x100 | w8 | w9
  undefined7 v83; // stack - 0xff
  char v84; // stack - 0xf8
  undefined7 v85; // stack - 0xf7
  char v86; // stack - 0x181 | stack - 0xf0
  undefined7 v87; // stack - 0xef
  unsigned long v88; // q0 | stack - 0xe8 | x8
  undefined7 v89; // stack - 0xdf
  char v90; // stack - 0x210 | stack - 0xd8 | w8
  undefined7 v91; // stack - 0x168 | stack - 0x20f | stack - 0xd7
  char v92; // stack - 0x161 | stack - 0x208 | stack - 0xd0 | w8
  undefined7 v93; // stack - 0x207 | stack - 0xcf
  char v94; // stack - 0x200 | stack - 0xc8
  undefined7 v95; // stack - 0x158 | stack - 0x1ff | stack - 0xc7
  unsigned long v96; // d0 | q0 | stack - 0x1f8 | stack - 0xc0 | x8
  unsigned long v97; // q0 | stack - 0xb8
  long v98; // d1 | stack - 0xb0 | x8 | x9
  unsigned long v99; // q1 | stack - 0xa8
  unsigned long v100; // d0 | stack - 0xa0
  unsigned long v101; // q0 | stack - 0x98
  unsigned long v102; // d1 | stack - 0x90
  long v103; // q1 | q2 | stack - 0x119 | stack - 0x88
  long *v104; // stack - 0x78 | x0 | x19
  
  v18 = a2[3];
  v33 = a2[4];
  v37 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v18 + 0x10,v33);
  if (!SUB168(v37,0))
    return NULL;
  v38 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(v18 + 0x10,v33);
  v30 = SUB168(v38,8);
  v18 = SUB168(v38,0);
  if (!v18) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v10);
    return (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("rename destination has no parent",0x20,&v10);
  }
  if (a3) { // branch-flip
    v17 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a3,a2);
    if (!v17) {
label_105beef14:
      v54 = 0;
      v53 = 0x1062a02;
      v52 = 0x10;
      v10 = a2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v9,0x10943aa9e,&v10);
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v10);
      v20 = (long *)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(&v9,&v10);
      return v20;
    }
    v26 = *(unsigned long *)(v17 + 0x28);
    v20 = (long *)*(long *)(v17 + 0x20);
    if (*(unsigned long *)(v17 + 0x18) <= 1) {
      v26 = *(unsigned long *)(v17 + 0x18);
      v20 = (long *)(v17 + 0x20);
    }
    v17 = v26 * 0x58;
    v6 = (char (*)[16])&v20[-0xb];
    do {
      v25 = v6;
      if (!v17) goto label_105beef14;
      v6 = (char (*)[16])&v25[5][8];
      v17 -= 0x58;
    } while (v25[10][8] != '\x01');
    if (v25[6][8] == '\x02') goto label_105beef14;
    v33 = *(unsigned long *)&v25[6][9];
    v34 = *(unsigned long *)&v25[7][1];
    v38 = *(char (*)[16])&v25[7][8];
    v64 = SUB161(v38,0xf);
    v63 = SUB167(v38,8);
    v62 = SUB167(v38,1);
    v58 = (char)((unsigned long)v33 >> 0x38);
    v57 = (char)((unsigned long)v33 >> 0x30);
    v56 = (undefined6)v33;
    v61 = (char)((unsigned long)v34 >> 0x38);
    v60 = (unsigned long)v34 >> 0x30;
    v59 = (undefined6)v34;
    v38 = *v6;
    v54 = SUB161(v38,0xf);
    v53 = SUB166(v38,9);
    v52 = SUB161(v38,8);
    v10 = SUB168(v38,0);
    v55 = v25[6][8];
    v65 = v6;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&v9,&v25[0xb],&v20[v26 * 0xb],&v10);
    if ((v92 == '\x02') || (v40 = *(char *)(v98 + 0x10), v40 == '\x02')) goto label_105beef14;
    v16 = *(unsigned long *)(v98 + 8);
    v42 = (char)((unsigned long)*(unsigned long *)(v98 + 0x11) >> 0x38);
    v41 = (undefined7)*(unsigned long *)(v98 + 0x11);
    v43 = (undefined7)*(unsigned long *)(v98 + 0x19);
    v38 = *(char (*)[16])(v98 + 0x20);
    v46 = SUB168(v38,8);
    v45 = SUB167(v38,1);
    v44 = SUB161(v38,0);
    v38 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v18,v30);
    v50 = SUB168(v38,8);
    v13 = SUB168(v38,0);
    v11 = (long *)0x1;
    v18 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a3,&v11);
    if (!v18) {
label_105beed64:
      if (v30) // branch-flip
        v82 = '\x02';
      else {
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13root_inode_idB7_(&v12,a3);
        if (v82 != '\x02') goto label_105bef014;
      }
      v18 = *v13;
      *v13 = v18 + -1;
      LORelease();
      if (v18 != 1)
        return NULL;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v13); // return-dupe
      return NULL;
    }
    v26 = *(unsigned long *)(v18 + 0x28);
    v20 = (long *)*(long *)(v18 + 0x20);
    if (*(unsigned long *)(v18 + 0x18) <= 1) {
      v26 = *(unsigned long *)(v18 + 0x18);
      v20 = (long *)(v18 + 0x20);
    }
    v18 = v26 * 0x58;
    v6 = (char (*)[16])&v20[-0xb];
    do {
      v25 = v6;
      if (!v18) goto label_105beed64;
      v6 = (char (*)[16])&v25[5][8];
      v18 -= 0x58;
    } while (v25[10][8] != '\x01');
    if (v25[6][8] == '\x02') goto label_105beed64;
    v33 = *(unsigned long *)&v25[6][9];
    v34 = *(unsigned long *)&v25[7][1];
    v38 = *(char (*)[16])&v25[7][8];
    v64 = SUB161(v38,0xf);
    v63 = SUB167(v38,8);
    v62 = SUB167(v38,1);
    v58 = (char)((unsigned long)v33 >> 0x38);
    v57 = (char)((unsigned long)v33 >> 0x30);
    v56 = (undefined6)v33;
    v61 = (char)((unsigned long)v34 >> 0x38);
    v60 = (unsigned long)v34 >> 0x30;
    v59 = (undefined6)v34;
    v38 = *v6;
    v54 = SUB161(v38,0xf);
    v53 = SUB166(v38,9);
    v52 = SUB161(v38,8);
    v10 = SUB168(v38,0);
    v55 = v25[6][8];
    v65 = v6;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&v9,&v25[0xb],&v20[v26 * 0xb],&v10);
    if ((v92 == '\x02') || (*(char *)(v98 + 0x10) == '\x02')) goto label_105beed64;
    v12 = *(unsigned long **)(v98 + 8);
    v84 = (char)((unsigned long)*(unsigned long *)(v98 + 0x11) >> 0x38);
    v83 = (undefined7)*(unsigned long *)(v98 + 0x11);
    v85 = (undefined7)*(unsigned long *)(v98 + 0x19);
    v88 = *(unsigned long *)(v98 + 0x28);
    v87 = (undefined7)((unsigned long)*(unsigned long *)(v98 + 0x20) >> 8);
    v86 = (char)*(unsigned long *)(v98 + 0x20);
    v82 = *(char *)(v98 + 0x10);
label_105bef014:
    v2[8] = v82;
    *(unsigned long *)v2 = (unsigned long)v12;
    memcpy(&v2[9],&v83,7);
    memcpy(&v3[1],&v85,7);
    v3[0] = v84;
    v3[8] = v86;
    memcpy(&v3[9],&v87,7);
    v47 = v88;
    v18 = *v13;
    *v13 = v18 + -1;
    LORelease();
    if (v18 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v13);
    }
    v91 = v41;
    v90 = v40;
    v89 = (undefined7)((unsigned long)v16 >> 8);
    v9 = v16;
    v95 = v45;
    v94 = v44;
    v93 = v43;
    v92 = v42;
    v96 = v46;
    a2 = (unsigned long *)(a3[5] + 0x10);
    v64 = (char)((unsigned long)a2 >> 0x38);
    v8 = v64;
    v63 = SUB87(a2,0);
    v7 = v63;
    v65 = NULL;
    v52 = 2;
    v19 = (unsigned long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v10,&v9);
    if (v19) { // branch-flip
      v30 = (unsigned long *)v19[1];
      v1 = (unsigned long *)*v19;
      if ((unsigned long *)v19[0xc] <= (unsigned long *)0x1) {
        v30 = (unsigned long *)v19[0xc];
        v1 = v19;
      }
      if (!v30) goto label_105bef838;
      a2 = NULL;
      if (v30 != (unsigned long *)0x1) {
        v18 = ((unsigned long)((long)v30 * 0x60 - 0x60U) >> 5) * -0x5555555555555555;
        v19 = (unsigned long *)0x1;
        v32 = v1;
        v31 = v1;
        do {
          v31 = &v31[0xc];
          if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v32,v31) <= '\0') {
            a2 = v19;
            v32 = v31;
          }
          v19 = (unsigned long *)((long)v19 + 1);
          v18 -= 1;
        } while (v18);
      }
      if (a2 < v30) {
        if (*(char *)&v1[(long)a2 * 0xc + 1] != '\x02') // branch-flip
          v39 = v1[(long)a2 * 0xc + 0xb] + 1;
        else {
          v39 = 1;
        }
        goto label_105bef14c;
      }
    }
    else {
      v39 = 1;
label_105bef14c:
      v91 = v41;
      v90 = v40;
      v89 = (undefined7)((unsigned long)v16 >> 8);
      v9 = v16;
      v95 = v45;
      v94 = v44;
      v93 = v43;
      v92 = v42;
      v96 = v46;
      v65 = NULL;
      v52 = 2;
      v63 = v7;
      v64 = v8;
      v20 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v10,&v9);
      v8 = v64;
      v7 = v63;
      v64 = (char)((unsigned long)a3 >> 0x38);
      v5 = v64;
      v63 = SUB87(a3,0);
      v4 = v63;
      if ((v20) && (!(*(unsigned char *)&v20[0x88] & 1))) {
        v24 = v20[0xc];
        v26 = v20[1];
        if (v24 <= 1)
          v26 = v24;
        if (!v26) goto label_105bef1d0;
        v22 = v20[0xd];
        if (v26 <= v22) {
          v64 = v8; // return-dupe
          v63 = v7;
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v22,v26,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v29 = (long *)*v20;
        if (v24 <= 1)
          v29 = v20;
        v30 = &v29[v22 * 0xc];
        v52 = *(char *)&v30[1];
        if (v52 == '\x02') goto label_105bef1d0;
        v10 = (unsigned long *)*v30;
        v33 = *(unsigned long *)((long)v30 + 9);
        v55 = (unsigned long)v33 >> 0x38;
        v54 = (char)((unsigned long)v33 >> 0x30);
        v53 = (undefined6)v33;
        v57 = (char)((unsigned long)*(unsigned long *)((long)v30 + 0x11) >> 0x30);
        v56 = (undefined6)*(unsigned long *)((long)v30 + 0x11);
        v33 = v30[3];
        v60 = (unsigned long)v33 >> 0x38;
        v59 = (undefined6)((unsigned long)v33 >> 8);
        v58 = (char)v33;
        v62 = (undefined7)((unsigned long)v30[4] >> 8);
        v61 = (char)v30[4];
        v67 = SUB161(dat_1099311b0,0xf);
        v66 = SUB167(dat_1099311b0,8);
        v65 = SUB168(dat_1099311b0,0);
        v71 = SUB161(dat_1099311c0,0xf);
        v70 = SUB167(dat_1099311c0,8);
        v69 = SUB161(dat_1099311c0,7);
        v68 = SUB167(dat_1099311c0,0);
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBX_13InodeLocationEEINtB2_12SpecFromIterBU_INtBX_18PendingCycleBreaksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtBZ_7history12WorktreeFileEE9from_iterBZ_(&v9,&v10);
        v18 = CONCAT71(v89,v9);
        v20 = (long *)CONCAT71(v91,v90);
        v17 = CONCAT71(v93,v92);
      }
      else {
label_105bef1d0:
        v17 = 0;
        v18 = 0;
        v20 = (long *)0x8;
      }
      v10 = (unsigned long *)*(unsigned long *)v2;
      v54 = SUB161(*(unsigned __int128 *)v2,0xf);
      v53 = SUB166(*(unsigned __int128 *)v2,9);
      v52 = SUB161(*(unsigned __int128 *)v2,8);
      v57 = SUB161(*(unsigned __int128 *)v3,7);
      v56 = SUB166(*(unsigned __int128 *)v3,1);
      v55 = SUB161(*(unsigned __int128 *)v3,0);
      v60 = SUB161(*(unsigned __int128 *)v3,0xf);
      v59 = SUB166(*(unsigned __int128 *)v3,9);
      v58 = SUB161(*(unsigned __int128 *)v3,8);
      v62 = (undefined7)((unsigned long)v47 >> 8);
      v61 = (char)v47;
      v63 = v4;
      v64 = v5;
label_105bef3f4:
      v67 = SUB161(dat_1099311b0,0xf);
      v66 = SUB167(dat_1099311b0,8);
      v65 = SUB168(dat_1099311b0,0);
      v71 = SUB161(dat_1099311c0,0xf);
      v70 = SUB167(dat_1099311c0,8);
      v69 = SUB161(dat_1099311c0,7);
      v68 = SUB167(dat_1099311c0,0);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBX_13InodeLocationEEINtB2_12SpecFromIterBU_INtBX_18PendingCycleBreaksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtBZ_7history12WorktreeFileEE9from_iterBZ_(&v14,&v10);
      v27 = &v20[v17 * 0x11];
      v28 = v20;
      v29 = v20;
      v11 = v20;
      v13 = v20;
      v50 = v18;
      v51 = v27;
      if (v17) {
        do {
          v28 = &v29[0x11];
          v81 = v29[0x10];
          v80 = (undefined7)((unsigned long)v29[0xf] >> 8);
          v73 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x59) >> 0x38);
          v72 = (undefined7)*(unsigned long *)((long)v29 + 0x59);
          v75 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x61) >> 0x38);
          v74 = (undefined7)*(unsigned long *)((long)v29 + 0x61);
          v77 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x69) >> 0x38);
          v76 = (undefined7)*(unsigned long *)((long)v29 + 0x69);
          v79 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x71) >> 0x38);
          v78 = (undefined7)*(unsigned long *)((long)v29 + 0x71);
          v69 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x49) >> 0x38);
          v68 = (undefined7)*(unsigned long *)((long)v29 + 0x49);
          v71 = (char)((unsigned long)*(unsigned long *)((long)v29 + 0x51) >> 0x38);
          v70 = (undefined7)*(unsigned long *)((long)v29 + 0x51);
          v38 = *(char (*)[16])((long)v29 + 9);
          v33 = *(unsigned long *)((long)v29 + 0x19);
          v34 = *(unsigned long *)((long)v29 + 0x21);
          v35 = *(char (*)[16])((long)v29 + 0x29);
          v36 = *(char (*)[16])((long)v29 + 0x39);
          v64 = SUB161(v35,0xf);
          v63 = SUB167(v35,8);
          v62 = SUB167(v35,1);
          v61 = SUB161(v35,0);
          v67 = SUB161(v36,0xf);
          v66 = SUB167(v36,8);
          v65 = SUB168(v36,0);
          v54 = SUB161(v38,0xf);
          v53 = SUB166(v38,9);
          v52 = SUB161(v38,8);
          v10 = SUB168(v38,0);
          v57 = (char)((unsigned long)v33 >> 0x38);
          v56 = (undefined6)((unsigned long)v33 >> 8);
          v55 = v33;
          v60 = (unsigned long)v34 >> 0x38;
          v59 = (undefined6)((unsigned long)v34 >> 8);
          v58 = (char)v34;
          if (*(char *)&v29[1] == '\x02') break;
          v84 = SUB161(v38,7);
          v83 = SUB167(v38,0);
          v85 = SUB167(v38,8);
          v88 = CONCAT62(v59,CONCAT11(v58,v57));
          v87 = (undefined7)(CONCAT62(v56,CONCAT11(v55,v54)) >> 8);
          v86 = v54;
          v96 = CONCAT71(v68,v67);
          v97 = CONCAT71(v70,v69);
          v98 = CONCAT71(v72,v71);
          v99 = CONCAT71(v74,v73);
          v100 = CONCAT71(v76,v75);
          v101 = CONCAT71(v78,v77);
          v102 = CONCAT71(v80,v79);
          v91 = v63;
          v90 = SUB161(v35,7);
          v89 = SUB167(v35,0);
          v9 = v60;
          v95 = v66;
          v94 = SUB161(v36,7);
          v93 = SUB167(v36,0);
          v92 = v64;
          v12 = (unsigned long *)*v29;
          v82 = *(char *)&v29[1];
          v103 = v81;
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14relocate_inodeB7_(v15,a0,&v12,a1,&v9);
          if (v15[0] & 1) {
            v13 = v28;
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBZ_13InodeLocationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB11_(&v11);
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBI_13InodeLocationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBK_(&v14);
            if (!v14)
              return v104;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v14 * 0x88,8);
            return v104;
          }
          v29 = v28;
        } while (v28 != v27);
      }
      v13 = v28;
      if ((long)v27 - (long)v28) {
        v26 = (unsigned long)((long)v27 - (long)v28) / 0x88;
        v29 = &v28[0xe];
        do {
          if (*(char *)&v29[-8] != '\x02') {
            v17 = *(long *)*v29;
            *(long *)*v29 = v17 + -1;
            LORelease();
            if (v17 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v29);
            }
          }
          v29 = &v29[0x11];
          v26 -= 1;
        } while (v26);
      }
      if (v18)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v18 * 0x88,8);
      v18 = v49 * 0x88;
      v19 = &v48[v49 * 0x11];
      v12 = v48;
      v83 = (undefined7)((unsigned long)v48 >> 8);
      v82 = (char)v48;
      v85 = (undefined7)((unsigned long)v14 >> 8);
      v84 = (char)v14;
      v87 = (undefined7)((unsigned long)v19 >> 8);
      v86 = SUB81(v19,0);
      v30 = v48;
      if (v49) {
        v1 = v48;
        do {
          v30 = &v1[0x11];
          if (*(char *)&v1[1] == '\x02') goto label_105bef60c;
          v89 = (undefined7)((unsigned long)*v1 >> 8);
          v9 = (char)*v1;
          v92 = (unsigned long)*(unsigned long *)((long)v1 + 9) >> 0x38;
          v91 = (undefined7)*(unsigned long *)((long)v1 + 9);
          v93 = (undefined7)*(unsigned long *)((long)v1 + 0x11);
          v96 = v1[4];
          v95 = (undefined7)((unsigned long)v1[3] >> 8);
          v94 = (char)v1[3];
          v62 = (undefined7)((unsigned long)v1[9] >> 8);
          v61 = (char)v1[9];
          v64 = (char)((unsigned long)v1[10] >> 0x38);
          v63 = (undefined7)v1[10];
          v65 = (unsigned long)v1[0xb];
          v67 = (char)((unsigned long)v1[0xc] >> 0x38);
          v66 = (undefined7)v1[0xc];
          v69 = (char)((unsigned long)v1[0xd] >> 0x38);
          v68 = (undefined7)v1[0xd];
          v71 = (char)((unsigned long)v1[0xe] >> 0x38);
          v70 = (undefined7)v1[0xe];
          v73 = (char)((unsigned long)v1[0xf] >> 0x38);
          v72 = (undefined7)v1[0xf];
          v75 = (char)((unsigned long)v1[0x10] >> 0x38);
          v74 = (undefined7)v1[0x10];
          v10 = (unsigned long *)v1[5];
          v33 = v1[6];
          v54 = (char)((unsigned long)v33 >> 0x38);
          v53 = (undefined6)((unsigned long)v33 >> 8);
          v52 = v33;
          v38 = *(char (*)[16])&v1[7];
          v60 = SUB161(v38,0xf);
          v59 = SUB166(v38,9);
          v58 = SUB161(v38,8);
          v57 = SUB161(v38,7);
          v56 = SUB166(v38,1);
          v55 = SUB161(v38,0);
          v90 = *(char *)&v1[1];
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14relocate_inodeB7_(&v11,a0,&v9,a1,&v10);
          v20 = v13;
          if ((unsigned long)v11 & 1) {
            v83 = (undefined7)((unsigned long)v30 >> 8);
            v82 = (char)v30;
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBZ_13InodeLocationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB11_(&v12);
            return v20;
          }
          v18 -= 0x88;
          v1 = v30;
        } while (v18);
        v30 = v19;
label_105bef60c:
        v83 = (undefined7)((unsigned long)v30 >> 8);
        v82 = (char)v30;
      }
      if ((long)v19 - (long)v30) {
        v26 = (unsigned long)((long)v19 - (long)v30) / 0x88;
        v30 = &v30[0xe];
        do {
          if (*(char *)&v30[-8] != '\x02') {
            v18 = *(long *)*v30;
            *(long *)*v30 = v18 + -1;
            LORelease();
            if (v18 == 1) {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v30);
            }
          }
          v30 = &v30[0x11];
          v26 -= 1;
        } while (v26);
      }
      if (v14)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,v14 * 0x88,8);
      v38 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,SUB168(v37,8));
      a3 = SUB168(v38,8);
      v30 = SUB168(v38,0);
      if (a3) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v19 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,v30);
      }
      else {
        v19 = v30;
      }
      if (v19) {
        *v19 = 1;
        v19[1] = 1;
        memcpy(&v19[2],SUB168(v37,0),SUB168(v37,8));
        v10 = (unsigned long *)*(unsigned long *)v2;
        v54 = SUB161(*(unsigned __int128 *)v2,0xf);
        v53 = SUB166(*(unsigned __int128 *)v2,9);
        v52 = SUB161(*(unsigned __int128 *)v2,8);
        v57 = SUB161(*(unsigned __int128 *)v3,7);
        v56 = SUB166(*(unsigned __int128 *)v3,1);
        v55 = SUB161(*(unsigned __int128 *)v3,0);
        v60 = SUB161(*(unsigned __int128 *)v3,0xf);
        v59 = SUB166(*(unsigned __int128 *)v3,9);
        v58 = SUB161(*(unsigned __int128 *)v3,8);
        v62 = (undefined7)((unsigned long)v47 >> 8);
        v61 = (char)v47;
        v71 = (char)((unsigned long)v19 >> 0x38);
        v70 = SUB87(v19,0);
        v73 = SUB161(v37,0xf);
        v72 = SUB167(v37,8);
        v75 = (char)((unsigned long)v39 >> 0x38);
        v74 = (undefined7)v39;
        v37 = *a1;
        v38 = a1[1];
        v65 = SUB168(v37,8);
        v64 = SUB161(v37,7);
        v63 = SUB167(v37,0);
        v69 = SUB161(v38,0xf);
        v68 = SUB167(v38,8);
        v67 = SUB161(v38,7);
        v66 = SUB167(v38,0);
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14relocate_inodeB7_(&v9,a0,&v16,a1,&v10);
        if (v9 != '\x01')
          return NULL;
        return (long *)CONCAT71(v91,v90);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v30,a3);
      a2 = NULL;
label_105bef838:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("locations must be non-emptyseal must contain at least one rangeseal ranges must be sorted and non-overlappingseal range could not be resolvedseal ranges must be non-empty and resolvablefragment indexes require parent tracking",0x1b,0x109931330);
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(a2,v30,0x109931318);
  }
  else {
    v17 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a0,a2);
    if (!v17) goto label_105beef14;
    v26 = *(unsigned long *)(v17 + 0x28);
    v20 = (long *)*(long *)(v17 + 0x20);
    if (*(unsigned long *)(v17 + 0x18) <= 1) {
      v26 = *(unsigned long *)(v17 + 0x18);
      v20 = (long *)(v17 + 0x20);
    }
    v17 = v26 * 0x58;
    v6 = (char (*)[16])&v20[-0xb];
    do {
      v25 = v6;
      if (!v17) goto label_105beef14;
      v6 = (char (*)[16])&v25[5][8];
      v17 -= 0x58;
    } while (v25[10][8] != '\x01');
    if (v25[6][8] == '\x02') goto label_105beef14;
    v33 = *(unsigned long *)&v25[6][9];
    v34 = *(unsigned long *)&v25[7][1];
    v38 = *(char (*)[16])&v25[7][8];
    v64 = SUB161(v38,0xf);
    v63 = SUB167(v38,8);
    v62 = SUB167(v38,1);
    v58 = (char)((unsigned long)v33 >> 0x38);
    v57 = (char)((unsigned long)v33 >> 0x30);
    v56 = (undefined6)v33;
    v61 = (char)((unsigned long)v34 >> 0x38);
    v60 = (unsigned long)v34 >> 0x30;
    v59 = (undefined6)v34;
    v38 = *v6;
    v54 = SUB161(v38,0xf);
    v53 = SUB166(v38,9);
    v52 = SUB161(v38,8);
    v10 = SUB168(v38,0);
    v55 = v25[6][8];
    v65 = v6;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&v9,&v25[0xb],&v20[v26 * 0xb],&v10);
    if ((v92 == '\x02') || (v40 = *(char *)(v98 + 0x10), v40 == '\x02')) goto label_105beef14;
    v16 = *(unsigned long *)(v98 + 8);
    v42 = (char)((unsigned long)*(unsigned long *)(v98 + 0x11) >> 0x38);
    v41 = (undefined7)*(unsigned long *)(v98 + 0x11);
    v43 = (undefined7)*(unsigned long *)(v98 + 0x19);
    v38 = *(char (*)[16])(v98 + 0x20);
    v46 = SUB168(v38,8);
    v45 = SUB167(v38,1);
    v44 = SUB161(v38,0);
    v38 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(v18,v30);
    v50 = SUB168(v38,8);
    v13 = SUB168(v38,0);
    v11 = (long *)0x1;
    v18 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a0,&v11);
    if (!v18) {
label_105beef04:
      if (v30) // branch-flip
        v82 = '\x02';
      else {
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13root_inode_idB7_(&v12,a0);
        if (v82 != '\x02') goto label_105bef210;
      }
      v18 = *v13;
      *v13 = v18 + -1;
      LORelease();
      if (v18 != 1)
        return NULL;
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v13);
      return NULL;
    }
    v26 = *(unsigned long *)(v18 + 0x28);
    v20 = (long *)*(long *)(v18 + 0x20);
    if (*(unsigned long *)(v18 + 0x18) <= 1) {
      v26 = *(unsigned long *)(v18 + 0x18);
      v20 = (long *)(v18 + 0x20);
    }
    v18 = v26 * 0x58;
    v6 = (char (*)[16])&v20[-0xb];
    do {
      v25 = v6;
      if (!v18) goto label_105beef04;
      v6 = (char (*)[16])&v25[5][8];
      v18 -= 0x58;
    } while (v25[10][8] != '\x01');
    if (v25[6][8] == '\x02') goto label_105beef04;
    v33 = *(unsigned long *)&v25[6][9];
    v34 = *(unsigned long *)&v25[7][1];
    v38 = *(char (*)[16])&v25[7][8];
    v64 = SUB161(v38,0xf);
    v63 = SUB167(v38,8);
    v62 = SUB167(v38,1);
    v58 = (char)((unsigned long)v33 >> 0x38);
    v57 = (char)((unsigned long)v33 >> 0x30);
    v56 = (undefined6)v33;
    v61 = (char)((unsigned long)v34 >> 0x38);
    v60 = (unsigned long)v34 >> 0x30;
    v59 = (undefined6)v34;
    v38 = *v6;
    v54 = SUB161(v38,0xf);
    v53 = SUB166(v38,9);
    v52 = SUB161(v38,8);
    v10 = SUB168(v38,0);
    v55 = v25[6][8];
    v65 = v6;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(&v9,&v25[0xb],&v20[v26 * 0xb],&v10);
    if ((v92 == '\x02') || (*(char *)(v98 + 0x10) == '\x02')) goto label_105beef04;
    v12 = *(unsigned long **)(v98 + 8);
    v84 = (char)((unsigned long)*(unsigned long *)(v98 + 0x11) >> 0x38);
    v83 = (undefined7)*(unsigned long *)(v98 + 0x11);
    v85 = (undefined7)*(unsigned long *)(v98 + 0x19);
    v88 = *(unsigned long *)(v98 + 0x28);
    v87 = (undefined7)((unsigned long)*(unsigned long *)(v98 + 0x20) >> 8);
    v86 = (char)*(unsigned long *)(v98 + 0x20);
    v82 = *(char *)(v98 + 0x10);
label_105bef210:
    v2[8] = v82;
    *(unsigned long *)v2 = (unsigned long)v12;
    memcpy(&v2[9],&v83,7);
    memcpy(&v3[1],&v85,7);
    v3[0] = v84;
    v3[8] = v86;
    memcpy(&v3[9],&v87,7);
    v47 = v88;
    v18 = *v13;
    *v13 = v18 + -1;
    LORelease();
    if (v18 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v13);
    }
    v91 = v41;
    v90 = v40;
    v89 = (undefined7)((unsigned long)v16 >> 8);
    v9 = v16;
    v95 = v45;
    v94 = v44;
    v93 = v43;
    v92 = v42;
    v96 = v46;
    v18 = ((long *)a0)[5] + 0x10;
    v64 = (char)((unsigned long)v18 >> 0x38);
    v63 = (undefined7)v18;
    v65 = NULL;
    v52 = 2;
    v19 = (unsigned long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v10,&v9);
    if (!v19) {
      v39 = 1;
label_105bef348:
      v91 = v41;
      v90 = v40;
      v89 = (undefined7)((unsigned long)v16 >> 8);
      v9 = v16;
      v95 = v45;
      v94 = v44;
      v93 = v43;
      v92 = v42;
      v96 = v46;
      v18 = ((long *)a0)[5] + 0x10;
      v64 = (char)((unsigned long)v18 >> 0x38);
      v63 = (undefined7)v18;
      v65 = NULL;
      v52 = 2;
      v20 = (long *)__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,&v10,&v9);
      v8 = v64;
      v7 = v63;
      v64 = (char)((unsigned long)a0 >> 0x38);
      v5 = v64;
      v63 = SUB87(a0,0);
      v4 = v63;
      if ((v20) && (!(*(unsigned char *)&v20[0x88] & 1))) {
        v24 = v20[0xc];
        v26 = v20[1];
        if (v24 <= 1)
          v26 = v24;
        if (!v26) goto label_105bef3cc;
        v22 = v20[0xd];
        if (v26 <= v22) {
          v64 = v8;
          v63 = v7;
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v22,v26,0x1099310d8);
        }
        v29 = (long *)*v20;
        if (v24 <= 1)
          v29 = v20;
        v30 = &v29[v22 * 0xc];
        v52 = *(char *)&v30[1];
        if (v52 == '\x02') goto label_105bef3cc;
        v10 = (unsigned long *)*v30;
        v33 = *(unsigned long *)((long)v30 + 9);
        v55 = (unsigned long)v33 >> 0x38;
        v54 = (char)((unsigned long)v33 >> 0x30);
        v53 = (undefined6)v33;
        v57 = (char)((unsigned long)*(unsigned long *)((long)v30 + 0x11) >> 0x30);
        v56 = (undefined6)*(unsigned long *)((long)v30 + 0x11);
        v33 = v30[3];
        v60 = (unsigned long)v33 >> 0x38;
        v59 = (undefined6)((unsigned long)v33 >> 8);
        v58 = (char)v33;
        v62 = (undefined7)((unsigned long)v30[4] >> 8);
        v61 = (char)v30[4];
        v67 = SUB161(dat_1099311b0,0xf);
        v66 = SUB167(dat_1099311b0,8);
        v65 = SUB168(dat_1099311b0,0);
        v71 = SUB161(dat_1099311c0,0xf);
        v70 = SUB167(dat_1099311c0,8);
        v69 = SUB161(dat_1099311c0,7);
        v68 = SUB167(dat_1099311c0,0);
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtBX_13InodeLocationEEINtB2_12SpecFromIterBU_INtBX_18PendingCycleBreaksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtBZ_7history12WorktreeFileEE9from_iterBZ_(&v9,&v10);
        v18 = CONCAT71(v89,v9);
        v20 = (long *)CONCAT71(v91,v90);
        v17 = CONCAT71(v93,v92);
      }
      else {
label_105bef3cc:
        v17 = 0;
        v18 = 0;
        v20 = (long *)0x8;
      }
      v10 = (unsigned long *)*(unsigned long *)v2;
      v54 = SUB161(*(unsigned __int128 *)v2,0xf);
      v53 = SUB166(*(unsigned __int128 *)v2,9);
      v52 = SUB161(*(unsigned __int128 *)v2,8);
      v57 = SUB161(*(unsigned __int128 *)v3,7);
      v56 = SUB166(*(unsigned __int128 *)v3,1);
      v55 = SUB161(*(unsigned __int128 *)v3,0);
      v60 = SUB161(*(unsigned __int128 *)v3,0xf);
      v59 = SUB166(*(unsigned __int128 *)v3,9);
      v58 = SUB161(*(unsigned __int128 *)v3,8);
      v62 = (undefined7)((unsigned long)v47 >> 8);
      v61 = (char)v47;
      v63 = v4;
      v64 = v5;
      goto label_105bef3f4;
    }
    a3 = (unsigned long *)v19[1];
    v1 = (unsigned long *)*v19;
    if ((unsigned long *)v19[0xc] <= (unsigned long *)0x1) {
      a3 = (unsigned long *)v19[0xc];
      v1 = v19;
    }
    if (!a3) goto label_105bef838;
    if (a3 != (unsigned long *)0x1) { // branch-flip
      v30 = NULL;
      v18 = ((unsigned long)((long)a3 * 0x60 - 0x60U) >> 5) * -0x5555555555555555;
      v19 = (unsigned long *)0x1;
      v32 = v1;
      v31 = v1;
      do {
        v31 = &v31[0xc];
        if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v32,v31) <= '\0') {
          v30 = v19;
          v32 = v31;
        }
        v19 = (unsigned long *)((long)v19 + 1);
        v18 -= 1;
      } while (v18);
    }
    else {
      v30 = NULL;
    }
    if (v30 < a3) {
      if (*(char *)&v1[(long)v30 * 0xc + 1] != '\x02') // branch-flip
        v39 = v1[(long)v30 * 0xc + 0xb] + 1;
      else {
        v39 = 1;
      }
      goto label_105bef348;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v30,a3,0x109931318);
  v26 = v21;
  v22 = v23;
  v7 = v63;
  v8 = v64;
  v64 = v8;
  v63 = v7;
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v22,v26,0x1099310d8);
}
