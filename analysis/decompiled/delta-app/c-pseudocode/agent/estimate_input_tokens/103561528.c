// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::estimate_input_tokens
// Address: 0x103561528; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvCsdNV5Aq88hmr_5agent21estimate_input_tokens(unsigned long a0)
{
  unsigned long v1; // x8
  char v2 [16]; // x1 | x19
  long v3; // stack - 0x40 | x1
  char *v4; // sp | stack - 0x28 | x8
  long v5; // stack - 0x38 | x0 | x19 | x8
  char v6 [16]; // x19 | x1:x0
  long v7; // stack - 0x38 | x0 | x8
  long v8; // stack - 0x30 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
  if (!v7)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v3 = 0x80;
  v8 = 0;
  v4 = &v3;
  v5 = __RINvXNvNtCs275vtTs9oZI_19language_model_core7requestsp_1__NtB5_20LanguageModelRequestNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsdNV5Aq88hmr_5agent(a0,&v4);
  if (v5) { // branch-flip
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
  }
  else {
    v5 = v7;
    if (v3 != -1) {
      v1 = v8 + 3;
      if (v3)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
      *(unsigned long *)&v2[8] = 0;
      *(unsigned long *)v2 = v1 >> 2;
      return *(unsigned __int128 *)v2 << 0x40;
    }
  }
  *(unsigned long *)&v6[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCsdNV5Aq88hmr_5agent(v5);
  *(unsigned long *)v6 = 1;
  return *(unsigned __int128 *)v6;
}
