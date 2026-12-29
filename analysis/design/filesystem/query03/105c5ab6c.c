// Generated c pseudocode; not original source.
// Address: 0x105c5ab6c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12insert_inodeB7_(void *a0,long *a1) // return-dupe x2
{
  char (*v1)[16]; // x19
  long *v2; // x1 | x22 | x8
  unsigned char v3; // w9
  char v4 [16]; // q0 | stack - 0x990
  char v5 [40]; // stack - 0x968
  char v6 [16]; // q0 | stack - 0x4d0
  char v7 [1088]; // stack - 0x918
  char v8 [16]; // q0 | stack - 0x937 | stack - 0x940
  char v9 [16]; // q0 | stack - 0x80
  long v10; // x0 | x23
  unsigned long v11; // x0
  unsigned long v12; // x0 | x1 | x24 | x8 | x9
  unsigned long v13; // x8
  char (*v14)[16]; // x8
  long *v15; // x20
  char v16 [16]; // q1 | stack - 0x980
  long v17; // stack - 0x970 | x8
  unsigned long v18; // d1 | stack - 0x930
  unsigned long v19; // q1 | stack - 0x928
  unsigned long v20; // stack - 0x920 | x8
  char v21; // stack - 0x4d8 | w8
  char v22 [16]; // q1 | stack - 0x4c0
  long v23; // stack - 0x4b0 | x8
  long v24; // stack - 0x4a8 | x8
  unsigned long v25; // stack - 0x4a0
  char v26 [16]; // q1 | stack - 0x70
  long v27; // stack - 0x60 | x8
  
  v1 = (char (*)[16])&a1[0x83];
  v17 = a1[0x87];
  *(unsigned __int128 *)v4 = *v1;
  *(unsigned __int128 *)v16 = *(char (*)[16])&a1[0x85];
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE20child_edge_for_inodeB7_(v5,a0,&a1[0x83]);
  v15 = &((long *)a0)[0xf];
  v24 = *v15 + 0x10;
  v25 = 0;
  v6[8] = 2;
  v10 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getBX_E0EB11_(0,v6,v4);
  if (!(*(unsigned char *)&a1[0x88] & 1)) {
    v13 = a1[0xc];
    v12 = a1[1];
    if (v13 <= 1)
      v12 = v13;
    if (v12) {
      v11 = a1[0xd];
      if (v12 <= v11)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v11,v12,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v2 = (long *)*a1;
      if (v13 <= 1)
        v2 = a1;
      v14 = (char (*)[16])&v2[v11 * 0xc];
      v3 = (*v14)[8];
      if (v3 == 2) goto label_105c5ac30;
      if (((*(int *)v14[2] != *(int *)&a1[0x87]) || (*(long *)*v14 != *(long *)*v1)) || (v3 != *(unsigned char *)&a1[0x84])) {
label_105c5ad84:
        *(unsigned __int128 *)v8 = *v14;
        v18 = *(unsigned long *)v14[1];
        v19 = *(unsigned long *)&v14[1][8];
        v20 = *(unsigned long *)v14[2];
      }
      else {
        if (v3 & 1) { // branch-flip
          if (*(long *)&v14[1][1] != *(long *)((long)a1 + 0x429) || *(long *)&(*v14)[9] != *(long *)((long)a1 + 0x421)) goto label_105c5ad84;
        }
        else if ((*(long *)&(*v14)[9] != *(long *)((long)a1 + 0x421) || *(long *)&v14[1][1] != *(long *)((long)a1 + 0x429)) || *(int *)&v14[1][9] != *(int *)((long)a1 + 0x431)) goto label_105c5ad84;
label_105c5ac30:
        v8[8] = 2;
      }
      goto label_105c5ac40;
    }
  }
  v8[8] = 2;
label_105c5ac40:
  v12 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(a1);
  memcpy(v6,a1,0x448);
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtB11_7history12WorktreeFileENtNtB7_9allocator12ArcAllocatorE6upsertB11_(v7,(long)a0 + 0x28,v6);
  if (v21 != '\x02')
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb15file_tree_state5InodeNtNtBG_7history12WorktreeFileEEBG_(v7);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17update_child_edgeB7_(a0,v1,v5,v8);
  *(unsigned __int128 *)v9 = *v1;
  *(unsigned __int128 *)v26 = *(char (*)[16])&a1[0x85];
  v27 = a1[0x87];
  if ((unsigned int)(v10 != 0) == (unsigned int)v12)
    return;
  if (v12 & 1) {
    __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB7_9allocator12ArcAllocatorE6upsertB10_(v6,v15,v9);
    return;
  }
  *(unsigned __int128 *)v6 = *v1;
  *(unsigned __int128 *)v22 = *(char (*)[16])&a1[0x85];
  v23 = a1[0x87];
  __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state7InodeIdNtNtB8_9allocator12ArcAllocatorE6removeINtNtCs8Mbv00yxnRz_4core6option6OptionBX_EEB11_(v7,v15,v6);
  return;
}
