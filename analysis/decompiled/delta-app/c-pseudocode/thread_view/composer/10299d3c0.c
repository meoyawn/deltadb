// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::composer::select_model_error_report
// Address: 0x10299d3c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8IpwkmZUuEM_11thread_view8composer25select_model_error_report(void *a0)
{
  char v1 [176]; // stack - 0x1a0
  char v2 [16]; // q0 | stack - 0x58
  long v3; // stack - 0xf0 | x8
  struct_16 *v4; // x0 | x20
  unsigned long *v5; // x8
  long v6; // stack - 0xe8 | x8
  long v7; // stack - 0xe0 | x22 | x8
  char v8; // stack - 0x78
  char v9 [16]; // d0 | q0 | stack - 0x58 | stack - 0x70
  unsigned long v10; // stack - 0x48 | stack - 0x60 | x8 | x9
  unsigned long v11; // stack - 0x48 | x8
  
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECs8IpwkmZUuEM_11thread_view(v1,(char *)0x107e51b2f,0x28,0x109651478);
  v8 = 0;
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v2,(char *)0x107e51b57,0xc);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v4) {
    v4->field_0x0 = 1;
    v4->field_0x8 = 1;
    memcpy(&v9,&v2,0x10);
    v10 = v11;
    if (v7 == v3)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&v3);
    v5 = (unsigned long *)(v6 + v7 * 0x28);
    *v5 = *(unsigned long *)v9;
    v5[1] = *(unsigned long *)&v9[8];
    v5[2] = v10;
    v5[3] = (unsigned long)v4;
    v5[4] = 0x109643b68;
    v7 += 1;
    memcpy(a0,v1,0x130);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
