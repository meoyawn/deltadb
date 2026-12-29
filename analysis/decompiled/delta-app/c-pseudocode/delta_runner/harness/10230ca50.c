// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::harness::HarnessRegistry>::retry_acp_connection
// Address: 0x10230ca50; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry20retry_acp_connection(struct_16 *a0,unsigned long a1,unsigned long a2)
{
  long *v1; // stack - 0x40 | x0 | x22
  long *v2; // stack - 0x40 | x0 | x22
  long v3; // x8
  unsigned __int128 v4; // x1:x0
  long v5; // stack - 0x38 | x1
  
  v4 = __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry11acp_harness(a2);
  v5 = SUB168(v4,8);
  v2 = SUB168(v4,0);
  if (!v2) {
    a0->field_0x0 = 1;
    a0->field_0x8 = 0;
    return;
  }
  v1 = v2;
  (**(void **)(v5 + 0x28))(a0,(long)v2 + (*(long *)(v5 + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10,a1,a2);
  v3 = *v2;
  *v2 = v3 + -1;
  if (v3 + -1)
    return;
  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL1_NtCsd3o7nXBhynO_6thread6ThreadQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBO_6result6ResultNtNtCs9gzNNEMJy83_12delta_runner18interactive_shells27InteractiveShellEnvironmentNtCs6SvTSpOxgPN_6anyhow5ErrorEEEL_E9drop_slowB48_(&v1);
  return;
}
