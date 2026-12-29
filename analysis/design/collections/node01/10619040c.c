// Generated c pseudocode; not original source.
// Address: 0x10619040c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB15_11BTreeNodeIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E10new_clonedB29_(void)
{
  unsigned long v1 [324]; // stack - 0xa40
  unsigned long *v2; // x0 | x19 | x8
  
  v1[0] = 0;
  __RNvXs8_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdENtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB1J_(v1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa30,8);
  if (v2) {
    *v2 = 1;
    v2[1] = 1;
    memcpy(&v2[2],v1,0xa20);
    return v2;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
