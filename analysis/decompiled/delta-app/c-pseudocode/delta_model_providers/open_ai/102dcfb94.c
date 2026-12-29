// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::open_ai::OpenAiModelProvider>::fetch_model_catalog
// Address: 0x102dcfb94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider19fetch_model_catalog(void *a0,unsigned long a1,unsigned long a2,void *a3)
{
  long v1; // tmp_ldxn | x8
  struct_68 *v2; // x0
  long *v3; // x21
  unsigned long v4; // x22
  char v5 [16]; // q0 | stack - 0x40
  char v6 [16]; // q0 | stack - 0x50
  unsigned long v7; // d0 | stack - 0x50
  unsigned long v8; // q0 | stack - 0x48
  unsigned long v9; // d1 | stack - 0x40
  unsigned long v10; // q1 | stack - 0x38
  
  v1 = *((long **)a0)[0x1b];
  *((long **)a0)[0x1b] = v1 + 1;
  if (0 <= v1) {
    v5 = *(char (*)[16])((long)a0 + 0xd8);
    v3 = ((long **)a3)[0x4f];
    v1 = *v3;
    *v3 = v1 + 1;
    if (0 <= v1) {
      v6 = *(char (*)[16])((long)a3 + 0x280);
      v1 = *((long **)a3)[0x51];
      *((long **)a3)[0x51] = v1 + 1;
      if (0 <= v1) {
        v4 = ((unsigned long *)a3)[0x52];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = (struct_68 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(600,8);
        if (v2) {
          v7 = SUB168(v6,0);
          v8 = SUB168(v6,8);
          v9 = SUB168(v5,0);
          v10 = SUB168(v5,8);
          v2->field_0x0 = v9;
          v2->field_0x8 = v10;
          v2->field_0x10 = a1;
          v2->field_0x18 = a2;
          v2->field_0x20 = v3;
          v2->field_0x28 = v7;
          v2->field_0x30 = v8;
          v2->field_0x38 = v4;
          v2->field_0x250 = 0;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,600);
      }
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x102dcfc50))(); // jump-as-call
  return;
}
