// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::tool_output_reference::ToolOutputReference>::parse
// Address: 0x103392648; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsjRfj4QlNGuc_5tools21tool_output_referenceNtB2_19ToolOutputReference5parse(mut a0: *mut struct_132, mut a1: *mut u8, mut a2: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xb8 | stack - 0xc0 | stack - 0xc7
  let mut v2: *mut u8; // stack - 0x110 | stack - 0x80 | x0 | x21
  let mut v3: u64; // stack - 0xd0 | x24 | x8
  let mut v4: *mut u8; // sp | stack - 0x80
  let mut v5: [u8; 32]; // stack - 0xa0
  let mut v6: *mut (); // x0 | x22
  let mut v7: *mut u8; // stack - 0x110 | stack - 0x80 | x0 | x21 | x22
  let mut v8: u64; // x23
  let mut v9: u64; // stack - 0xd0 | x24
  let mut v10: u8; // stack - 0xc8 | w25
  let mut v11: u64; // stack - 0x108 | stack - 0x68 | stack - 0x78 | x1 | x20
  let mut v12: u64; // d1 | stack - 0xb7 | stack - 0xf0
  let mut v13: [u8; 7]; // stack - 0xaf | stack - 0xe8
  let mut v14: u8; // stack - 0xa8 | stack - 0xe1
  let mut v15: [u8; 7]; // stack - 0xa7 | stack - 0xe0
  let mut v16: u8; // stack - 0xc8 | w25
  let mut v17: [u8; 7]; // stack - 0xc7
  let mut v18: i64; // stack - 0xc0 | x8
  let mut v19: u8; // stack - 0xb8
  let mut v20: u64; // d1 | stack - 0xb7 | stack - 0xf0
  let mut v21: [u8; 7]; // stack - 0xaf | stack - 0xe8
  let mut v22: u8; // stack - 0xa8 | stack - 0xe1
  let mut v23: [u8; 7]; // stack - 0xa7 | stack - 0xe0
  let mut v24: *mut *const (); // stack - 0x78
  let mut v25: u64; // stack - 0x70
  let mut v26: u64; // stack - 0x108 | stack - 0x68 | stack - 0x78 | x1 | x20
  let mut v27: u64; // stack - 0x60
  let mut v28: u8; // stack - 0x58
  
  v25 = 0;
  v28 = 1;
  v27 = 0x2f0000002f;
  v2 = a1;
  v11 = a2;
  v4 = a1 as *mut *mut u8;
  v24 = a2 as *mut *const ();
  v26 = a2;
  __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(&mut v3,&mut v4);
  if v3 != 1 { // branch-flip
    if a2 == 0 {
      /* kuna: unstructured goto to label_10339273c */ panic!("kuna: unstructured goto to label_10339273c");
    }
    v7 = a1;
    v10 = 0x2;
// label_103392760:
    if 0 <= (a2 as i64) {
      /* kuna: unstructured goto to label_1033926f4 */ panic!("kuna: unstructured goto to label_1033926f4");
    }
// label_103392774:
    v8 = 0;
  }
  else {
    a2 -= v18;
    if a2 == 0 {
// label_10339273c:
      v24 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCsjRfj4QlNGuc_5tools;
      v4 = &mut v2;
      v6 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093ab642,&mut v4) as *mut ();
      (*a0).field_0x0 = 0xffffffffffffffff;
      (*a0).field_0x8 = v6;
      return;
    }
    v7 = &mut a1[v18];
    if CONCAT71(v17,v16) != 0 {
      __RNvXs5_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v3,a1,CONCAT71(v17,v16));
      if v16 == 0x2 {
        /* kuna: unstructured goto to label_10339273c */ panic!("kuna: unstructured goto to label_10339273c");
      }
      v1._7_8_ = v18;
      v1._0_7_ = v17;
      v1[0xf] = v19;
      v9 = v3;
      v12 = v20;
      v13 = v21;
      v14 = v22;
      v15 = v23;
      v10 = v16;
      /* kuna: unstructured goto to label_103392760 */ panic!("kuna: unstructured goto to label_103392760");
    }
    v10 = 0x2;
    if (a2 as i64) <= -1 {
      /* kuna: unstructured goto to label_103392774 */ panic!("kuna: unstructured goto to label_103392774");
    }
// label_1033926f4:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v6 != core::ptr::null_mut__ {
      memcpy(v6,v7,a2);
      *((*a0).field_0x21 as *mut u64) = v1._0_8_;
      *(&mut (*a0).field_0x21[8] as *mut u64) = v1._8_8_;
      *(&mut (*a0).field_0x21[0x10] as *mut u64) = v12;
      *(&mut (*a0).field_0x21[0x18] as *mut u64) = CONCAT17(v14,v13);
      (*a0).field_0x40 = CONCAT71(v15,v14);
      (*a0).field_0x0 = a2;
      (*a0).field_0x8 = v6;
      (*a0).field_0x10 = a2;
      (*a0).field_0x18 = v9;
      (*a0).field_0x20 = v10;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,a2);
// label_10339273c:
  v24 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCsjRfj4QlNGuc_5tools;
  v4 = &mut v2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x1093a804c,&mut v4);
  v4 = 0xffffffffffffffff as *mut *mut u8;
  v6 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsjRfj4QlNGuc_5tools(v5,&mut v4) as *mut ();
  (*a0).field_0x0 = 0xffffffffffffffff;
  (*a0).field_0x8 = v6;
  return;
}
