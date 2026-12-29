// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::llm_token_mint_was_denied_for_payment
// Address: 0x106e252b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment(void)
{
  long v1 [2]; // stack - 0x60 | x0
  long v2; // stack - 0x40 | x8
  long *v3; // x0 | x19
  long v4; // x1
  unsigned long v5; // x19
  unsigned __int128 v6; // x1:x0
  long v7; // stack - 0x50 | x8
  long v8; // stack - 0x38 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
  v4 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  while( true ) {
    v5 = 0;
    if (!v3) {
label_106e25348:
      if ((v1[0]) && (v7))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v7 << 4,8);
      return v5;
    }
    (**(void **)(v4 + 0x38))(&v2,v3);
    if (((v8 == 0x6c0f70be9afddd70 && v2 == 0x586bd418a9e1f0b1) && (0 <= *v3)) && (*(short *)&v3[6] == 0x192)) {
      v5 = 1;
      goto label_106e25348;
    }
    v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v4 = SUB168(v6,8);
    v3 = SUB168(v6,0);
  }
}
