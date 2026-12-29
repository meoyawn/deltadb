// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::diff::diff3_range_to_merge_range
// Address: 0x105cd01e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb4diff26diff3_range_to_merge_range(mut a0: *mut i64, mut a1: *mut (), mut a2: i64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  let mut v1: bool; // tmpzr | zr
  let mut v2: bool; // tmpzr | zr
  let mut v3: bool; // tmpzr | zr
  let mut v4: i64; // d0 | stack - 0x90 | x8
  let mut v5: u64; // stack - 0xd8
  let mut v6: u64; // stack - 0xa8
  let mut v7: u64; // stack - 0xc0
  let mut v8: i64; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | x11 | x12 | x14 | x21 | x24
  let mut v9: *mut u64; // x11 | x8
  let mut v10: *mut u64; // x8
  let mut v11: i64; // stack - 0x110 | stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | stack - 0xf0 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x28
  let mut v12: i64; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x11 | x12 | x14 | x20 | x21 | x22 | x24 | x26 | x28 | x9
  let mut v13: i64; // stack - 0x78 | stack - 0xa0 | stack - 0xe8 | x11 | x12 | x14 | x22 | x24 | x25 | x28 | x9
  let mut v14: *mut i64; // x19
  let mut v15: u64; // x19 | x22
  let mut v16: i64; // stack - 0x120 | stack - 0x80 | x20
  let mut v17: i64; // stack - 0x78 | stack - 0xb8 | stack - 0xe0 | x11 | x12 | x21 | x24 | x9
  let mut v18: i64; // stack - 0x70 | stack - 0x98 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25
  let mut v19: i64; // stack - 0x78 | stack - 0xa0 | stack - 0xb8 | stack - 0xd0 | stack - 0xe0 | stack - 0xe8 | x11 | x12 | x14 | x20 | x21 | x22 | x24 | x28 | x9
  let mut v20: i64; // stack - 0x110 | stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | stack - 0xf0 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x26 | x28
  let mut v21: i64; // stack - 0x70 | stack - 0xb0 | stack - 0xf0 | x10 | x11 | x23 | x25 | x28
  let mut v22: [u8; 16]; // q0
  let mut v23: [u8; 16]; // q1
  let mut v24: [u8; 16]; // q2
  let mut v25: [u8; 16]; // d0 | d3 | q3 | stack - 0x110
  let mut v26: [u8; 16]; // d1 | d4 | q4 | stack - 0x120
  let mut v27: [u8; 16]; // d2 | d5 | q5 | stack - 0x130
  let mut v28: i64; // stack - 0x70 | stack - 0x98 | stack - 0xf8 | x10 | x11 | x23 | x24 | x25 | x8 | x9
  let mut v29: i64; // stack - 0x70 | stack - 0xb0 | stack - 0xf0 | x10 | x11 | x23 | x25 | x28
  let mut v30: i64; // stack - 0x78 | stack - 0xa0 | stack - 0xe8 | x11 | x12 | x14 | x22 | x24 | x28 | x9
  let mut v31: i64; // stack - 0x78 | stack - 0xb8 | stack - 0xe0 | x11 | x12 | x21 | x24 | x9
  let mut v32: i64; // stack - 0x78 | stack - 0xd0 | x12 | x24
  let mut v33: i64; // stack - 0x70 | stack - 0xc8 | x11 | x25
  let mut v34: i64; // stack - 0x78 | stack - 0xb8 | x11 | x12 | x21
  let mut v35: i64; // stack - 0x70 | stack - 0xb0 | x10 | x11 | x28
  let mut v36: i64; // stack - 0x78 | stack - 0xa0 | x11 | x12 | x14
  let mut v37: i64; // stack - 0x70 | stack - 0x98 | x10 | x11 | x23
  let mut v38: i64; // q0 | stack - 0x88 | x11 | x8
  let mut v39: i64; // stack - 0x80 | x20 | x8
  let mut v40: i64; // stack - 0x70 | stack - 0x98 | stack - 0xb0 | stack - 0xc8 | x10 | x11 | x23 | x25 | x28
  
  v5 = 0;
  v7 = 0;
  v6 = 0;
  v4 = 0;
  v38 = 8;
  v39 = 0;
  if a2 != 0 {
    v16 = 0;
    v1 = 0;
    v2 = 0;
    v3 = 0;
    a2 *= 0x38;
    v14 = (a1 as i64 + 0x10) as *mut i64;
    loop {
      v12 = v14[-2];
      if 3 <= v12 { // branch-flip
        if v12 != 3 {
          if v12 == 4 {
            v8 = v14[-1];
            v40 = *v14;
            if (!v2 || (v17 == v21)) {
              v7 = 1;
              v17 = v8;
              v34 = v8;
// label_105cd0480:
              v21 = v40;
              v35 = v40;
// label_105cd0488:
              v2 = 1;
              /* kuna: unstructured goto to label_105cd029c */ panic!("kuna: unstructured goto to label_105cd029c");
            }
            if v8 == v40 {
              /* kuna: unstructured goto to label_105cd0488 */ panic!("kuna: unstructured goto to label_105cd0488");
            }
            if v21 == v8 {
              /* kuna: unstructured goto to label_105cd0480 */ panic!("kuna: unstructured goto to label_105cd0480");
            }
            v10 = &mut v7; // return-dupe
            __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v8 = v14[-1];
          v40 = *v14;
          if (!v3 || (v13 == v18)) {
            v6 = 1;
            v13 = v8;
            v36 = v8;
// label_105cd04d4:
            v18 = v40;
            v37 = v40;
// label_105cd04dc:
            v3 = 1;
            /* kuna: unstructured goto to label_105cd029c */ panic!("kuna: unstructured goto to label_105cd029c");
          }
          if v8 == v40 {
            /* kuna: unstructured goto to label_105cd04dc */ panic!("kuna: unstructured goto to label_105cd04dc");
          }
          if v18 == v8 {
            /* kuna: unstructured goto to label_105cd04d4 */ panic!("kuna: unstructured goto to label_105cd04d4");
          }
// label_105cd07c4:
          v10 = &mut v6;
          __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0);
        }
        v8 = v14[-1];
        v40 = *v14;
        if (v1 && (v19 != v20)) {
          if v8 != v40 {
            if v20 != v8 {
              v10 = &mut v5; // return-dupe
              __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0);
            }
            v20 = v40; // crossjump-dupe
            v33 = v40;
          }
        }
        else {
          v5 = 1;
          v19 = v8;
          v32 = v8;
          v20 = v40;
          v33 = v40;
        }
        v8 = v14[1];
        v40 = v14[2];
        if (v3 && (v13 != v18)) {
          if v8 != v40 {
            if v18 != v8 {
              /* kuna: unstructured goto to label_105cd07c4 */ panic!("kuna: unstructured goto to label_105cd07c4");
            }
            v18 = v40; // crossjump-dupe
            v37 = v40;
          }
        }
        else {
          v6 = 1;
          v13 = v8;
          v36 = v8;
          v18 = v40;
          v37 = v40;
        }
        v3 = 1;
        v1 = 1;
      }
      else if v12 != 0 { // branch-flip
        if v12 != 1 { // branch-flip
          v8 = v14[-1];
          v40 = *v14;
          if (v1 && (v19 != v20)) {
            if v8 != v40 {
              if v20 != v8 {
                v10 = &mut v5;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0);
              }
              v20 = v40; // crossjump-dupe
              v33 = v40;
            }
          }
          else {
            v5 = 1;
            v19 = v8;
            v32 = v8;
            v20 = v40;
            v33 = v40;
          }
          v8 = v14[1];
          v40 = v14[2];
          if (v2 && (v17 != v21)) {
            if v8 != v40 {
              if v21 != v8 {
                v10 = &mut v7;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0);
              }
              v21 = v40; // crossjump-dupe
              v35 = v40;
            }
          }
          else {
            v7 = 1;
            v17 = v8;
            v34 = v8;
            v21 = v40;
            v35 = v40;
          }
        }
        else {
          v8 = v14[-1];
          v40 = *v14;
          if (v1 && (v19 != v20)) {
            if v8 != v40 {
              if v20 != v8 {
                v10 = &mut v5;
                __RINvNtCs8Mbv00yxnRz_4core9panicking13assert_failedjjEB4_(0,&mut v10[2],&mut v8,0,a5,0x1099380e0);
              }
              v20 = v40; // crossjump-dupe
              v33 = v40;
            }
          }
          else {
            v5 = 1;
            v19 = v8;
            v32 = v8;
            v20 = v40;
            v33 = v40;
          }
          if (!v2 || (v17 == v21)) {
            v21 = 0;
            v17 = 0;
            v7 = 1;
            v34 = 0;
            v35 = 0;
          }
          if (!v3 || (v13 == v18)) {
            v18 = 0;
            v13 = 0;
            v6 = 1;
            v3 = 1;
            v2 = 1;
            v1 = 1;
            v36 = 0;
            v37 = 0;
            /* kuna: unstructured goto to label_105cd029c */ panic!("kuna: unstructured goto to label_105cd029c");
          }
          v3 = 1;
        }
        v2 = 1;
        v1 = 1;
      }
      else {
        v5 = 0;
        v7 = 0;
        v6 = 0;
        if v1 {
          v12 = v19;
          v11 = v20;
          if v2 {
            v28 = v18;
            v30 = v13;
            if !v3 {
              v30 = 0;
              v28 = 0;
            }
            v15 = 1;
            v29 = v21;
            v31 = v17;
            /* kuna: unstructured goto to label_105cd05a0 */ panic!("kuna: unstructured goto to label_105cd05a0");
          }
          if v3 {
            v31 = 0;
            v29 = 0;
// label_105cd056c:
            v15 = 1;
            v28 = v18;
            v30 = v13;
            /* kuna: unstructured goto to label_105cd05a0 */ panic!("kuna: unstructured goto to label_105cd05a0");
          }
        }
        else {
          if v2 {
            if v3 {
              v12 = 0;
              v11 = 0;
              v29 = v21;
              v31 = v17;
              /* kuna: unstructured goto to label_105cd056c */ panic!("kuna: unstructured goto to label_105cd056c");
            }
            v15 = 2;
            v12 = v17;
            v11 = v21;
          }
          else {
            if !v3 {
              /* kuna: unstructured goto to label_105cd0650 */ panic!("kuna: unstructured goto to label_105cd0650");
            }
            v15 = 3;
            v12 = v13;
            v11 = v18;
          }
// label_105cd05a0:
          if v16 == v4 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v4);
          }
          v9 = (v38 + v16 * 0x38) as *mut u64;
          *v9 = v15;
          v9[1] = v12;
          v9[2] = v11;
          v9[3] = v31;
          v9[4] = v29;
          v9[5] = v30;
          v9[6] = v28;
          v16 += 1;
          v39 = v16;
        }
