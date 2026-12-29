// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::sentry_event::background_error_event
// Address: 0x103a9e8a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event22background_error_event(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut u64; // x28 | x8
  let mut v3: u64; // x2 | x8
  let mut v4: u16; // tmp
  let mut v5: i64; // x22 | x8
  let mut v6: u64; // d1 | stack - 0x138
  let mut v7: i64; // d1 | stack - 0x108 | x8
  let mut v8: i32; // w0
  let mut v9: *mut (); // x0 | x21
  let mut v10: *mut u64; // x21 | x28 | x8
  let mut v11: *mut u64; // x24 | x8
  let mut v12: *mut u64; // x21 | x8
  let mut v13: *mut (); // x22
  let mut v14: u64; // x23
  let mut v15: *mut u64; // x24
  let mut v16: u64; // x20 | x25 | x26
  let mut v17: i64; // x27
  let mut v18: i64; // stack - 0x140 | x8 | x9
  let mut v19: u64; // q1 | stack - 0x130
  let mut v20: u64; // d0 | stack - 0x128
  let mut v21: u64; // q0 | stack - 0x120
  let mut v22: u64; // d0 | stack - 0x118
  let mut v23: u64; // q0 | stack - 0x110
  let mut v24: i64; // q1 | stack - 0x100 | x8
  let mut v25: i64; // d1 | stack - 0xf8 | x22 | x8
  let mut v26: u64; // q1 | stack - 0xf0
  let mut v27: u64; // d0 | stack - 0xe8
  let mut v28: u64; // q0 | stack - 0xe0
  let mut v29: u64; // d0 | stack - 0xd8
  let mut v30: u64; // q0 | stack - 0xd0
  let mut v31: u64; // d1 | stack - 0xc8
  let mut v32: u64; // q1 | stack - 0xc0
  let mut v33: u64; // d1 | stack - 0xb8
  let mut v34: u64; // q1 | stack - 0xb0
  let mut v35: u64; // d0 | stack - 0xa8
  let mut v36: u64; // q0 | stack - 0xa0
  let mut v37: u64; // d0 | stack - 0x98
  let mut v38: u64; // q0 | stack - 0x90
  let mut v39: u64; // d1 | stack - 0x88
  let mut v40: u64; // q1 | stack - 0x80
  let mut v41: u64; // d0 | stack - 0x78
  let mut v42: u64; // q0 | stack - 0x70
  
  __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event11error_event(&mut v6,a1,a2,0x10829b550,0x10,_delta_background_errorapi_endpointuser_visible_errordelta_user_visible_erroranthropicopenaiOpenCode_GoThis_OpenCode_account_does_not_have_a_Go_subscription__,0x16);
  v12 = *((*((a1 as i64 + 0x108) as *mut i64) + 0x10) as *mut *mut u64);
  if v12 != core::ptr::null_mut__ {
    v18 = *((*((a1 as i64 + 0x108) as *mut i64) + 0x18) as *mut i64);
    loop {
      v4 = *((v12 as i64 + 0x3d2) as *mut u16);
      v17 = (v4 as u64) << 4;
      v16 = 0xffffffffffffffff;
      v10 = v12;
      v11 = &mut v12[0x11];
      loop {
        v15 = v11;
        if v17 == 0 {
          v16 = v4 as u64;
          /* kuna: unstructured goto to label_103a9e984 */ panic!("kuna: unstructured goto to label_103a9e984");
        }
        v2 = &mut v10[2];
        v3 = v10[1];
        v5 = 0xc - v3;
        if 0xd <= v3 || v5 == 0 {
          v3 = 0xc;
        }
        v8 = memcmp(_api_endpointuser_visible_errordelta_user_visible_erroranthropicopenaiOpenCode_GoThis_OpenCode_account_does_not_have_a_Go_subscription__,*v10 as *mut (),v3);
        if v8 != 0 {
          v5 = v8 as i64;
        }
        v1 = 0 < v5;
        if v5 <= -1 {
          v1 = 0xff;
        }
        v16 += 1;
        v17 -= 0x10;
        v10 = v2;
        v11 = &mut v15[9];
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        break;
      }
// label_103a9e984:
      if v18 == 0 {
        /* kuna: unstructured goto to label_103a9ea30 */ panic!("kuna: unstructured goto to label_103a9ea30");
      }
      v12 = v12[v16 + 0x7b] as *mut u64;
      v18 -= 1;
    }
    if v15[6] == 0x8000000000000003 {
      v16 = v15[9];
      if 0 <= (v16 as i64) {
        /* kuna: unstructured goto to label_103a9e9c8 */ panic!("kuna: unstructured goto to label_103a9e9c8");
      }
      v14 = 0;
      /* kuna: unstructured goto to label_103a9e9bc */ panic!("kuna: unstructured goto to label_103a9e9bc");
    }
  }
  /* kuna: unstructured goto to label_103a9ea30 */ panic!("kuna: unstructured goto to label_103a9ea30");
  loop {
    v13 = v15[8] as *mut ();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = 1;
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1) as *mut ();
    if v9 != core::ptr::null_mut__ {
      break;
    }
// label_103a9e9bc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,v16);
// label_103a9e9c8:
    if v16 == 0 {
      v9 = 0x1 as *mut ();
      if v25 != v7 {
        /* kuna: unstructured goto to label_103a9ea14 */ panic!("kuna: unstructured goto to label_103a9ea14");
      }
      /* kuna: unstructured goto to label_103a9ea08 */ panic!("kuna: unstructured goto to label_103a9ea08");
    }
  }
  memcpy(v9,v13,v16);
  if v25 == v7 {
// label_103a9ea08:
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v7);
  }
// label_103a9ea14:
  v11 = (v24 + v25 * 0x18) as *mut u64;
  *v11 = v16;
  v11[1] = v9 as u64;
  v11[2] = v16;
  v25 += 1;
// label_103a9ea30:
  a0[0x14] = v37;
  a0[0x15] = v38;
  a0[0x16] = v39;
  a0[0x17] = v40;
  a0[0x18] = v41;
  a0[0x19] = v42;
  a0[0xc] = v29;
  a0[0xd] = v30;
  a0[0xe] = v31;
  a0[0xf] = v32;
  a0[0x10] = v33;
  a0[0x11] = v34;
  a0[0x12] = v35;
  a0[0x13] = v36;
  a0[4] = v22;
  a0[5] = v23;
  a0[6] = v7;
  a0[7] = v24;
  a0[8] = v25;
  a0[9] = v26;
  a0[10] = v27;
  a0[0xb] = v28;
  *a0 = v6;
  a0[1] = v19;
  a0[2] = v20;
  a0[3] = v21;
  return;
}
