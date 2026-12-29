// Generated c pseudocode; not original source.
// Address: 0x105c5fea4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE24materialize_path_deletedB7_(void *a0,unsigned long a1,unsigned long a2,int a3) // early-return x2, ite-dedupe
{
  unsigned long *******v1; // stack - 0x1d8 | x10
  long v2; // stack - 0x1f8
  unsigned long *******v3; // stack - 0x1d8 | x10
  char v4 [16]; // q0 | stack - 0x180 | stack - 0xd0 | w8 | x0 | x19
  char v5 [16]; // q0 | stack - 0x100 | stack - 0x180 | stack - 0xa0
  long *v6 [2]; // stack - 0x1f0 | x8
  char v7 [16]; // q0 | stack - 0x100 | stack - 0x180
  char v8 [40]; // stack - 0x150
  char v9 [16]; // q0 | stack - 0x100 | stack - 0x180
  char v10 [40]; // stack - 0x128
  unsigned int v11; // w0
  long v12; // x0 | x21
  long v13; // x0
  undefined8 v14; // stack - 0xc8 | x0 | x19
  char (*v15)[16]; // x20 | x22
  long v16; // tmp_ldxn | x22 | x25 | x8
  unsigned long *******v17; // stack - 0x1d8 | x10 | x24
  unsigned __int128 v18; // x1:x0
  unsigned long v19; // stack - 0x1e0 | x8 | x9
  unsigned long v20; // stack - 0x1d0 | stack - 0x1e0 | x11 | x8 | x9
  char v21 [16]; // q1 | stack - 0x170 | stack - 0xf0
  unsigned long ******v22; // stack - 0x160 | stack - 0xe0 | x8
  char v23 [16]; // q1 | stack - 0x170 | stack - 0xf0
  unsigned long ******v24; // stack - 0x160 | stack - 0xe0 | x8
  char v25 [16]; // q1 | stack - 0x170 | stack - 0xc0
  unsigned long ******v26; // stack - 0x160 | stack - 0xb0 | x8
  char v27 [16]; // q1 | stack - 0x170 | stack - 0x90 | stack - 0xf0
  unsigned long ******v28; // stack - 0x160 | stack - 0x80 | stack - 0xe0 | x8
  long v29; // stack - 0x78 | x8
  unsigned long v30; // stack - 0x70
  
  v1 = v17;
  v18 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_();
  if (!SUB168(v18,0))
    return 0;
  __RNvXsi_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(&v2,SUB168(v18,0),SUB168(v18,8));
  v17 = v3;
  if (v19 <= 1) {
    v20 = v19;
    v17 = (unsigned long *******)&v3;
  }
  if (a3) { // branch-flip
    for (v16 = v20 * 0x58; v15 = (char (*)[16])&v1[1], v16; v16 = v16 + -0x58) {
      if (*(unsigned char *)&v17[10] & 1) {
        *(unsigned __int128 *)v5 = *v15;
        *(unsigned __int128 *)v27 = v15[1];
        v28 = *(unsigned long *******)v15[2];
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12delete_inodeB7_(v4,a0,v5,a2);
        if (v4[0] & 1) {
          v14 = *(unsigned long *)&v4[8];
          v16 = *v6[0];
          *v6[0] = v16 + -1;
          LORelease();
          if (v16 == 1) {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v6);
          }
          if (v19 <= 1)
            return v14;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v19 * 0x58,8); // return-dupe
          return v14;
        }
      }
      v17 = &v17[0xb];
      v1 = (unsigned long *******)v15[5];
    }
  }
  else {
    for (v16 = v20 * 0x58; v15 = (char (*)[16])&v1[1], v16; v16 = v16 + -0x58) {
      if (*(unsigned char *)&v17[10] & 1) {
        *(unsigned __int128 *)v9 = *v15;
        *(unsigned __int128 *)v21 = v15[1];
        v22 = *(unsigned long *******)v15[2];
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v8,a0,v9);
        v29 = ((long *)a0)[0xf] + 0x10;
        v30 = 0;
        v5[8] = 2;
        v12 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v5,v9);
        if (__RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE6updateNtB10_7InodeIduNCNvMsg_B10_INtB10_8FileTreeB2g_B1L_E22materialize_path_owners2_0EB12_((long)a0 + 0x28,v9) & 1) {
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v10,a0,v9);
          __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a0,v9,v8,v10);
          memcpy(&v4,&v9,0x10);
          memcpy(&v25,&v21,0x10);
          v26 = v22;
          v29 = ((long *)a0)[5] + 0x10;
          v30 = 0;
          v5[8] = 2;
          v13 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB12_7history12WorktreeFileENtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getNtB10_7InodeIdE0EB12_(0,v5,v4);
          if (v13) { // branch-flip
            v11 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(v13);
            memcpy(&v7,&v9,0x10);
            memcpy(&v23,&v21,0x10);
            v24 = v22;
            if ((v12 != 0) != v11) {
              if (!(v11 & 1)) goto label_105c600fc;
              __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v5,(long)a0 + 0x78,v7);
            }
          }
          else {
            memcpy(&v7,&v9,0x10);
            memcpy(&v23,&v21,0x10);
            v24 = v22;
            if (v12) {
label_105c600fc:
              memcpy(&v5,&v9,0x10);
              memcpy(&v27,&v21,0x10);
              v28 = v22;
              memcpy(&v7,&v9,0x10);
              memcpy(&v23,&v21,0x10);
              v24 = v22;
              __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v4,(long)a0 + 0x78,v5);
            }
          }
        }
        *(unsigned __int128 *)v5 = *v15;
        *(unsigned __int128 *)v27 = v15[1];
        v28 = *(unsigned long *******)v15[2];
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17remove_path_ownerB7_(a0,a1,v5);
      }
      v17 = &v17[0xb];
      v1 = (unsigned long *******)v15[5];
    }
  }
  v16 = *v6[0];
  *v6[0] = v16 + -1;
  LORelease();
  if (v16 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(v6);
  }
  v14 = 0;
  if (v19 <= 1)
    return 0;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v19 * 0x58,8);
  return v14;
}
