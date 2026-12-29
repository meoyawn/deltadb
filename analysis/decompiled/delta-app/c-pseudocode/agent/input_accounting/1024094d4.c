// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::input_accounting::hash_serializable::<language_model_core::request::LanguageModelRequestTool>
// Address: 0x1024094d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvNtCsdNV5Aq88hmr_5agent16input_accounting17hash_serializableNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolECs9gzNNEMJy83_12delta_runner(struct_14 *a0,unsigned long a1) // return-dupe
{
  long v1; // stack - 0x50 | x1 | x21
  long v2; // stack - 0x50 | x1 | x21
  char *v3; // sp | stack - 0x38 | x8
  long v4; // stack - 0x48 | x0 | x20
  long v5; // stack - 0x48 | x0 | x20
  unsigned long v6; // stack - 0x40
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
  if (!v5)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v2 = 0x80;
  v6 = 0;
  v3 = &v2;
  v4 = __RINvXNvNtCs275vtTs9oZI_19language_model_core7requestsd_1__NtB5_24LanguageModelRequestToolNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs9gzNNEMJy83_12delta_runner(a1,&v3);
  v1 = v2;
  if (v4) { // branch-flip
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
  }
  else {
    v4 = v5;
    if (v2 != -1) {
      __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(a0->field_0x1,v5,v6);
      a0->field_0x0 = 0;
      if (!v1)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      return;
    }
  }
  a0->field_0x8 = v4;
  a0->field_0x0 = 1;
  return;
}
