// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::payment_required_error
// Address: 0x103e98624; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdzX1M7stki_21language_models_cloud22payment_required_error(struct_83 *a0,unsigned short a1)
{
  unsigned long v1; // q0 | ram 0x1097813e8
  char *v2; // x0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1);
  if (v2) {
    *(unsigned long *)&v2[0x20] = *(unsigned long *)&s_1082c3220[0x69];
    *(unsigned long *)&v2[0x28] = *(unsigned long *)&s_1082c3220[0x71];
    *(unsigned long *)&v2[0x30] = *(unsigned long *)&s_1082c3220[0x79];
    *(unsigned long *)&v2[0x38] = *(unsigned long *)&s_1082c3220[0x81];
    *(unsigned long *)&v2[0x40] = *(unsigned long *)&s_1082c3220[0x89];
    *(unsigned long *)v2 = *(unsigned long *)&s_1082c3220[0x49];
    *(unsigned long *)&v2[8] = *(unsigned long *)&s_1082c3220[0x51];
    *(unsigned long *)&v2[0x10] = *(unsigned long *)&s_1082c3220[0x59];
    *(unsigned long *)&v2[0x18] = *(unsigned long *)&s_1082c3220[0x61];
    v1 = dat_1097813e8;
    a0->field_0x50 = dat_1097813e0;
    a0->field_0x58 = v1;
    a0->field_0x60 = dat_1097813f0;
    a0->field_0x68 = a1;
    a0->field_0x10 = 0x48;
    a0->field_0x18 = v2;
    a0->field_0x20 = dat_1082c31f0;
    a0->field_0x28 = dat_1082c31f8;
    a0->field_0x48 = 0xffffffff;
    a0->field_0x0 = 7;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
