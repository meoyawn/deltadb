// Generated c pseudocode; not original source.
// Address: 0x105c5be6c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13root_inode_idB7_(unsigned long *a0,unsigned long a1) // return-dupe
{
  unsigned long v1; // x10 | x11 | x8
  char v2; // w9
  long *v3; // x0
  char (*v4)[16]; // stack - 0x50 | x11
  unsigned long v5; // stack - 0xd0
  char v6 [16]; // stack - 0xb8
  char v7 [16]; // q0 | stack - 0x80
  long *v8; // stack - 0xc8 | x0 | x20
  long *v9; // stack - 0xc8 | x0 | x20
  long v10; // tmp_ldxn | x0 | x10 | x8
  char (*v11)[16]; // stack - 0x50 | x11
  unsigned long v12; // q0
  unsigned __int128 v13; // x1:x0
  unsigned long v14; // stack - 0xc0 | x1
  char v15; // stack - 0xa8 | w8
  long v16; // stack - 0x88 | x8
  char v17; // stack - 0x70 | w8
  unsigned long v18; // d0 | stack - 0x6f
  undefined7 v19; // stack - 0x67
  char v20; // stack - 0x60
  char v21 [15]; // stack - 0x5f
  char (*v22)[16]; // stack - 0x50 | x11
  
  v13 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(1,0);
  v14 = SUB168(v13,8);
  v9 = SUB168(v13,0);
  v5 = 1;
  v8 = v9;
  v10 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,&v5);
  if (v10) {
    v1 = *(unsigned long *)(v10 + 0x28);
    v3 = (long *)*(long *)(v10 + 0x20);
    if (*(unsigned long *)(v10 + 0x18) <= 1) {
      v1 = *(unsigned long *)(v10 + 0x18);
      v3 = (long *)(v10 + 0x20);
    }
    v10 = v1 * 0x58;
    v4 = (char (*)[16])&v3[-0xb];
    do {
      v11 = v4;
      if (!v10) {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("file tree should have a root directorycreated entry path has no parentnon-root entry path has no parentnon-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x26,0x1099314e0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v4 = (char (*)[16])&v11[5][8];
      v10 -= 0x58;
    } while (v11[10][8] != '\x01');
    if (v11[6][8] != '\x02') {
      v18 = *(unsigned long *)&v11[6][9];
      v21._0_15_ = SUB1615(*(char (*)[16])&v11[7][8],1);
      v20 = (char)((unsigned long)*(unsigned long *)&v11[7][1] >> 0x38);
      v19 = (undefined7)*(unsigned long *)&v11[7][1];
      *(unsigned __int128 *)v7 = *v4;
      v17 = v11[6][8];
      v22 = v4;
      __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v6,&v11[0xb],&v3[v1 * 0xb],v7);
      if ((v15 != '\x02') && (v2 = *(char *)(v16 + 0x10), v2 != '\x02')) {
        *a0 = *(unsigned long *)(v16 + 8);
        *(char *)&a0[1] = v2;
        v12 = *(unsigned long *)(v16 + 0x19);
        *(unsigned long *)((long)a0 + 9) = *(unsigned long *)(v16 + 0x11);
        *(unsigned long *)((long)a0 + 0x11) = v12;
        *(char (*)[16])&a0[3] = *(char (*)[16])(v16 + 0x20);
        v10 = *v9;
        *v9 = v10 + -1;
        LORelease();
        if (v10 != 1)
          return;
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v8);
        return;
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("file tree should have a root directorycreated entry path has no parentnon-root entry path has no parentnon-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x26,0x1099314e0);
}
