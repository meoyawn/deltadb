// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::delta_thread::markdown_code_block
// Address: 0x1031f81e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block(mut a0: u64, mut a1: *mut u8, mut a2: *mut u8, mut a3: u64) // return-dupe
{
  let mut v1: u32; // w14
  let mut v2: *mut u8; // stack - 0x68 | stack - 0x98 | x1 | x13
  let mut v3: i64; // stack - 0x58 | x1
  let mut v4: u64; // stack - 0xa8 | x3
  let mut v5: u64; // stack - 0x40 | x0
  let mut v6: u64; // x0 | x9
  let mut v7: *mut u8; // stack - 0x68 | stack - 0x80 | stack - 0x90 | stack - 0x98 | x1 | x13 | x2 | x20
  let mut v8: *mut u8; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  let mut v9: *mut u8; // x11
  let mut v10: *mut u8; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  let mut v11: u32; // w12 | w14
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: u64; // stack - 0xa0
  let mut v14: *mut *const (); // stack - 0x90
  let mut v15: *mut u8; // stack - 0x88 | x1 | x10 | x11 | x21 | x9
  let mut v16: *mut *const (); // stack - 0x80
  let mut v17: *mut u8; // stack - 0x78 | stack - 0x88 | x1 | x10 | x11 | x21 | x9
  let mut v18: *mut *const (); // stack - 0x70 | x9
  let mut v19: *mut u8; // stack - 0x68 | stack - 0x98 | x1 | x13
  let mut v20: u16; // stack - 0x60
  let mut v21: u64; // stack - 0x50
  let mut v22: u64; // stack - 0x38 | x1
  
  v13 = 4;
  v18 = &mut a1[a2 as i64] as *mut u8;
  v2 = core::ptr::null_mut__;
  v20 = 1;
  if a2 != core::ptr::null_mut__ { // branch-flip
    v7 = core::ptr::null_mut__;
    v8 = a1;
    v10 = a1;
    loop {
      v9 = &mut v10[1];
      v11 = *v10 as u32;
      if b'\0' <= (*v10 as u8) { // branch-flip
// label_1031f829c:
        v19 = &mut v9[v7 as i64 - v8 as i64];
        v8 = v9;
      }
      else {
        if v11 <= 0xdf {
          v9 = &mut v8[2];
          v11 = v8[1] & 0x3f | (v11 & 0x1f) << 6;
          /* kuna: unstructured goto to label_1031f829c */ panic!("kuna: unstructured goto to label_1031f829c");
        }
        v1 = v8[2] & 0x3f | (v8[1] & 0x3f) << 6;
        if 0xf0 <= v11 { // branch-flip
          v10 = &mut v8[4];
          v11 = v8[3] & 0x3f | v1 << 6 | (v11 & 7) << 0x12;
          v19 = &mut v10[v7 as i64 - v8 as i64];
          v8 = v10;
        }
        else {
          v10 = &mut v8[3];
          v11 = v1 | (v11 & 0x1f) << 0xc;
          v19 = &mut v10[v7 as i64 - v8 as i64];
          v8 = v10;
        }
      }
      if v11 != 0x60 {
        v2 = v19;
        v17 = v8;
        /* kuna: unstructured goto to label_1031f8300 */ panic!("kuna: unstructured goto to label_1031f8300");
      }
      v7 = v19;
      v17 = v18 as *mut u8;
      v10 = v8;
      if !(v8 as *mut *const () != v18) {
        break;
      }
    }
  }
  else {
    v19 = core::ptr::null_mut__;
    v17 = a1;
  }
  v20 = 0x101;
  v7 = a2;
// label_1031f8300:
  v4 = a3;
  v14 = a2 as *mut *const ();
  v15 = a1;
  v16 = a2 as *mut *const ();
  v6 = __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_3str4iter5SplitNCNvNtCsjRfj4QlNGuc_5tools12delta_thread19markdown_code_block0ENvMB12_e3lenENtNtNtBa_6traits8iterator8Iterator4foldjNCINvNvB2A_6max_by4foldjNvYjNtNtBc_3cmp3Ord3cmpE0EB1s_(&mut v2,v7);
  if v6 <= 2 {
    v6 = 2;
  }
  __RNvMNtCshxvaOLs88l5_5alloc5sliceSh6repeatCsjRfj4QlNGuc_5tools(&mut v3,0x107e859b7,1,v6 + 1);
  v12 = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(a1,a2);
  v22 = SUB168(v12,8);
  v5 = SUB168(v12,0);
  v14 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v15 = &mut v4 as *mut u64;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v17 = &mut v5 as *mut u64;
  v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsjRfj4QlNGuc_5tools;
  v2 = &mut v3 as *mut u8;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x107e859b8,&mut v2);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
    return;
  }
  return;
}
