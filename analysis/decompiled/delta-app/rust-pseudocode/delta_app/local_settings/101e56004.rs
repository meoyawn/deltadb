// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::local_settings::start
// Address: 0x101e56004; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings5start(mut a0: u64, mut a1: *mut struct_3, mut a2: *mut i64, mut a3: u64, mut a4: u64)
{
  let mut v1: u8; // w24
  let mut v2: *mut i64; // stack - 0x70 | x1 | x20
  let mut v3: [u32; 2]; // stack - 0x60 | w8
  let mut v4: i64; // tmp_ldxn | x1 | x8
  let mut v5: u64; // stack - 0x68 | x2 | x23
  let mut v6: i64; // stack - 0x58 | x1
  let mut v7: *mut u8; // stack - 0x50 | x0
  let mut v8: i64; // stack - 0x48 | x8
  
  v2 = a2;
  v5 = a3;
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v3,_DELTA_FIRST_RUNdirectory_has_no_existing_ancestordirectory_has_no_namethe_database_directory_argument_is_set_once_at_startupmanaged_repositories_,0xf);
  if v3[0] & 1 != 0 { // branch-flip
    if 0xfffffffffffffffe <= ((v6 - 1) as u64) {
      __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3); // return-dupe
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
      return;
    }
  }
  else {
    if v8 != 0 {
      if v8 != 1 { // branch-flip
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
        }
      }
      else {
        v1 = *v7;
        if v6 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v6,1);
        }
        if v1 == b'0' {
          __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(v3);
          __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings23start_in_data_directory(a0,a1,a2,a3,v3,a4);
          return;
        }
      }
      __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings12start_memory(a0,a4);
      v4 = *a2;
      *a2 = v4 + -1;
      LORelease();
      if v4 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCsljYkpZbVMBP_8delta_fs2FsEL_E9drop_slowCswNYa5su7Pa_12agent_skills(&mut v2);
      }
      v4 = (*a1).field_0x0;
      if v4 == -1 {
        return;
      }
      if v4 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x8,v4,1);
      return;
    }
    if v6 == 0 {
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
