// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PromptStructureBreakdown>::total_tool_output_bytes
// Address: 0x103565104; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes(mut a0: *mut ()) -> i64
{
  let mut v1: *mut u16; // tmp
  let mut v2: bool; // tmpzr | w13 | zr
  let mut v3: i64; // x0
  let mut v4: u64; // x8
  let mut v5: u64; // x8
  let mut v6: *mut i64; // x8
  let mut v7: i64; // x9
  let mut v8: *mut i64; // x10 | x11
  let mut v9: *mut i64; // x10 | x11 | x12
  let mut v10: *mut i64; // x10 | x11 | x12
  
  v8 = *((a0 as i64 + 0x28) as *mut *mut i64);
  v2 = v8 != core::ptr::null_mut__;
  v7 = *((a0 as i64 + 0x38) as *mut i64);
  if v8 == core::ptr::null_mut__ || v7 == 0 {
    return 0;
  }
  v3 = 0;
  v9 = core::ptr::null_mut__;
  v4 = *((a0 as i64 + 0x30) as *mut u64);
  loop {
    if !v2 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
    if v9 != core::ptr::null_mut__ { // branch-flip
      v5 = v4;
      if *((v9 as i64 + 0x16a) as *mut u16) <= v4 {
        /* kuna: unstructured goto to label_1035651a8 */ panic!("kuna: unstructured goto to label_1035651a8");
      }
// label_10356517c:
      v10 = v9;
    }
    else {
      while  {
        v9 = v8;
        v4 != 0
      } {
        v4 -= 1;
        v8 = v9[0x2e] as *mut i64;
      }
      v8 = core::ptr::null_mut__;
      v5 = 0;
      if *((v9 as i64 + 0x16a) as *mut i16) != 0 {
        /* kuna: unstructured goto to label_10356517c */ panic!("kuna: unstructured goto to label_10356517c");
      }
// label_1035651a8:
      loop {
        v10 = *v9 as *mut i64;
        if v10 == core::ptr::null_mut__ {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
        }
        v8 = (v8 as i64 + 1) as *mut i64;
        v1 = &mut v9[0x2d] as *mut u16;
        v5 = *v1 as u64;
        v9 = v10;
        if !(*((v10 as i64 + 0x16a) as *mut u16) <= *v1) {
          break;
        }
      }
    }
    if v8 != core::ptr::null_mut__ { // branch-flip
      v6 = &mut v10[v5 + 0x2f];
      loop {
        v9 = *v6 as *mut i64;
        v6 = &mut v9[0x2e];
        v8 = (v8 as i64 + -1) as *mut i64;
        if !(v8 != core::ptr::null_mut__) {
          break;
        }
      }
      v4 = 0;
    }
    else {
      v4 = v5 + 1;
      v9 = v10;
    }
    v8 = core::ptr::null_mut__;
    v3 = v10[v5 + 0x22] + v3;
    v2 = 1;
    v7 -= 1;
    if v7 == 0 {
      return v3;
    }
  }
}
