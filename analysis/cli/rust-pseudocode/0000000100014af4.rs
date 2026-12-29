// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100014af4; symbol: delta::read_record_batch::<std::io::stdio::StdinLock>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs40CL2fjZNU_5delta17read_record_batchNtNtNtCs82bWklYMk3w_3std2io5stdio9StdinLockEB2_(mut a0: *mut i64, mut a1: *mut struct_0)
{
  let mut v1: u8; // w10 | w19
  let mut v2: [u8; 16]; // q0 | stack - 0x70 | stack - 0x88
  let mut v3: *mut *const (); // stack - 0xa0 | stack - 0xd0 | x1 | x19 | x26 | x8
  let mut v4: *mut *const (); // stack - 0xd0 | x1 | x26 | x8
  let mut v5: u64; // stack - 0x78
  let mut v6: i64; // d0 | stack - 0xe8 | x8
  let mut v7: [u8; 24]; // stack - 0xb8
  let mut v8: u64; // x0 | x12 | x26 | x8
  let mut v9: u64; // x0
  let mut v10: *mut u64; // x8
  let mut v11: u64; // x26 | x8 | x9
  let mut v12: *mut *const (); // stack - 0xd0 | x1 | x10 | x8 | x9
  let mut v13: i64; // stack - 0xd8 | x13 | x19 | x8
  let mut v14: *mut *const (); // stack - 0xa0 | x1 | x19 | x24 | x9
  let mut v15: *mut *const (); // stack - 0x90 | stack - 0xc0 | x21 | x24 | x25
  let mut v16: *mut *const (); // stack - 0x90 | stack - 0xc0 | x21 | x22 | x24 | x25
  let mut v17: *mut *const (); // stack - 0x90 | stack - 0x98 | stack - 0xc0 | stack - 0xc8 | x0 | x21 | x23 | x24 | x25 | x26 | x9
  let mut v18: *mut *const (); // stack - 0x98 | stack - 0xc8 | x24 | x26 | x9
  let mut v19: *mut *const (); // stack - 0xc0 | x21 | x25
  let mut v20: *mut *const (); // stack - 0x90 | stack - 0x98 | stack - 0xc8 | stack - 0xd0 | x1 | x24 | x26 | x8 | x9
  let mut v21: i64; // x27
  let mut v22: i64; // q0 | stack - 0xe0 | x8
  let mut v23: i64; // stack - 0xd8 | x19 | x8
  let mut v24: *mut *const (); // stack - 0xc8 | x24
  let mut v25: *mut *const (); // stack - 0xc0 | x21 | x25
  let mut v26: *mut *const (); // stack - 0x98 | stack - 0xc8 | x24 | x26 | x8 | x9
  let mut v27: *mut *const (); // stack - 0x90 | stack - 0xc0 | x21 | x24 | x25 | x9
  let mut v28: [u8; 16]; // q0 | stack - 0x70 | stack - 0x88 | w10 | w8 | x21
  let mut v29: [u8; 16]; // q0 | stack - 0x70 | stack - 0x88
  
  v6 = 0;
  v23 = 0;
  v21 = 0;
  v22 = 8;
  loop {
    v12 = (*a1).field_0x10;
    v20 = (*a1).field_0x18;
    if v23 != 0 {
      if v20 == v12 {
// label_100014e50:
        v17 = core::ptr::null_mut__;
// label_100014e54:
        *a0 = v6;
        a0[1] = v22;
        a0[2] = v23;
        a0[3] = v17 as i64;
        return;
      }
      v13 = 0;
      v8 = v21 + 5;
      while v12[v13 + (*a1).field_0x0] != 10 {
        v13 += 1;
        v8 += 2;
        if v20 as i64 - v12 as i64 == v13 {
          /* kuna: unstructured goto to label_100014e50 */ panic!("kuna: unstructured goto to label_100014e50");
        }
      }
      if (v23 == 0x100 || (0x1000000 < v8)) {
        /* kuna: unstructured goto to label_100014e50 */ panic!("kuna: unstructured goto to label_100014e50");
      }
    }
    v4 = core::ptr::null_mut__;
    v24 = 0x1 as *mut *const ();
    v18 = 0x1 as *mut *const ();
    v25 = core::ptr::null_mut__;
    v15 = core::ptr::null_mut__;
    loop {
      v14 = (*a1).field_0x0 as *mut *const ();
      if v20 <= v12 {
        v26 = (*a1).field_0x8;
        v27 = core::ptr::null_mut__;
        v28[0] = (*a1).field_0x20;
        v3 = v14;
        v8 = __RNvXs5_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_9StdinLockNtB7_4Read8read_buf(&mut a1[1],&mut v3);
        (*a1).field_0x10 = core::ptr::null_mut__;
        (*a1).field_0x18 = v27;
        (*a1).field_0x20 = v28[0];
        if v8 == 0 {
          v12 = core::ptr::null_mut__;
          v20 = v27;
          /* kuna: unstructured goto to label_100014c00 */ panic!("kuna: unstructured goto to label_100014c00");
        }
// label_100014ddc:
        v17 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v8) as *mut *const ();
        v12 = v4;
        /* kuna: unstructured goto to label_100014df0 */ panic!("kuna: unstructured goto to label_100014df0");
      }
// label_100014c00:
      v8 = v20 as i64 - v12 as i64;
      if v14 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_100014ddc */ panic!("kuna: unstructured goto to label_100014ddc");
      }
      if v8 == 0 {
        if v15 != core::ptr::null_mut__ {
          v12 = &mut v24[v15 as i64];
          v18 = v24;
          /* kuna: unstructured goto to label_100014ce8 */ panic!("kuna: unstructured goto to label_100014ce8");
        }
        v20 = 0xffffffffffffffff as *mut *const ();
        v12 = v4;
// label_100014d48:
        v4 = v12;
        if v12 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_100014df4 */ panic!("kuna: unstructured goto to label_100014df4");
        }
        /* kuna: unstructured goto to label_100014dac */ panic!("kuna: unstructured goto to label_100014dac");
      }
      v11 = 0;
      v14 = &mut v14[v12 as i64];
      loop {
        if v14[v11] == 10 {
          v11 += 1;
          /* kuna: unstructured goto to label_100014c38 */ panic!("kuna: unstructured goto to label_100014c38");
        }
        v11 += 1;
        if !(v8 != v11) {
          break;
        }
      }
      v11 = v8;
