// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::agent_threads::apply_model_settings
// Address: 0x102350e14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner13agent_threads20apply_model_settings(unsigned long a0,char (*a1)[16])
{
  char v1 [16]; // q0 | stack - 0x70
  char v2 [16]; // q0 | stack - 0x50
  char (*v3)[16]; // x20
  unsigned long v4; // x21
  char v5 [16]; // q1 | stack - 0x60
  char v6 [16]; // q1 | stack - 0x40
  
  v3 = &a1[2];
  v4 = *(unsigned long *)*a1;
  if (*(long *)*v3) {
    *(unsigned __int128 *)v1 = *v3;
    *(unsigned __int128 *)v5 = a1[3];
    if (v4 == 0xfffffffffffffffe) {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9set_model(a0,v3);
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,(unsigned char)a1[4][0]); // tail-call
      return;
    }
    *(unsigned __int128 *)v2 = *a1;
    *(unsigned __int128 *)v6 = a1[1];
    __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector29store_model_thinking_settings(a0,v1,v2);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9set_model(a0,v3);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,(unsigned char)a1[4][0]);
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,(unsigned char)a1[4][0]);
  if (0xfffffffffffffffe <= v4 || !v4)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a1)[1],v4,1); // tail-call
  return;
}
