// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::mobile::MobileBottomBar>::toggle_control
// Address: 0x102a2f6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8IpwkmZUuEM_11thread_view6mobileNtB5_15MobileBottomBar14toggle_control(mut a0: *mut (), mut a1: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // q0 | stack - 0x60 | x21 | x8
  let mut v2: i64; // d0 | stack - 0x60 | tmp_ldxn | x21 | x8 | x9
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut i64; // x8
  let mut v5: i64; // x0 | x20 | x9
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x80
  let mut v7: u64; // d1 | stack - 0x70
  let mut v8: u64; // q1 | stack - 0x68
  let mut v9: [u8; 16]; // q1 | stack - 0x50 | x0
  let mut v10: u64; // stack - 0x40 | x9
  
  v5 = *((a0 as i64 + 0x18) as *mut i64);
  if v5 == -1 {
    v2 = *(*a1 as *mut i64);
    v6._0_16_ = *((*a1 as i64 + 8) as *mut [u8; 16]);
    v7 = *(&mut a1[1][8] as *mut u64);
    v8 = *(a1[2] as *mut u64);
    /* kuna: unstructured goto to label_102a2f804 */ panic!("kuna: unstructured goto to label_102a2f804");
  }
  v1._0_16_ = *a1;
  v9._0_16_ = a1[1];
  v10 = *(a1[2] as *mut u64);
  if v5 != *(*a1 as *mut i64) { // branch-flip
    v6._0_16_ = *((*a1 as i64 + 8) as *mut [u8; 16]);
    v7 = *(&mut a1[1][8] as *mut u64);
    v8 = *(a1[2] as *mut u64);
    v2 = v1._0_8_;
  }
  else {
    if v1._0_8_ != 1 { // branch-flip
      if v1._0_8_ == 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v1 as u64 | 8);
        if v9._0_8_ != -1 {
          v2 = *((v9._0_8_ + 8) as *mut i64);
          *((v9._0_8_ + 8) as *mut i64) = v2 + -1;
          LORelease();
          if v2 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._0_8_,0x50,8);
            v2 = -1;
            /* kuna: unstructured goto to label_102a2f770 */ panic!("kuna: unstructured goto to label_102a2f770");
          }
        }
      }
    }
    else if (v1._8_8_ as *mut i64 != core::ptr::null_mut__ && (v2 = *(v1._8_8_ as *mut i64), *(v1._8_8_ as *mut i64) = v2 + -1, v2 + -1 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(v1 as u64 | 8);
    }
    v2 = -1;
  }
// label_102a2f770:
  if v5 != 1 { // branch-flip
    if v5 == 0 {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0 as i64 + 0x20);
      v5 = *((a0 as i64 + 0x28) as *mut i64);
      if v5 != -1 {
        v3 = *((v5 + 8) as *mut i64);
        *((v5 + 8) as *mut i64) = v3 + -1;
        LORelease();
        if v3 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,0x50,8);
        }
      }
    }
  }
  else {
    v4 = *(((a0 as i64 + 0x20) as *mut u64) as *mut *mut i64);
    if (v4 != core::ptr::null_mut__ && (v5 = *v4, *v4 = v5 + -1, v5 + -1 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_((a0 as i64 + 0x20) as *mut u64);
    }
  }
// label_102a2f804:
  *((a0 as i64 + 0x18) as *mut i64) = v2;
  *((a0 as i64 + 0x20) as *mut u64) = v6._0_8_;
  *((a0 as i64 + 0x28) as *mut u64) = v6._8_8_;
  *((a0 as i64 + 0x30) as *mut u64) = v7;
  *((a0 as i64 + 0x38) as *mut u64) = v8;
  return;
}
