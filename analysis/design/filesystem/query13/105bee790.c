// Generated c pseudocode; not original source.
// Address: 0x105bee790; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB6_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB8_7history12WorktreeFileE12apply_deleteB10_B1Z_EB8_(unsigned long a0,unsigned long a1,unsigned long a2,long a3)
{
  unsigned long v1; // x10 | x11 | x8
  char (*v2)[16]; // tmp
  char v3 [16]; // stack - 0xa8
  char v4 [16]; // q0 | stack - 0x70 | w8 | x2 | x21
  unsigned long v5; // stack - 0xd0 | x8
  long v6; // x0 | x10 | x8
  long *v7; // x0 | x9
  long v8; // x10 | x8
  char (*v9)[16]; // stack - 0x40 | x11
  undefined7 v10; // stack - 0xe8
  char v11; // stack - 0xb8 | stack - 0xe1
  char v12 [15]; // stack - 0xb7 | stack - 0xe0
  char v13; // stack - 0xc8 | w9
  unsigned long v14; // d0 | stack - 0xc7 | stack - 0xf0
  undefined7 v15; // stack - 0xbf | stack - 0xe8
  char v16; // stack - 0xb8 | stack - 0xe1
  char v17 [15]; // stack - 0xb7 | stack - 0xe0
  char v18; // stack - 0x98 | w8
  long v19; // stack - 0x78 | x10
  char v20; // stack - 0x60 | w8
  unsigned long v21; // d0 | stack - 0x5f
  undefined7 v22; // stack - 0x57
  char v23; // stack - 0x50
  char v24 [15]; // stack - 0x4f
  char (*v25)[16]; // stack - 0x40 | x11
  
  if (a3) { // branch-flip
    v6 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a3,a2);
    if (!v6) goto label_105bee934;
    v1 = *(unsigned long *)(v6 + 0x28);
    v7 = (long *)*(long *)(v6 + 0x20);
    if (*(unsigned long *)(v6 + 0x18) <= 1) {
      v1 = *(unsigned long *)(v6 + 0x18);
      v7 = (long *)(v6 + 0x20);
    }
    v8 = v1 * 0x58;
    v9 = (char (*)[16])&v7[-0xb];
    v6 = v8;
    do {
      if (!v6) goto label_105bee934;
      v2 = &v9[10];
      v9 = (char (*)[16])&v9[5][8];
      v6 -= 0x58;
    } while ((*v2)[8] != '\x01');
  }
  else {
    v6 = __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE14entry_for_pathB7_(a0,a2);
    if (!v6) goto label_105bee934;
    v1 = *(unsigned long *)(v6 + 0x28);
    v7 = (long *)*(long *)(v6 + 0x20);
    if (*(unsigned long *)(v6 + 0x18) <= 1) {
      v1 = *(unsigned long *)(v6 + 0x18);
      v7 = (long *)(v6 + 0x20);
    }
    v8 = v1 * 0x58;
    v9 = (char (*)[16])&v7[-0xb];
    v6 = v8;
    do {
      if (!v6) goto label_105bee934;
      v2 = &v9[10];
      v9 = (char (*)[16])&v9[5][8];
      v6 -= 0x58;
    } while ((*v2)[8] != '\x01');
  }
  if (v9[1][0] != '\x02') {
    v21 = *(unsigned long *)&v9[1][1];
    v24._0_15_ = SUB1615(v9[2],1);
    v23 = (char)((unsigned long)*(unsigned long *)&v9[1][9] >> 0x38);
    v22 = (undefined7)*(unsigned long *)&v9[1][9];
    *(unsigned __int128 *)v4 = *v9;
    v20 = v9[1][0];
    v25 = v9;
    __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtB8_6filter6FilterINtNtNtBc_5slice4iter4IterINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtB1O_5delta7DeltaIdEENCNvMsj_B1M_INtB1M_13FileTreeEntryB2L_E11owner_entry0ENCINvNvNtNtNtBa_6traits8iterator8Iterator10max_by_key3keyRB1J_TyNtB1M_7InodeIdENCB3b_s_0E0EB48_4foldTB51_B4W_ENCINvNvB48_6max_by4foldB5D_INvB46_7compareB4W_B51_EE0EB1O_(v3,&v9[5][8],(long)v7 + v8,v4);
    if (v18 != '\x02') {
      v5 = *(unsigned long *)(v19 + 8);
      v13 = *(char *)(v19 + 0x10);
      v14 = *(unsigned long *)(v19 + 0x11);
      v10 = (undefined7)*(unsigned long *)(v19 + 0x19);
      v12._0_15_ = SUB1615(*(char (*)[16])(v19 + 0x20),1);
      v11 = SUB161(*(char (*)[16])(v19 + 0x20),0);
      if (v13 != '\x02') {
        v15 = v10;
        v16 = v11;
        memcpy(&v17,&v12,0xf);
        __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12delete_inodeB7_(v4,a0,&v5,a1);
        if (v4[0] == '\x01')
          return *(unsigned long *)&v4[8];
        return 0;
      }
    }
  }
label_105bee934:
  *(unsigned long *)&v4[8] = (unsigned long)__RNvXs1R_NtCs3D23YHuNlAj_7deltadb9file_treeNtB6_9EntryPathNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  *(unsigned long *)v4 = a2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x10943aa84,v4);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v4);
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs3D23YHuNlAj_7deltadb(v3,v4);
}
