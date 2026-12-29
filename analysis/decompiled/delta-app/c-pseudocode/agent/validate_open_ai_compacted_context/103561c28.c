// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::validate_open_ai_compacted_context
// Address: 0x103561c28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvCsdNV5Aq88hmr_5agent34validate_open_ai_compacted_context(char *a0,unsigned long a1,unsigned long a2) // early-return
{
  undefined8 v1; // stack - 0xb8 | x0 | x19 | x20
  long *v2; // stack - 0xe0
  long v3; // stack - 0xc0 | x22 | x8
  unsigned long v4; // stack - 0x78 | x8
  long *v5; // stack - 0xd8 | x0 | x20 | x28 | x8
  long *v6; // stack - 0xc8 | stack - 0xd8 | x0 | x19 | x20 | x25 | x28 | x8
  long v7; // stack - 0xc0 | x22 | x8 | x9
  unsigned long v8; // x21
  long *v9; // stack - 0xc8 | x20 | x25
  long *v10; // stack - 0xc8 | stack - 0xd8 | x20 | x25 | x28 | x8
  long v11; // stack - 0xc0 | stack - 0xd0 | x22
  long *v12; // stack - 0xc8 | x20 | x25
  char v13 [16]; // q0 | stack - 0xb8 | x0 | x19 | x20 | x8
  char v14 [16]; // q1 | stack - 0xa8
  char v15 [16]; // q2 | stack - 0x98
  char v16 [16]; // q3 | stack - 0x88
  unsigned long v17; // stack - 0x70 | x1 | x24
  unsigned long v18; // stack - 0x68 | x2 | x23
  
  if (*a0 == '\xff')
    return NULL;
  if (*a0 == '\xfe')
    a0 = &a0[8];
  v7 = (unsigned char)a0[0x18] - 0x17UL;
  if ((unsigned char)a0[0x18] <= 0x17)
    v7 = 0;
  if (v7) {
    if (v7 != 1) { // branch-flip
      v7 = *(long *)&a0[0x28];
      v6 = (long *)(*(long *)&a0[0x20] + 0x10);
    }
    else {
      v6 = *(long **)&a0[0x20];
      v7 = *(long *)&a0[0x28];
    }
    if ((v7 == 0x1f) && (((*v6 == 0x722e69616e65706f && v6[1] == 0x7365736e6f707365) && v6[2] == 0x692d7475706e692e) && *(long *)((long)v6 + 0x17) == 0x31762e736d657469)) {
      __RNvNtCs6bkl8SmslFi_7open_ai9responses25provider_compaction_items(&v3,a0,a0);
      v7 = v3;
      v1 = *(unsigned long *)v13;
      if (v3 == -2)
        return (long *)*(unsigned long *)v13;
      if (v3 != -1) {
        v9 = (long *)(*(unsigned long *)v13 + *(unsigned long *)&v13[8] * 9 * 8);
        v2 = (long *)*(unsigned long *)v13;
        v10 = (long *)*(unsigned long *)v13;
        v11 = v3;
        v6 = (long *)*(unsigned long *)v13;
        v5 = (long *)*(unsigned long *)v13;
        v12 = v9;
        if (*(unsigned long *)&v13[8]) {
          do {
            v6 = &v5[9];
            if (*v5 == -1) goto label_103561e38;
            *(unsigned __int128 *)v13 = *(char (*)[16])&v5[1];
            *(unsigned __int128 *)v14 = *(char (*)[16])&v5[3];
            *(unsigned __int128 *)v15 = *(char (*)[16])&v5[5];
            *(unsigned __int128 *)v16 = *(char (*)[16])&v5[7];
            v3 = *v5;
            v5 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f43,0x11,&v3);
            if (((v5) && (*v5 == -0x7ffffffffffffffd)) && (v4 = v5[3], 0xa00001 <= v4)) {
              v10 = v6;
              v17 = a1;
              v18 = a2;
              v6 = (long *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdNV5Aq88hmr_5agent30OversizedOpenAiCompactionStateE4fromB1l_(&v4);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&v3);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&v2);
              return v6;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&v3);
            v5 = v6;
          } while (v6 != v9);
          v6 = v9;
        }
label_103561e38:
        v10 = v6;
        if ((long)v9 - (long)v6) {
          v8 = (unsigned long)((long)v9 - (long)v6) / 0x48;
          do {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v6);
            v6 = &v6[9];
            v8 -= 1;
          } while (v8);
        }
        if (v7)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v7 * 0x48,8);
      }
    }
  }
  return NULL;
}
