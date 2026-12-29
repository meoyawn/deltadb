// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::read_utf8_file::ReadUtf8FileError>::user_message
// Address: 0x102274480; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs9gzNNEMJy83_12delta_runner14read_utf8_fileNtB2_17ReadUtf8FileError12user_message(mut a0: u64, mut a1: *mut ()) // return-dupe x6
{
  let mut v1: i64; // stack - 0x68 | x1
  let mut v2: *mut i64; // stack - 0x50 | x8
  let mut v3: u32; // w0 | w8
  let mut v4: u64; // x8
  let mut v5: *mut *const (); // pc | x8
  let mut v6: u64; // x9
  let mut v7: u64; // stack - 0x60
  let mut v8: *mut *const (); // stack - 0x48
  let mut v9: *mut u64; // stack - 0x40 | x20
  let mut v10: *mut *const (); // stack - 0x38
  
  __RNvNtCs9gzNNEMJy83_12delta_runner14read_utf8_file16user_facing_path(&mut v1,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64));
  v4 = *((a1 as i64 + 0x18) as *mut u64);
  v6 = v4 & 3;
  if 2 <= v6 { // branch-flip
    if v6 != 2 {
      v3 = (v4 >> 0x20) as u32 & 0xff;
      /* kuna: unstructured goto to label_102274564 */ panic!("kuna: unstructured goto to label_102274564");
    }
    v5 = *((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ());
    v3 = (*v5)(v4 >> 0x20) & 0xff;
    if 0xe <= v3 {
      /* kuna: unstructured goto to label_102274510 */ panic!("kuna: unstructured goto to label_102274510");
    }
// label_102274568:
    if v3 == 0 {
      v2 = &mut v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938fe83,&mut v2);
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1); // return-dupe
      return;
    }
    if v3 == 1 {
      v2 = &mut v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938feb7,&mut v2);
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
  }
  else {
    if v6 != 0 { // branch-flip
      v3 = *((v4 + 0x1f) as *mut u8) as u32;
// label_102274564:
      if v3 <= 0xd {
        /* kuna: unstructured goto to label_102274568 */ panic!("kuna: unstructured goto to label_102274568");
      }
    }
    else {
      v3 = *((v4 + 0x10) as *mut u8) as u32;
      if *((v4 + 0x10) as *mut u8) <= 0xd {
        /* kuna: unstructured goto to label_102274568 */ panic!("kuna: unstructured goto to label_102274568");
      }
    }
// label_102274510:
    if v3 == 0xe {
      v2 = &mut v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938fefa,&mut v2);
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
    if v3 == 0xf {
      v2 = &mut v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ff3a,&mut v2);
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
    if v3 == 0x15 {
      v2 = &mut v1;
      v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ff90,&mut v2);
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
      return;
    }
  }
  v2 = &mut v1;
  v8 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v10 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
  v9 = (a1 as i64 + 0x18) as *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10938ffc7,&mut v2);
  if v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v1,1);
  return;
}
