// Generated c pseudocode; not original source.
// Address: 0x1002d8fc0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
long * __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtCsd3o7nXBhynO_6thread8ThreadIdNtNtB2m_10subthreads15ThreadReferenceENtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCs8hsSsqM5tuH_9delta_app(unsigned long *a0)
{
  long *v1; // x0 | x20 | x24
  long v2; // x8
  long *v3; // x24
  unsigned __int128 v4; // x1:x0
  unsigned __int128 v5; // x1:x0
  
  v3 = (long *)*a0;
  if (*v3 != 1) { // branch-flip
    v1 = (long *)__RNvMsd_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtCsd3o7nXBhynO_6thread8ThreadIdNtNtB2s_10subthreads15ThreadReferenceENtNtBI_9allocator11RcAllocatorEE17clone_from_ref_inCs8hsSsqM5tuH_9delta_app(&v3[2]);
    v2 = *v3;
    *v3 = v2 + -1;
    if (!(v2 + -1))
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtCsd3o7nXBhynO_6thread8ThreadIdNtNtB2s_10subthreads15ThreadReferenceENtNtBI_9allocator11RcAllocatorEE9drop_slowB2s_(a0);
  }
  else {
    v1 = v3;
    if (v3[1] == 1) {
      return &v1[2];
    }
    v4 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,0x3720);
    v5 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,0x3720);
    v1 = SUB168(v5,0);
    if (SUB168(v5,8)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v1 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v5,8),v1);
    }
    if (!v1)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(SUB168(v4,0),SUB168(v4,8)); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *v1 = 1;
    v1[1] = 1;
    memcpy(&v1[2],&v3[2],0x3720);
    *v3 = *v3 + -1;
    v3[1] = v3[1] + -1;
  }
  *a0 = (unsigned long)v1;
  return &v1[2];
}
