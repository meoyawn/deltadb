// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::LocalTurnsHost>::build_thread_resolver
// Address: 0x1015d8fb8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21build_thread_resolver(long a0)
{
  unsigned long v1; // d0 | stack - 0x50
  unsigned long *v2; // x0
  long v3; // tmp_ldxn | x8 | x9
  long *v4; // x19
  unsigned long v5; // x20
  long *v6; // x21
  unsigned long v7; // q0 | stack - 0x48
  unsigned long v8; // d1 | stack - 0x40
  unsigned long v9; // q1 | stack - 0x38
  
  v3 = **(long **)(a0 + 0x14a0);
  **(long **)(a0 + 0x14a0) = v3 + 1;
  if (v3 != -1) {
    v5 = *(unsigned long *)(a0 + 0x14a0);
    v6 = *(long **)(a0 + 0x13f8);
    v4 = *(long **)(a0 + 0x1400);
    v3 = *v6;
    *v6 = v3 + 1;
    if (v3 != -1) {
      if (v4) {
        v3 = *v4;
        *v4 = v3 + 1;
        if (v3 < 0) {
          (*(void *)SoftwareBreakpoint(1,0x1015d9088))(); // jump-as-call, return-dupe
          return;
        }
      }
      (**(void **)(*(long *)(a0 + 0x1500) + 0x138))(&v1,*(long *)(a0 + 0x14f8) + (*(long *)(*(long *)(a0 + 0x1500) + 0x10) - 1U & 0xfffffffffffffff0U) + 0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8);
      if (v2) {
        *v2 = 1;
        v2[1] = 1;
        v2[2] = v5;
        v2[3] = (unsigned long)v6;
        v2[4] = (unsigned long)v4;
        v2[5] = v1;
        v2[6] = v7;
        v2[7] = v8;
        v2[8] = v9;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  (*(void *)SoftwareBreakpoint(1,0x1015d9088))();
  return;
}