// label_100014c38:
      v19 = &mut v15[v11];
      if (0x1000000 as *mut *const ()) < v19 {
        v5 = 0x10;
        v3 = &mut v5 as *mut *const ();
        v26 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v7,0x10072bd67,&mut v3);
        v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v7) as *mut *const ();
        v20 = 0xfffffffffffffffe as *mut *const ();
        v12 = v4;
        /* kuna: unstructured goto to label_100014d48 */ panic!("kuna: unstructured goto to label_100014d48");
      }
      v9 = v11 - 1;
      if v8 <= v9 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v9,v8,0x10075d390); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if v8 < v11 {
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11,v8,0x10075d3a8);
        /* kuna: unstructured goto to label_100014ea0 */ panic!("kuna: unstructured goto to label_100014ea0");
      }
      v1 = v14[v9] as u8;
      if ((v4 as i64 - v15 as i64) as u64) < v11 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(&mut v4,v15,v11,1,1);
        v19 = &mut v25[v11];
        v15 = v25;
        v18 = v24;
      }
      memcpy(&mut v18[v15 as i64],v14,v11);
      v20 = (*a1).field_0x18;
      v12 = v20;
      if &mut (*a1).field_0x10[v11] <= v20 {
        v12 = &mut (*a1).field_0x10[v11];
      }
      (*a1).field_0x10 = v12;
      v15 = v19;
      v25 = v19;
      if !(v1 != 10) {
        break;
      }
    }
    if v19 != core::ptr::null_mut__ {
      v12 = &mut v18[v19 as i64];
// label_100014ce8:
      v20 = v18;
// label_100014cec:
      v14 = &mut v20[1];
      v1 = *v20 as u8;
      if ((0x20 <= v1 && (v1 != 0x7f)) || (v1 as u32 - 9 <= 1 || v1 == 0xd)) {
        /* kuna: unstructured goto to label_100014d00 */ panic!("kuna: unstructured goto to label_100014d00");
      }
      v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs40CL2fjZNU_5delta(_record_contains_a_raw_control_character__escape_it_in_the_record_s_JSON_string_,0x4e) as *mut *const ();
      v12 = v4;
// label_100014df0:
      v20 = 0xfffffffffffffffe as *mut *const ();
      v4 = v12;
      if v12 != core::ptr::null_mut__ {
// label_100014df4:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v12,1);
      }
      /* kuna: unstructured goto to label_100014dac */ panic!("kuna: unstructured goto to label_100014dac");
    }
    v15 = core::ptr::null_mut__;
// label_100014d54:
    v20 = v4;
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v5,v18,v15);
    v16 = v15;
    v17 = v18;
    v2 = v28._0_16_;
    if v5 & 1 != 0 {
      v28._0_16_ = v29._0_16_;
      v2 = v28._0_16_;
      v3 = v20;
      v26 = v18;
      v27 = v15;
      if v20 != 0xffffffffffffffff as *mut *const () {
// label_100014ea0:
        v17 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCshxvaOLs88l5_5alloc6string13FromUtf8ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(&mut v3,_record_must_be_UTF_8record_contains_a_raw_control_character__escape_it_in_the_record_s_JSON_string_,0x14) as *mut *const ();
        /* kuna: unstructured goto to label_100014e54 */ panic!("kuna: unstructured goto to label_100014e54");
      }
      v28._0_8_ = SUB168(v29._0_16_,0);
      v16 = v28._0_8_ as *mut *const ();
      v17 = v15;
      v20 = v18;
    }
    v28._0_16_ = v2;
    if v20 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_100014e54 */ panic!("kuna: unstructured goto to label_100014e54");
    }
// label_100014dac:
    v13 = v23;
    if v20 == 0xfffffffffffffffe as *mut *const () {
      /* kuna: unstructured goto to label_100014e54 */ panic!("kuna: unstructured goto to label_100014e54");
    }
    if v20 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_100014e50 */ panic!("kuna: unstructured goto to label_100014e50");
    }
    if v23 == v6 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v6);
    }
    v21 = v21 + v16 as i64 * 2 + 3;
    v10 = (v22 + v13 * 0x18) as *mut u64;
    *v10 = v20 as u64;
    v10[1] = v17 as u64;
    v10[2] = v16 as u64;
    v23 = v13 + 1;
  }
// label_100014d00:
  v20 = v14;
  if v14 == v12 {
    /* kuna: unstructured goto to label_100014d54 */ panic!("kuna: unstructured goto to label_100014d54");
  }
  /* kuna: unstructured goto to label_100014cec */ panic!("kuna: unstructured goto to label_100014cec");
}
