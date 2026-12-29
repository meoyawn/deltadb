// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::worktree_file_assets::available_asset_name
// Address: 0x1005c572c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app20worktree_file_assets20available_asset_name(mut a0: *mut i64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: *mut *const (), mut a5: *mut *mut *mut *mut *mut *mut *mut u64, mut a6: u64) // return-dupe
{
  let mut v1: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xb0 | stack - 0xd0
  let mut v2: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0xa0 | x0 | x1 | x26 | x27 | x8
  let mut v3: i64; // stack - 0xb8 | x1 | x20 | x8
  let mut v4: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x90 | stack - 0xa0 | stack - 0xe8 | x1 | x20
  let mut v5: i32; // stack - 0xbc | w19
  let mut v6: i64; // stack - 0x80 | x1
  let mut v7: *mut *const (); // stack - 0x98 | x0 | x25 | x8
  let mut v8: i64; // stack - 0xb0 | tmp_ldxn | x28 | x8
  let mut v9: *mut *const (); // stack - 0x98 | stack - 0xe0 | x0 | x27
  let mut v10: *mut *const (); // stack - 0x98 | x0 | x25 | x26 | x3
  let mut v11: i32; // stack - 0xbc | w19
  let mut v12: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x90 | stack - 0xd8 | x1 | x20
  let mut v13: i64; // stack - 0xa8 | stack - 0xb8 | x20
  let mut v14: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x90 | stack - 0xa0 | stack - 0xe8 | x1 | x20 | x24 | x26 | x4
  let mut v15: u64; // x27
  let mut v16: *mut i64; // stack - 0x100 | x19 | x8
  let mut v17: *mut *const (); // stack - 0x98 | stack - 0xe0 | x0 | x27
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x90 | stack - 0xd8 | x1 | x20
  let mut v19: i64; // stack - 0xb0 | x28
  let mut v20: i64; // stack - 0xa8 | x20
  let mut v21: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x90 | x1 | x20 | x24 | x8
  let mut v22: *mut *const (); // stack - 0x88
  let mut v23: u64; // stack - 0x78 | x1
  let mut v24: u64; // stack - 0x70 | x2
  
  if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9file_stem(a4,a5) != 0 && (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2), v2 != 0x1 as *mut *mut *mut *mut *mut *mut *mut u64)) {
    __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&mut v2,v7,v21);
    if v2 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
      v10 = v7;
      v14 = v21;
      if 0 <= (v21 as i64) {
        /* kuna: unstructured goto to label_1005c5ab4 */ panic!("kuna: unstructured goto to label_1005c5ab4");
      }
      v15 = 0;
      /* kuna: unstructured goto to label_1005c5a94 */ panic!("kuna: unstructured goto to label_1005c5a94");
    }
    v9 = v7;
    v14 = v2;
    v12 = v21;
    if v21 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1005c57b8 */ panic!("kuna: unstructured goto to label_1005c57b8");
    }
    if v2 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v2,1);
    }
  }
// label_1005c5788:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut *const ();
  if v9 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v9[4] = 0x65;
  *(v9 as *mut u32) = 0x67616d69;
  v14 = 0x5 as *mut *mut *mut *mut *mut *mut *mut u64;
  v12 = 0x5 as *mut *mut *mut *mut *mut *mut *mut u64;
// label_1005c57b8:
  loop {
    v4 = v14;
    v17 = v9;
    v18 = v12;
    v16 = a0;
    if (__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path9extension(a4,a5) == 0 || (__RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2), v2 == 0x1 as *mut *mut *mut *mut *mut *mut *mut u64)) {
      break;
    }
    __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(&mut v2,v7,v21);
    a5 = v21;
    v10 = v7;
    a4 = v7;
    v14 = v2;
    if v2 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
      /* kuna: unstructured goto to label_1005c583c */ panic!("kuna: unstructured goto to label_1005c583c");
    }
    loop {
      if 0 <= (a5 as i64) { // branch-flip
        if a5 == core::ptr::null_mut__ {
          v14 = core::ptr::null_mut__;
          v10 = 0x1 as *mut *const ();
          /* kuna: unstructured goto to label_1005c583c */ panic!("kuna: unstructured goto to label_1005c583c");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v14 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5,1) as *mut *const ();
        if v10 != core::ptr::null_mut__ {
          memcpy(v10,a4,a5 as u64);
          v14 = a5;
          /* kuna: unstructured goto to label_1005c583c */ panic!("kuna: unstructured goto to label_1005c583c");
        }
      }
      else {
        v14 = core::ptr::null_mut__;
      }
      v10 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,a5) as *mut *const ();
// label_1005c5ab4:
      if v14 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1005c5788 */ panic!("kuna: unstructured goto to label_1005c5788");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1) as *mut *const ();
      if v9 != core::ptr::null_mut__ {
        break;
      }
// label_1005c5a94:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v15,v14);
    }
    memcpy(v9,v10,v14 as u64);
    v12 = v14;
  }
  v10 = a4;
  v14 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
// label_1005c583c:
  v11 = 1;
  loop {
    v5 = v11;
    if v11 != 1 { // branch-flip
      v2 = &mut v4 as *mut *mut *mut *mut *mut *mut *mut u64;
      v21 = &mut v5 as *mut *mut *mut *mut *mut *mut *mut u64;
      v7 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v22 = __RNvXs9_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3implNtB9_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x109351afe,&mut v2);
      if v14 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
        /* kuna: unstructured goto to label_1005c5874 */ panic!("kuna: unstructured goto to label_1005c5874");
      }
// label_1005c5900:
      v13 = v20;
      v8 = v19;
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,&mut v4);
      if v14 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
        /* kuna: unstructured goto to label_1005c5900 */ panic!("kuna: unstructured goto to label_1005c5900");
      }
// label_1005c5874:
      v13 = v20;
      if v3 == v20 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v3,v20,1,1,1);
      }
      *((v19 + v13) as *mut u8) = 0x2e;
      v13 += 1;
      v20 = v13; // branch-flip
      if a5 <= ((v3 - v13) as *mut *mut *mut *mut *mut *mut *mut u64) {
        v8 = v19;
        if a5 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1005c58a4 */ panic!("kuna: unstructured goto to label_1005c58a4");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v3,v13,a5,1,1);
        v13 = v20;
// label_1005c58a4:
        v8 = v19;
        memcpy((v19 + v13) as *mut (),v10,a5 as u64);
      }
      v20 = v13 + a5 as i64;
      v13 = v20;
    }
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v6,a2,a3);
    v2 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v6,v8,v13) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v2 != core::ptr::null_mut__ { // branch-flip
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
      if v6 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6,1);
      }
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
      }
    }
    else {
      __RNvMs6_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_8Worktree10entry_path(&mut v2,a1,v23,v24,a6);
      if v2 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 { // branch-flip
        if v3 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v3,1);
        }
        v13 = -1;
        v8 = *(v7 as *mut i64);
        *(v7 as *mut i64) = v8 + -1;
        LORelease();
        if v8 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_(&mut v7);
        }
      }
      else {
        v1._8_8_ = v20;
        v1._0_8_ = v19;
        v13 = v3;
      }
      if v6 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v6,1);
      }
      if v13 != -1 {
        *v16 = v13;
        *(&mut v16[1] as *mut [u8; 16]) = v1._0_16_;
        if 1 <= (v14 as i64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v14,1);
        }
        if v4 == core::ptr::null_mut__ {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v4,1);
        return;
      }
    }
    v11 += 1;
  }
}
