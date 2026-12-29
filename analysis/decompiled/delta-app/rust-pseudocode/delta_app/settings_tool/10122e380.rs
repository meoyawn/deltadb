// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::settings_tool::AgentSettings>::segments
// Address: 0x10122e380; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app13settings_toolNtB2_13AgentSettings8segments(mut a0: *mut u64, mut a1: u64, mut a2: *mut ())
{
  let mut v1: u64; // d0 | stack - 0x80
  let mut v2: u64; // stack - 0x68
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: *mut u64; // q0 | stack - 0x78 | x0
  let mut v5: i64; // stack - 0x70 | x20 | x8
  let mut v6: u64; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  let mut v7: u64; // stack - 0x58 | x0
  let mut v8: u64; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  let mut v9: u64; // stack - 0x48
  let mut v10: u64; // stack - 0x40 | stack - 0x50 | stack - 0x60 | x1
  let mut v11: u64; // stack - 0x38
  let mut v12: u8; // stack - 0x30
  let mut v13: u16; // stack - 0x28
  
  v3 = (**((a2 as i64 + 0x28) as *mut *mut *const ()))(a1);
  v6 = SUB168(v3,8);
  v7 = SUB168(v3,0);
  v2 = 0;
  v9 = 0;
  v11 = 0x2e0000002e;
  v12 = 1;
  v13 = 1;
  v8 = v6;
  v10 = v6;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecReEINtB2_18SpecFromIterNestedB11_INtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitcEE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v1,&mut v2);
  if v5 != 0 {
    if v4[1] != 6 { // branch-flip
      if (v4[1] != 8 || (*(*v4 as *mut i64) != 0x656c626174726f70)) {
        /* kuna: unstructured goto to label_10122e420 */ panic!("kuna: unstructured goto to label_10122e420");
      }
    }
    else if *(*v4 as *mut i32) != 0x6974616e || *(&mut (*v4 as *mut i32)[1] as *mut i16) != 0x6576 {
      /* kuna: unstructured goto to label_10122e420 */ panic!("kuna: unstructured goto to label_10122e420");
    }
    memmove(v4,&mut v4[2],(v5 + -1) * 0x10);
    v5 -= 1;
  }
// label_10122e420:
  *a0 = v1;
  a0[1] = v4 as u64;
  a0[2] = v5;
  return;
}
