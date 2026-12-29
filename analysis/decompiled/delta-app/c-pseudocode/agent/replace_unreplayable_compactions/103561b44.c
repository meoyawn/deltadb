// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::replace_unreplayable_compactions
// Address: 0x103561b44; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdNV5Aq88hmr_5agent32replace_unreplayable_compactions(void *a0) // return-dupe
{
  long *v1; // stack - 0x90 | x8
  char v2 [16]; // q0 | stack - 0x88
  char *v3; // sp | stack - 0x70 | x23
  long *v4; // x20 | x26 | x27
  long v5; // x21
  long *v6; // x20 | x26
  long *v7; // x20 | x26
  long v8; // stack - 0x78 | x8
  void *v9; // stack - 0x68
  
  if (!((long *)a0)[2])
    return;
  v5 = ((long *)a0)[2] * 0xa0;
  v4 = ((long **)a0)[1];
  v6 = ((long **)a0)[1];
  do {
    v7 = &v6[0x14];
    if ((*v6 == -0x7ffffffffffffffa) && ((*(char (*)[16])&v4[1])[0] != '\xfe')) {
      v1 = &v4[9];
      v9 = __RNvXs1j_NtCs8Mbv00yxnRz_4core3fmtQINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
      v3 = &v1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10938f911,&v3);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v4);
      *v4 = -0x8000000000000000;
      *(char (*)[16])&v4[1] = *(unsigned __int128 *)v2;
      v4[3] = v8;
    }
    v5 -= 0xa0;
    v4 = v7;
    v6 = v7;
  } while (v5);
  return;
}
