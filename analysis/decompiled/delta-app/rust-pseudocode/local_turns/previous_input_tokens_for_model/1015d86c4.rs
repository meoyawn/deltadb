// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::previous_input_tokens_for_model
// Address: 0x1015d86c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns31previous_input_tokens_for_model(mut a0: *mut i64, mut a1: u64) -> bool // return-dupe x3
{
  let mut v1: *mut u64; // stack - 0x50 | x21
  let mut v2: *mut *mut u64; // stack - 0x80 | w8 | x8
  let mut v3: u64; // stack - 0x68 | w3 | w8 | x21
  let mut v4: *mut u64; // stack - 0x50 | x21 | x8
  let mut v5: [*mut i64; 2]; // stack - 0x78 | x8
  let mut v6: *mut i64; // stack - 0x48 | x0 | x20 | x8
  let mut v7: *mut i64; // stack - 0x60 | x22 | x8
  let mut v8: u8; // stack - 0x31
  let mut v9: bool; // tmpzr | w22 | zr
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: *mut (); // x0
  let mut v12: *mut i64; // stack - 0x48 | stack - 0x60 | x0 | x20 | x22
  let mut v13: u64; // stack - 0x68 | x21 | x9
  let mut v14: u64; // stack - 0x58 | x2
  let mut v15: u64; // stack - 0x40 | x2
  
  if *a0 == -1 {
    return 0;
  }
  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel11provider_id(&mut v2,a1);
  v3 = 0;
  v7 = 0x1 as *mut i64;
  v15 = 0x60000020;
  v4 = &mut v3;
  v14 = 0;
  v6 = 0x1095a70e8 as *mut i64;
  if __RNvXsb_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v2,&mut v4) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorDeltaPromptTooLargetokensInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerOther_,0x37,&mut v8,0x1095a6b28,0x1095a7118);
  }
  else {
    v12 = v7;
    v13 = v3;
    if (a0[5] != v14 || (v11 = a0[4] as *mut (), memcmp(v11,v7,v14) != 0)) {
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
      }
      if 0x19 <= (v2 as u8) {
        v10 = *v5[0];
        *v5[0] = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
          return 0;
        }
        return 0;
      }
      return 0;
    }
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
    }
    if 0x19 <= (v2 as u8) {
      v10 = *v5[0];
      *v5[0] = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
      }
    }
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel2id(&mut v3,a1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut i64;
    if v12 != core::ptr::null_mut__ {
      v4 = 0x80 as *mut u64;
      v6 = v12;
      v15 = 0;
      v2 = &mut v4;
      v10 = (v3 & 0xff) - 0x17;
      if (v3 as u8) <= 0x17 {
        v10 = 0;
      }
      if v10 != 0 { // branch-flip
        if v10 != 1 { // branch-flip
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
          v1 = v4;
          v12 = v6;
        }
        else {
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
          v1 = v4;
          v12 = v6;
        }
      }
      else {
        __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
        v1 = v4;
        v12 = v6;
      }
      v4 = v1;
      v6 = v12;
      if v1 != 0xffffffffffffffff as *mut u64 { // branch-flip
        if a0[2] != v15 { // branch-flip
          v9 = 1;
        }
        else {
          v11 = a0[1] as *mut ();
          v9 = memcmp(v11,v12,v15) != 0;
        }
        if v1 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v1,1);
        }
      }
      else {
        if *v12 != 1 { // branch-flip
          if (*v12 == 0 && (v12[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
          }
        }
        else {
          v13 = v12[1] & 3;
          if (2 <= v13 - 2 && (v13 != 0)) {
            v6 = (v12[1] - 1) as *mut i64;
            v4 = 0xffffffffffffff03 as *mut u64;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x28,8);
        v9 = 1;
      }
      if 0x19 <= (v3 as u8) {
        v10 = *v7;
        *v7 = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v7);
        }
      }
      if !v9 {
        return a0[0x18] + a0[0x1a] + a0[0x19] + a0[0x1b] != 0;
      }
      return 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
