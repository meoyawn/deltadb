// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::is_supported_shell_code_language
// Address: 0x102600c78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view32is_supported_shell_code_language(mut a0: *mut (), mut a1: u64) -> bool
{
  let mut v1: bool; // tmpzr | w21 | zr
  let mut v2: *mut u32; // x0 | x20
  let mut v3: u32; // w8
  let mut v4: u64; // x8
  let mut v5: *mut u8; // x8
  let mut v6: *mut u8; // x8
  let mut v7: u32; // w9
  let mut v8: i64; // x9
  let mut v9: *mut u32; // x10
  let mut v10: *mut u32; // x10
  let mut v11: *mut u64; // x10
  let mut v12: *mut u64; // x10
  let mut v13: u64; // d3 | x22
  let mut v14: u8; // h3 | w10
  let mut v15: u8; // s3
  let mut v16: u8; // s3
  let mut v17: u8; // d3
  let mut v18: u8; // d3
  let mut v19: u8; // d3
  let mut v20: u8; // d3
  let mut v21: u64; // d4 | x10 | x11 | x8
  
  if 0 <= (a1 as i64) {
    /* kuna: unstructured goto to label_102600ca0 */ panic!("kuna: unstructured goto to label_102600ca0");
  }
  v13 = 0;
  loop {
    a0 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,a1) as *mut ();
// label_102600ca0:
    if a1 == 0 {
      return 0;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = 1;
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1) as *mut u32;
    if !(v2 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v2,a0,a1);
  if 8 <= a1 { // branch-flip
    if 0x40 <= a1 { // branch-flip
      v4 = a1 & 0x7fffffffffffffc0;
      v21 = a1 & 0x7fffffffffffffc0;
      v9 = &mut v2[8];
      loop {
        *(&mut v9[-8] as *mut u8) = -(((*(&mut v9[-8] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-8] as *mut u8);
        *((v9 as i64 + -0x1f) as *mut u8) = -(((*((v9 as i64 + -0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x1f) as *mut u8);
        *((v9 as i64 + -0x1e) as *mut u8) = -(((*((v9 as i64 + -0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x1e) as *mut u8);
        *((v9 as i64 + -0x1d) as *mut u8) = -(((*((v9 as i64 + -0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x1d) as *mut u8);
        *(&mut v9[-7] as *mut u8) = -(((*(&mut v9[-7] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-7] as *mut u8);
        *((v9 as i64 + -0x1b) as *mut u8) = -(((*((v9 as i64 + -0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x1b) as *mut u8);
        *((v9 as i64 + -0x1a) as *mut u8) = -(((*((v9 as i64 + -0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x1a) as *mut u8);
        *((v9 as i64 + -0x19) as *mut u8) = -(((*((v9 as i64 + -0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x19) as *mut u8);
        *(&mut v9[-6] as *mut u8) = -(((*(&mut v9[-6] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-6] as *mut u8);
        *((v9 as i64 + -0x17) as *mut u8) = -(((*((v9 as i64 + -0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x17) as *mut u8);
        *((v9 as i64 + -0x16) as *mut u8) = -(((*((v9 as i64 + -0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x16) as *mut u8);
        *((v9 as i64 + -0x15) as *mut u8) = -(((*((v9 as i64 + -0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x15) as *mut u8);
        *(&mut v9[-5] as *mut u8) = -(((*(&mut v9[-5] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-5] as *mut u8);
        *((v9 as i64 + -0x13) as *mut u8) = -(((*((v9 as i64 + -0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x13) as *mut u8);
        *((v9 as i64 + -0x12) as *mut u8) = -(((*((v9 as i64 + -0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x12) as *mut u8);
        *((v9 as i64 + -0x11) as *mut u8) = -(((*((v9 as i64 + -0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0x11) as *mut u8);
        *(&mut v9[-4] as *mut u8) = -(((*(&mut v9[-4] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-4] as *mut u8);
        *((v9 as i64 + -0xf) as *mut u8) = -(((*((v9 as i64 + -0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0xf) as *mut u8);
        *((v9 as i64 + -0xe) as *mut u8) = -(((*((v9 as i64 + -0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0xe) as *mut u8);
        *((v9 as i64 + -0xd) as *mut u8) = -(((*((v9 as i64 + -0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0xd) as *mut u8);
        *(&mut v9[-3] as *mut u8) = -(((*(&mut v9[-3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-3] as *mut u8);
        *((v9 as i64 + -0xb) as *mut u8) = -(((*((v9 as i64 + -0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -0xb) as *mut u8);
        *((v9 as i64 + -10) as *mut u8) = -(((*((v9 as i64 + -10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -10) as *mut u8);
        *((v9 as i64 + -9) as *mut u8) = -(((*((v9 as i64 + -9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -9) as *mut u8);
        *(&mut v9[-2] as *mut u8) = -(((*(&mut v9[-2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-2] as *mut u8);
        *((v9 as i64 + -7) as *mut u8) = -(((*((v9 as i64 + -7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -7) as *mut u8);
        *((v9 as i64 + -6) as *mut u8) = -(((*((v9 as i64 + -6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -6) as *mut u8);
        *((v9 as i64 + -5) as *mut u8) = -(((*((v9 as i64 + -5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -5) as *mut u8);
        *(&mut v9[-1] as *mut u8) = -(((*(&mut v9[-1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[-1] as *mut u8);
        *((v9 as i64 + -3) as *mut u8) = -(((*((v9 as i64 + -3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -3) as *mut u8);
        *((v9 as i64 + -2) as *mut u8) = -(((*((v9 as i64 + -2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -2) as *mut u8);
        *((v9 as i64 + -1) as *mut u8) = -(((*((v9 as i64 + -1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + -1) as *mut u8);
        v10 = &mut v9[0x10];
        *(v9 as *mut u8) = -(((*(v9 as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(v9 as *mut u8);
        *((v9 as i64 + 1) as *mut u8) = -(((*((v9 as i64 + 1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 1) as *mut u8);
        *((v9 as i64 + 2) as *mut u8) = -(((*((v9 as i64 + 2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 2) as *mut u8);
        *((v9 as i64 + 3) as *mut u8) = -(((*((v9 as i64 + 3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 3) as *mut u8);
        *(&mut v9[1] as *mut u8) = -(((*(&mut v9[1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[1] as *mut u8);
        *((v9 as i64 + 5) as *mut u8) = -(((*((v9 as i64 + 5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 5) as *mut u8);
        *((v9 as i64 + 6) as *mut u8) = -(((*((v9 as i64 + 6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 6) as *mut u8);
        *((v9 as i64 + 7) as *mut u8) = -(((*((v9 as i64 + 7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 7) as *mut u8);
        *(&mut v9[2] as *mut u8) = -(((*(&mut v9[2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[2] as *mut u8);
        *((v9 as i64 + 9) as *mut u8) = -(((*((v9 as i64 + 9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 9) as *mut u8);
        *((v9 as i64 + 10) as *mut u8) = -(((*((v9 as i64 + 10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 10) as *mut u8);
        *((v9 as i64 + 0xb) as *mut u8) = -(((*((v9 as i64 + 0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0xb) as *mut u8);
        *(&mut v9[3] as *mut u8) = -(((*(&mut v9[3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[3] as *mut u8);
        *((v9 as i64 + 0xd) as *mut u8) = -(((*((v9 as i64 + 0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0xd) as *mut u8);
        *((v9 as i64 + 0xe) as *mut u8) = -(((*((v9 as i64 + 0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0xe) as *mut u8);
        *((v9 as i64 + 0xf) as *mut u8) = -(((*((v9 as i64 + 0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0xf) as *mut u8);
        *(&mut v9[4] as *mut u8) = -(((*(&mut v9[4] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[4] as *mut u8);
        *((v9 as i64 + 0x11) as *mut u8) = -(((*((v9 as i64 + 0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x11) as *mut u8);
        *((v9 as i64 + 0x12) as *mut u8) = -(((*((v9 as i64 + 0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x12) as *mut u8);
        *((v9 as i64 + 0x13) as *mut u8) = -(((*((v9 as i64 + 0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x13) as *mut u8);
        *(&mut v9[5] as *mut u8) = -(((*(&mut v9[5] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[5] as *mut u8);
        *((v9 as i64 + 0x15) as *mut u8) = -(((*((v9 as i64 + 0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x15) as *mut u8);
        *((v9 as i64 + 0x16) as *mut u8) = -(((*((v9 as i64 + 0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x16) as *mut u8);
        *((v9 as i64 + 0x17) as *mut u8) = -(((*((v9 as i64 + 0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x17) as *mut u8);
        *(&mut v9[6] as *mut u8) = -(((*(&mut v9[6] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[6] as *mut u8);
        *((v9 as i64 + 0x19) as *mut u8) = -(((*((v9 as i64 + 0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x19) as *mut u8);
        *((v9 as i64 + 0x1a) as *mut u8) = -(((*((v9 as i64 + 0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x1a) as *mut u8);
        *((v9 as i64 + 0x1b) as *mut u8) = -(((*((v9 as i64 + 0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x1b) as *mut u8);
        *(&mut v9[7] as *mut u8) = -(((*(&mut v9[7] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v9[7] as *mut u8);
        *((v9 as i64 + 0x1d) as *mut u8) = -(((*((v9 as i64 + 0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x1d) as *mut u8);
        *((v9 as i64 + 0x1e) as *mut u8) = -(((*((v9 as i64 + 0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x1e) as *mut u8);
        *((v9 as i64 + 0x1f) as *mut u8) = -(((*((v9 as i64 + 0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v9 as i64 + 0x1f) as *mut u8);
        v21 -= 0x40;
        v9 = v10;
        if !(v21 != 0) {
          break;
        }
      }
      if a1 != v4 {
        v21 = v4;
        if a1 & 0x38 == 0 {
          /* kuna: unstructured goto to label_102600dcc */ panic!("kuna: unstructured goto to label_102600dcc");
        }
        /* kuna: unstructured goto to label_102600d88 */ panic!("kuna: unstructured goto to label_102600d88");
      }
    }
    else {
      v21 = 0;
// label_102600d88:
      v4 = a1 & 0x7ffffffffffffff8;
      v8 = v21 - v4;
      v11 = (v2 as i64 + v21) as *mut u64;
      loop {
        v13 = *v11;
        v14 = ((v13 as u64) >> 8) as u8;
        v15 = ((v13 as u64) >> 0x10) as u8;
        v16 = ((v13 as u64) >> 0x18) as u8;
        v17 = ((v13 as u64) >> 0x20) as u8;
        v18 = ((v13 as u64) >> 0x28) as u8;
        v19 = ((v13 as u64) >> 0x30) as u8;
        v20 = ((v13 as u64) >> 0x38) as u8;
        v21 = CONCAT17(-(((v20 + 0xbf) as u8) < 0x1a),CONCAT16(-(((v19 + 0xbf) as u8) < 0x1a),CONCAT15(-(((v18 + 0xbf) as u8) < 0x1a),CONCAT14(-(((v17 + 0xbf) as u8) < 0x1a),CONCAT13(-(((v16 + 0xbf) as u8) < 0x1a),CONCAT12(-(((v15 + 0xbf) as u8) < 0x1a),CONCAT11(-(((v14 + 0xbf) as u8) < 0x1a),-(((v13 as u8 + 0xbf) as u8) < 0x1a)))))))) & 0x2020202020202020;
        v12 = &mut v11[1];
        *v11 = CONCAT17((v21 >> 0x38) as u8 | v20,CONCAT16((v21 >> 0x30) as u8 | v19,CONCAT15((v21 >> 0x28) as u8 | v18,CONCAT14((v21 >> 0x20) as u8 | v17,CONCAT13((v21 >> 0x18) as u8 | v16,CONCAT12((v21 >> 0x10) as u8 | v15,CONCAT11((v21 >> 8) as u8 | v14,v21 as u8 | v13 as u8)))))));
        v8 += 8;
        v11 = v12;
        if !(v8 != 0) {
          break;
        }
      }
      if a1 != v4 {
        /* kuna: unstructured goto to label_102600dcc */ panic!("kuna: unstructured goto to label_102600dcc");
      }
    }
  }
  else {
    v4 = 0;
// label_102600dcc:
    v8 = a1 - v4;
    v5 = (v2 as i64 + v4) as *mut u8;
    loop {
      v14 = 0x20;
      if 0x1a <= *v5 as u32 - 0x41 {
        v14 = 0;
      }
      v6 = &mut v5[1];
      *v5 = v14 | *v5;
      v8 -= 1;
      v5 = v6;
      if !(v8 != 0) {
        break;
      }
    }
  }
  v1 = 0;
  if 4 <= (a1 as i64) { // branch-flip
    if a1 != 4 {
      if a1 != 5 { // branch-flip
        if a1 == 0xb {
          v1 = *(v2 as *mut i64) == 0x7263736c6c656873 && *((v2 as i64 + 3) as *mut i64) == 0x7470697263736c6c;
        }
      }
      else {
        v1 = *v2 == 0x6c656873 && *(&mut v2[1] as *mut u8) == b'l';
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1); // return-dupe
      return v1;
    }
    v3 = *v2;
    v7 = 0x68736162;
  }
  else {
    if a1 != 2 {
      if a1 == 3 {
        if *(v2 as *mut u16) != 0x737a || *((v2 as i64 + 2) as *mut u8) != b'h' { // branch-flip
          v1 = *(v2 as *mut u16) == 0x736b && *((v2 as i64 + 2) as *mut u8) == b'h';
        }
        else {
          v1 = 1;
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1);
      return v1;
    }
    v3 = *(v2 as *mut u16) as u32;
    v7 = 0x6873;
  }
  v1 = v3 == v7;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1,1);
  return v1;
}
