// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::ImageSources>::iter
// Address: 0x105200734; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_Csd3o7nXBhynO_6threadNtB5_12ImageSources4iter(unsigned long *a0,struct_3 *a1)
{
  struct_3 *v1; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (struct_3 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v1) {
    v1->field_0x0 = a1->field_0x0 + 0x10;
    v1->field_0x8 = 0;
    *a0 = 1;
    a0[1] = (unsigned long)v1;
    a0[2] = 1;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (struct_3 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
    if (v1) {
      v1->field_0x0 = a1->field_0x8 + 0x10;
      v1->field_0x8 = 0;
      a0[3] = 1;
      a0[4] = (unsigned long)v1;
      a0[5] = 1;
      a0[6] = (unsigned long)a1;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
