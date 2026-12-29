// Generated c pseudocode; not original source.
// Address: 0x105c5bfc0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14birth_locationB7_(unsigned long *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long *a4) // return-dupe x3
{
  unsigned long v1; // x10 | x11 | x8
  char v2; // stack - 0x138 | w27
  long *v3; // x0
  unsigned long *v4; // x0 | x23 | x25
  char (*v5)[16]; // stack - 0x70 | x11
  unsigned long v6; // stack - 0x150 | x1 | x25
  unsigned long v7; // stack - 0x118
  char v8 [16]; // stack - 0xd8
  char v9 [16]; // q0 | stack - 0xa0
  unsigned long v10; // stack - 0x140 | x28 | x9
  long *v11; // stack - 0x110 | x0 | x23
  long v12; // tmp_ldxn | x0 | x1 | x10 | x24 | x8
  unsigned long *v13; // x0 | x23 | x25
  unsigned long v14; // x1 | x21
  char v15; // w8
  char (*v16)[16]; // stack - 0x70 | x11
  long *v17; // stack - 0x110 | x0 | x23
  unsigned long v18; // q0 | stack - 0x140 | x28 | x9
  unsigned long v19; // d1
  unsigned long v20; // q1
  unsigned __int128 v21; // x1:x0
  unsigned __int128 v22; // x1:x0
  unsigned __int128 v23; // x1:x0
  unsigned long v24; // stack - 0x148 | x2 | x23
  char v25; // stack - 0x138 | w27
  unsigned long v26; // d0 | stack - 0x137
  undefined7 v27; // stack - 0x12f
  char v28; // stack - 0x128
  undefined7 v29; // stack - 0x127
  unsigned long v30; // q0 | stack - 0x120
  unsigned long v31; // stack - 0x108 | x1
  unsigned long v32; // d0 | stack - 0x100 | stack - 0x137
  undefined7 v33; // stack - 0x12f | stack - 0xf8
  char v34; // stack - 0x128 | stack - 0xf1
  undefined7 v35; // stack - 0x127 | stack - 0xf0
  unsigned long v36; // q0 | stack - 0x120 | stack - 0xe9
  char v37; // stack - 0xc8 | w8
  long v38; // stack - 0xa8 | x8
  char v39; // stack - 0x90 | w8
  unsigned long v40; // d0 | stack - 0x8f
  undefined7 v41; // stack - 0x87
  char v42; // stack - 0x80
  char v43 [15]; // stack - 0x7f
  char (*v44)[16]; // stack - 0x70 | x11
  
  v6 = a2;
  v24 = a3;
  v21 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(a2,a3);
  v14 = SUB168(v21,8);
  if (!SUB168(v21,0)) {
    v15 = 0xff;
label_105c5c1b4:
    *(char *)&a0[1] = v15;
    return;
  }
  v22 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath6parent(a2,a3);
  if (!SUB168(v22,0)) {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v9);
    *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb("created entry path has no parentnon-root entry path has no parentnon-root entry path has no basenamerelocated child inode not foundrelocated child is not located under its parentcoalesced inodes must both be directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination and source slices have different lengthsstored seal boundaries must resolve in their fragment indexalias summary covering at least one item must have max_source_endSealedIntervalKeystartseal_idinterval_indexinternal error: entered unreachable codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded - unbounded is invalidunbounded - unbounded is invalidderived file tree entries should have a visible ownerInodeIdordinalStartfragment_idEnd",0x20,v9);
    v15 = 0xfe;
    goto label_105c5c1b4;
  }
  v23 = __RNvXs2_NtCsbDOmPPY3Dh7_4path8abs_pathINtNtCshxvaOLs88l5_5alloc4sync3ArcNtB5_7AbsPathEINtNtCs8Mbv00yxnRz_4core7convert4FromRB17_E4from(SUB168(v22,0),SUB168(v22,8));
  v31 = SUB168(v23,8);
  v17 = SUB168(v23,0);
  v7 = 1;
  v11 = v17;
  v12 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a1,&v7);
  if (v12) { // branch-flip
    v1 = *(unsigned long *)(v12 + 0x28);
    v3 = (long *)*(long *)(v12 + 0x20);
    if (*(unsigned long *)(v12 + 0x18) <= 1) {
      v1 = *(unsigned long *)(v12 + 0x18);
      v3 = (long *)(v12 + 0x20);
    }
    v12 = v1 * 0x58;
    v5 = (char (*)[16])&v3[-0xb];
    do {
      v16 = v5;
      if (!v12) goto label_105c5c0e8;
      v5 = (char (*)[16])&v16[5][8];
      v12 -= 0x58;
    } while (v16[10][8] != '\x01');
    if (v16[6][8] == '\x02') goto label_105c5c0e8;
    v40 = *(unsigned long *)&v16[6][9];
    v43._0_15_ = SUB1615(*(char (*)[16])&v16[7][8],1);
    v42 = (char)((unsigned long)*(unsigned long *)&v16[7][1] >> 0x38);
    v41 = (undefined7)*(unsigned long *)&v16[7][1];
    *(unsigned __int128 *)v9 = *v5;
    v39 = v16[6][8];
    v44 = v5;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v8,&v16[0xb],&v3[v1 * 0xb],v9);
    if ((v37 == '\x02') || (v2 = *(char *)(v38 + 0x10), v2 == '\x02')) goto label_105c5c0e8;
    v10 = *(unsigned long *)(v38 + 8);
    v26 = *(unsigned long *)(v38 + 0x11);
    v27 = (undefined7)*(unsigned long *)(v38 + 0x19);
    v30 = *(unsigned long *)(v38 + 0x28);
    v29 = (undefined7)((unsigned long)*(unsigned long *)(v38 + 0x20) >> 8);
    v28 = (char)*(unsigned long *)(v38 + 0x20);
    v25 = v2;
  }
  else {
label_105c5c0e8:
    if ((SUB168(v22,8)) || (__RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE13root_inode_idB7_(&v10,a1), v2 = v25, v25 == '\x02')) goto label_105c5c1ec;
  }
  v18 = v10;
  v32 = v26;
  v33 = v27;
  v36 = v30;
  v35 = v29;
  v34 = v28;
  v12 = *v17;
  *v17 = v12 + -1;
  LORelease();
  if (v12 == 1) {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v11);
  }
  v22 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v14);
  v12 = SUB168(v22,8);
  v13 = SUB168(v22,0);
  v4 = v13;
  if (v12) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,v13);
  }
  if (v4) {
    *v4 = 1;
    v4[1] = 1;
    memcpy(&v4[2],SUB168(v21,0),v14);
    *a0 = v18;
    *(char *)&a0[1] = v2;
    *(unsigned long *)((long)a0 + 9) = v32;
    *(unsigned long *)((long)a0 + 0x11) = CONCAT17(v34,v33);
    a0[3] = CONCAT71(v35,v34);
    a0[4] = v36;
    v18 = a4[1];
    v19 = a4[2];
    v20 = a4[3];
    a0[5] = *a4;
    a0[6] = v18;
    a0[7] = v19;
    a0[8] = v20;
    a0[9] = (unsigned long)v4;
    a0[10] = v14;
    a0[0xb] = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v13,v12);
  v17 = NULL;
label_105c5c1ec:
  *(unsigned long *)&v9[8] = (unsigned long)__RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathNtB6_5Debug3fmtCs3D23YHuNlAj_7deltadb;
  *(unsigned long *)v9 = (unsigned long)&v6;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10943c378,v9);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v9);
  *a0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v8,v9);
  *(char *)&a0[1] = 0xfe;
  v12 = *v17;
  *v17 = v12 + -1;
  LORelease();
  if (v12 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v11);
  return;
}
