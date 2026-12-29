// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::response::model_error_for_provider
// Address: 0x103572b78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsdNV5Aq88hmr_5agent8response24model_error_for_provider(unsigned long a0,char (*a1)[16],unsigned long a2)
{
  unsigned long v1; // stack - 0xc8 | x1
  long v2; // stack - 0x48 | x1
  char v3 [16]; // q0 | ram 0x107eb1718 | stack - 0xb8 | stack - 0xc0 | x0
  void *v4; // pc | x8
  long *v5; // stack - 0xa8 | x21
  unsigned long v6; // d1 | stack - 0x38 | stack - 0xb0 | x8
  long *v7; // q1 | stack - 0xa8 | x21
  char v8 [16]; // q1 | stack - 0xa0
  char v9 [16]; // q0 | stack - 0x90
  unsigned long v10; // d0 | stack - 0x80
  unsigned long v11; // q0 | stack - 0x78
  unsigned long v12; // d1 | stack - 0x70
  unsigned long v13; // q1 | stack - 0x68
  unsigned long v14; // d0 | stack - 0x60
  unsigned long v15; // q0 | stack - 0x58
  unsigned long v16; // stack - 0x40
  unsigned long v17; // stack - 0x38 | x8
  
  *(unsigned long *)&v3[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCs275vtTs9oZI_19language_model_core25LanguageModelProviderNameNtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
  *(unsigned long *)v3 = (unsigned long)&v1;
  v1 = a2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v2,0x1093ae6a3,v3);
  if (*(long *)*a1 == 0x19) {
    v5 = *(long **)&(*a1)[8];
    v4 = *(void **)(*v5 + 0x20);
    memcpy(&v3,&dat_107eb1718,0x10);
    if (!(*v4)(v5,v3)) {
      v6 = v17;
      v7 = v5;
      *(unsigned long *)&v3[8] = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCsdNV5Aq88hmr_5agent(v3);
      *(unsigned long *)v3 = 0x19;
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3); // return-dupe
      return;
    }
  }
  v10 = *(unsigned long *)a1[4];
  v11 = *(unsigned long *)&a1[4][8];
  v12 = *(unsigned long *)a1[5];
  v13 = *(unsigned long *)&a1[5][8];
  v14 = *(unsigned long *)a1[6];
  v15 = *(unsigned long *)&a1[6][8];
  *(unsigned __int128 *)v3 = *a1;
  v6 = *(unsigned long *)a1[1];
  v7 = *(long **)&a1[1][8];
  *(unsigned __int128 *)v8 = a1[2];
  *(unsigned __int128 *)v9 = a1[3];
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3);
  return;
}
