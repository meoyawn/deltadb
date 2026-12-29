// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::message_addressing::truncate_start
// Address: 0x1028c7c4c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view18message_addressing14truncate_start(mut a0: *mut u64, mut a1: *mut u8, mut a2: *mut u8, mut a3: i64)
{
  let mut v1: i64; // x14
  let mut v2: u8; // w12 | w13
  let mut v3: *mut u8; // stack - 0x60 | x0 | x11 | x12
  let mut v4: *mut u8; // sp | stack - 0x50 | x9
  let mut v5: *mut (); // x0 | x20
  let mut v6: *mut u64; // x8
  let mut v7: *mut u64; // x8
  let mut v8: *mut u8; // stack - 0x60 | x0 | x11 | x12 | x13 | x14
  let mut v9: *mut u8; // stack - 0x60 | x0 | x11 | x12 | x13 | x14
  let mut v10: u64; // x22
  let mut v11: *mut u8; // stack - 0x58 | x3
  let mut v12: *mut *const (); // stack - 0x48
  
  v4 = &mut v3;
  v11 = core::ptr::null_mut__;
  if a3 != 0 { // branch-flip
    v8 = a1;
    loop {
      if v8 == &mut a1[a2 as i64] {
        /* kuna: unstructured goto to label_1028c7d04 */ panic!("kuna: unstructured goto to label_1028c7d04");
      }
      v9 = &mut v8[1];
      v2 = *v8;
      if (v2 as u8) <= 0xff {
        v1 = 3;
        if 0xf0 <= v2 {
          v1 = 4;
        }
        v9 = &mut v8[2];
        if 0xe0 <= v2 {
          v9 = &mut v8[v1];
        }
      }
      v11 = &mut v9[v11 as i64 - v8 as i64];
      a3 -= 1;
      v8 = v9;
      if !(a3 != 0) {
        break;
      }
    }
  }
  else {
    v9 = a1;
  }
  if v9 != &mut a1[a2 as i64] {
    if v11 == core::ptr::null_mut__ {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view; // return-dupe
      v3 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&mut v4);
      return;
    }
    if a2 <= v11 { // branch-flip
      if v11 == a2 {
        v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
        v3 = a1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&mut v4);
        return;
      }
    }
    else if 0xbf < (a1[v11 as i64] as u8) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
      v3 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&mut v4);
      return;
    }
    a1 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,0,v11,0x1096497e8) as *mut u8;
    a0 = v6;
  }
// label_1028c7d04:
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_1028c7d18 */ panic!("kuna: unstructured goto to label_1028c7d18");
  }
  v10 = 0;
  loop {
    a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a2) as *mut u8;
    a0 = v7;
// label_1028c7d18:
    if a2 == core::ptr::null_mut__ {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v5 != core::ptr::null_mut__ {
      memcpy(v5,a1,a2 as u64);
// label_1028c7d98:
      *a0 = a2 as u64;
      a0[1] = v5 as u64;
      a0[2] = a2 as u64;
      return;
    }
  }
  v5 = 0x1 as *mut ();
  /* kuna: unstructured goto to label_1028c7d98 */ panic!("kuna: unstructured goto to label_1028c7d98");
}
