// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::custom::CustomProvider>::retire
// Address: 0x102dcf714; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider6retire(void *a0,struct_20 *a1)
{
  long v1; // x22
  long v2; // tmp_ldxn | x21 | x8
  long v3; // x23
  long *v4; // x25 | x8
  long v5; // x26
  unsigned long *v6; // x27
  
  ((char *)a0)[0x158] = 1;
  v2 = ((long *)a0)[10];
  v1 = ((long *)a0)[0xb];
  ((unsigned long *)a0)[0xb] = 0;
  if (v1) {
    v3 = 0;
    do {
      v4 = (long *)(v2 + v3 * 0x48);
      if (*v4)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[1],*v4,1);
      v5 = v4[5];
      if (v5) {
        v6 = (unsigned long *)(v4[4] + 8);
        do {
          if (v6[-1])
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v6,v6[-1],1);
          v6 = &v6[3];
          v5 -= 1;
        } while (v5);
      }
      if (v4[3])
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[4],v4[3] * 0x18,8);
      v3 += 1;
    } while (v3 != v1);
  }
  v4 = *(long **)(unsigned long *)((long)a0 + 0xf0);
  if (v4) {
    v2 = *v4;
    *v4 = v2 + -1;
    LORelease();
    if (v2 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((unsigned long *)((long)a0 + 0xf0));
    }
  }
  ((unsigned long *)a0)[0x1e] = 0;
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models(a0);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(a1->field_0x0,a1->field_0x8,a1->field_0xc); // tail-call
  return;
}
