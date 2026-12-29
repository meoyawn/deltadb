// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PromptStructureBreakdown>::total_bytes
// Address: 0x10356498c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes(mut a0: *mut [u8; 16]) -> i64
{
  let mut v1: *mut u16; // tmp
  let mut v2: bool; // tmpzr | w15 | zr
  let mut v3: i64; // x9
  let mut v4: i64; // x10
  let mut v5: *mut i64; // x11 | x13
  let mut v6: u64; // x12
  let mut v7: u64; // x12
  let mut v8: *mut i64; // x12
  let mut v9: *mut i64; // x11 | x13 | x14
  let mut v10: *mut i64; // x11 | x13 | x14
  
  v5 = *(&mut a0[2][8] as *mut *mut i64);
  v2 = v5 != core::ptr::null_mut__;
  v4 = *(&mut a0[3][8] as *mut i64);
  v3 = 0;
  if v5 != core::ptr::null_mut__ && v4 != 0 {
    v9 = core::ptr::null_mut__;
    v6 = *(a0[3] as *mut u64);
    loop {
      if !v2 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      if v9 != core::ptr::null_mut__ { // branch-flip
        v7 = v6;
        if *((v9 as i64 + 0x16a) as *mut u16) <= v6 {
          /* kuna: unstructured goto to label_103564a4c */ panic!("kuna: unstructured goto to label_103564a4c");
        }
// label_103564a20:
        v10 = v9;
      }
      else {
        while  {
          v9 = v5;
          v6 != 0
        } {
          v6 -= 1;
          v5 = v9[0x2e] as *mut i64;
        }
        v5 = core::ptr::null_mut__;
        v7 = 0;
        if *((v9 as i64 + 0x16a) as *mut i16) != 0 {
          /* kuna: unstructured goto to label_103564a20 */ panic!("kuna: unstructured goto to label_103564a20");
        }
// label_103564a4c:
        loop {
          v10 = *v9 as *mut i64;
          if v10 == core::ptr::null_mut__ {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
          }
          v5 = (v5 as i64 + 1) as *mut i64;
          v1 = &mut v9[0x2d] as *mut u16;
          v7 = *v1 as u64;
          v9 = v10;
          if !(*((v10 as i64 + 0x16a) as *mut u16) <= *v1) {
            break;
          }
        }
      }
      if v5 != core::ptr::null_mut__ { // branch-flip
        v8 = &mut v10[v7 + 0x2f];
        loop {
          v9 = *v8 as *mut i64;
          v8 = &mut v9[0x2e];
          v5 = (v5 as i64 + -1) as *mut i64;
          if !(v5 != core::ptr::null_mut__) {
            break;
          }
        }
        v6 = 0;
      }
      else {
        v6 = v7 + 1;
        v9 = v10;
      }
      v5 = core::ptr::null_mut__;
      v3 = v10[v7 + 0x22] + v3;
      v2 = 1;
      v4 -= 1;
      if !(v4 != 0) {
        break;
      }
    }
  }
  return SUB168(*a0,0) + SUB168(a0[1],0) + SUB168(*a0,8) + SUB168(a0[1],8) + *(a0[2] as *mut i64) + *(a0[4] as *mut i64) + *(&mut a0[4][8] as *mut i64) + v3;
}
