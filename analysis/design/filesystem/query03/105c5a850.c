// Generated c pseudocode; not original source.
// Address: 0x105c5a850; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12delete_inodeB7_(unsigned short *a0,void *a1,char (*a2)[16],unsigned long a3) // return-dupe x4
{
  char v1 [16]; // q0 | ram 0x1099311b0 | stack - 0x1c0 | stack - 0xa0 | x10 | x8 | x9
  char v2 [16]; // q0 | stack - 0x100 | stack - 0x1c0 | stack - 0x98 | stack - 0xa0 | x10 | x11 | x8
  char v3 [16]; // q0 | stack - 0xd0
  char v4 [32]; // stack - 0x1a0
  char v5 [40]; // stack - 0x150
  char v6 [16]; // q0 | stack - 0x180
  char v7 [40]; // stack - 0x128
  char v8 [16]; // q0 | stack - 0x100
  unsigned int v9; // w0
  long v10; // d0 | x0 | x1 | x25
  long v11; // x0
  long *v12; // x23
  char v13 [16]; // q1 | ram 0x1099311c0 | stack - 0x1b0 | x12
  char v14 [16]; // q1 | stack - 0x170
  unsigned long v15; // stack - 0x160 | x8
  char v16 [16]; // q1 | stack - 0xf0
  unsigned long v17; // stack - 0xe0 | x8
  char v18 [16]; // q1 | stack - 0xc0
  unsigned long v19; // stack - 0xb0 | x8
  char v20 [16]; // q1 | stack - 0x88 | stack - 0x90 | stack - 0xf0 | x10 | x9
  unsigned long v21; // stack - 0x1a8 | stack - 0x80 | stack - 0xe0 | x12 | x8
  void *v22; // stack - 0x78 | x1 | x21 | x23 | x24 | x8
  unsigned long v23; // stack - 0x70
  
  *(unsigned __int128 *)v3 = *a2;
  *(unsigned __int128 *)v18 = a2[1];
  v19 = *(unsigned long *)a2[2];
  v22 = (long)(*(long *)((long)a1 + 0x28) + 0x10);
  v23 = 0;
  v2[8] = 2;
  v10 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v2,v3);
  if ((!v10) || (*(unsigned char *)(v10 + 0x440) & 1)) {
    *a0 = 0;
    return;
  }
  memcpy(&v1,&dat_1099311b0,0x10);
  memcpy(&v13,&dat_1099311c0,0x10);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE19collect_descendantsB7_(a1,a2,v1);
  v10 = *(long *)*(unsigned long *)v1;
  *(unsigned long *)&v2[8] = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
  *(unsigned long *)v2 = *(unsigned long *)v1;
  *(unsigned long *)&v20[8] = *(unsigned long *)v1 + *(unsigned long *)&v1[8] + 1;
  *(unsigned long *)v20 = (unsigned long)(*(unsigned long *)v1 + 8);
  v21 = *(unsigned long *)&v13[8];
  v22 = a1;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v4,v2);
  *(unsigned __int128 *)v6 = *a2;
  *(unsigned __int128 *)v14 = a2[1];
  v15 = *(unsigned long *)a2[2];
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v5,a1,a2);
  v12 = &((long *)a1)[0xf];
  v22 = (void *)(*v12 + 0x10);
  v23 = 0;
  v2[8] = 2;
  v10 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v2,v6);
  if (!__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E22materialize_path_owners2_0EB12_((long *)((long)a1 + 0x28),v6)) {
    *(unsigned long *)&v2[8] = (unsigned long)__RNvXsl_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_7InodeIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
    *(unsigned long *)v2 = (unsigned long)a2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x10943c35c,v2);
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v2);
    *(unsigned long *)&a0[4] = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v3,v2);
    *(char *)a0 = 1;
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v4);
    if (!*(unsigned long *)&v1[8])
      return;
    goto label_105c5aaec;
  }
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v7,a1,a2);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a1,a2,v5,v7);
  *(unsigned __int128 *)v3 = *a2;
  *(unsigned __int128 *)v18 = a2[1];
  v19 = *(unsigned long *)a2[2];
  v22 = (long)(((long *)a1)[5] + 0x10);
  v23 = 0;
  v2[8] = 2;
  v11 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v2,v3);
  if (v11) { // branch-flip
    v9 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v11);
    *(unsigned __int128 *)v8 = *a2;
    *(unsigned __int128 *)v16 = a2[1];
    v17 = *(unsigned long *)a2[2];
    if ((v10 != 0) != v9) {
      if (!(v9 & 1)) goto label_105c5aa48;
      __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v2,v12,v8);
    }
  }
  else {
    *(unsigned __int128 *)v8 = *a2;
    *(unsigned __int128 *)v16 = a2[1];
    v17 = *(unsigned long *)a2[2];
    if (v10) {
label_105c5aa48:
      memcpy(&v2,&v8,0x10);
      memcpy(&v20,&v16,0x10);
      v21 = v17;
      __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v3,v12,v2);
    }
  }
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE27revert_pending_cycle_breaksB7_(a1,v1,v4);
  v10 = *(long *)*(unsigned long *)v1;
  *(unsigned long *)&v2[8] = CONCAT17(-(0 <= v10),CONCAT16(-('\0' <= (char)((unsigned long)v10 >> 0x30)),CONCAT15(-('\0' <= (char)((unsigned long)v10 >> 0x28)),CONCAT14(-('\0' <= (char)((unsigned long)v10 >> 0x20)),CONCAT13(-('\0' <= (char)((unsigned long)v10 >> 0x18)),CONCAT12(-('\0' <= (char)((unsigned long)v10 >> 0x10)),CONCAT11(-('\0' <= (char)((unsigned long)v10 >> 8)),-('\0' <= (char)v10)))))))) & 0x8080808080808080;
  *(unsigned long *)v2 = *(unsigned long *)v1;
  *(unsigned long *)&v20[8] = *(unsigned long *)v1 + *(unsigned long *)&v1[8] + 1;
  *(unsigned long *)v20 = (unsigned long)(*(unsigned long *)v1 + 8);
  v21 = *(unsigned long *)&v13[8];
  v22 = a1;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB19_9file_tree9EntryPathINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB2r_4iter6traits7collect12FromIteratorTB15_B1U_EE9from_iterINtNtNtB3O_8adapters10filter_map9FilterMapINtNtB9_3set4IterB15_ENCNvMsg_B17_INtB17_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB19_7history12WorktreeFileE19capture_inode_paths0EEB19_(v3,v2);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE16apply_entry_diffB7_(a1,v1,v4,v3,a3);
  *a0 = 0x100;
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v3);
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtBT_9file_tree9EntryPathEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBT_(v4);
  if (!*(unsigned long *)&v1[8])
    return;
label_105c5aaec:
  v10 = *(long *)&v1[8] * 0x29 + 0x31;
  if (!v10)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v1 + *(long *)&v1[8] * -0x28 + -0x28,v10,8);
  return;
}
