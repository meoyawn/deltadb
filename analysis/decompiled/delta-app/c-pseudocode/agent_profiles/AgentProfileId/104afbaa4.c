// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::AgentProfileId>::worker
// Address: 0x104afbaa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCshTRkAf01xzq_14agent_profilesNtB2_14AgentProfileId6worker(void)
{
  unsigned long *v1; // x0 | x20
  unsigned long *v2; // x0 | x20
  long v3; // x1 | x19
  unsigned __int128 v4; // x1:x0
  
  v4 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
  v3 = SUB168(v4,8);
  v2 = SUB168(v4,0);
  v1 = v2;
  if (v3) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,v2);
  }
  if (!v1)
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *v1 = 1;
  v1[1] = 1;
  *(unsigned int *)&v1[2] = 0x6b726f77;
  ((unsigned short *)v1)[10] = 0x7265;
  return;
}
