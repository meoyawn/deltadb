// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::history_retention::quote_identifier
// Address: 0x101c20b9c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app17history_retention16quote_identifier(mut a0: u64, mut a1: i64, mut a2: u64) // return-dupe
{
  let mut v1: *mut *const (); // stack - 0x70 | x27
  let mut v2: *mut u8; // stack - 0x78 | x8 | x9
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x98 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | stack - 0xc8 | x1 | x2 | x20 | x21 | x23 | x8
  let mut v4: u64; // stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x8
  let mut v5: u64; // stack - 0x68 | stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x24 | x26 | x8
  let mut v6: u64; // x22
  let mut v7: i64; // stack - 0xb8 | x22
  let mut v8: u64; // x23
  let mut v9: u64; // stack - 0x68 | x24 | x26
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: i64; // stack - 0xc0 | x0 | x8
  let mut v12: i64; // stack - 0xb8 | x1 | x22
  let mut v13: i64; // stack - 0xa0 | x8
  let mut v14: u64; // stack - 0x98 | stack - 0xa8 | stack - 0xc8 | x2 | x20 | x23 | x8
  let mut v15: u64; // stack - 0x90
  let mut v16: u8; // stack - 0x88
  let mut v17: *mut *const (); // stack - 0x70 | x27
  let mut v18: u64; // stack - 0x68 | x24 | x26
  
  if 0 <= (a2 as i64) {
    /* kuna: unstructured goto to label_101c20bd4 */ panic!("kuna: unstructured goto to label_101c20bd4");
  }
  v6 = 0;
  loop {
    v10 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,a2);
    a1 = SUB168(v10,8);
    a0 = SUB168(v10,0);
// label_101c20bd4:
    if a2 == 0 {
      v11 = 1;
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = 1;
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if !(v11 == 0) {
      break;
    }
  }
  v12 = 0;
  v3._8_8_ = a2;
  v3._0_8_ = a1;
  v13 = 0;
  v15 = 0x2200000022;
  v16 = 1;
  v4 = a2;
  v14 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v2,v3);
  v7 = 0;
  v9 = 0;
  v5 = a2;
  if v2 == 0x1 as *mut u8 {
    v7 = 0;
    v5 = 0;
    loop {
      v9 = v18;
      v1 = v17;
      v8 = v17 as i64 - v5;
      if v8 <= v4 - v7 { // branch-flip
        if v17 != v5 as *mut *const () {
          /* kuna: unstructured goto to label_101c20d6c */ panic!("kuna: unstructured goto to label_101c20d6c");
        }
// label_101c20d04:
        v12 = v7 + v8;
        v5 = v4 - v12;
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v4,v7,v17 as i64 - v5,1,1);
        v7 = v12;
        if v1 == v5 as *mut *const () {
          /* kuna: unstructured goto to label_101c20d04 */ panic!("kuna: unstructured goto to label_101c20d04");
        }
// label_101c20d6c:
        memcpy((v11 + v7) as *mut (),(a1 + v5) as *mut (),v8);
        v12 = v7 + v8;
        v5 = v4 - v12;
      }
      if v5 < 2 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v4,v12,2,1,1);
      }
      *((v11 + v12) as *mut u16) = 0x2222;
      v7 = v12 + 2;
      v12 = v7;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v2,v3);
      v5 = v9;
      if !(v2 as u64 & 1 != 0) {
        break;
      }
    }
    v5 = a2 - v9;
    if v4 - v7 < v5 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsf6Ugp14WWaS_9delta_app(&mut v4,v7,a2 - v9,1,1);
      v7 = v12;
    }
  }
  if a2 != v9 {
    memcpy((v11 + v7) as *mut (),(a1 + v9) as *mut (),v5);
  }
  v13 = v7 + v5;
  v3._0_8_ = v4;
  v3._8_8_ = v11;
  v2 = v3;
  v17 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x109381c5b,&mut v2);
  if v3._0_8_ == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3._8_8_,v3._0_8_,1);
  return;
}
