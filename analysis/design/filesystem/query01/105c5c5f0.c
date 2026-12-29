// Generated c pseudocode; not original source.
// Address: 0x105c5c5f0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14relocate_inodeB7_(unsigned short *a0,void *a1,char (*a2)[16],unsigned long a3,unsigned long *a4)
{
  char (*v1)[16]; // stack - 0x200 | x8
  void *v2; // stack - 0x1f8 | x22
  char v3 [16]; // q0 | ram 0x1099311b0 | stack - 0x260 | x10 | x8 | x9
  char v4 [32]; // stack - 0x238
  char (*v5)[16]; // d0 | stack - 0x200 | x2 | x22 | x8
  char v6 [40]; // stack - 0x150
  char v7 [16]; // q0 | stack - 0x100 | stack - 0xa0
  char v8 [16]; // q0 | stack - 0x180
  char v9 [40]; // stack - 0x128
  char v10 [16]; // q0 | stack - 0xd0
  char v11 [16]; // q0 | stack - 0x100
  long v12; // stack - 0x198 | x8
  void *v13; // q0 | stack - 0x1f8 | x11 | x22
  void *v14; // stack - 0x210 | x26 | x8
  bool v15; // tmpzr | w8 | zr
  unsigned int v16; // w0
  unsigned long *v17; // x0
  long v18; // x0
  unsigned long v19; // stack - 0x208 | x23
  long *v20; // x0 | x24
  void *v21; // stack - 0x210 | x26
  char (*v22)[16]; // stack - 0x218 | x27
  long v23; // d0 | tmp_ldxn | x0 | x1 | x25 | x8 | x9
  char v24 [16]; // q1 | ram 0x1099311c0 | stack - 0x250 | x12
  char (*v25)[16]; // stack - 0x218 | x27 | x8
  unsigned long v26; // stack - 0x208 | x23
  unsigned long v27; // d1 | stack - 0x1f0 | x10 | x9
  long v28; // q1 | stack - 0x1e8 | x9
  unsigned long v29; // d0 | stack - 0x1e0 | stack - 0x248 | x12
  void *v30; // q0 | stack - 0x1d8 | x1 | x21 | x24
  unsigned long v31; // d1 | stack - 0x1d0
  unsigned long v32; // q1 | stack - 0x1c8
  unsigned long v33; // d0 | stack - 0x1c0
  unsigned long v34; // q0 | stack - 0x1b8
  unsigned long v35; // d1 | stack - 0x1b0
  unsigned long v36; // q1 | stack - 0x1a8
  unsigned long v37; // stack - 0x190
  long v38; // stack - 0x188 | x24
  char v39 [16]; // q1 | stack - 0x170
  unsigned long v40; // stack - 0x160 | x8
  char v41 [16]; // q1 | stack - 0xf0
  unsigned long v42; // stack - 0xe0 | x8
  char v43 [16]; // q1 | stack - 0xc0
  unsigned long v44; // stack - 0xb0 | x8
  char v45 [16]; // q1 | stack - 0x90 | stack - 0xf0
  unsigned long v46; // stack - 0x80 | stack - 0xe0 | x8
  long v47; // stack - 0x78 | x8
  unsigned long v48; // stack - 0x70
  
  memcpy(&v3,&dat_1099311b0,0x10);
  memcpy(&v24,&dat_1099311c0,0x10);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE19collect_descendantsB7_(a1,a2,v3);
  v28 = (long)(void *)*(unsigned long *)v3 + *(unsigned long *)&v3[8] + 1;
  v27 = (long)(void *)*(unsigned long *)v3 + 8;
  v23 = *(long *)(void *)*(unsigned long *)v3;
  v13 = (void *)(CONCAT17(-(0 <= v23),CONCAT16(-('\0' <= (char)((unsigned long)v23 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v23 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v23 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v23 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v23 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v23 >> 8)),-('\0' <= (char)v23)))))))) & 0x8080808080808080);
  v5 = (char (*)[16])*(unsigned long *)v3;
  v29 = *(unsigned long *)&v24[8];
  v30 = a1;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v4,&v5);
  v17 = (unsigned long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v4,a2);
  if (v17) { // branch-flip
    v22 = (char (*)[16])*v17;
    v21 = (void *)v17[1];
    v23 = *(long *)v21;
    *(long *)v21 = v23 + 1;
    if (v23 < 0) {
      (*(void *)SoftwareBreakpoint(1,0x105c5cab8))(); // jump-as-call, return-dupe
      return;
    }
    v19 = v17[2];
    v25 = v22;
    v14 = v21;
    v26 = v19;
  }
  else {
    v22 = (char (*)[16])0xffffffffffffffff;
    v25 = (char (*)[16])0xffffffffffffffff;
  }
  v29 = a4[4];
  v30 = (void *)a4[5];
  v31 = a4[6];
  v32 = a4[7];
  v33 = a4[8];
  v34 = a4[9];
  v35 = a4[10];
  v36 = a4[0xb];
  v5 = (char (*)[16])*a4;
  v13 = (void *)a4[1];
  v27 = a4[2];
  v28 = a4[3];
  *(unsigned __int128 *)v8 = *a2;
  *(unsigned __int128 *)v39 = a2[1];
  v40 = *(unsigned long *)a2[2];
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v6,a1,a2);
  v20 = &((long *)a1)[0xf];
  v47 = *v20 + 0x10;
  v48 = 0;
  v7[8] = 2;
  v23 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v7,v8);
  if (__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E14relocate_inode0EB12_((long)a1 + 0x28,v8,&v5)) { // branch-flip
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v9,a1,a2);
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a1,a2,v6,v9);
    *(unsigned __int128 *)v10 = *a2;
    *(unsigned __int128 *)v43 = a2[1];
    v44 = *(unsigned long *)a2[2];
    v47 = ((long *)a1)[5] + 0x10;
    v48 = 0;
    v7[8] = 2;
    v18 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v7,v10);
    if (v18) { // branch-flip
      v16 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v18);
      *(unsigned __int128 *)v11 = *a2;
      *(unsigned __int128 *)v41 = a2[1];
      v42 = *(unsigned long *)a2[2];
      if ((v23 != 0) != v16) {
        if (!(v16 & 1)) goto label_105c5c7e0;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v7,v20,v11);
      }
    }
    else {
      *(unsigned __int128 *)v11 = *a2;
      *(unsigned __int128 *)v41 = a2[1];
      v42 = *(unsigned long *)a2[2];
      if (v23) {
label_105c5c7e0:
        memcpy(&v7,&v11,0x10);
        memcpy(&v45,&v41,0x10);
        v46 = v42;
        __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v10,v20,v7);
      }
    }
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE27revert_pending_cycle_breaksB7_(a1,v3,v4);
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13cycle_membersB7_(&v12,a1,a2);
    if (v38) {
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE16capture_subtreesB7_(a1,v37,v38,v3,v4);
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13resolve_cycleB7_(a1,&v12);
    }
    v28 = (long)(void *)*(unsigned long *)v3 + *(unsigned long *)&v3[8] + 1;
    v27 = (long)(void *)*(unsigned long *)v3 + 8;
    v23 = *(long *)(void *)*(unsigned long *)v3;
    v13 = (void *)(CONCAT17(-(0 <= v23),CONCAT16(-('\0' <= (char)((unsigned long)v23 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v23 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v23 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v23 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v23 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v23 >> 8)),-('\0' <= (char)v23)))))))) & 0x8080808080808080);
    v5 = (char (*)[16])*(unsigned long *)v3;
    v29 = *(unsigned long *)&v24[8];
    v30 = a1;
    __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v7,&v5);
    v20 = (long *)__RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBS_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBS_(v7,a2);
    if (v20) { // branch-flip
      v1 = (char (*)[16])*v20;
      v2 = (void *)v20[1];
      v23 = *(long *)v2;
      *(long *)v2 = v23 + 1;
      if (v23 < 0) {
        (*(void *)SoftwareBreakpoint(1,0x105c5cab8))();
        return;
      }
      v27 = v20[2];
      v5 = v1;
      v13 = v2;
      if (v22 != v1) // branch-flip
        v15 = 0;
      else {
        v15 = v19 == v27 && v21 == v2;
        if ((v21 != v2) && (v19 == v27))
          v15 = memcmp(&v21[0x10],&v2[0x10],v19) == 0;
      }
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE16apply_entry_diffB7_(a1,v3,v4,v7,a3);
      ((unsigned char *)a0)[1] = v15 ^ 1;
      *(char *)a0 = 0;
      v23 = *(long *)v2;
      *(long *)v2 = v23 + -1;
      LORelease();
      if (v23 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v13);
      }
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v7);
    }
    else {
      __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE16apply_entry_diffB7_(a1,v3,v4,v7,a3);
      if (v22 != (char (*)[16])0xffffffffffffffff) { // branch-flip
        *a0 = 0x100;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v7);
      }
      else {
        *a0 = 0;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v7);
      }
    }
    if (!v38) {
      if (v12)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,v12 * 0x28,8);
    }
    if (v25 == (char (*)[16])0xffffffffffffffff) goto label_105c5c9f8;
    v23 = *(long *)v14;
    *(long *)v14 = v23 + -1;
    LORelease();
  }
  else {
    v13 = __RNvXsl_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_7InodeIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    v5 = a2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10943c3c0,&v5);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v5);
    *(unsigned long *)&a0[4] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v7,&v5);
    *(char *)a0 = 1;
    if (v22 == (char (*)[16])0xffffffffffffffff) goto label_105c5c9f8;
    v23 = *(long *)v21;
    *(long *)v21 = v23 + -1;
    LORelease();
  }
  if (v23 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v14);
  }
label_105c5c9f8:
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v4);
  if ((*(unsigned long *)&v3[8]) && (v23 = *(unsigned long *)&v3[8] * 0x29 + 0x31, v23))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v3 + *(unsigned long *)&v3[8] * -0x28 + -0x28,v23,8);
  return;
}
