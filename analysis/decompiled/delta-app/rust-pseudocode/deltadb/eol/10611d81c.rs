// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::eol::tracked_content_has_crlf
// Address: 0x10611d81c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb3eol24tracked_content_has_crlf(mut a0: *mut u8, mut a1: u64) -> bool
{
  let mut v1: *mut u8; // x8
  let mut v2: u16; // q0 | q1
  let mut v3: u16; // q0 | q1
  let mut v4: u16; // q0 | q1
  let mut v5: *mut u8; // x0 | x17 | x9
  let mut v6: *mut u8; // x0 | x17 | x9
  let mut v7: i64; // x9
  let mut v8: u64; // x10
  let mut v9: u64; // x10 | x11
  let mut v10: i64; // x12
  let mut v11: i64; // x13
  let mut v12: u8; // w16
  let mut v13: *mut u8; // x0 | x17
  let mut v14: u16; // h0 | h1
  let mut v15: u32; // s0 | s1
  let mut v16: [u8; 6]; // d0 | d1
  let mut v17: [u8; 16]; // d0 | q0
  let mut v18: [u8; 16]; // d0 | q0
  let mut v19: [u8; 16]; // b1 | d1 | h1 | q1 | s1
  let mut v20: [u8; 16]; // d1 | q1
  
  if a1 != 0 {
    v1 = &mut a0[a1];
    if 0x10 <= a1 { // branch-flip
      v14 = CONCAT11(-(a0[1] == 0xd),-(*a0 == 0xd));
      v15 = CONCAT13(-(a0[3] == 0xd),CONCAT12(-(a0[2] == 0xd),v14));
      v16 = CONCAT15(-(a0[5] == 0xd),CONCAT14(-(a0[4] == 0xd),v15));
      v17._0_8_ = CONCAT17(-(a0[7] == 0xd),CONCAT16(-(a0[6] == 0xd),v16));
      v17[8] = -(a0[8] == 0xd);
      v17[9] = -(a0[9] == 0xd);
      v17[10] = -(a0[10] == 0xd);
      v17[0xb] = -(a0[0xb] == 0xd);
      v17[0xc] = -(a0[0xc] == 0xd);
      v17[0xd] = -(a0[0xd] == 0xd);
      v17[0xe] = -(a0[0xe] == 0xd);
      v17[0xf] = -(a0[0xf] == 0xd);
      v4 = CONCAT11(v17[9],v17[8]);
      v3 = CONCAT11(v17[0xb],v17[10]);
      v2 = CONCAT11(v17[0xd],v17[0xc]);
      if CONCAT17((SUB162(v17._0_16_,0xe) >> 4) as u8,CONCAT16((v2 >> 4) as u8,CONCAT15((v3 >> 4) as u8,CONCAT14((v4 >> 4) as u8,CONCAT13((((v17._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v16 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v15 as u32) >> 0x14) as u16) as u8,(v14 >> 4) as u8))))))) & 0x8888888888888888 == 0 {
        v9 = 0x10 - (a0 as u64 & 0xf);
        v5 = &mut a0[v9];
        if (0x40 <= a1 && (v9 <= a1 - 0x40)) {
          loop {
            v19[0] = -((((-(v5[0x30] == 0xd) | -(v5[0x10] == 0xd) | -(*v5 == 0xd) | -(v5[0x20] == 0xd)) << 7) as u8) < b'\0');
            v19[1] = -((((-(v5[0x31] == 0xd) | -(v5[0x11] == 0xd) | -(v5[1] == 0xd) | -(v5[0x21] == 0xd)) << 7) as u8) < b'\0');
            v19[2] = -((((-(v5[0x32] == 0xd) | -(v5[0x12] == 0xd) | -(v5[2] == 0xd) | -(v5[0x22] == 0xd)) << 7) as u8) < b'\0');
            v19[3] = -((((-(v5[0x33] == 0xd) | -(v5[0x13] == 0xd) | -(v5[3] == 0xd) | -(v5[0x23] == 0xd)) << 7) as u8) < b'\0');
            v19[4] = -((((-(v5[0x34] == 0xd) | -(v5[0x14] == 0xd) | -(v5[4] == 0xd) | -(v5[0x24] == 0xd)) << 7) as u8) < b'\0');
            v19[5] = -((((-(v5[0x35] == 0xd) | -(v5[0x15] == 0xd) | -(v5[5] == 0xd) | -(v5[0x25] == 0xd)) << 7) as u8) < b'\0');
            v19[6] = -((((-(v5[0x36] == 0xd) | -(v5[0x16] == 0xd) | -(v5[6] == 0xd) | -(v5[0x26] == 0xd)) << 7) as u8) < b'\0');
            v19[7] = -((((-(v5[0x37] == 0xd) | -(v5[0x17] == 0xd) | -(v5[7] == 0xd) | -(v5[0x27] == 0xd)) << 7) as u8) < b'\0');
            v19[8] = -((((-(v5[0x38] == 0xd) | -(v5[0x18] == 0xd) | -(v5[8] == 0xd) | -(v5[0x28] == 0xd)) << 7) as u8) < b'\0');
            v19[9] = -((((-(v5[0x39] == 0xd) | -(v5[0x19] == 0xd) | -(v5[9] == 0xd) | -(v5[0x29] == 0xd)) << 7) as u8) < b'\0');
            v19[10] = -((((-(v5[0x3a] == 0xd) | -(v5[0x1a] == 0xd) | -(v5[10] == 0xd) | -(v5[0x2a] == 0xd)) << 7) as u8) < b'\0');
            v19[0xb] = -((((-(v5[0x3b] == 0xd) | -(v5[0x1b] == 0xd) | -(v5[0xb] == 0xd) | -(v5[0x2b] == 0xd)) << 7) as u8) < b'\0');
            v19[0xc] = -((((-(v5[0x3c] == 0xd) | -(v5[0x1c] == 0xd) | -(v5[0xc] == 0xd) | -(v5[0x2c] == 0xd)) << 7) as u8) < b'\0');
            v19[0xd] = -((((-(v5[0x3d] == 0xd) | -(v5[0x1d] == 0xd) | -(v5[0xd] == 0xd) | -(v5[0x2d] == 0xd)) << 7) as u8) < b'\0');
            v19[0xe] = -((((-(v5[0x3e] == 0xd) | -(v5[0x1e] == 0xd) | -(v5[0xe] == 0xd) | -(v5[0x2e] == 0xd)) << 7) as u8) < b'\0');
            v19[0xf] = -((((-(v5[0x3f] == 0xd) | -(v5[0x1f] == 0xd) | -(v5[0xf] == 0xd) | -(v5[0x2f] == 0xd)) << 7) as u8) < b'\0');
            if SUB168(NEON_umaxp(v19._0_16_,v19._0_16_,1),0) != 0 {
              /* kuna: unstructured goto to label_10611d868 */ panic!("kuna: unstructured goto to label_10611d868");
            }
            v5 = &mut v5[0x40];
            if !(v5 <= &mut v1[-0x40]) {
              break;
            }
          }
        }
        loop {
          if &mut v1[-0x10] < v5 {
            if v1 <= v5 {
              return 0;
            }
            v14 = CONCAT11(-(v1[-0xf] == 0xd),-(v1[-0x10] == 0xd));
            v15 = CONCAT13(-(v1[-0xd] == 0xd),CONCAT12(-(v1[-0xe] == 0xd),v14));
            v16 = CONCAT15(-(v1[-0xb] == 0xd),CONCAT14(-(v1[-0xc] == 0xd),v15));
            v18._0_8_ = CONCAT17(-(v1[-9] == 0xd),CONCAT16(-(v1[-10] == 0xd),v16));
            v18[8] = -(v1[-8] == 0xd);
            v18[9] = -(v1[-7] == 0xd);
            v18[10] = -(v1[-6] == 0xd);
            v18[0xb] = -(v1[-5] == 0xd);
            v18[0xc] = -(v1[-4] == 0xd);
            v18[0xd] = -(v1[-3] == 0xd);
            v18[0xe] = -(v1[-2] == 0xd);
            v18[0xf] = -(v1[-1] == 0xd);
            v4 = CONCAT11(v18[9],v18[8]);
            v3 = CONCAT11(v18[0xb],v18[10]);
            v2 = CONCAT11(v18[0xd],v18[0xc]);
            if CONCAT17((SUB162(v18._0_16_,0xe) >> 4) as u8,CONCAT16((v2 >> 4) as u8,CONCAT15((v3 >> 4) as u8,CONCAT14((v4 >> 4) as u8,CONCAT13((((v18._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v16 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v15 as u32) >> 0x14) as u16) as u8,(v14 >> 4) as u8))))))) & 0x8888888888888888 == 0 {
              return 0;
            }
            break;
          }
          v6 = &mut v5[0x10];
          v14 = CONCAT11(-(v5[1] == 0xd),-(*v5 == 0xd));
          v15 = CONCAT13(-(v5[3] == 0xd),CONCAT12(-(v5[2] == 0xd),v14));
          v16 = CONCAT15(-(v5[5] == 0xd),CONCAT14(-(v5[4] == 0xd),v15));
          v20._0_8_ = CONCAT17(-(v5[7] == 0xd),CONCAT16(-(v5[6] == 0xd),v16));
          v20[8] = -(v5[8] == 0xd);
          v20[9] = -(v5[9] == 0xd);
          v20[10] = -(v5[10] == 0xd);
          v20[0xb] = -(v5[0xb] == 0xd);
          v20[0xc] = -(v5[0xc] == 0xd);
          v20[0xd] = -(v5[0xd] == 0xd);
          v20[0xe] = -(v5[0xe] == 0xd);
          v20[0xf] = -(v5[0xf] == 0xd);
          v4 = CONCAT11(v20[9],v20[8]);
          v3 = CONCAT11(v20[0xb],v20[10]);
          v2 = CONCAT11(v20[0xd],v20[0xc]);
          v5 = v6;
          if !(CONCAT17((SUB162(v20._0_16_,0xe) >> 4) as u8,CONCAT16((v2 >> 4) as u8,CONCAT15((v3 >> 4) as u8,CONCAT14((v4 >> 4) as u8,CONCAT13((((v20._0_8_ as u64) >> 0x34) as u16) as u8,CONCAT12((((v16 as [u8; 6]) >> 0x24) as u16) as u8,CONCAT11((((v15 as u32) >> 0x14) as u16) as u8,(v14 >> 4) as u8))))))) & 0x8888888888888888 == 0) {
            break;
          }
        }
      }
