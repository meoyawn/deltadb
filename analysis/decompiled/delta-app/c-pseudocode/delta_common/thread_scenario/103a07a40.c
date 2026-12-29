// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::thread_scenario::strategies::image_width
// Address: 0x103a07a40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs5yj3heXl1W2_12delta_common15thread_scenario10strategies11image_width(struct_56 *a0)
{
  struct_57 *v1; // x0 | x20
  struct_57 *v2; // x0 | x21
  struct_57 *v3; // x0 | x22
  unsigned long *v4; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (struct_57 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
  if (v1) {
    v1->field_0x0 = 1;
    v1->field_0x8 = 1;
    v1->field_0x10 = 0x10;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (struct_57 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v2) {
      v2->field_0x0 = 1;
      v2->field_0x8 = 1;
      v2->field_0x10 = 0x40;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = (struct_57 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
      if (v3) {
        v3->field_0x0 = 1;
        v3->field_0x8 = 1;
        v3->field_0x10 = 0x167;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v4 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
        if (v4) {
          *v4 = 1;
          v4[1] = 1;
          v4[2] = dat_108298030;
          a0->field_0x0 = 1;
          a0->field_0x8 = (unsigned long *)v1;
          a0->field_0x10 = 1;
          a0->field_0x18 = (unsigned long *)v2;
          a0->field_0x20 = 1;
          a0->field_0x28 = (unsigned long *)v3;
          a0->field_0x30 = 1;
          a0->field_0x38 = v4;
          return;
        }
      }
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