// label_105cd0650:
        v25._0_16_ = *(&mut v14[3] as *mut [u8; 16]);
        v26._0_16_ = *(&mut v14[1] as *mut [u8; 16]);
        v27._0_16_ = *(&mut v14[-1] as *mut [u8; 16]);
        if v16 == v4 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v4);
        }
        v3 = 0;
        v2 = 0;
        v1 = 0;
        v22 = NEON_ext(v25._0_16_,v25._0_16_,8,1);
        v23 = NEON_ext(v26._0_16_,v26._0_16_,8,1);
        v24 = NEON_ext(v27._0_16_,v27._0_16_,8,1);
        v9 = (v38 + v16 * 0x38) as *mut u64;
        *v9 = 0;
        v27._8_8_ = SUB168(v24,0);
        *(&mut v9[1] as *mut [u8; 16]) = v27._0_16_;
        v26._8_8_ = SUB168(v23,0);
        *(&mut v9[3] as *mut [u8; 16]) = v26._0_16_;
        v25._8_8_ = SUB168(v22,0);
        *(&mut v9[5] as *mut [u8; 16]) = v25._0_16_;
        v16 += 1;
        v39 = v16;
      }
// label_105cd029c:
      v14 = &mut v14[7];
      a2 -= 0x38;
      if !(a2 != 0) {
        break;
      }
    }
    v5 = 0;
    v7 = 0;
    v6 = 0;
    if v1 {
      if v2 {
        if !v3 {
          v18 = 0;
          v13 = 0;
        }
        v15 = 1;
      }
      else {
        if !v3 {
          /* kuna: unstructured goto to label_105cd078c */ panic!("kuna: unstructured goto to label_105cd078c");
        }
        v21 = 0;
        v17 = 0;
        v15 = 1;
      }
    }
    else if v2 {
      if v3 {
        v15 = 1;
        v20 = 0;
        v19 = 0;
      }
      else {
        v15 = 2;
        v20 = v21;
        v19 = v17;
      }
    }
    else {
      if !v3 {
        /* kuna: unstructured goto to label_105cd078c */ panic!("kuna: unstructured goto to label_105cd078c");
      }
      v15 = 3;
      v20 = v18;
      v19 = v13;
    }
    if v16 == v4 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v4);
    }
    v9 = (v38 + v16 * 0x38) as *mut u64;
    *v9 = v15;
    v9[1] = v19;
    v9[2] = v20;
    v9[3] = v17;
    v9[4] = v21;
    v9[5] = v13;
    v9[6] = v18;
    v39 = v16 + 1;
  }
// label_105cd078c:
  *a0 = v4;
  a0[1] = v38;
  a0[2] = v39;
  return;
}
