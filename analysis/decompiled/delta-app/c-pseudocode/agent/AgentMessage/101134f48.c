// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::AgentMessage>::user::<alloc::string::String>
// Address: 0x101134f48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMCsdNV5Aq88hmr_5agentNtB3_12AgentMessage4userNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(struct_146 *a0,unsigned long *a1)
{
  unsigned long *v1; // x0
  unsigned long v2; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8);
  if (v1) {
    *v1 = 0x8000000000000000;
    v2 = a1[1];
    v1[1] = *a1;
    v1[2] = v2;
    v1[3] = a1[2];
    a0->field_0x0 = 0;
    a0->field_0x28 = 1;
    a0->field_0x30 = v1;
    a0->field_0x38 = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
