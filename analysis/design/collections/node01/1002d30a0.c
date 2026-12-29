// Generated c pseudocode; not original source.
// Address: 0x1002d30a0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_5btree9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB15_11BTreeNodeIdENtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(unsigned long *a0)
{
  unsigned long v1 [324]; // stack - 0xa60
  long v2; // tmp_ldxn | x1 | x22 | x8 | x9
  long *v3; // x19 | x21
  long *v4; // x0 | x19 | x21 | x22 | x23
  long *v5; // x0 | x21 | x23
  long v6; // xzr
  unsigned __int128 v7; // x1:x0
  
  v1[0] = 0;
  v2 = *(long *)*a0;
  if (v2 == 1)
    *(long *)*a0 = v6;
  v3 = (long *)*a0;
  if (v2 != 1) { // branch-flip
    v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0xa20);
    v2 = SUB168(v7,8);
    v5 = SUB168(v7,0);
    v4 = v5;
    if (v2) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v2,v5);
    }
    if (!v4)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v4 = 1;
    v4[1] = 1;
    __RNvXs8_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_9BTreeNodeINtNtB7_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_11BTreeNodeIdENtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v1,&v3[2]);
    memcpy(&v4[2],v1,0xa20);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(a0);
    }
    *a0 = (unsigned long)v4;
  }
  else if (v3[1] != 1) { // branch-flip
    v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0xa20);
    v2 = SUB168(v7,8);
    v5 = SUB168(v7,0);
    v4 = v5;
    if (v2) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v2,v5);
    }
    if (!v4) {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v2);
    }
    *v4 = 1;
    v4[1] = 1;
    memcpy(&v4[2],&v3[2],0xa20);
    *a0 = (unsigned long)v4;
    if (v3 != (long *)0xffffffffffffffff) {
      v2 = v3[1];
      v3[1] = v2 + -1;
      LORelease();
      if (v2 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,0xa30,8);
      }
    }
  }
  else {
    *v3 = 1;
    v4 = v3;
  }
  return &v4[2];
}
