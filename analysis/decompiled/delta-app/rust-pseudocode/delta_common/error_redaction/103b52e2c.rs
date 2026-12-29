// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::error_redaction::path_end
// Address: 0x103b52e2c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common15error_redaction8path_end(mut a0: i64, mut a1: *mut u8, mut a2: *mut u8, mut a3: u32) -> *mut u8
{
  let mut v1: *mut u8; // x25
  let mut v2: *mut u8; // x12 | x2
  let mut v3: i64; // x12
  let mut v4: i64; // x12
  let mut v5: u8; // w11 | w9
  let mut v6: u32; // w10 | w14
  let mut v7: bool; // tmp
  let mut v8: i64; // stack - 0x88 | x11 | x23 | x8
  let mut v9: bool; // tmp
  let mut v10: i64; // stack - 0x98 | x8
  let mut v11: *mut u8; // stack - 0x80 | x19 | x8
  let mut v12: i64; // stack - 0x78 | x0 | x21
  let mut v13: u8; // tmpzr | zr
  let mut v14: i32; // w0 | w13
  let mut v15: u32; // w10 | w13
  let mut v16: *mut u8; // stack - 0x70 | stack - 0x80 | x1 | x10 | x19 | x2 | x20 | x27 | x8
  let mut v17: u64; // x10
  let mut v18: *mut u8; // x25
  let mut v19: *mut u8; // x10 | x27
  let mut v20: u32; // w11 | w12 | w28 | w9
  let mut v21: u32; // w12 | w28
  let mut v22: i64; // stack - 0x90 | x12 | x8
  let mut v23: i64; // stack - 0x88 | x11 | x23 | x8
  let mut v24: *mut u8; // stack - 0x70 | x1 | x19 | x20
  let mut v25: *mut *mut u8; // stack - 0x68 | x8
  
  v10 = 0;
  v22 = 4;
  v23 = 0;
  if a2 != core::ptr::null_mut__ {
    v13 = a2 == a1;
    if a1 <= a2 {
      /* kuna: unstructured goto to label_103b52e9c */ panic!("kuna: unstructured goto to label_103b52e9c");
    }
    v13 = a2[a0] == 0xc0;
    if (a2[a0] as u8) <= 0xbf {
      loop {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,a2,a1,0x109767508);
// label_103b52e9c:
        if !(!(v13 as bool)) {
          break;
        }
      }
    }
  }
  v16 = a2;
  if a2 == a1 {
// label_103b533a0:
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v10 << 2,4);
    }
    return v16;
  }
  v7 = 0;
  v19 = &mut a2[a0];
  v18 = core::ptr::null_mut__;
  v20 = 0xffffffff;
// label_103b52ef4:
  v8 = v23;
  v16 = &mut v19[1];
  v21 = *v19 as u32;
  if b'\0' <= (*v19 as u8) { // branch-flip
    v1 = &mut v16[v18 as i64 - v19 as i64];
    v2 = &mut (&mut v18[a2 as i64])[1];
    v19 = v16;
  }
  else {
    if 0xe0 <= v21 { // branch-flip
      v15 = v19[2] & 0x3f | (v19[1] & 0x3f) << 6;
      if 0xf0 <= v21 { // branch-flip
        v16 = &mut v19[4];
        v21 = v19[3] & 0x3f | v15 << 6 | (v21 & 7) << 0x12;
      }
      else {
        v16 = &mut v19[3];
        v21 = v15 | (v21 & 0x1f) << 0xc;
      }
    }
    else {
      v16 = &mut v19[2];
      v21 = v19[1] & 0x3f | (v21 & 0x1f) << 6;
    }
    v1 = &mut v16[v18 as i64 - v19 as i64];
    v3 = 3;
    if 0x10000 <= v21 {
      v3 = 4;
    }
    v4 = 2;
    if 0x800 <= v21 {
      v4 = v3;
    }
    if v21 <= 0x7f {
      v4 = 1;
    }
    v2 = &mut (&mut v18[a2 as i64])[v4];
    v19 = v16;
  }
  if v2 != core::ptr::null_mut__ {
    v11 = &mut v18[a2 as i64];
    if a1 <= v2 { // branch-flip
      if v2 != a1 {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v2,a1,0x109767520); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
    }
    else if (v2[a0] as u8) <= 0xbf {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v2,a1,0x109767520);
    }
  }
  v11 = &mut v18[a2 as i64];
  if v2 == a1 {
    v17 = 0xffffffff;
// label_103b53070:
    if a3 == 0xffffffff {
      /* kuna: unstructured goto to label_103b52fe8 */ panic!("kuna: unstructured goto to label_103b52fe8");
    }
// label_103b53074:
    if v21 == a3 && !v7 {
      /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
    }
    /* kuna: unstructured goto to label_103b53084 */ panic!("kuna: unstructured goto to label_103b53084");
  }
  v2 = &mut v2[a0];
  v15 = *v2 as u32;
  v17 = v15 as u64;
  if b'\0' <= (*v2 as u8) {
    /* kuna: unstructured goto to label_103b53070 */ panic!("kuna: unstructured goto to label_103b53070");
  }
  if 0xe0 <= v15 { // branch-flip
    v6 = v2[2] & 0x3f | (v2[1] & 0x3f) << 6;
    if 0xf0 <= v15 {
      v17 = (v2[3] & 0x3f | v6 << 6 | (v15 & 7) << 0x12) as u64;
      /* kuna: unstructured goto to label_103b53070 */ panic!("kuna: unstructured goto to label_103b53070");
    }
    v6 |= (v15 & 0x1f) << 0xc;
  }
  else {
    v6 = v2[1] & 0x3f | (v15 & 0x1f) << 6;
  }
  v17 = v6 as u64;
  if a3 != 0xffffffff {
    /* kuna: unstructured goto to label_103b53074 */ panic!("kuna: unstructured goto to label_103b53074");
  }
