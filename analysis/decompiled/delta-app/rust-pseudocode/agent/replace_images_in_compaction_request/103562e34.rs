// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::replace_images_in_compaction_request
// Address: 0x103562e34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent36replace_images_in_compaction_request(mut a0: *mut ()) -> i64
{
  let mut v1: [u8; 16]; // q0 | ram 0x107eb0f84 | ram 0x107eb0f8c
  let mut v2: [u8; 16]; // q3 | ram 0x107eb0fa4 | ram 0x107eb0fac | x1:x0
  let mut v3: [u8; 16]; // q0 | ram 0x107eb0fb4 | ram 0x107eb0fbc
  let mut v4: [u8; 16]; // q1 | ram 0x107eb0fc4 | ram 0x107eb0fcc
  let mut v5: *mut u64; // x0 | x20 | x22
  let mut v6: [u8; 16]; // q0 | ram 0x107d9c400 | stack - 0x80
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut [u8; 16]; // x0 | x21
  let mut v9: *mut u64; // x0 | x26
  let mut v10: u64; // x1
  let mut v11: i64; // stack - 0x90 | x8
  let mut v12: i64; // x8
  let mut v13: i64; // stack - 0x88 | x9
  let mut v14: u64; // x1 | x2 | x8 | x9
  let mut v15: i64; // x19
  let mut v16: i64; // x1 | x21
  let mut v17: *mut u64; // x0 | x22
  let mut v18: *mut [u8; 16]; // x23
  let mut v19: *mut [u8; 16]; // x20 | x23
  let mut v20: *mut [u8; 16]; // x23
  let mut v21: i64; // x24
  let mut v22: i64; // x25
  let mut v23: *mut u64; // x0 | x26
  
  v6 = dat_107d9c400;
  v13 = *((a0 as i64 + 0x28) as *mut i64);
  v14 = *((a0 as i64 + 0x30) as *mut u64);
  if v14 != 0 { // branch-flip
    v10 = v14 - (*((v13 + v14 * 0x28 + -7) as *mut u8) == b'\0');
    if v14 < v10 {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v10,v14,0x1096ec1d8);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v10 = 0;
  }
  v15 = 0;
  if v10 != 0 {
    v11 = v13 + v10 * 0x28;
    loop {
      v12 = *((v13 + 0x10) as *mut i64);
      if v12 != 0 {
        v18 = *((v13 + 8) as *mut *mut [u8; 16]);
        v19 = v18;
        loop {
          v20 = &mut v19[10];
          v14 = *(*v19 as *mut u64) ^ 0x8000000000000000;
          if 0 <= (*(*v19 as *mut u64) as i64) {
            v14 = 4;
          }
          if 1 << (v14 & 0x3f) & 0x57 == 0 {
            if v14 != 3 { // branch-flip
              if *(&mut v19[1][8] as *mut i64) != 0 {
                v22 = *(v19[1] as *mut i64);
                v21 = *(&mut v19[1][8] as *mut i64) * 0x18;
                v23 = (v22 + 8) as *mut u64;
                loop {
                  if *(&mut v23[-1] as *mut u8) != 0xff {
                    v2._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0x61);
                    v16 = SUB168(v2._0_16_,8);
                    v17 = SUB168(v2._0_16_,0);
                    v5 = v17;
                    if v16 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,v17) as *mut u64;
                    }
                    if v5 == core::ptr::null_mut__ {
                      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16);
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
                    }
                    *v5 = 1;
                    v5[1] = 1;
                    v5[2] = dat_107eb0f84;
                    v5[3] = dat_107eb0f8c;
                    v4._8_8_ = dat_107eb0fcc;
                    v4._0_8_ = dat_107eb0fc4;
                    *(&mut v5[10] as *mut [u8; 16]) = v4._0_16_;
                    v5[0xc] = dat_107eb0fd4;
                    v5[0xd] = dat_107eb0fdc;
                    v2._8_8_ = dat_107eb0fac;
                    v2._0_8_ = dat_107eb0fa4;
                    v3._8_8_ = dat_107eb0fbc;
                    v3._0_8_ = dat_107eb0fb4;
                    *(&mut v5[6] as *mut [u8; 16]) = v2._0_16_;
                    *(&mut v5[8] as *mut [u8; 16]) = v3._0_16_;
                    *(&mut v5[0xe] as *mut u8) = 0x5d;
                    *(&mut v5[4] as *mut [u8; 16]) = dat_107eb0f94;
                    if *(&mut v23[-1] as *mut u8) != 0xff { // branch-flip
                      if 0x19 <= *(&mut v23[-1] as *mut u8) {
                        v7 = *(*v23 as *mut i64);
                        *(*v23 as *mut i64) = v7 + -1;
                        LORelease();
                        v9 = v23;
                        if v7 == 1 {
                          /* kuna: unstructured goto to label_103562f8c */ panic!("kuna: unstructured goto to label_103562f8c");
                        }
                      }
                    }
                    else {
                      v7 = *(*v23 as *mut i64);
                      *(*v23 as *mut i64) = v7 + -1;
                      LORelease();
                      if v7 == 1 {
                        v9 = (v22 + 8) as *mut u64;
// label_103562f8c:
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
                      }
                    }
                    *(&mut v23[-1] as *mut u8) = 0xff;
                    v15 += 1;
                    *v23 = v5 as u64;
                    v23[1] = 0x61;
                  }
                  v22 += 0x18;
                  v23 = &mut v23[3];
                  v21 -= 0x18;
                  if !(v21 != 0) {
                    break;
                  }
                }
              }
            }
            else {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x61,1) as *mut [u8; 16];
              if v8 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
              }
              v8[6][0] = 0x5d;
              *(v8[2] as *mut u64) = dat_107eb0fa4;
              *(&mut v8[2][8] as *mut u64) = dat_107eb0fac;
              *(v8[3] as *mut u64) = dat_107eb0fb4;
              *(&mut v8[3][8] as *mut u64) = dat_107eb0fbc;
              *(v8[4] as *mut u64) = dat_107eb0fc4;
              *(&mut v8[4][8] as *mut u64) = dat_107eb0fcc;
              *(v8[5] as *mut u64) = dat_107eb0fd4;
              *(&mut v8[5][8] as *mut u64) = dat_107eb0fdc;
              v1._8_8_ = dat_107eb0f8c;
              v1._0_8_ = dat_107eb0f84;
              *v8 = v1._0_16_;
              v8[1] = dat_107eb0f94;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v19);
              *v19 = v6;
              v15 += 1;
              *(v19[1] as *mut *mut [u8; 16]) = v8;
              *(&mut v19[1][8] as *mut u64) = 0x61;
            }
          }
          v19 = v20;
          if !(v20 != &mut v18[v12 * 10]) {
            break;
          }
        }
      }
      v13 += 0x28;
      if !(v13 != v11) {
        break;
      }
    }
  }
  return v15;
}
