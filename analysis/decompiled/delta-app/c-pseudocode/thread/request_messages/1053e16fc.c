// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::request_messages::legacy_reasoning_model_key
// Address: 0x1053e16fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsd3o7nXBhynO_6thread16request_messages26legacy_reasoning_model_key(unsigned long *a0,char (*a1)[16],void *a2,unsigned long a3) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0xa0 | w8 | x8
  char v2 [24]; // stack - 0x70
  unsigned long v3; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  long v4; // tmp_ldxn | x8
  unsigned long v5; // x22
  unsigned long v6; // stack - 0x90 | x8
  void *v7; // stack - 0x88 | x2 | x21
  unsigned long v8; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  void *v9; // stack - 0x50 | x0 | x23
  unsigned long v10; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  
  *(unsigned __int128 *)v1 = *a1;
  v6 = *(unsigned long *)a1[1];
  v7 = a2;
  v8 = a3;
  if (a3) {
    if (0 <= (long)a3) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = 1;
      v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
      if (v9) {
        memcpy(v9,a2,a3);
        v3 = a3;
        v10 = a3;
        __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v2,&v3);
        __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey3new(a0,v1,v2);
        return;
      }
    }
    else {
      v5 = 0;
    }
    a0 = (unsigned long *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,a3);
  }
  *a0 = 0;
  if (v1[0] <= 0x18)
    return;
  v4 = *(long *)*(unsigned long *)&v1[8];
  *(long *)*(unsigned long *)&v1[8] = v4 + -1;
  LORelease();
  if (v4 != 1)
    return;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((unsigned long)v1 | 8);
  return;
}
