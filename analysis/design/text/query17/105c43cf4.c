// Generated c pseudocode; not original source.
// Address: 0x105c43cf4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE3newB7_(unsigned long *a0,unsigned long *a1)
{
  char v1 [16]; // q0 | ram 0x106fe71f0 | stack - 0x2690
  unsigned long v2; // d0 | stack - 0x2678
  char v3 [16]; // q0 | ram 0x106fe71f0 | stack - 0x2650 | stack - 0x2690
  unsigned long v4; // x0 | x20
  unsigned long v5; // q0 | stack - 0x2670
  char v6 [16]; // q1 | stack - 0x2668
  unsigned long v7; // stack - 0x2658 | x8
  unsigned long v8; // stack - 0x2640
  unsigned long v9; // d0 | stack - 0x2638
  unsigned long v10; // q0 | stack - 0x2630
  char v11 [16]; // q1 | stack - 0x2628
  char v12; // stack - 0x2618
  char v13 [16]; // q0 | stack - 0x2600 | stack - 0x2610
  char v14 [16]; // q0 | stack - 0x2600 | stack - 0x2610
  unsigned long v15; // stack - 0x25f0
  unsigned int v16; // stack - 0x2238
  unsigned int v17; // stack - 0x2138
  unsigned int v18; // stack - 0x2038
  unsigned long v19; // stack - 0x2030
  unsigned int v20; // stack - 0x1438
  unsigned int v21; // stack - 0x1338
  unsigned long v22; // stack - 0x1030
  
  v22 = 0;
  v19 = 0;
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorE25with_parent_tracking_kindB11_(&v2,1);
  v9 = *a1;
  v10 = a1[1];
  *(unsigned __int128 *)v11 = *(char (*)[16])&a1[2];
  v12 = 1;
  v8 = 0;
  *(unsigned long *)v3 = 1;
  *(unsigned __int128 *)v13 = ZEXT816(0);
  v15 = 0;
  memcpy(&v14,&v13,0x10);
  __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorE9push_withB11_(&v2,v3,1);
  v1 = dat_106fe71f0;
  *a0 = v2;
  a0[1] = v5;
  *(char (*)[16])&a0[2] = *(unsigned __int128 *)v6;
  a0[4] = v7;
  v8 &= 0xffffffff00000000;
  v18 = 0;
  memcpy(&v3,&dat_106fe71f0,0x10);
  a0[5] = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index10FragmentIdNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  a0[6] = 0;
  a0[9] = 0;
  v8 &= 0xffffffff00000000;
  v20 = 0;
  memcpy(&v3,&v1,0x10);
  a0[10] = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_14fragment_index13FragmentAliasNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  a0[0xb] = 0;
  a0[0xe] = 0;
  v8 &= 0xffffffff00000000;
  v21 = 0;
  memcpy(&v3,&v1,0x10);
  a0[0xf] = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_4seal21IndexedSealedIntervalNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  a0[0x10] = 0;
  a0[0x13] = 0;
  v8 &= 0xffffffff00000000;
  v21 = 0;
  memcpy(&v3,&v1,0x10);
  v4 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_4seal21IndexedSealedIntervalNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  v8 &= 0xffffffff00000000;
  v16 = 0;
  memcpy(&v3,&v1,0x10);
  a0[0x14] = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  a0[0x15] = 0;
  a0[0x18] = 0;
  v8 &= 0xffffffff00000000;
  v17 = 0;
  memcpy(&v3,&v1,0x10);
  a0[0x1e] = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_4text11InsertionIdNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v3);
  a0[0x1f] = 0;
  a0[0x22] = 0;
  a0[0x19] = v4;
  a0[0x1a] = 0;
  a0[0x1d] = 0;
  return;
}
