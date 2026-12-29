// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::window_bounds::PersistedWindowBounds>::connected_display_id
// Address: 0x100ef9cd0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8hsSsqM5tuH_9delta_app13window_boundsNtB5_21PersistedWindowBounds20connected_display_id(mut a0: *mut (), mut a1: u64) -> [u8; 16]
{
  let mut v1: *mut i64; // stack - 0x78 | stack - 0x88 | x26
  let mut v2: i64; // x22
  let mut v3: i64; // x8 | x9
  let mut v4: *mut i64; // x19 | x20 | x27 | x8
  let mut v5: u64; // stack - 0x90 | x23
  let mut v6: *mut i64; // x19 | x20
  let mut v7: u8; // stack - 0x78 | w8
  let mut v8: u8; // stack - 0x70
  let mut v9: *mut i64; // stack - 0x78 | stack - 0x88 | x26
  let mut v10: *mut u8; // x0 | x1 | x21
  let mut v11: [u8; 16]; // x1:x0 | x22
  let mut v12: u64; // x24 | x8
  let mut v13: i64; // stack - 0x70 | stack - 0x80 | x28 | x8
  let mut v14: i64; // x25 | x8
  let mut v15: *mut i64; // x19 | x20 | x27 | x8
  let mut v16: u64; // x0 | x22
  let mut v17: i64; // stack - 0x70 | stack - 0x80 | x28
  let mut v18: [u8; 7]; // stack - 0x77
  let mut v19: [u8; 7]; // stack - 0x6f
  let mut v20: u8; // stack - 0x68
  let mut v21: [u8; 7]; // stack - 0x67
  
  v10 = &mut v7;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8displays(&mut v7,a1);
  v6 = CONCAT71(v19,v8) as *mut i64;
  v3 = CONCAT71(v21,v20);
  v5 = CONCAT71(v18,v7);
  if v3 != 0 { // branch-flip
    v14 = *((a0 as i64 + 0x30) as *mut i64);
    v2 = *((a0 as i64 + 0x38) as *mut i64);
    v4 = v6;
    loop {
      v15 = &mut v4[2];
      v1 = *v4 as *mut i64;
      v13 = v4[1];
      v12 = *((v13 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0;
      v9 = v1;
      v17 = v13;
      (**((v13 + 0x28) as *mut *mut *const ()))(&mut v7,v1 as i64 + v12 + 0x10);
      if v7 != 0x1 { // branch-flip
        if CONCAT17(v20,v19) == v2 && CONCAT17(v8,v18) == v14 {
          v18 = ((v1 as u64) >> 8) as [u8; 7];
          v7 = v1 as u8;
          v19 = ((v13 as u64) >> 8) as [u8; 7];
          v8 = v13 as u8;
          v10 = (**((v13 + 0x20) as *mut *mut *const ()))(v1 as i64 + v12 + 0x10) as *mut u8;
          v14 = *v1;
          *v1 = v14 + -1;
          if v14 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v7);
          }
          v16 = 1;
          /* kuna: unstructured goto to label_100ef9dc0 */ panic!("kuna: unstructured goto to label_100ef9dc0");
        }
      }
      else {
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
      }
      v13 = *v1;
      *v1 = v13 + -1;
      if v13 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v9);
      }
      v4 = v15;
      if !(v15 != &mut v6[v3 * 2]) {
        break;
      }
    }
    v16 = 0;
  }
  else {
    v16 = 0;
    v15 = v6;
// label_100ef9dc0:
    v12 = &mut v6[v3 * 2] as i64 - v15 as i64;
    if v12 != 0 {
      v12 >>= 4;
      loop {
        v3 = *(*v15 as *mut i64) + -1;
        *(*v15 as *mut i64) = v3;
        if v3 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        }
        v15 = &mut v15[2];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
  }
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5 << 4,8);
  }
  v11._8_8_ = v10 as u64;
  v11._0_8_ = v16;
  return v11._0_16_;
}
