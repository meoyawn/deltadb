// Generated c pseudocode; not original source.
// Address: 0x105c5d614; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17inode_id_for_pathB7_(unsigned long *a0)
{
  unsigned long v1; // x10 | x11 | x8
  long *v2; // x0
  char v3 [16]; // stack - 0x98
  char v4 [16]; // q0 | stack - 0x60
  long v5; // x0 | x10 | x8
  char (*v6)[16]; // stack - 0x30 | x11
  unsigned long v7; // q0
  unsigned long v8; // d1
  unsigned long v9; // q1
  char v10; // stack - 0x88 | w8
  long v11; // stack - 0x68 | x8
  char v12; // stack - 0x50 | w8
  unsigned long v13; // d0 | stack - 0x4f
  undefined7 v14; // stack - 0x47
  char v15; // stack - 0x40
  char v16 [15]; // stack - 0x3f
  char (*v17)[16]; // stack - 0x30 | x11
  
  v5 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_();
  if (v5) {
    v1 = *(unsigned long *)(v5 + 0x28);
    v2 = (long *)*(long *)(v5 + 0x20);
    if (*(unsigned long *)(v5 + 0x18) <= 1) {
      v1 = *(unsigned long *)(v5 + 0x18);
      v2 = (long *)(v5 + 0x20);
    }
    v5 = v1 * 0x58;
    v17 = (char (*)[16])&v2[-0xb];
    do {
      v6 = v17;
      if (!v5) goto label_105c5d6bc;
      v17 = (char (*)[16])&v6[5][8];
      v5 -= 0x58;
    } while (v6[10][8] != '\x01');
    v12 = v6[6][8];
    if (v12 != '\x02') {
      v13 = *(unsigned long *)&v6[6][9];
      v16._0_15_ = SUB1615(*(char (*)[16])&v6[7][8],1);
      v15 = (char)((unsigned long)*(unsigned long *)&v6[7][1] >> 0x38);
      v14 = (undefined7)*(unsigned long *)&v6[7][1];
      *(unsigned __int128 *)v4 = *v17;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v3,&v6[0xb],&v2[v1 * 0xb],v4);
      if (v10 != '\x02') {
        v7 = *(unsigned long *)(v11 + 0x10);
        v8 = *(unsigned long *)(v11 + 0x18);
        v9 = *(unsigned long *)(v11 + 0x20);
        *a0 = *(unsigned long *)(v11 + 8);
        a0[1] = v7;
        a0[2] = v8;
        a0[3] = v9;
        a0[4] = *(unsigned long *)(v11 + 0x28);
        return;
      }
    }
  }
label_105c5d6bc:
  *(char *)&a0[1] = 2;
  return;
}