// label_10611d868:
      v10 = 0;
      v8 = 0;
      v9 = 0;
      v11 = 0;
      v7 = 0;
      loop {
        v5 = &mut a0[1];
        v12 = *a0;
        if v12 != 10 {
          if v12 != 0x7f { // branch-flip
            if v12 != 0xd { // branch-flip
// label_10611d8fc:
              if 0x20 <= v12 { // branch-flip
// label_10611d918:
                v9 += 1;
              }
              else {
                if v12 <= 0x1b {
                  if 1 << ((v12 & 0x1f) as u64) & 0x8003700 != 0 {
                    /* kuna: unstructured goto to label_10611d918 */ panic!("kuna: unstructured goto to label_10611d918");
                  }
                  if v12 == 0 {
                    v11 += 1;
                  }
                }
                v8 += 1;
              }
            }
            else {
              if v5 == v1 {
// label_10611d93c:
                if v10 != -1 {
                  return 0;
                }
                /* kuna: unstructured goto to label_10611d960 */ panic!("kuna: unstructured goto to label_10611d960");
              }
              v6 = v5;
              loop {
                v13 = &mut v6[1];
                v12 = *v6;
                if v12 == 10 {
                  break;
                }
                if v12 != 0xd {
                  v5 = &mut v5[1];
                  v10 += 1;
                  if v12 != 0x7f {
                    /* kuna: unstructured goto to label_10611d8fc */ panic!("kuna: unstructured goto to label_10611d8fc");
                  }
                  /* kuna: unstructured goto to label_10611d88c */ panic!("kuna: unstructured goto to label_10611d88c");
                }
                v10 += 1;
                v5 = v13;
                v6 = v13;
                if v13 == v1 {
                  /* kuna: unstructured goto to label_10611d93c */ panic!("kuna: unstructured goto to label_10611d93c");
                }
              }
              v7 += 1;
              v5 = &mut v5[1];
            }
          }
          else {
// label_10611d88c:
            v8 += 1;
            v12 = 0x7f;
          }
        }
        a0 = v5;
        if !(v5 != v1) {
          break;
        }
      }
      v8 -= v12 == 0x1a;
      if v10 == 0 {
// label_10611d960:
        if (v11 == 0 && (v8 <= v9 >> 7)) {
          return v7 != 0;
        }
      }
    }
    else {
      v5 = a0;
      loop {
        v6 = &mut v5[1];
        if *v5 == 0xd {
          /* kuna: unstructured goto to label_10611d868 */ panic!("kuna: unstructured goto to label_10611d868");
        }
        a1 -= 1;
        v5 = v6;
        if !(a1 != 0) {
          break;
        }
      }
    }
  }
  return 0;
}
