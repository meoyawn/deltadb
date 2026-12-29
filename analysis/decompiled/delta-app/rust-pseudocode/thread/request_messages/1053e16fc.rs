// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::request_messages::legacy_reasoning_model_key
// Address: 0x1053e16fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread16request_messages26legacy_reasoning_model_key(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut (), mut a3: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0xa0 | w8 | x8
  let mut v2: [u8; 24]; // stack - 0x70
  let mut v3: u64; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: u64; // x22
  let mut v6: u64; // stack - 0x90 | x8
  let mut v7: *mut (); // stack - 0x88 | x2 | x21
  let mut v8: u64; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  let mut v9: *mut (); // stack - 0x50 | x0 | x23
  let mut v10: u64; // stack - 0x48 | stack - 0x58 | stack - 0x80 | x19 | x3
  
  v1._0_16_ = *a1;
  v6 = *(a1[1] as *mut u64);
  v7 = a2;
  v8 = a3;
  if a3 != 0 {
    if 0 <= (a3 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
      if v9 != core::ptr::null_mut__ {
        memcpy(v9,a2,a3);
        v3 = a3;
        v10 = a3;
        __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v2,&mut v3);
        __RNvMsn_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKey3new(a0,v1,v2);
        return;
      }
    }
    else {
      v5 = 0;
    }
    a0 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,a3) as *mut u64;
  }
  *a0 = 0;
  if v1[0] <= 0x18 {
    return;
  }
  v4 = *(v1._8_8_ as *mut i64);
  *(v1._8_8_ as *mut i64) = v4 + -1;
  LORelease();
  if v4 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v1 as u64 | 8);
  return;
}
