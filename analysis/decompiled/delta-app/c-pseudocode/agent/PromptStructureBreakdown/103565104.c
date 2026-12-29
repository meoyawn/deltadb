// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PromptStructureBreakdown>::total_tool_output_bytes
// Address: 0x103565104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes(void *a0)
{
  unsigned short *v1; // tmp
  bool v2; // tmpzr | w13 | zr
  long v3; // x0
  unsigned long v4; // x8
  unsigned long v5; // x8
  long *v6; // x8
  long v7; // x9
  long *v8; // x10 | x11
  long *v9; // x10 | x11 | x12
  long *v10; // x10 | x11 | x12
  
  v8 = ((long **)a0)[5];
  v2 = v8 != NULL;
  v7 = ((long *)a0)[7];
  if (!v8 || !v7)
    return 0;
  v3 = 0;
  v9 = NULL;
  v4 = ((unsigned long *)a0)[6];
  while( true ) {
    if (!v2)
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    if (v9) { // branch-flip
      v5 = v4;
      if (((unsigned short *)v9)[0xb5] <= v4) goto label_1035651a8;
label_10356517c:
      v10 = v9;
    }
    else {
      while (v9 = v8, v4) {
        v4 -= 1;
        v8 = (long *)v9[0x2e];
      }
      v8 = NULL;
      v5 = 0;
      if (((short *)v9)[0xb5]) goto label_10356517c;
label_1035651a8:
      do {
        v10 = (long *)*v9;
        if (!v10) {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
        }
        v8 = (long *)((long)v8 + 1);
        v1 = (unsigned short *)&v9[0x2d];
        v5 = *v1;
        v9 = v10;
      } while (((unsigned short *)v10)[0xb5] <= *v1);
    }
    if (v8) { // branch-flip
      v6 = &v10[v5 + 0x2f];
      do {
        v9 = (long *)*v6;
        v6 = &v9[0x2e];
        v8 = (long *)((long)v8 + -1);
      } while (v8);
      v4 = 0;
    }
    else {
      v4 = v5 + 1;
      v9 = v10;
    }
    v8 = NULL;
    v3 = v10[v5 + 0x22] + v3;
    v2 = 1;
    v7 -= 1;
    if (!v7)
      return v3;
  }
}
