// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::system_id::load_or_create
// Address: 0x101e56144; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app9system_id14load_or_create(mut a0: *mut struct_39) // return-dupe
{
  let mut v1: u64; // stack - 0xd0 | stack - 0xf0 | x20 | x23 | x24
  let mut v2: u64; // stack - 0xe0 | x23
  let mut v3: *mut u64; // stack - 0xd8 | x22
  let mut v4: i64; // stack - 0x120 | x1
  let mut v5: *mut u64; // stack - 0xd8 | x1 | x22 | x8
  let mut v6: u64; // stack - 0xe8 | x22 | x8
  let mut v7: *mut u64; // stack - 0x100 | x9
  let mut v8: u64; // stack - 0xf0 | x24
  let mut v9: u64; // stack - 0x108 | x0
  let mut v10: u8; // stack - 0x61
  let mut v11: u64; // stack - 0xd0 | x20 | x23 | x8
  let mut v12: u64; // stack - 0x108 | x0
  let mut v13: *mut (); // x0 | x26
  let mut v14: i64; // stack - 0xe8 | x1 | x22 | x24
  let mut v15: *mut (); // stack - 0x110 | x0 | x21
  let mut v16: u64; // x25
  let mut v17: [u8; 16]; // x1:x0
  let mut v18: u64; // stack - 0x118 | x20
  let mut v19: *mut (); // stack - 0x110 | x21
  let mut v20: *mut *const (); // stack - 0xf8
  let mut v21: u64; // stack - 0xe0 | x23
  let mut v22: u64; // d0 | ram 0x107bba660 | stack - 0xc8 | x1
  let mut v23: u64; // q0 | ram 0x107bba668 | stack - 0xc0
  let mut v24: *mut u8; // stack - 0xb8
  let mut v25: u64; // d0 | ram 0x107397610 | stack - 0xb0
  let mut v26: u64; // q0 | ram 0x107397618 | stack - 0xa8
  let mut v27: u64; // stack - 0xa0
  let mut v28: u64; // stack - 0x98
  let mut v29: u64; // d0 | ram 0x107ddde28 | stack - 0x90
  let mut v30: u64; // stack - 0x88
  let mut v31: *mut *mut u64; // stack - 0x80 | x10
  let mut v32: *mut u64; // stack - 0x78 | x8
  let mut v33: u64; // stack - 0x70
  
  __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&mut v5);
  v1 = v11;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,v11,v22,0x107ddfebf,9);
  if v5 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
  }
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v5,v18,v19);
  v3 = v5;
  v15 = v19;
  if v5 != 0xffffffffffffffff as *mut u64 { // branch-flip
    v1 = v11;
    v17 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(v11,v22);
    v14 = SUB168(v17,8);
    v15 = SUB168(v17,0);
    if v14 != 0 {
      if 0 <= v14 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = 1;
        v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1) as *mut ();
        if v13 != core::ptr::null_mut__ {
          memcpy(v13,v15,v14);
          (*a0).field_0x0 = v14;
          (*a0).field_0x8 = v13 as u64;
          (*a0).field_0x10 = v14;
          (*a0).field_0x18 = 0;
          if v3 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v3,1);
          }
          /* kuna: unstructured goto to label_101e56370 */ panic!("kuna: unstructured goto to label_101e56370");
        }
      }
      else {
        v16 = 0;
        v15 = v19;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v14);
      /* kuna: unstructured goto to label_101e561e8 */ panic!("kuna: unstructured goto to label_101e561e8");
    }
    v15 = v19;
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v3,1);
    }
  }
  else {
// label_101e561e8:
    if 2 <= (v11 & 3) - 2 && v11 & 3 != 0 {
      v6 = v11 - 1;
      v8 = CONCAT71(v8._1_7_,3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
    }
  }
  __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&mut v7);
  v8 = 0;
  v6 = 1;
  v22 = 0x60000020;
  v5 = &mut v8;
  v21 = 0;
  v11 = 0x1095f9b70;
  if __RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v7,&mut v5) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,&mut v10,0x1095f9300,0x1095f9ba0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v2 = v21;
  v14 = v6;
  v1 = v8;
  v12 = __RNvNvNtCs82bWklYMk3w_3std2fs5write5inner(v18,v15,v6,v21);
  if v12 != 0 {
    v9 = v12;
    if dat_109a3e0f8 != 0 {
      v7 = &mut v9;
      v20 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      v8 = 0;
      v27 = 0x107ddfec8;
      v28 = 0x14;
      v31 = &mut v7;
      v30 = 0x10938a83d;
      v5 = core::ptr::null_mut__;
      v11 = 0x107ddfec8;
      v22 = dat_107bba660;
      v23 = dat_107bba668;
      v24 = _crates_delta_app_src_system_id_rs_;
      v25 = dat_107397610;
      v26 = dat_107397618;
      v29 = dat_107ddde28;
      v32 = &mut v8;
      v33 = 0x1095f6280;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v10,&mut v5);
      v12 = v9;
    }
    if (2 <= (v12 & 3) - 2 && (v12 & 3 != 0)) {
      v11 = v12 - 1;
      v5 = CONCAT71(v5._1_7_,3) as *mut u64;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v11);
    }
  }
  (*a0).field_0x0 = v1;
  (*a0).field_0x8 = v14;
  (*a0).field_0x10 = v2;
  (*a0).field_0x18 = 1;
// label_101e56370:
  if v4 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v4,1);
  return;
}
