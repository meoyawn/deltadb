// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::open_router::OpenRouterModelProvider>::fetch_model_catalog
// Address: 0x102d88810; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB4_23OpenRouterModelProvider19fetch_model_catalog(void *a0,unsigned long a1,unsigned long a2)
{
  long v1; // tmp_ldxn | x8
  struct_69 *v2; // x0
  char v3 [16]; // q0 | stack - 0x30
  unsigned long v4; // d0 | stack - 0x30
  unsigned long v5; // q0 | stack - 0x28
  
  v1 = *((long **)a0)[0x1f];
  *((long **)a0)[0x1f] = v1 + 1;
  if (0 <= v1) {
    v3 = *(char (*)[16])((long)a0 + 0xf8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = (struct_69 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x248,8);
    if (v2) {
      v4 = SUB168(v3,0);
      v5 = SUB168(v3,8);
      v2->field_0x0 = v4;
      v2->field_0x8 = v5;
      v2->field_0x10 = a1;
      v2->field_0x18 = a2;
      v2->field_0x240 = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x248);
  }
  (*(void *)SoftwareBreakpoint(1,0x102d8888c))(); // jump-as-call
  return;
}
