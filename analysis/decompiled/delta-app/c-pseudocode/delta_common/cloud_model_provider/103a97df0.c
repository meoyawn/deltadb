// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::cloud_model_provider::CloudModelProvider>::new
// Address: 0x103a97df0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs5yj3heXl1W2_12delta_common20cloud_model_providerNtB4_18CloudModelProvider3new(struct_50 *a0,unsigned long a1)
{
  unsigned long v1; // q0 | ram 0x109761808
  unsigned long v2; // d1 | ram 0x109761810
  unsigned long v3; // q1 | ram 0x109761818
  unsigned long v4; // d0 | stack - 0x38
  struct_16 *v5; // x0
  unsigned long v6; // q0 | stack - 0x30
  unsigned long v7; // stack - 0x28 | x8
  
  __RNvMs_NtCs5yj3heXl1W2_12delta_common20cloud_model_providerNtB4_18CloudModelProvider18pending_model_list(&v4,a1);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v5) {
    v5->field_0x0 = 1;
    v5->field_0x8 = 1;
    a0->field_0x0 = v4;
    a0->field_0x8 = v6;
    v3 = dat_109761818;
    v2 = dat_109761810;
    v1 = dat_109761808;
    a0->field_0x18 = dat_109761800;
    a0->field_0x20 = v1;
    a0->field_0x50 = 0;
    a0->field_0x10 = v7;
    a0->field_0x28 = v2;
    a0->field_0x30 = v3;
    *(unsigned short *)a0->field_0x51 = 0x200;
    a0->field_0x38 = (unsigned long *)v5;
    a0->field_0x40 = 0x109762ea0;
    a0->field_0x48 = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
