// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::dispatch_sign_in
// Address: 0x101e93d94; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsf6Ugp14WWaS_9delta_app16dispatch_sign_in(mut a0: *mut ()) // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: *mut i64; // x20
  let mut v3: *mut i64; // stack - 0xb0 | x21
  let mut v4: u64; // tmp
  let mut v5: [u64; 2]; // stack - 0xc0
  let mut v6: u8; // stack - 0x31
  let mut v7: *mut i64; // stack - 0xb0 | x21 | x8
  let mut v8: i64; // x8 | x9
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: [u8; 16]; // q0
  let mut v14: u64; // d2
  let mut v15: i64; // stack - 0xa8 | x8 | x9
  let mut v16: u64; // d0 | ram 0x106fe7010 | stack - 0xa0
  let mut v17: u64; // q0 | ram 0x106fe7018 | stack - 0x98
  let mut v18: *mut u8; // stack - 0x90
  let mut v19: u64; // d0 | ram 0x107397610 | stack - 0x88
  let mut v20: u64; // q0 | ram 0x107397618 | stack - 0x80
  let mut v21: u64; // stack - 0x78
  let mut v22: u64; // stack - 0x70
  let mut v23: u64; // d0 | ram 0x107de0780 | stack - 0x68
  let mut v24: u64; // stack - 0x60
  let mut v25: u64; // stack - 0x58
  let mut v26: *mut u8; // sp | stack - 0x50 | x8
  let mut v27: u64; // stack - 0x48
  
  v26 = v5;
  if *((a0 as i64 + 0x408) as *mut i64) != 0 {
    v8 = 0;
    v9 = *((a0 as i64 + 0x3f8) as *mut u64);
    v10 = *((a0 as i64 + 0x3f0) as *mut i64);
    v13 = ZEXT816(0x1212121212121212);
    v11 = v9 & 0x24afa0957871b925;
    v14 = *((v10 + v11) as *mut u64);
    v1 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v13,1)),-(v14 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
// label_101e93dfc:
    if v1 != 0 {
      v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v12 = v10 + (v11 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v9) * -0x20;
      if *((v12 + -0x18) as *mut i64) == 0x24afa0957871b925 && *((v12 + -0x20) as *mut i64) == -0x7ee4e70dafdb804d {
        v2 = *((v12 + -0x10) as *mut *mut i64);
        (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v7,v2);
        if v15 != 0x24afa0957871b925 || v7 != 0x811b18f250247fb3 as *mut i64 { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095f6c60);
        }
        else {
          v8 = *(*v2 as *mut i64);
          *(*v2 as *mut i64) = v8 + 1;
          if v8 != -1 {
            v3 = *v2 as *mut i64;
            v15 = v2[1];
            v7 = v3;
            (**((v15 + 0x28) as *mut *mut *const ()))(v3 as i64 + (*((v15 + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a0);
            v8 = *v3;
            *v3 = v8 + -1;
            if v8 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtNtCsEUXNfmgVVH_2ui10components12context_menu11ContextMenuEEEL_E9drop_slowB3r_(&mut v7);
              return;
            }
            return;
          }
        }
        (*(SoftwareBreakpoint(1,0x101e93f98) as *mut *const ()))(); // jump-as-call
        return;
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_101e93dfc */ panic!("kuna: unstructured goto to label_101e93dfc");
    }
    if NEON_umaxv(CONCAT17(-(((v14 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v14 as u64) >> 8) as u8 == 0xff),-(v14 as u8 == 0xff)))))))),1) & 1 == 0 {
      v8 += 8;
      v11 = v11 + v8 & v9;
      v14 = *((v10 + v11) as *mut u64);
      v1 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v13,1)),-(v14 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_101e93dfc */ panic!("kuna: unstructured goto to label_101e93dfc");
    }
  }
  if dat_109a3e0f8 != 0 {
    v5[0] = 0;
    v21 = 0x107de0cd0;
    v22 = 9;
    v24 = 0x107de0cae;
    v25 = 0x45;
    v7 = core::ptr::null_mut__;
    v15 = 0x107de0cd0;
    v16 = dat_106fe7010;
    v17 = dat_106fe7018;
    v18 = _crates_delta_app_src_delta_app_rs_;
    v19 = dat_107397610;
    v20 = dat_107397618;
    v23 = dat_107de0780;
    v27 = 0x1095f6280;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v6,&mut v7);
    return;
  }
  return;
}