// label_103b52fe8:
  v14 = 0x28;
  v15 = v17 as u32;
  v9 = 0;
  match v21 {
    10 | 0xd => {
      break;
    }
    0xb | 0xc | 0xe | 0xf | 0x10 | 0x11 | 0x12 | 0x13 | 0x14 | 0x15 | 0x16 | 0x17 | 0x18 | 0x19 | 0x1a | 0x1b | 0x1c | 0x1d | 0x1e | 0x1f | 0x20 | 0x21 | 0x23 | 0x24 | 0x25 | 0x26 | 0x2a | 0x2b | 0x2c | 0x2d | 0x2e | 0x2f | 0x30 | 0x31 | 0x32 | 0x33 | 0x34 | 0x35 | 0x36 | 0x37 | 0x38 | 0x39 | 0x3b | 0x3c | 0x3d | 0x3f | 0x40 | 0x41 | 0x42 | 0x43 | 0x44 | 0x45 | 0x46 | 0x47 | 0x48 | 0x49 | 0x4a | 0x4b | 0x4c | 0x4d | 0x4e | 0x4f | 0x50 | 0x51 | 0x52 | 0x53 | 0x54 | 0x55 | 0x56 | 0x57 | 0x58 | 0x59 | 0x5a | 0x5e | 0x5f => {
      /* kuna: unstructured goto to label_103b52ee8 */ panic!("kuna: unstructured goto to label_103b52ee8");
    }
    0x22 | 0x60 => {
// label_103b52ee0:
      if !v7 {
        /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
      }
      /* kuna: unstructured goto to label_103b52ee4 */ panic!("kuna: unstructured goto to label_103b52ee4");
    }
    0x27 => {
      if v7 {
        /* kuna: unstructured goto to label_103b52ee4 */ panic!("kuna: unstructured goto to label_103b52ee4");
      }
      if ((v15 != 0xffffffff && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if 0x85 <= v15 {
          v20 = v15 >> 8;
          if 0x20 <= v20 { // branch-flip
            if v20 == 0x20 {
              v5 = (WHITESPACE_MAP[v17 & 0xff] as u8) >> 1;
              /* kuna: unstructured goto to label_103b53394 */ panic!("kuna: unstructured goto to label_103b53394");
            }
            if v20 == 0x30 {
              if v15 != 0x3000 {
                /* kuna: unstructured goto to label_103b52ee4 */ panic!("kuna: unstructured goto to label_103b52ee4");
              }
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else if v20 != 0 { // branch-flip
            if v20 == 0x16 {
              if v15 != 0x1680 {
                /* kuna: unstructured goto to label_103b52ee4 */ panic!("kuna: unstructured goto to label_103b52ee4");
              }
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else {
            v5 = WHITESPACE_MAP[v17 & 0xff] as u8;
// label_103b53394:
            if v5 & 1 != 0 {
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
        }
        v9 = 0;
        if (0x34 < v15 - 0x29 || (1 << ((v15 - 0x29) as u64 & 0x3f) & 0x10000000000009 == 0)) {
          /* kuna: unstructured goto to label_103b52ee8 */ panic!("kuna: unstructured goto to label_103b52ee8");
        }
      }
    }
    0x28 | 0x5b => {
      if v23 == v10 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVeccE8grow_oneCs3Y9O23Z6fDg_9gix_utils(&mut v10);
      }
      *((v22 + v8 * 4) as *mut u32) = v21;
      v23 = v8 + 1;
      v9 = 0;
      /* kuna: unstructured goto to label_103b52ee8 */ panic!("kuna: unstructured goto to label_103b52ee8");
    }
    0x29 => {
      /* kuna: unstructured goto to label_103b531d0 */ panic!("kuna: unstructured goto to label_103b531d0");
    }
    0x3a => {
      if ((v15 != 0xffffffff && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if 0x85 <= v15 {
          v20 = v15 >> 8;
          if 0x20 <= v20 { // branch-flip
            if v20 == 0x20 {
              v5 = (WHITESPACE_MAP[v17 & 0xff] as u8) >> 1;
              /* kuna: unstructured goto to label_103b53364 */ panic!("kuna: unstructured goto to label_103b53364");
            }
            if (v20 == 0x30 && (v15 == 0x3000)) {
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else if v20 != 0 { // branch-flip
            if (v20 == 0x16 && (v15 == 0x1680)) {
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else {
            v5 = WHITESPACE_MAP[v17 & 0xff] as u8;
// label_103b53364:
            if v5 & 1 != 0 {
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
        }
        v25 = &mut v11;
        v12 = a0;
        v24 = a1;
        v14 = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtNtCs8Mbv00yxnRz_4core4cell4lazy8LazyCellNtNtNtCs678bS8kaJWH_5regex5regex6string5RegexEE4withNCNvNtCs5yj3heXl1W2_12delta_common15error_redaction8path_end0bEB2z_(0x109767538,&mut v12);
        v16 = v11;
        if v14 == 0 {
          v9 = 0;
          /* kuna: unstructured goto to label_103b52ee8 */ panic!("kuna: unstructured goto to label_103b52ee8");
        }
        /* kuna: unstructured goto to label_103b533a0 */ panic!("kuna: unstructured goto to label_103b533a0");
      }
    }
    0x3e => {
      if v20 == 0x2d {
        /* kuna: unstructured goto to label_103b52ee4 */ panic!("kuna: unstructured goto to label_103b52ee4");
      }
    }
    0x5c => {
      /* kuna: unstructured goto to label_103b5308c */ panic!("kuna: unstructured goto to label_103b5308c");
    }
    0x5d => {
      v14 = 0x5b;
// label_103b531d0:
      if (v23 != 0 && (*((v22 + (v23 + -1) * 4) as *mut i32) == v14)) {
        v23 -= 1;
// label_103b53084:
        if v21 != 0x5c { // branch-flip
// label_103b52ee4:
          v9 = 0;
        }
        else {
// label_103b5308c:
          v9 = (v7 ^ 1) as bool;
        }
        /* kuna: unstructured goto to label_103b52ee8 */ panic!("kuna: unstructured goto to label_103b52ee8");
      }
      if ((v15 != 0xffffffff && (v15 != 0x20)) && (5 <= v15 - 9)) {
        if 0x85 <= v15 {
          v20 = v15 >> 8;
          if 0x20 <= v20 { // branch-flip
            if v20 == 0x20 {
              v5 = (WHITESPACE_MAP[v17 & 0xff] as u8) >> 1;
              /* kuna: unstructured goto to label_103b53318 */ panic!("kuna: unstructured goto to label_103b53318");
            }
            if v20 == 0x30 {
              if v15 != 0x3000 {
                /* kuna: unstructured goto to label_103b53084 */ panic!("kuna: unstructured goto to label_103b53084");
              }
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else if v20 != 0 { // branch-flip
            if v20 == 0x16 {
              if v15 != 0x1680 {
                /* kuna: unstructured goto to label_103b53084 */ panic!("kuna: unstructured goto to label_103b53084");
              }
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
          else {
            v5 = WHITESPACE_MAP[v17 & 0xff] as u8;
// label_103b53318:
            if v5 & 1 != 0 {
              /* kuna: unstructured goto to label_103b53398 */ panic!("kuna: unstructured goto to label_103b53398");
            }
          }
        }
        if (0x3b < v15 || (1 << (v17 & 0x3f) & 0xc00500000000000 == 0)) {
          /* kuna: unstructured goto to label_103b53084 */ panic!("kuna: unstructured goto to label_103b53084");
        }
      }
    }
    _ => {
      if (v21 == 0x2019 || (v21 == 0x201d)) {
        /* kuna: unstructured goto to label_103b52ee0 */ panic!("kuna: unstructured goto to label_103b52ee0");
      }
// label_103b52ee8:
      v7 = v9;
      v18 = v1;
      v20 = v21;
      v16 = a1;
      if v19 == &mut a1[a0] {
        /* kuna: unstructured goto to label_103b533a0 */ panic!("kuna: unstructured goto to label_103b533a0");
      }
      /* kuna: unstructured goto to label_103b52ef4 */ panic!("kuna: unstructured goto to label_103b52ef4");
    }
    
  }
// label_103b53398:
  v16 = v11;
  /* kuna: unstructured goto to label_103b533a0 */ panic!("kuna: unstructured goto to label_103b533a0");
}
