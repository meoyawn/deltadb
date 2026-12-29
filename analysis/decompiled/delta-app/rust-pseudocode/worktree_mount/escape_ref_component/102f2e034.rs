// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::escape_ref_component
// Address: 0x102f2e034; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount20escape_ref_component(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: u8; // stack - 0x89 | w25
  let mut v2: i64; // stack - 0x88 | x25
  let mut v3: *mut (); // stack - 0x80 | x26
  let mut v4: u64; // stack - 0x78 | x27
  let mut v5: u8; // stack - 0x89 | w25
  let mut v6: i64; // stack - 0x88 | x25
  let mut v7: *mut u8; // stack - 0x70 | x8
  let mut v8: i64; // d0 | stack - 0xa8 | x1 | x20 | x8
  let mut v9: i64; // stack - 0xa0 | x0 | x24
  let mut v10: *mut i64; // x8
  let mut v11: *mut u8; // x21
  let mut v12: u64; // x22
  let mut v13: i64; // stack - 0x98 | x22
  let mut v14: i64; // q0 | stack - 0xa0 | x0 | x24
  let mut v15: i64; // stack - 0x98 | x22 | x8
  let mut v16: *mut (); // stack - 0x80 | x26
  let mut v17: u64; // stack - 0x78 | x27
  let mut v18: *mut *const (); // stack - 0x68
  
  if 0 <= a2 {
    /* kuna: unstructured goto to label_102f2e06c */ panic!("kuna: unstructured goto to label_102f2e06c");
  }
  v12 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,a2) as *mut u8;
    a0 = v10;
// label_102f2e06c:
    if a2 == 0 {
      v8 = 0;
      v14 = 1;
      v15 = 0;
      /* kuna: unstructured goto to label_102f2e1b4 */ panic!("kuna: unstructured goto to label_102f2e1b4");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 1;
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if !(v9 == 0) {
      break;
    }
  }
  v13 = 0;
  v14 = v9;
  v15 = 0;
  v8 = a2;
  loop {
    v11 = &mut a1[1];
    v1 = *a1;
    v5 = v1;
    if ((10 <= v1 as u32 - 0x30 && 0x1a <= (v1 & 0xffffffdf) - 0x41 && (v1 != 0x2d)) && (v1 != 0x5f)) {
      v7 = &mut v5;
      v18 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x107e6a98e,&mut v7);
      v4 = v17;
      v3 = v16;
      v2 = v6;
      if v17 <= ((v8 - v13) as u64) { // branch-flip
        if v17 != 0 {
          /* kuna: unstructured goto to label_102f2e13c */ panic!("kuna: unstructured goto to label_102f2e13c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v8,v13,v17,1,1);
        v13 = v15;
        v9 = v14;
// label_102f2e13c:
        memcpy((v9 + v13) as *mut (),v3,v4);
      }
      v13 += v4;
      v15 = v13;
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
      }
    }
    else {
      if v8 == v13 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v8,v13,1,1,1);
      }
      *((v14 + v13) as *mut u8) = v1;
      v13 += 1;
      v9 = v14;
      v15 = v13;
    }
    a2 -= 1;
    a1 = v11;
    if a2 == 0 {
// label_102f2e1b4:
      *a0 = v8;
      a0[1] = v14;
      a0[2] = v15;
      return;
    }
  }
}
