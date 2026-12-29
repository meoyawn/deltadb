// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::file_tree_state::FileTree<delta_collections::allocator::ArcAllocator, deltadb::history::WorktreeFile>>::apply_create_text_file_at
// Address: 0x105c602e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE25apply_create_text_file_atB7_(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: *mut [u8; 16], mut a4: *mut ()) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x490
  let mut v2: [u8; 936]; // stack - 0x420
  let mut v3: i64; // stack - 0x48 | x8
  let mut v4: *mut i64; // stack - 0x40 | stack - 0x488 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: [u8; 16]; // q1 | stack - 0x38 | stack - 0x480 | x9
  let mut v7: u64; // d0 | stack - 0x470 | x8
  let mut v8: u64; // q0 | stack - 0x468
  let mut v9: u64; // d1 | stack - 0x460
  let mut v10: u64; // q1 | stack - 0x458
  let mut v11: u64; // d0 | stack - 0x450
  let mut v12: u64; // q0 | stack - 0x448
  let mut v13: u64; // d1 | stack - 0x440
  let mut v14: u64; // q1 | stack - 0x438
  let mut v15: [u8; 16]; // q0 | ram 0x106fe71f0 | stack - 0x430
  let mut v16: u64; // d0 | stack - 0x78
  let mut v17: u64; // q0 | stack - 0x70
  let mut v18: u64; // d1 | stack - 0x68
  let mut v19: u64; // q1 | stack - 0x60
  let mut v20: u64; // stack - 0x58 | x9
  let mut v21: u8; // stack - 0x50
  let mut v22: u64; // stack - 0x38 | stack - 0x480 | x9
  
  v7 = *(a3[2] as *mut u64);
  v8 = *(&mut a3[2][8] as *mut u64);
  v9 = *(a3[3] as *mut u64);
  v10 = *(&mut a3[3][8] as *mut u64);
  v11 = *(a3[4] as *mut u64);
  v12 = *(&mut a3[4][8] as *mut u64);
  v13 = *(a3[5] as *mut u64);
  v14 = *(&mut a3[5][8] as *mut u64);
  v1._0_16_ = *a3;
  v6._0_16_ = a3[1];
  v16 = *(*a1 as *mut u64);
  v17 = *((*a1 as i64 + 8) as *mut u64);
  v18 = *(a1[1] as *mut u64);
  v19 = *(&mut a1[1][8] as *mut u64);
  v20 = *(a1[2] as *mut u64);
  memcpy(v2,a4,0x3a8);
  v15._0_16_ = dat_106fe71f0;
  v21 = 0;
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE12insert_inodeB7_(a0,v1);
  v1._0_16_ = *a1;
  v6._0_16_ = a1[1];
  v7 = *(a1[2] as *mut u64);
  __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE17derive_inode_pathB7_(&mut v3,a0,v1);
  if v3 == -1 {
    return;
  }
  if v3 == 0 {
    v6._0_8_ = v22;
    v1._8_8_ = v4 as u64;
    v1._0_8_ = 1;
    __RNvMsg_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_8FileTreeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtNtB7_7history12WorktreeFileE28upsert_entry_owner_with_kindB7_(a0,v1,a1,a2);
    return;
  }
  v5 = *v4;
  *v4 = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v4);
  return;
}
