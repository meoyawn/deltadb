// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: acp_client::connection::completion_details
// Address: 0x1035e7cac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client10connection18completion_details(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x58
  let mut v2: *mut u64; // stack - 0x40 | x8
  let mut v3: u8; // stack - 0x21
  let mut v4: *mut u8; // x0
  let mut v5: u64; // q0 | stack - 0x50
  let mut v6: u64; // stack - 0x48 | x8
  let mut v7: u64; // stack - 0x38
  let mut v8: u64; // stack - 0x30
  
  if *a1 != -1 { // branch-flip
    v1 = 0;
    v5 = 1;
    v8 = 0x60000020;
    v2 = &mut v1;
    v6 = 0;
    v7 = 0x1096ef9a8;
    if __RNvXs4_NtCslNuI3ivjBNK_10acp_client10connectionNtB5_15ConnectionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,&mut v2) == 0 {
      *a0 = v1;
      a0[1] = v5;
      a0[2] = v6;
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorcannot_poll_Select_twicecannot_clone__Sender_____too_many_outstanding_sendersdescription___is_deprecated__use_Display_,0x37,&mut v3,0x1096ef808,0x1096ef9d8);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut u8;
    if v4 != core::ptr::null_mut__ {
      v4[0xf] = b's';
      v4[0x10] = b'h';
      v4[0x11] = b'e';
      v4[0x12] = b'd';
      *(v4 as *mut u64) = s_107eb31d7._383_8_;
      *(&mut v4[8] as *mut u64) = s_107eb31d7._391_8_;
      *a0 = 0x13;
      a0[1] = v4 as u64;
      a0[2] = 0x13;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
