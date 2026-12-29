// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::local_settings::start
// Address: 0x101e56004; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings5start(unsigned long a0,struct_3 *a1,long *a2,unsigned long a3,unsigned long a4)
{
  char v1; // w24
  long *v2; // stack - 0x70 | x1 | x20
  unsigned int v3 [2]; // stack - 0x60 | w8
  long v4; // tmp_ldxn | x1 | x8
  unsigned long v5; // stack - 0x68 | x2 | x23
  long v6; // stack - 0x58 | x1
  char *v7; // stack - 0x50 | x0
  long v8; // stack - 0x48 | x8
  
  v2 = a2;
  v5 = a3;
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v3,"DELTA_FIRST_RUNdirectory has no existing ancestordirectory has no namethe database directory argument is set once at startupmanaged-repositories",0xf);
  if (v3[0] & 1) { // branch-flip
    if (0xfffffffffffffffe <= (unsigned long)(v6 - 1U)) {
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3); // return-dupe
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
      return;
    }
  }
  else {
    if (v8) {
      if (v8 != 1) { // branch-flip
        if (v6)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
      }
      else {
        v1 = *v7;
        if (v6)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
        if (v1 == '0') {
          __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3);
          __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
          return;
        }
      }
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings12start_memory(a0,a4);
      v4 = *a2;
      *a2 = v4 + -1;
      LORelease();
      if (v4 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCsljYkpZbVMBP_8delta_fs2FsEL_E9drop_slowCswNYa5su7Pa_12agent_skills(&v2);
      }
      v4 = a1->field_0x0;
      if (v4 == -1)
        return;
      if (!v4)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x8,v4,1);
      return;
    }
    if (!v6) {
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3);
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
  __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3);
  __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
  return;
}
