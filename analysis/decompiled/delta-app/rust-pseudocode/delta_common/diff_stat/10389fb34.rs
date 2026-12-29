// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::diff_stat::unavailable_diff_stat::<(&str, usize)>
// Address: 0x10389fb34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs5yj3heXl1W2_12delta_common9diff_stat21unavailable_diff_statTRejEEB4_(mut a0: *mut (), mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x1060
  let mut v2: [u8; 832]; // stack - 0xb30
  let mut v3: [u8; 8]; // stack - 0x7b8 | w8
  let mut v4: [u8; 1344]; // stack - 0x600
  let mut v5: [u8; 24]; // stack - 0x60
  let mut v6: [u8; 104]; // stack - 0xb98
  let mut v7: *mut i64; // stack - 0x7f0 | x0 | x21 | x8
  let mut v8: *mut i64; // x0 | x21
  let mut v9: i64; // x9
  let mut v10: i64; // stack - 0x1050 | x8
  let mut v11: u64; // stack - 0x1040
  let mut v12: u64; // stack - 0x7e8
  let mut v13: u8; // stack - 0x7e0 | w8
  let mut v14: u64; // stack - 0x7b0 | x20
  let mut v15: u8; // stack - 0x7a8
  let mut v16: u64; // stack - 0x7a0 | x21
  let mut v17: u64; // stack - 0x798 | x22
  let mut v18: u32; // stack - 0xc0
  let mut v19: u32; // stack - 0x80
  let mut v20: u8; // stack - 0x48
  
  v11 = 0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v2,0x109709820);
  v16 = *a1;
  v17 = a1[1];
  v14 = a1[2];
  if v3[0] != 0xff {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs5yj3heXl1W2_12delta_common(v3);
  }
  v3[0] = 0x5;
  v15 = 0x18;
  memcpy(v1,v2,0x530);
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v4);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,_Stats_unavailableLine_counts_are_unavailable_because_at_least_one_changed_file_exceeds_the_diff_size_limits__,0x11);
  v20 = 0;
  v19 = 0xe;
  v18 = 2;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v2,v4,0x10975f0c8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v6,v2);
  memcpy(v2,v1,0x530);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v1,_Line_counts_are_unavailable_because_at_least_one_changed_file_exceeds_the_diff_size_limits__,0x5b);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut i64;
  if v8 != core::ptr::null_mut__ {
    *v8 = 1;
    v8[1] = 1;
    *(&mut v8[2] as *mut [u8; 16]) = v1._0_16_;
    v8[4] = v10;
    if v13 != 0x2 {
      v9 = *v7;
      *v7 = v9 + -1;
      if v9 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v7);
      }
    }
    v7 = v8;
    v12 = 0x10975dbd0;
    v13 = 0;
    memcpy(a0,v2,0x530);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
