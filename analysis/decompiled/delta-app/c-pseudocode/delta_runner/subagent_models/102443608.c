// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::subagent_models::resolve_model_selector
// Address: 0x102443608; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models22resolve_model_selector(long *a0,unsigned long a1,char *a2,unsigned long a3,unsigned long a4)
{
  long v1; // d0 | stack - 0x60 | x8
  char *v2; // x1 | x22 | x8 | x9
  long v3; // q0 | stack - 0x58
  long v4; // d1 | stack - 0x50
  long v5; // q1 | stack - 0x48
  
  v2 = a2;
  if (a2[0x18] != '\xff') {
    __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models20exact_subagent_model(&v1,a1,&a2[0x18],a2,a4);
    if (v1) {
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v4;
      a0[3] = v5;
      return;
    }
    v2 = NULL;
  }
  if (a2[0x30] != '\xff')
    v2 = &a2[0x30];
  if (v2) {
    __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry15model_key_by_id(a0,a1,v2,a3,a4); // tail-call
    return;
  }
  *a0 = 0;
  return;
}
