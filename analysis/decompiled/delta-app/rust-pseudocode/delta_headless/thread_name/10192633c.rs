// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::thread_name
// Address: 0x10192633c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless11thread_name(mut a0: *mut u64, mut a1: i64, mut a2: *mut i64) // return-dupe
{
  let mut v1: *mut i64; // stack - 0xa0 | x0 | x20 | x21 | x8 | x9
  let mut v2: i64; // stack - 0x58 | x1 | x8
  let mut v3: i64; // stack - 0x90 | x0 | x10 | x20
  let mut v4: *mut i64; // stack - 0xa0 | x0 | x21
  let mut v5: u64; // x0
  let mut v6: *mut u64; // x0
  let mut v7: *mut (); // x0 | x23
  let mut v8: i64; // x1
  let mut v9: i64; // x1 | x10 | x8
  let mut v10: u64; // x1 | x20
  let mut v11: u64; // x22
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: *mut *const (); // stack - 0x98 | x8 | x9
  let mut v14: *mut i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v15: u64; // stack - 0x80
  let mut v16: *mut i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v17: u64; // stack - 0x70
  let mut v18: u8; // stack - 0x68
  let mut v19: u16; // stack - 0x60
  let mut v20: u64; // stack - 0x50
  let mut v21: i64; // stack - 0x48 | x8
  
  v1 = core::ptr::null_mut__;
  v15 = 0;
  v17 = 0xa0000000a;
  v18 = 1;
  v19 = 0;
  v13 = a2 as *mut *const ();
  v3 = a1;
  v14 = a2;
  v16 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v2,&mut v3);
  if v2 != 1 { // branch-flip
    if (v19 & 0x100 != 0 || ((v19 & 1 == 0 && (v13 == v1 as *mut *const ())))) {
      v9 = 0;
      a1 = 1;
      /* kuna: unstructured goto to label_101926400 */ panic!("kuna: unstructured goto to label_101926400");
    }
    v8 = v13 as i64 - v1 as i64;
    a1 = v3;
  }
  else {
    v8 = v21 - v1 as i64;
  }
  a1 += v1 as i64;
  v9 = v8;
  if ((v8 != 0 && (*((a1 + v8 + -1) as *mut u8) == b'\n')) && (v9 = v8 + -1, v9 != 0)) {
    if *((a1 + v8 + -2) as *mut u8) == b'\r' {
      v9 = v8 + -2;
    }
  }
// label_101926400:
  v12 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsltTK35yF6pL_14delta_headless(a1,v9);
  v10 = SUB168(v12,8);
  v4 = SUB168(v12,0);
  if v10 != 0 {
    if 0x20 <= v10 { // branch-flip
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars();
    }
    else {
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v4,v10);
    }
    if 0x3d <= v5 {
      v13 = (v4 as i64 + v10) as i64;
      v3 = 0x3c;
      v1 = v4;
      __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtNtBS_8adapters4take4TakeNtNtNtBU_3str4iter5CharsEECsltTK35yF6pL_14delta_headless(&mut v2,&mut v1);
      v13 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v1 = &mut v2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10935a952,&mut v1);
      if v2 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v2,1);
      return;
    }
    if 0 <= (v10 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut ();
      if v7 != core::ptr::null_mut__ {
        memcpy(v7,v4,v10);
        *a0 = v10;
        a0[1] = v7 as u64;
        a0[2] = v10;
        return;
      }
    }
    else {
      v11 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v10);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u64;
  if v6 != core::ptr::null_mut__ {
    *(&mut v6[1] as *mut u32) = 0x6e757220;
    *v6 = dat_107dbb179;
    *a0 = 0xc;
    a0[1] = v6 as u64;
    a0[2] = 0xc;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
