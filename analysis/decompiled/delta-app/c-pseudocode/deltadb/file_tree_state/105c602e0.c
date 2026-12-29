// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::file_tree_state::FileTree<delta_collections::allocator::ArcAllocator, deltadb::history::WorktreeFile>>::apply_create_text_file_at
// Address: 0x105c602e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE25apply_create_text_file_atB7_(unsigned long a0,char (*a1)[16],unsigned long a2,char (*a3)[16],void *a4) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x490
  char v2 [936]; // stack - 0x420
  long v3; // stack - 0x48 | x8
  long *v4; // stack - 0x40 | stack - 0x488 | x8
  long v5; // tmp_ldxn | x8
  char v6 [16]; // q1 | stack - 0x38 | stack - 0x480 | x9
  unsigned long v7; // d0 | stack - 0x470 | x8
  unsigned long v8; // q0 | stack - 0x468
  unsigned long v9; // d1 | stack - 0x460
  unsigned long v10; // q1 | stack - 0x458
  unsigned long v11; // d0 | stack - 0x450
  unsigned long v12; // q0 | stack - 0x448
  unsigned long v13; // d1 | stack - 0x440
  unsigned long v14; // q1 | stack - 0x438
  char v15 [16]; // q0 | ram 0x106fe71f0 | stack - 0x430
  unsigned long v16; // d0 | stack - 0x78
  unsigned long v17; // q0 | stack - 0x70
  unsigned long v18; // d1 | stack - 0x68
  unsigned long v19; // q1 | stack - 0x60
  unsigned long v20; // stack - 0x58 | x9
  char v21; // stack - 0x50
  unsigned long v22; // stack - 0x38 | stack - 0x480 | x9
  
  v7 = *(unsigned long *)a3[2];
  v8 = *(unsigned long *)&a3[2][8];
  v9 = *(unsigned long *)a3[3];
  v10 = *(unsigned long *)&a3[3][8];
  v11 = *(unsigned long *)a3[4];
  v12 = *(unsigned long *)&a3[4][8];
  v13 = *(unsigned long *)a3[5];
  v14 = *(unsigned long *)&a3[5][8];
  *(unsigned __int128 *)v1 = *a3;
  *(unsigned __int128 *)v6 = a3[1];
  v16 = *(unsigned long *)*a1;
  v17 = ((unsigned long *)*a1)[1];
  v18 = *(unsigned long *)a1[1];
  v19 = *(unsigned long *)&a1[1][8];
  v20 = *(unsigned long *)a1[2];
  memcpy(v2,a4,0x3a8);
  memcpy(&v15,&dat_106fe71f0,0x10);
  v21 = 0;
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12insert_inodeB7_(a0,v1);
  *(unsigned __int128 *)v1 = *a1;
  *(unsigned __int128 *)v6 = a1[1];
  v7 = *(unsigned long *)a1[2];
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&v3,a0,v1);
  if (v3 == -1)
    return;
  if (!v3) {
    *(unsigned long *)v6 = v22;
    *(unsigned long *)&v1[8] = (unsigned long)v4;
    *(unsigned long *)v1 = 1;
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE28upsert_entry_owner_with_kindB7_(a0,v1,a1,a2);
    return;
  }
  v5 = *v4;
  *v4 = v5 + -1;
  LORelease();
  if (v5 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&v4);
  return;
}
