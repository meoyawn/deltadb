// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::new
// Address: 0x1010ba6e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE3newCs8hsSsqM5tuH_9delta_app(struct_5 *a0)
{
  struct_4 *v1; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (struct_4 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17b0,8);
  if (v1) {
    v1->field_0x0 = 1;
    v1->field_0x8 = 1;
    v1->field_0x10 = dat_106fe71f0;
    v1->field_0x18 = dat_106fe71f8;
    v1->field_0x20 = 0;
    v1->field_0x728 = 0;
    a0->field_0x0 = (unsigned long *)v1;
    a0->field_0x8 = 0;
    a0->field_0x20 = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
