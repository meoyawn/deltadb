// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103b519e4
// Symbol: __RNvNtCs5yj3heXl1W2_12delta_common15error_redaction22retained_prefix_length
// Demangled: delta_common::error_redaction::retained_prefix_length

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common15error_redaction22retained_prefix_length(mut a0: *mut u32, mut a1: u64) -> i64 // ite-dedupe
{
  let mut v1: u8; // w12
  let mut v2: bool; // tmpzr | zr
  let mut v3: u8; // tmpzr | zr
  let mut v4: bool; // tmpzr | zr
  let mut v5: u64; // x1 | x11 | x2 | x8 | x9
  let mut v6: u8; // w10 | w11 | w12 | w13 | w14 | w15 | w16 | w8
  let mut v7: u8; // w11 | w12 | w13 | w14 | w8
  let mut v8: u64; // x1 | x10 | x11 | x12 | x14 | x20 | x8 | x9
  let mut v9: u64; // x8
  let mut v10: u64; // x8
  let mut v11: u64; // x8
  let mut v12: i64; // x10 | x11 | x12 | x15 | x8
  let mut v13: *mut u32; // x9
  let mut v14: *mut u32; // x9
  let mut v15: *mut u32; // x9
  let mut v16: *mut u32; // x10 | x9
  let mut v17: *mut u8; // x10
  let mut v18: *mut u8; // x10 | x11
  let mut v19: u64; // x1 | x10 | x11 | x8 | x9
  let mut v20: u64; // x10
  let mut v21: i64; // x10 | x11 | x12 | x15 | x8
  let mut v22: u32; // w10 | w11 | w12 | w13 | w14 | w15 | w16 | w17
  let mut v23: *mut u32; // x11 | x13 | x14
  let mut v24: *mut u32; // x0 | x10 | x11 | x12 | x13 | x14
  let mut v25: u8; // w12
  let mut v26: u32; // w10 | w11 | w12 | w13 | w14 | w16 | w17
  let mut v27: u8; // w13 | w14 | w15
  let mut v28: *mut u32; // x0 | x10 | x11 | x12 | x13 | x14
  let mut v29: i64; // x19
  let mut v30: [u8; 16]; // x1:x0
  
  v29 = 0;
  v5 = 7;
  v8 = a1 - 7;
  v2 = v8 == 0;
  if a1 <= 6 || v2 {
    /* kuna: unstructured goto to label_103b51a14 */ panic!("kuna: unstructured goto to label_103b51a14");
  }
// label_103b51a04:
  if 0xc0 <= *((a0 as i64 + 7) as *mut u8) {
    loop {
      v7 = 0x20;
      v6 = v7;
      if 0x1a <= *(a0 as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *(a0 as *mut u8) != 0x66 {
        break;
      }
      if 0x1a <= *((a0 as i64 + 1) as *mut u8) as u32 - 0x41 {
        v7 = 0;
      }
      if v7 | *((a0 as i64 + 1) as *mut u8) != 0x69 {
        break;
      }
      v7 = 0x20;
      v6 = v7;
      if 0x1a <= *((a0 as i64 + 2) as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *((a0 as i64 + 2) as *mut u8) != 0x6c {
        break;
      }
      v6 = v7;
      if 0x1a <= *((a0 as i64 + 3) as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *((a0 as i64 + 3) as *mut u8) != 0x65 {
        break;
      }
      v6 = v7;
      if 0x1a <= *(&mut a0[1] as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *(&mut a0[1] as *mut u8) != 0x3a {
        break;
      }
      if 0x1a <= *((a0 as i64 + 5) as *mut u8) as u32 - 0x41 {
        v7 = 0;
      }
      if v7 | *((a0 as i64 + 5) as *mut u8) != 0x2f {
        break;
      }
      v6 = 0x20;
      if 0x1a <= *((a0 as i64 + 6) as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *((a0 as i64 + 6) as *mut u8) != 0x2f {
        break;
      }
      v19 = a1 - 8;
      if a1 <= 7 {
        return v5 + v29;
      }
      v16 = (a0 as i64 + 7) as *mut u32;
      v1 = *(v16 as *mut u8);
      if v1 < 0xc0 {
        v30 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,7,a1,0x109767460);
        a1 = SUB168(v30,8);
        a0 = SUB168(v30,0);
// label_103b52df8:
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,8,a1,0x109767478);
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      if v1 != b'/' {
        return v5 + v29;
      }
      if (3 <= v8 && (*((a0 as i64 + 9) as *mut u8) == b':')) {
        if *(&mut a0[2] as *mut u8) < 0xc0 {
          /* kuna: unstructured goto to label_103b52df8 */ panic!("kuna: unstructured goto to label_103b52df8");
        }
        v12 = 8;
        a1 = v19;
        a0 = &mut a0[2];
      }
      else {
        v12 = 7;
        a1 = v8;
        a0 = v16;
      }
      v29 = v12 + v29;
      v8 = a1 - 7;
      v2 = v8 == 0;
      if 7 <= a1 && !v2 {
        /* kuna: unstructured goto to label_103b51a04 */ panic!("kuna: unstructured goto to label_103b51a04");
      }
// label_103b51a14:
      if !v2 {
        v16 = (a0 as i64 + a1) as *mut u32;
        if a1 != 0 {
          /* kuna: unstructured goto to label_103b51c6c */ panic!("kuna: unstructured goto to label_103b51c6c");
        }
        v5 = 0;
        v2 = 0;
        /* kuna: unstructured goto to label_103b521a8 */ panic!("kuna: unstructured goto to label_103b521a8");
      }
    }
  }
  if 9 <= a1 { // branch-flip
    if 0xbf < *(&mut a0[2] as *mut u8) {
// label_103b51b64:
      v7 = 0x20;
      v6 = v7;
      if 0x1a <= *(a0 as *mut u8) as u32 - 0x41 {
        v6 = 0;
      }
      if v6 | *(a0 as *mut u8) == 0x5c {
        if 0x1a <= *((a0 as i64 + 1) as *mut u8) as u32 - 0x41 {
          v7 = 0;
        }
        if v7 | *((a0 as i64 + 1) as *mut u8) == 100 {
          v7 = 0x20;
          v6 = v7;
          if 0x1a <= *((a0 as i64 + 2) as *mut u8) as u32 - 0x41 {
            v6 = 0;
          }
          if v6 | *((a0 as i64 + 2) as *mut u8) == 0x65 {
            if 0x1a <= *((a0 as i64 + 3) as *mut u8) as u32 - 0x41 {
              v7 = 0;
            }
            if v7 | *((a0 as i64 + 3) as *mut u8) == 0x76 {
              v7 = 0x20;
              v6 = v7;
              if 0x1a <= *(&mut a0[1] as *mut u8) as u32 - 0x41 {
                v6 = 0;
              }
              if v6 | *(&mut a0[1] as *mut u8) == 0x69 {
                if 0x1a <= *((a0 as i64 + 5) as *mut u8) as u32 - 0x41 {
                  v7 = 0;
                }
                if v7 | *((a0 as i64 + 5) as *mut u8) == 99 {
                  v7 = 0x20;
                  v6 = v7;
                  if 0x1a <= *((a0 as i64 + 6) as *mut u8) as u32 - 0x41 {
                    v6 = 0;
                  }
                  if v6 | *((a0 as i64 + 6) as *mut u8) == 0x65 {
                    if 0x1a <= *((a0 as i64 + 7) as *mut u8) as u32 - 0x41 {
                      v7 = 0;
                    }
                    if v7 | *((a0 as i64 + 7) as *mut u8) == 0x5c {
                      return v29 + 8;
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  else if a1 == 8 {
    /* kuna: unstructured goto to label_103b51b64 */ panic!("kuna: unstructured goto to label_103b51b64");
  }
  v16 = (a0 as i64 + a1) as *mut u32;
// label_103b51c6c:
  v8 = 0;
  v28 = a0;
  v24 = a0;
  loop {
    v23 = (v24 as i64 + 1) as *mut u32;
    v6 = *(v24 as *mut u8);
    v22 = v6 as u32;
    v24 = v23;
    if (v6 as u8) < b'\0' {
      v26 = *((v28 as i64 + 1) as *mut u8) & 0x3f;
      if 0xe0 <= v22 { // branch-flip
        v26 = *((v28 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
        if 0xf0 <= v22 { // branch-flip
          v22 = *((v28 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
          v24 = &mut v28[1];
        }
        else {
          v22 = v26 | (v22 & 0x1f) << 0xc;
          v24 = (v28 as i64 + 3) as *mut u32;
        }
      }
      else {
        v22 = v26 | (v22 & 0x1f) << 6;
        v24 = (v28 as i64 + 2) as *mut u32;
      }
    }
    if (v22 != 0x5c && (v22 != 0x2f)) {
      /* kuna: unstructured goto to label_103b51d28 */ panic!("kuna: unstructured goto to label_103b51d28");
    }
    v8 = (v8 - v28 as i64) + v24 as i64;
    v28 = v24;
    if !(v24 != v16) {
      break;
    }
  }
  v8 = a1;
// label_103b51d28:
  if 4 <= a1 {
    v22 = (*a0 & 0xff00ff00) >> 8 | (*a0 & 0xff00ff) << 8;
    v26 = v22 >> 0x10 | v22 << 0x10;
    v22 = (v26 < 0x5c3f3f5c) as u32;
    if 0x5c3f3f5d <= v26 {
      v22 = 0xffffffff;
    }
    v5 = 4;
    if v22 == 0 {
      /* kuna: unstructured goto to label_103b52018 */ panic!("kuna: unstructured goto to label_103b52018");
    }
  }
  v5 = 0;
  if v8 <= 1 {
    /* kuna: unstructured goto to label_103b52018 */ panic!("kuna: unstructured goto to label_103b52018");
  }
  v18 = (a0 as i64 + v8) as *mut u8;
  v3 = a1 == v8;
  if a1 <= v8 {
    /* kuna: unstructured goto to label_103b51da4 */ panic!("kuna: unstructured goto to label_103b51da4");
  }
  v3 = *v18 == 0xc0;
  if (*v18 as u8) <= 0xbf {
    loop {
      v30 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v8,a1,0x109767490);
      a1 = SUB168(v30,8);
      a0 = SUB168(v30,0);
      v8 = v9;
      v16 = v13;
      v18 = v17;
// label_103b51da4:
      if !(!(v3 as bool)) {
        break;
      }
    }
  }
  if a1 == v8 {
    return a1 + v29;
  }
  v22 = *v18 as u32;
  if b'\0' <= (*v18 as u8) { // branch-flip
    if v22 != 0x2e && v22 != 0x3f {
      return v8 + v29;
    }
  }
  else if 0xe0 <= v22 { // branch-flip
    v26 = v18[2] & 0x3f | (v18[1] & 0x3f) << 6;
    if 0xf0 <= v22 { // branch-flip
      v22 = v18[3] & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
      if v22 != 0x2e && v22 != 0x3f {
        return v8 + v29;
      }
    }
    else {
      v26 |= (v22 & 0x1f) << 0xc;
      if v26 != 0x2e && v26 != 0x3f {
        return v8 + v29;
      }
    }
  }
  else {
    v22 = v18[1] & 0x3f | (v22 & 0x1f) << 6;
    if v22 != 0x2e && v22 != 0x3f {
      return v8 + v29;
    }
  }
  if (a1 - v8 < 2 || ((v18[1] != 0x5c && (v18[1] != 0x2f)))) {
    return v8 + v29;
  }
  v5 = v8 + 1;
  v19 = a1;
  if v8 != 0xffffffffffffffff {
    v19 = a1 - v5;
    if a1 < v5 || v19 == 0 {
      if v19 != 0 {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
      }
      v19 = 0;
    }
  }
  v12 = 0;
  v21 = a1 - v5;
  if v21 != 0 {
    v24 = (a0 as i64 + v5) as *mut u32;
    v28 = v24;
    loop {
      v23 = (v24 as i64 + 1) as *mut u32;
      v6 = *(v24 as *mut u8);
      v22 = v6 as u32;
      v24 = v23;
      if (v6 as u8) < b'\0' {
        v26 = *((v28 as i64 + 1) as *mut u8) & 0x3f;
        if 0xe0 <= v22 { // branch-flip
          v26 = *((v28 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
          if 0xf0 <= v22 { // branch-flip
            v22 = *((v28 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
            v24 = &mut v28[1];
          }
          else {
            v22 = v26 | (v22 & 0x1f) << 0xc;
            v24 = (v28 as i64 + 3) as *mut u32;
          }
        }
        else {
          v22 = v26 | (v22 & 0x1f) << 6;
          v24 = (v28 as i64 + 2) as *mut u32;
        }
      }
      if (v22 != 0x5c && (v22 != 0x2f)) {
        /* kuna: unstructured goto to label_103b51f58 */ panic!("kuna: unstructured goto to label_103b51f58");
      }
      v12 = (v12 - v28 as i64) + v24 as i64;
      v28 = v24;
      if !(v24 != v16) {
        break;
      }
    }
    v12 = v21;
  }
// label_103b51f58:
  v5 = (v5 - v21) + v19 + v12;
  if v5 != 0 {
    v3 = a1 == v5;
    if a1 <= v5 {
      /* kuna: unstructured goto to label_103b51f8c */ panic!("kuna: unstructured goto to label_103b51f8c");
    }
    v3 = *((a0 as i64 + v5) as *mut u8) == 0xc0;
    if *((a0 as i64 + v5) as *mut u8) <= 0xbf {
      loop {
        v30 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
        a1 = SUB168(v30,8);
        a0 = SUB168(v30,0);
        v8 = v10;
        v16 = v14;
// label_103b51f8c:
        if !(!(v3 as bool)) {
          break;
        }
      }
    }
  }
  v18 = (a0 as i64 + v5) as *mut u8;
  if 4 <= a1 - v5 { // branch-flip
    if (v18[3] as u8) <= 0xbf {
      /* kuna: unstructured goto to label_103b52018 */ panic!("kuna: unstructured goto to label_103b52018");
    }
  }
  else if a1 - v5 != 3 {
    /* kuna: unstructured goto to label_103b52018 */ panic!("kuna: unstructured goto to label_103b52018");
  }
  v7 = 0x20;
  v6 = v7;
  if 0x1a <= *v18 as u32 - 0x41 {
    v6 = 0;
  }
  if v6 | *v18 == 0x75 {
    if 0x1a <= v18[1] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[1] == 0x6e {
      v6 = 0x20;
      if 0x1a <= v18[2] as u32 - 0x41 {
        v6 = 0;
      }
      v2 = v6 | v18[2] != 99;
      v19 = v5 + 3;
      if ((!v2 && v19 <= a1) && (v2 || a1 != v19) && ((*((a0 as i64 + v19) as *mut u8) == b'\\' || (*((a0 as i64 + v19) as *mut u8) == b'/')))) {
        return (a1 - __RINvMNtCs8Mbv00yxnRz_4core3stre18trim_start_matchesAcj2_ECs5yj3heXl1W2_12delta_common(a0 as i64 + v19,a1 - v19)) + v29;
      }
    }
  }
// label_103b52018:
  if (v5 < a1 && (v19 = v5 + 1, (*((a0 as i64 + v5) as *mut u8) & 0xffffffdf) - 0x41 <= 0x19 && v19 < a1)) {
    /* kuna: unstructured goto to label_103b52080 */ panic!("kuna: unstructured goto to label_103b52080");
  }
// label_103b5203c:
  if v5 != 0 {
    return v5 + v29;
  }
  v2 = 0;
  v5 = v8;
  if v8 != 0 {
    loop {
      if a1 <= v5 { // branch-flip
        if v5 == a1 {
          /* kuna: unstructured goto to label_103b521a8 */ panic!("kuna: unstructured goto to label_103b521a8");
        }
      }
      else if 0xbf < *((a0 as i64 + v5) as *mut u8) {
        /* kuna: unstructured goto to label_103b521a8 */ panic!("kuna: unstructured goto to label_103b521a8");
      }
      v30 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,v5,a1,0x1097674d8);
      a1 = SUB168(v30,8);
      a0 = SUB168(v30,0);
      v8 = v11;
      v16 = v15;
      v19 = v20;
// label_103b52080:
      if *((a0 as i64 + v19) as *mut u8) != b':' {
        break;
      }
      v19 = v5 + 2;
      if a1 < v19 || a1 - v19 == 0 {
        break;
      }
      v24 = (a0 as i64 + v19) as *mut u32;
      if (*(v24 as *mut u8) != b'/' && (*(v24 as *mut u8) != b'\\')) {
        break;
      }
      v12 = 0;
      v28 = v24;
      loop {
        v23 = (v24 as i64 + 1) as *mut u32;
        v6 = *(v24 as *mut u8);
        v22 = v6 as u32;
        v24 = v23;
        if (v6 as u8) < b'\0' {
          v26 = *((v28 as i64 + 1) as *mut u8) & 0x3f;
          if 0xe0 <= v22 { // branch-flip
            v26 = *((v28 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
            if 0xf0 <= v22 { // branch-flip
              v22 = *((v28 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
              v24 = &mut v28[1];
            }
            else {
              v22 = v26 | (v22 & 0x1f) << 0xc;
              v24 = (v28 as i64 + 3) as *mut u32;
            }
          }
          else {
            v22 = v26 | (v22 & 0x1f) << 6;
            v24 = (v28 as i64 + 2) as *mut u32;
          }
        }
        if (v22 != 0x5c && (v22 != 0x2f)) {
          /* kuna: unstructured goto to label_103b52198 */ panic!("kuna: unstructured goto to label_103b52198");
        }
        v12 = (v12 - v28 as i64) + v24 as i64;
        v28 = v24;
        if !(v24 != v16) {
          break;
        }
      }
      v12 = a1 - v19;
// label_103b52198:
      v5 = v12 + v19;
      v2 = 1;
      if v5 == 0 {
        /* kuna: unstructured goto to label_103b521a4 */ panic!("kuna: unstructured goto to label_103b521a4");
      }
    }
    /* kuna: unstructured goto to label_103b5203c */ panic!("kuna: unstructured goto to label_103b5203c");
  }
// label_103b521a4:
  v5 = 0;
// label_103b521a8:
  v18 = (a0 as i64 + v5) as *mut u8;
  v24 = (a0 as i64 + v5) as *mut u32;
  v12 = 0;
  loop {
    v21 = v12;
    if v24 == v16 {
      v21 = a1 - v5;
      break;
    }
    v28 = (v24 as i64 + 1) as *mut u32;
    v22 = *(v24 as *mut u8) as u32;
    if (*(v24 as *mut u8) as u8) <= 0xff {
      v26 = *((v24 as i64 + 1) as *mut u8) & 0x3f;
      if 0xe0 <= v22 { // branch-flip
        v26 = *((v24 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
        if 0xf0 <= v22 { // branch-flip
          v28 = &mut v24[1];
          v22 = *((v24 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
        }
        else {
          v28 = (v24 as i64 + 3) as *mut u32;
          v22 = v26 | (v22 & 0x1f) << 0xc;
        }
      }
      else {
        v28 = (v24 as i64 + 2) as *mut u32;
        v22 = v26 | (v22 & 0x1f) << 6;
      }
    }
    v12 = v21 - v24 as i64;
    v4 = 0;
    if v22 == 0x5c {
      v4 = v2;
    }
    v24 = v28;
    v12 += v28 as i64;
    if !(v22 != 0x2f && !v4) {
      break;
    }
  }
  if v2 {
    v8 = ((v21 - 5) as u64) >> 1 | v21 - 5 << 0x3f;
    if 3 <= (v8 as i64) { // branch-flip
      if v8 == 7 {
        v25 = *v18;
        v27 = v25 + 0xbf;
        /* kuna: unstructured goto to label_103b52a24 */ panic!("kuna: unstructured goto to label_103b52a24");
      }
      if v8 != 4 { // branch-flip
        if v8 != 3 {
          return v5 + v29;
        }
        v25 = *v18;
        v27 = v25 + 0xbf;
      }
      else {
        v25 = *v18;
        v27 = v25 + 0xbf;
// label_103b52438:
        v7 = 0x20;
        v6 = v7;
        if 0x1a <= v27 {
          v6 = 0;
        }
        if v6 | v25 == 0x70 {
          if 0x1a <= v18[1] as u32 - 0x41 {
            v7 = 0;
          }
          if v7 | v18[1] == 0x72 {
            v7 = 0x20;
            v6 = v7;
            if 0x1a <= v18[2] as u32 - 0x41 {
              v6 = 0;
            }
            if v6 | v18[2] == 0x6f {
              if 0x1a <= v18[3] as u32 - 0x41 {
                v7 = 0;
              }
              if v7 | v18[3] == 0x67 {
                v7 = 0x20;
                v6 = v7;
                if 0x1a <= v18[4] as u32 - 0x41 {
                  v6 = 0;
                }
                if v6 | v18[4] == 0x72 {
                  if 0x1a <= v18[5] as u32 - 0x41 {
                    v7 = 0;
                  }
                  if v7 | v18[5] == 0x61 {
                    v7 = 0x20;
                    v6 = v7;
                    if 0x1a <= v18[6] as u32 - 0x41 {
                      v6 = 0;
                    }
                    if v6 | v18[6] == 0x6d {
                      if 0x1a <= v18[7] as u32 - 0x41 {
                        v7 = 0;
                      }
                      if v7 | v18[7] == 0x20 {
                        v6 = 0x20;
                        if 0x1a <= v18[8] as u32 - 0x41 {
                          v6 = 0;
                        }
                        if v6 | v18[8] == 0x66 {
                          v6 = 0x20;
                          if 0x1a <= v18[9] as u32 - 0x41 {
                            v6 = 0;
                          }
                          if v6 | v18[9] == 0x69 {
                            v7 = 0x20;
                            v6 = v7;
                            if 0x1a <= v18[10] as u32 - 0x41 {
                              v6 = 0;
                            }
                            if v6 | v18[10] == 0x6c {
                              if 0x1a <= v18[0xb] as u32 - 0x41 {
                                v7 = 0;
                              }
                              if v7 | v18[0xb] == 0x65 {
                                v6 = 0x20;
                                if 0x1a <= v18[0xc] as u32 - 0x41 {
                                  v6 = 0;
                                }
                                if v6 | v18[0xc] == 0x73 {
                                  /* kuna: unstructured goto to label_103b52860 */ panic!("kuna: unstructured goto to label_103b52860");
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
        if v21 != 0xb {
          if v21 != 0x13 {
            return v5 + v29;
          }
          /* kuna: unstructured goto to label_103b52a24 */ panic!("kuna: unstructured goto to label_103b52a24");
        }
      }
    }
    else {
      if v8 != 0 { // branch-flip
        if v8 != 1 {
          return v5 + v29;
        }
        v25 = *v18;
        v27 = v25 + 0xbf;
      }
      else {
        v25 = *v18;
        v27 = (v25 as u32 - 0x41) as u8;
        v7 = 0x20;
        v6 = v7;
        if 0x1a <= v25 as u32 - 0x41 {
          v6 = 0;
        }
        if v6 | v25 == 0x75 {
          if 0x1a <= v18[1] as u32 - 0x41 {
            v7 = 0;
          }
          if v7 | v18[1] == 0x73 {
            v7 = 0x20;
            v6 = v7;
            if 0x1a <= v18[2] as u32 - 0x41 {
              v6 = 0;
            }
            if v6 | v18[2] == 0x65 {
              if 0x1a <= v18[3] as u32 - 0x41 {
                v7 = 0;
              }
              if v7 | v18[3] == 0x72 {
                v6 = 0x20;
                if 0x1a <= v18[4] as u32 - 0x41 {
                  v6 = 0;
                }
                if v6 | v18[4] == 0x73 {
                  /* kuna: unstructured goto to label_103b52860 */ panic!("kuna: unstructured goto to label_103b52860");
                }
              }
            }
          }
        }
        v8 = ((v21 - 7) as u64) >> 1 | v21 - 7 << 0x3f;
        if 2 < (v8 as i64) {
          if v8 == 3 {
            /* kuna: unstructured goto to label_103b52438 */ panic!("kuna: unstructured goto to label_103b52438");
          }
          if v8 != 6 {
            return v5 + v29;
          }
          /* kuna: unstructured goto to label_103b52a24 */ panic!("kuna: unstructured goto to label_103b52a24");
        }
        if v8 != 0 {
          if v8 != 2 {
            return v5 + v29;
          }
          /* kuna: unstructured goto to label_103b52c5c */ panic!("kuna: unstructured goto to label_103b52c5c");
        }
      }
      v7 = 0x20;
      v6 = v7;
      if 0x1a <= v27 {
        v6 = 0;
      }
      if v6 | v25 == 0x77 {
        if 0x1a <= v18[1] as u32 - 0x41 {
          v7 = 0;
        }
        if v7 | v18[1] == 0x69 {
          v7 = 0x20;
          v6 = v7;
          if 0x1a <= v18[2] as u32 - 0x41 {
            v6 = 0;
          }
          if v6 | v18[2] == 0x6e {
            if 0x1a <= v18[3] as u32 - 0x41 {
              v7 = 0;
            }
            if v7 | v18[3] == 100 {
              v7 = 0x20;
              v6 = v7;
              if 0x1a <= v18[4] as u32 - 0x41 {
                v6 = 0;
              }
              if v6 | v18[4] == 0x6f {
                if 0x1a <= v18[5] as u32 - 0x41 {
                  v7 = 0;
                }
                if v7 | v18[5] == 0x77 {
                  v6 = 0x20;
                  if 0x1a <= v18[6] as u32 - 0x41 {
                    v6 = 0;
                  }
                  if v6 | v18[6] == 0x73 {
                    /* kuna: unstructured goto to label_103b52860 */ panic!("kuna: unstructured goto to label_103b52860");
                  }
                }
              }
            }
          }
        }
      }
      if v21 == 0xb {
        /* kuna: unstructured goto to label_103b52c5c */ panic!("kuna: unstructured goto to label_103b52c5c");
      }
      if v21 != 0x13 {
        if v21 != 0xd {
          return v5 + v29;
        }
        /* kuna: unstructured goto to label_103b52438 */ panic!("kuna: unstructured goto to label_103b52438");
      }
// label_103b52a24:
      v7 = 0x20;
      v6 = v7;
      if 0x1a <= v27 {
        v6 = 0;
      }
      if v6 | v25 == 0x70 {
        if 0x1a <= v18[1] as u32 - 0x41 {
          v7 = 0;
        }
        if v7 | v18[1] == 0x72 {
          v7 = 0x20;
          v6 = v7;
          if 0x1a <= v18[2] as u32 - 0x41 {
            v6 = 0;
          }
          if v6 | v18[2] == 0x6f {
            if 0x1a <= v18[3] as u32 - 0x41 {
              v7 = 0;
            }
            if v7 | v18[3] == 0x67 {
              v7 = 0x20;
              v6 = v7;
              if 0x1a <= v18[4] as u32 - 0x41 {
                v6 = 0;
              }
              if v6 | v18[4] == 0x72 {
                if 0x1a <= v18[5] as u32 - 0x41 {
                  v7 = 0;
                }
                if v7 | v18[5] == 0x61 {
                  v7 = 0x20;
                  v6 = v7;
                  if 0x1a <= v18[6] as u32 - 0x41 {
                    v6 = 0;
                  }
                  if v6 | v18[6] == 0x6d {
                    if 0x1a <= v18[7] as u32 - 0x41 {
                      v7 = 0;
                    }
                    if v7 | v18[7] == 0x20 {
                      v6 = 0x20;
                      if 0x1a <= v18[8] as u32 - 0x41 {
                        v6 = 0;
                      }
                      if v6 | v18[8] == 0x66 {
                        v6 = 0x20;
                        if 0x1a <= v18[9] as u32 - 0x41 {
                          v6 = 0;
                        }
                        if v6 | v18[9] == 0x69 {
                          v7 = 0x20;
                          v6 = v7;
                          if 0x1a <= v18[10] as u32 - 0x41 {
                            v6 = 0;
                          }
                          if v6 | v18[10] == 0x6c {
                            if 0x1a <= v18[0xb] as u32 - 0x41 {
                              v7 = 0;
                            }
                            if v7 | v18[0xb] == 0x65 {
                              v7 = 0x20;
                              v6 = v7;
                              if 0x1a <= v18[0xc] as u32 - 0x41 {
                                v6 = 0;
                              }
                              if v6 | v18[0xc] == 0x73 {
                                if 0x1a <= v18[0xd] as u32 - 0x41 {
                                  v7 = 0;
                                }
                                if v7 | v18[0xd] == 0x20 {
                                  v6 = 0x20;
                                  if 0x1a <= v18[0xe] as u32 - 0x41 {
                                    v6 = 0;
                                  }
                                  if v6 | v18[0xe] == 0x28 {
                                    v6 = 0x20;
                                    if 0x1a <= v18[0xf] as u32 - 0x41 {
                                      v6 = 0;
                                    }
                                    if v6 | v18[0xf] == 0x78 {
                                      v7 = 0x20;
                                      v6 = v7;
                                      if 0x1a <= v18[0x10] as u32 - 0x41 {
                                        v6 = 0;
                                      }
                                      if v6 | v18[0x10] == 0x38 {
                                        if 0x1a <= v18[0x11] as u32 - 0x41 {
                                          v7 = 0;
                                        }
                                        if v7 | v18[0x11] == 0x36 {
                                          v6 = 0x20;
                                          if 0x1a <= v18[0x12] as u32 - 0x41 {
                                            v6 = 0;
                                          }
                                          if v6 | v18[0x12] == 0x29 {
                                            /* kuna: unstructured goto to label_103b52860 */ panic!("kuna: unstructured goto to label_103b52860");
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
      if v21 != 0xb {
        return v5 + v29;
      }
    }
// label_103b52c5c:
    v7 = 0x20;
    v6 = v7;
    if 0x1a <= v27 {
      v6 = 0;
    }
    if v6 | v25 != 0x70 {
      return v5 + v29;
    }
    if 0x1a <= v18[1] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[1] != 0x72 {
      return v5 + v29;
    }
    v7 = 0x20;
    v6 = v7;
    if 0x1a <= v18[2] as u32 - 0x41 {
      v6 = 0;
    }
    if v6 | v18[2] != 0x6f {
      return v5 + v29;
    }
    if 0x1a <= v18[3] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[3] != 0x67 {
      return v5 + v29;
    }
    v7 = 0x20;
    v6 = v7;
    if 0x1a <= v18[4] as u32 - 0x41 {
      v6 = 0;
    }
    if v6 | v18[4] != 0x72 {
      return v5 + v29;
    }
    if 0x1a <= v18[5] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[5] != 0x61 {
      return v5 + v29;
    }
    v7 = 0x20;
    v6 = v7;
    if 0x1a <= v18[6] as u32 - 0x41 {
      v6 = 0;
    }
    if v6 | v18[6] != 0x6d {
      return v5 + v29;
    }
    if 0x1a <= v18[7] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[7] != 100 {
      return v5 + v29;
    }
    v7 = 0x20;
    v6 = v7;
    if 0x1a <= v18[8] as u32 - 0x41 {
      v6 = 0;
    }
    if v6 | v18[8] != 0x61 {
      return v5 + v29;
    }
    if 0x1a <= v18[9] as u32 - 0x41 {
      v7 = 0;
    }
    if v7 | v18[9] != 0x74 {
      return v5 + v29;
    }
    v6 = 0x20;
    if 0x1a <= v18[10] as u32 - 0x41 {
      v6 = 0;
    }
    if v6 | v18[10] != 0x61 {
      return v5 + v29;
    }
  }
  else if 6 <= v21 { // branch-flip
    if v21 != 6 { // branch-flip
      if v21 != 7 { // branch-flip
        if v21 != 0xc {
          return v5 + v29;
        }
        v22 = *(&mut v18[8] as *mut u32);
        v4 = *(v18 as *mut i64) == 0x746163696c707041;
        v26 = 0x736e6f69;
      }
      else {
        if (*(v18 as *mut i32) == 0x756c6f56 && *(&mut v18[3] as *mut i32) == 0x73656d75 || (*(v18 as *mut i32) == 0x76697270 && *(&mut v18[3] as *mut i32) == 0x65746176)) {
          /* kuna: unstructured goto to label_103b52860 */ panic!("kuna: unstructured goto to label_103b52860");
        }
        v22 = *(&mut v18[3] as *mut u32);
        v4 = *(v18 as *mut i32) == 0x7262694c;
        v26 = 0x79726172;
      }
    }
    else {
      v22 = *(&mut v18[4] as *mut u16) as u32;
      v4 = *(v18 as *mut i32) == 0x74737953;
      v26 = 0x6d65;
    }
// label_103b52858:
    if !v4 || v22 != v26 {
      return v5 + v29;
    }
  }
  else if v21 != 3 { // branch-flip
    if v21 != 4 { // branch-flip
      if v21 != 5 {
        return v5 + v29;
      }
      if *(v18 as *mut i32) != 0x72657355 || v18[4] != 0x73 {
        v22 = v18[4] as u32;
        v4 = *(v18 as *mut i32) == 0x6964656d;
        v26 = 0x61;
        /* kuna: unstructured goto to label_103b52858 */ panic!("kuna: unstructured goto to label_103b52858");
      }
    }
    else if ((*(v18 as *mut i32) != 0x656d6f68 && (*(v18 as *mut i32) != 0x746f6f72)) && (*(v18 as *mut i32) != 0x636f7270)) {
      return v5 + v29;
    }
  }
  else if (((((*(v18 as *mut i16) != 0x6176 || v18[2] != 0x72 && (*(v18 as *mut i16) != 0x6d74 || v18[2] != 0x70)) && (*(v18 as *mut i16) != 0x6e6d || v18[2] != 0x74)) && ((*(v18 as *mut i16) != 0x7375 || v18[2] != 0x72 && (*(v18 as *mut i16) != 0x7465 || v18[2] != 99)))) && ((*(v18 as *mut i16) != 0x706f || v18[2] != 0x74 && ((*(v18 as *mut i16) != 0x6564 || v18[2] != 0x76 && (*(v18 as *mut i16) != 0x7973 || v18[2] != 0x73)))))) && (*(v18 as *mut i16) != 0x7572 || v18[2] != 0x6e)) {
    v22 = v18[2] as u32;
    v4 = *(v18 as *mut i16) == 0x7273;
    v26 = 0x76;
    /* kuna: unstructured goto to label_103b52858 */ panic!("kuna: unstructured goto to label_103b52858");
  }
// label_103b52860:
  v5 = v21 + v5;
  v8 = a1;
  if v5 != 0 {
    v8 = a1 - v5;
    if a1 < v5 || v8 == 0 {
      if v8 != 0 {
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
        __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
      }
      v8 = 0;
    }
    else if *((a0 as i64 + v5) as *mut u8) <= 0xbf {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail();
    }
  }
  v12 = a1 - v5;
  if v12 != 0 { // branch-flip
    v21 = 0;
    v24 = a0;
    a0 = (a0 as i64 + v5) as *mut u32;
    if v2 {
      loop {
        v28 = (a0 as i64 + 1) as *mut u32;
        v6 = *(a0 as *mut u8);
        v22 = v6 as u32;
        a0 = v28;
        if (v6 as u8) < b'\0' {
          v26 = *((v24 as i64 + 1) as *mut u8) & 0x3f;
          if 0xe0 <= v22 { // branch-flip
            v26 = *((v24 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
            if 0xf0 <= v22 { // branch-flip
              v22 = *((v24 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
              a0 = &mut v24[1];
            }
            else {
              v22 = v26 | (v22 & 0x1f) << 0xc;
              a0 = (v24 as i64 + 3) as *mut u32;
            }
          }
          else {
            v22 = v26 | (v22 & 0x1f) << 6;
            a0 = (v24 as i64 + 2) as *mut u32;
          }
        }
        if (v22 != 0x5c && (v22 != 0x2f)) {
          return (v5 - v12) + v8 + v21 + v29;
        }
        v21 = (v21 - v24 as i64) + a0 as i64;
        v24 = a0;
        if !(a0 != v16) {
          break;
        }
      }
    }
    else {
      loop {
        v28 = (a0 as i64 + 1) as *mut u32;
        v6 = *(a0 as *mut u8);
        v22 = v6 as u32;
        a0 = v28;
        if (v6 as u8) <= 0xff {
          v26 = *((v24 as i64 + 1) as *mut u8) & 0x3f;
          if 0xe0 <= v22 { // branch-flip
            v26 = *((v24 as i64 + 2) as *mut u8) & 0x3f | v26 << 6;
            if 0xf0 <= v22 { // branch-flip
              v22 = *((v24 as i64 + 3) as *mut u8) & 0x3f | v26 << 6 | (v22 & 7) << 0x12;
              a0 = &mut v24[1];
            }
            else {
              v22 = v26 | (v22 & 0x1f) << 0xc;
              a0 = (v24 as i64 + 3) as *mut u32;
            }
          }
          else {
            a0 = (v24 as i64 + 2) as *mut u32;
            v22 = v26 | (v22 & 0x1f) << 6;
          }
        }
        if v22 != 0x2f {
          return (v5 - v12) + v8 + v21 + v29;
        }
        v21 = (v21 - v24 as i64) + a0 as i64;
        v24 = a0;
        if !(a0 != v16) {
          break;
        }
      }
    }
    v21 = v12;
  }
  else {
    v21 = 0;
  }
  return (v5 - v12) + v8 + v21 + v29;
}