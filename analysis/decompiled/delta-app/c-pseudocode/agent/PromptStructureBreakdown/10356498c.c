// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PromptStructureBreakdown>::total_bytes
// Address: 0x10356498c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes(char (*a0)[16])
{
  unsigned short *v1; // tmp
  bool v2; // tmpzr | w15 | zr
  long v3; // x9
  long v4; // x10
  long *v5; // x11 | x13
  unsigned long v6; // x12
  unsigned long v7; // x12
  long *v8; // x12
  long *v9; // x11 | x13 | x14
  long *v10; // x11 | x13 | x14
  
  v5 = *(long **)&a0[2][8];
  v2 = v5 != NULL;
  v4 = *(long *)&a0[3][8];
  v3 = 0;
  if (v5 && v4) {
    v9 = NULL;
    v6 = *(unsigned long *)a0[3];
    do {
      if (!v2)
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      if (v9) { // branch-flip
        v7 = v6;
        if (((unsigned short *)v9)[0xb5] <= v6) goto label_103564a4c;
label_103564a20:
        v10 = v9;
      }
      else {
        while (v9 = v5, v6) {
          v6 -= 1;
          v5 = (long *)v9[0x2e];
        }
        v5 = NULL;
        v7 = 0;
        if (((short *)v9)[0xb5]) goto label_103564a20;
label_103564a4c:
        do {
          v10 = (long *)*v9;
          if (!v10) {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
          }
          v5 = (long *)((long)v5 + 1);
          v1 = (unsigned short *)&v9[0x2d];
          v7 = *v1;
          v9 = v10;
        } while (((unsigned short *)v10)[0xb5] <= *v1);
      }
      if (v5) { // branch-flip
        v8 = &v10[v7 + 0x2f];
        do {
          v9 = (long *)*v8;
          v8 = &v9[0x2e];
          v5 = (long *)((long)v5 + -1);
        } while (v5);
        v6 = 0;
      }
      else {
        v6 = v7 + 1;
        v9 = v10;
      }
      v5 = NULL;
      v3 = v10[v7 + 0x22] + v3;
      v2 = 1;
      v4 -= 1;
    } while (v4);
  }
  return SUB168(*a0,0) + SUB168(a0[1],0) + SUB168(*a0,8) + SUB168(a0[1],8) + *(long *)a0[2] + *(long *)a0[4] + *(long *)&a0[4][8] + v3;
}
