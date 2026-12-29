// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::fuzzy_match::Query>::new
// Address: 0x103b4daf4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsd_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB5_5Query3new(mut a0: *mut struct_164, mut a1: *mut u8, mut a2: i64, mut a3: u8) // return-dupe
{
  let mut v1: *mut u8; // stack - 0x80 | x20
  let mut v2: u32; // w0 | w12 | w14 | w9
  let mut v3: u8; // w12
  let mut v4: u32; // w13 | w14 | w9
  let mut v5: [u8; 16]; // q0 | stack - 0x50 | stack - 0xa0
  let mut v6: *mut u8; // x11 | x13 | x24 | x8
  let mut v7: i64; // stack - 0xc0 | x8
  let mut v8: u64; // stack - 0xa8 | x24 | x8
  let mut v9: i64; // stack - 0xd8 | x1
  let mut v10: u64; // d0 | stack - 0x68
  let mut v11: *mut u8; // stack - 0x88 | stack - 0x98 | x0 | x11 | x13 | x19 | x24 | x8
  let mut v12: u64; // stack - 0xa8 | x24
  let mut v13: u64; // stack - 0xd0 | x21
  let mut v14: u64; // stack - 0xc8 | x1
  let mut v15: u64; // stack - 0xb8 | x21
  let mut v16: u64; // stack - 0xb0 | x1
  let mut v17: i64; // stack - 0x90 | stack - 0xa0 | x1
  let mut v18: *mut u8; // stack - 0x88 | stack - 0x98 | x0 | x11 | x19 | x24
  let mut v19: i64; // stack - 0x90 | stack - 0xa0 | x1
  let mut v20: *mut u8; // stack - 0x88 | stack - 0x98 | x0 | x11 | x19 | x24
  let mut v21: *mut u8; // stack - 0x80 | x20
  let mut v22: u64; // stack - 0x78
  let mut v23: u16; // stack - 0x70
  let mut v24: u64; // q0 | stack - 0x60
  let mut v25: u64; // stack - 0x58 | x9
  
  if a2 != 0 {
    v1 = &mut a1[a2];
    v11 = a1;
    loop {
      v2 = *v11 as u32;
      v6 = &mut v11[1];
      if (*v11 as u8) < b'\0' {
        if 0xe0 <= v2 { // branch-flip
          v4 = v11[2] & 0x3f | (v11[1] & 0x3f) << 6;
          if 0xf0 <= v2 { // branch-flip
            v2 = v11[3] & 0x3f | v4 << 6 | (v2 & 7) << 0x12;
            v6 = &mut v11[4];
          }
          else {
            v2 = v4 | (v2 & 0x1f) << 0xc;
            v6 = &mut v11[3];
          }
        }
        else {
          v2 = v11[1] & 0x3f | (v2 & 0x1f) << 6;
          v6 = &mut v11[2];
        }
      }
      v11 = v6;
      if (5 <= v2 - 9 && (v2 != 0x20)) {
        if 0x85 <= v2 {
          v4 = v2 >> 8;
          if 0x20 <= v4 { // branch-flip
            if v4 == 0x20 {
              v3 = (WHITESPACE_MAP[v2 as u64 & 0xff] as u8) >> 1;
              /* kuna: unstructured goto to label_103b4dc3c */ panic!("kuna: unstructured goto to label_103b4dc3c");
            }
            if (v4 == 0x30 && (v2 == 0x3000)) {
              /* kuna: unstructured goto to label_103b4db3c */ panic!("kuna: unstructured goto to label_103b4db3c");
            }
          }
          else if v4 != 0 { // branch-flip
            if (v4 == 0x16 && (v2 == 0x1680)) {
              /* kuna: unstructured goto to label_103b4db3c */ panic!("kuna: unstructured goto to label_103b4db3c");
            }
          }
          else {
            v3 = WHITESPACE_MAP[v2 as u64 & 0xff] as u8;
// label_103b4dc3c:
            if v3 & 1 != 0 {
              /* kuna: unstructured goto to label_103b4db3c */ panic!("kuna: unstructured goto to label_103b4db3c");
            }
          }
        }
        v8 = 0;
        v22 = 0;
        v23 = 1;
        v17 = a2;
        v18 = a1;
        v19 = a2;
        v20 = a1;
        v21 = v1;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_NtNtNtCs8Mbv00yxnRz_4core3str4iter15SplitWhitespaceE9from_iterCs5yj3heXl1W2_12delta_common(&mut v7,&mut v8);
        __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehReECs5yj3heXl1W2_12delta_common(&mut v9,v15,v16,__thread____,1);
        if v7 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7 << 4,8);
        }
        __RNvMs_NtCs4WAVIQeRXNz_14nucleo_matcher7patternNtB4_7Pattern3new(&mut v10,v13,v14,1,1,0);
        if a3 == 0x2 {
          /* kuna: unstructured goto to label_103b4ddac */ panic!("kuna: unstructured goto to label_103b4ddac");
        }
        if a3 != b'\0' {
          /* kuna: unstructured goto to label_103b4ddcc */ panic!("kuna: unstructured goto to label_103b4ddcc");
        }
        v11 = a1;
        /* kuna: unstructured goto to label_103b4dcfc */ panic!("kuna: unstructured goto to label_103b4dcfc");
      }
// label_103b4db3c:
      if !(v11 != v1) {
        break;
      }
    }
  }
  (*a0).field_0x0 = 0xffffffffffffffff;
  return;
// label_103b4ddac:
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VeccEINtB2_18SpecFromIterNestedcINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterNtNtNtB1D_3str4iter5CharsNCNCNvMsd_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB2X_5Query3new00EE9from_iterB2Z_(&mut v8,a1,v1);
  v5._8_8_ = v18 as u64;
  v5._0_8_ = v17;
  v12 = v8;
  /* kuna: unstructured goto to label_103b4ddd0 */ panic!("kuna: unstructured goto to label_103b4ddd0");
  while v11 != v1 {
// label_103b4dcfc:
    v2 = *v11 as u32;
    v6 = &mut v11[1];
    if (*v11 as u8) <= 0xff {
      if 0xe0 <= v2 { // branch-flip
        v4 = v11[2] & 0x3f | (v11[1] & 0x3f) << 6;
        if 0xf0 <= v2 { // branch-flip
          v2 = v11[3] & 0x3f | v4 << 6 | (v2 & 7) << 0x12;
          v6 = &mut v11[4];
        }
        else {
          v2 = v4 | (v2 & 0x1f) << 0xc;
          v6 = &mut v11[3];
        }
      }
      else {
        v2 = v11[1] & 0x3f | (v2 & 0x1f) << 6;
        v6 = &mut v11[2];
      }
    }
    v11 = v6;
    if (v2 - 0x41 <= 0x19 || ((0xc0 <= v2 && (__RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data9uppercase6lookup(v2) & 1 != 0)))) {
      /* kuna: unstructured goto to label_103b4ddac */ panic!("kuna: unstructured goto to label_103b4ddac");
    }
  }
// label_103b4ddcc:
  v12 = 0xffffffffffffffff;
// label_103b4ddd0:
  v8 = 0;
  __RINvXs_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB5_7CharBagINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendcE6extendNtNtNtB18_3str4iter5CharsEB7_(&mut v8,a1,v1);
  (*a0).field_0x0 = v10;
  (*a0).field_0x8 = v24;
  (*a0).field_0x10 = v25;
  (*a0).field_0x18 = v12;
  *&mut (*a0).field_0x20 = v5._0_16_;
  (*a0).field_0x30 = v8;
  if v9 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v9,1);
  return;
}
