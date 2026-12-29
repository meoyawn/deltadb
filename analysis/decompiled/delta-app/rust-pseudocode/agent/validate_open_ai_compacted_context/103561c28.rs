// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::validate_open_ai_compacted_context
// Address: 0x103561c28; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent34validate_open_ai_compacted_context(mut a0: *mut u8, mut a1: u64, mut a2: u64) -> *mut i64 // early-return
{
  let mut v1: u64; // stack - 0xb8 | x0 | x19 | x20
  let mut v2: *mut i64; // stack - 0xe0
  let mut v3: i64; // stack - 0xc0 | x22 | x8
  let mut v4: u64; // stack - 0x78 | x8
  let mut v5: *mut i64; // stack - 0xd8 | x0 | x20 | x28 | x8
  let mut v6: *mut i64; // stack - 0xc8 | stack - 0xd8 | x0 | x19 | x20 | x25 | x28 | x8
  let mut v7: i64; // stack - 0xc0 | x22 | x8 | x9
  let mut v8: u64; // x21
  let mut v9: *mut i64; // stack - 0xc8 | x20 | x25
  let mut v10: *mut i64; // stack - 0xc8 | stack - 0xd8 | x20 | x25 | x28 | x8
  let mut v11: i64; // stack - 0xc0 | stack - 0xd0 | x22
  let mut v12: *mut i64; // stack - 0xc8 | x20 | x25
  let mut v13: [u8; 16]; // q0 | stack - 0xb8 | x0 | x19 | x20 | x8
  let mut v14: [u8; 16]; // q1 | stack - 0xa8
  let mut v15: [u8; 16]; // q2 | stack - 0x98
  let mut v16: [u8; 16]; // q3 | stack - 0x88
  let mut v17: u64; // stack - 0x70 | x1 | x24
  let mut v18: u64; // stack - 0x68 | x2 | x23
  
  if *a0 == 0xff {
    return core::ptr::null_mut__;
  }
  if *a0 == 0xfe {
    a0 = &mut a0[8];
  }
  v7 = (a0[0x18] as u8) as u64 - 0x17;
  if (a0[0x18] as u8) <= 0x17 {
    v7 = 0;
  }
  if v7 != 0 {
    if v7 != 1 { // branch-flip
      v7 = *(&mut a0[0x28] as *mut i64);
      v6 = (*(&mut a0[0x20] as *mut i64) + 0x10) as *mut i64;
    }
    else {
      v6 = *(&mut a0[0x20] as *mut *mut i64);
      v7 = *(&mut a0[0x28] as *mut i64);
    }
    if (v7 == 0x1f && (((*v6 == 0x722e69616e65706f && v6[1] == 0x7365736e6f707365) && v6[2] == 0x692d7475706e692e) && *((v6 as i64 + 0x17) as *mut i64) == 0x31762e736d657469)) {
      __RNvNtCs6bkl8SmslFi_7open_ai9responses25provider_compaction_items(&mut v3,a0,a0);
      v7 = v3;
      v1 = v13._0_8_;
      if v3 == -2 {
        return v13._0_8_ as *mut i64;
      }
      if v3 != -1 {
        v9 = (v13._0_8_ + v13._8_8_ * 9 * 8) as *mut i64;
        v2 = v13._0_8_ as *mut i64;
        v10 = v13._0_8_ as *mut i64;
        v11 = v3;
        v6 = v13._0_8_ as *mut i64;
        v5 = v13._0_8_ as *mut i64;
        v12 = v9;
        if v13._8_8_ != 0 {
          loop {
            v6 = &mut v5[9];
            if *v5 == -1 {
              /* kuna: unstructured goto to label_103561e38 */ panic!("kuna: unstructured goto to label_103561e38");
            }
            v13._0_16_ = *(&mut v5[1] as *mut [u8; 16]);
            v14._0_16_ = *(&mut v5[3] as *mut [u8; 16]);
            v15._0_16_ = *(&mut v5[5] as *mut [u8; 16]);
            v16._0_16_ = *(&mut v5[7] as *mut [u8; 16]);
            v3 = *v5;
            v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f43,0x11,&mut v3) as *mut i64;
            if ((v5 != core::ptr::null_mut__ && (*v5 == -0x7ffffffffffffffd)) && (v4 = v5[3], 0xa00001 <= v4)) {
              v10 = v6;
              v17 = a1;
              v18 = a2;
              v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdNV5Aq88hmr_5agent30OversizedOpenAiCompactionStateE4fromB1l_(&mut v4) as *mut i64;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v3);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v2);
              return v6;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v3);
            v5 = v6;
            if !(v6 != v9) {
              break;
            }
          }
          v6 = v9;
        }
// label_103561e38:
        v10 = v6;
        if v9 as i64 - v6 as i64 != 0 {
          v8 = (v9 as i64 - v6 as i64) as u64 / 0x48;
          loop {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v6);
            v6 = &mut v6[9];
            v8 -= 1;
            if !(v8 != 0) {
              break;
            }
          }
        }
        if v7 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v7 * 0x48,8);
        }
      }
    }
  }
  return core::ptr::null_mut__;
}
