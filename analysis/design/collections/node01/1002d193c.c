// Generated c pseudocode; not original source.
// Address: 0x1002d193c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs8hsSsqM5tuH_9delta_app(unsigned long *a0)
{
  char v1 [280]; // stack - 0x158
  long v2; // tmp_ldxn | x1 | x22 | x8 | x9
  long *v3; // x19 | x21
  long *v4; // x0 | x19 | x21 | x22 | x23
  long *v5; // x0 | x21 | x23
  long v6; // xzr
  unsigned __int128 v7; // x1:x0
  
  v2 = *(long *)*a0;
  if (v2 == 1)
    *(long *)*a0 = v6;
  v3 = (long *)*a0;
  if (v2 != 1) { // branch-flip
    v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x118);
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
    __RNvXs6_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_5btree11BTreeNodeIdNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v1,&v3[2]);
    memcpy(&v4[2],v1,0x118);
    v2 = *v3;
    *v3 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(a0);
    }
    *a0 = (unsigned long)v4;
  }
  else if (v3[1] != 1) { // branch-flip
    v7 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,0x118);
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
    memcpy(&v4[2],&v3[2],0x118);
    *a0 = (unsigned long)v4;
    if (v3 != (long *)0xffffffffffffffff) {
      v2 = v3[1];
      v3[1] = v2 + -1;
      LORelease();
      if (v2 == 1) {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,0x128,8);
      }
    }
  }
  else {
    *v3 = 1;
    v4 = v3;
  }
  return &v4[2];
}
