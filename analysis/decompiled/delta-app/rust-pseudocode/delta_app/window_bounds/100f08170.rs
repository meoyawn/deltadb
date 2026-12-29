// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::window_bounds::WindowBoundsPersistence>::from_preloaded
// Address: 0x100f08170; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app13window_boundsNtB4_23WindowBoundsPersistence14from_preloaded(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u64, mut a5: *mut struct_159, mut a6: u64)
{
  let mut v1: *mut i64; // stack - 0x90 | x25
  let mut v2: i64; // x28 | x9
  let mut v3: i64; // x8
  let mut v4: u8; // stack - 0x80 | w8
  let mut v5: u8; // stack - 0x78
  let mut v6: *mut i64; // stack - 0x90 | x25
  let mut v7: *mut i64; // stack - 0xe8 | x0 | x20 | x24 | x27
  let mut v8: *mut u64; // x0
  let mut v9: u64; // stack - 0xf0 | x1 | x27 | x8
  let mut v10: u64; // x2
  let mut v11: bool; // w19
  let mut v12: u64; // x22 | x23 | x27 | x9
  let mut v13: u64; // x19 | x23
  let mut v14: i64; // x24 | x9
  let mut v15: *mut i64; // stack - 0xe8 | x0 | x20 | x24 | x26 | x27
  let mut v16: *mut (); // stack - 0x118 | x27
  let mut v17: [u8; 16]; // b0 | d0 | h0 | q0 | s0 | stack - 0xd0
  let mut v18: *mut (); // d1 | stack - 0xe0
  let mut v19: u64; // q1 | stack - 0xd8
  let mut v20: i64; // d0 | stack - 0xc0
  let mut v21: i64; // q0 | stack - 0xb8
  let mut v22: i64; // d1 | stack - 0xb0
  let mut v23: i64; // q1 | stack - 0xa8
  let mut v24: i64; // d0 | stack - 0xa0
  let mut v25: i64; // q0 | stack - 0x98
  let mut v26: i64; // stack - 0x88 | x8
  let mut v27: [u8; 7]; // stack - 0x7f
  let mut v28: [u8; 7]; // stack - 0x77
  let mut v29: u8; // stack - 0x70
  let mut v30: [u8; 7]; // stack - 0x6f
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App8displays(&mut v4,a6);
  v7 = CONCAT71(v28,v5) as *mut i64;
  v12 = CONCAT71(v30,v29);
  v9 = CONCAT71(v27,v4);
  v14 = (*a5).field_0x0;
  if v14 != -1 { // branch-flip
    if (*a5).field_0x10 == a2 {
      v16 = (*a5).field_0x8;
      if memcmp(v16,a1,a2) == 0 {
        v13 = v12 << 4;
        v12 = (*a5).field_0x30;
        v2 = (*a5).field_0x38;
        v15 = v7;
        loop {
          if v13 == 0 {
            v12 = *((*a5).field_0x18 as *mut i64);
            v15 = (*a5).field_0x20;
            if v14 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v14,1);
            }
            if 0xfffffffffffffffe <= ((v12 - 1) as u64) { // branch-flip
              v14 = -1;
            }
            else {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1);
              v14 = -1;
            }
            /* kuna: unstructured goto to label_100f08428 */ panic!("kuna: unstructured goto to label_100f08428");
          }
          v1 = *v15 as *mut i64;
          v26 = v15[1];
          v6 = v1;
          (**((v26 + 0x28) as *mut *mut *const ()))(&mut v4,v1 as i64 + (*((v26 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
          if v4 & 1 != 0 { // branch-flip
            __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
            v11 = 1;
            v3 = *v1 + -1;
            *v1 = v3;
          }
          else {
            v11 = CONCAT17(v5,v27) != v12 || CONCAT17(v29,v28) != v2;
            v3 = *v1 + -1;
            *v1 = v3;
          }
          if v3 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&mut v6);
          }
          v15 = &mut v15[2];
          v13 -= 0x10;
          if !(v11) {
            break;
          }
        }
        v20 = (*a5).field_0x28;
        v21 = (*a5).field_0x30;
        v22 = (*a5).field_0x38;
        v23 = (*a5).field_0x40;
        v24 = (*a5).field_0x48;
        v25 = (*a5).field_0x50;
        v18 = (*a5).field_0x8;
        v19 = (*a5).field_0x10;
        v17[0] = (*a5).field_0x18[0];
        v17[1] = (*a5).field_0x18[1];
        v17[2] = (*a5).field_0x18[2];
        v17[3] = (*a5).field_0x18[3];
        v17[4] = (*a5).field_0x18[4];
        v17[5] = (*a5).field_0x18[5];
        v17[6] = (*a5).field_0x18[6];
        v17[7] = (*a5).field_0x18[7];
        v17._8_8_ = (*a5).field_0x20 as u64;
        if v13 != 0 {
          v13 >>= 4;
          loop {
            v12 = *(*v15 as *mut i64) + -1;
            *(*v15 as *mut i64) = v12;
            if v12 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
            }
            v15 = &mut v15[2];
            v13 -= 1;
            if !(v13 != 0) {
              break;
            }
          }
        }
// label_100f08428:
        if v9 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9 << 4,8);
        }
        /* kuna: unstructured goto to label_100f082c8 */ panic!("kuna: unstructured goto to label_100f082c8");
      }
    }
    if v12 != 0 {
      v15 = v7;
      loop {
        v2 = *(*v15 as *mut i64) + -1;
        *(*v15 as *mut i64) = v2;
        if v2 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        }
        v15 = &mut v15[2];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9 << 4,8);
    }
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a5).field_0x8,v14,1);
    }
    v9 = *((*a5).field_0x18 as *mut i64);
    if (v9 != -1 && (v9 != 0)) {
      v7 = (*a5).field_0x20;
      v10 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,v10); // crossjump-dupe
    }
  }
  else {
    if v12 != 0 {
      v15 = v7;
      loop {
        v14 = *(*v15 as *mut i64) + -1;
        *(*v15 as *mut i64) = v14;
        if v14 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(v15);
        }
        v15 = &mut v15[2];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if v9 != 0 {
      v9 <<= 4;
      v10 = 8;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,v10);
    }
  }
  v14 = -1;
// label_100f082c8:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
  if v8 != core::ptr::null_mut__ {
    *v8 = 1;
    v8[1] = 1;
    v8[2] = 0;
    v8[3] = v14;
    v8[8] = v20;
    v8[9] = v21;
    v8[10] = v22;
    v8[0xb] = v23;
    v8[0xc] = v24;
    v8[0xd] = v25;
    v8[4] = v18 as u64;
    v8[5] = v19;
    v8[6] = v17._0_8_;
    v8[7] = v17._8_8_;
    *a0 = a1 as u64;
    a0[1] = a2;
    a0[2] = v8 as u64;
    a0[3] = a3;
    a0[4] = a4;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
