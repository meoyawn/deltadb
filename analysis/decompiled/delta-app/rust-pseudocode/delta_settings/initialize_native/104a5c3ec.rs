// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::initialize_native
// Address: 0x104a5c3ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings17initialize_native(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut ()) // return-dupe x2
{
  let mut v1: u64; // x14
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x840
  let mut v4: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x300 | x25
  let mut v5: *mut *const (); // stack - 0x2f8 | x24
  let mut v6: i64; // stack - 0x830 | x8
  let mut v7: i64; // stack - 0x598 | x25
  let mut v8: i64; // stack - 0x308 | x25 | x26
  let mut v9: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x300 | stack - 0x78 | stack - 0x828 | x25 | x8
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x300 | stack - 0x70 | x8
  let mut v11: [u8; 648]; // stack - 0x590
  let mut v12: *mut [u8; 16]; // x0 | x22
  let mut v13: i64; // stack - 0x308 | stack - 0x598 | x1 | x25 | x26 | x8
  let mut v14: u64; // x9
  let mut v15: i64; // x1 | x10
  let mut v16: u64; // x13
  let mut v17: i64; // x15
  let mut v18: u8; // stack - 0x59f | w23
  let mut v19: *mut [u8; 16]; // x24
  let mut v20: [u8; 16]; // q0
  let mut v21: [u8; 16]; // d2 | q2
  let mut v22: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x828 | x8
  let mut v23: u8; // stack - 0x5a0 | w8
  let mut v24: u8; // stack - 0x59f | w23
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x300 | x0 | x23 | x25
  let mut v26: *mut *const (); // d1 | q0 | ram 0x1085f5420 | stack - 0x2f8 | x24
  let mut v27: u64; // q1 | ram 0x1085f5428 | stack - 0x2f0
  let mut v28: *mut u64; // stack - 0x2e8 | x0
  let mut v29: u64; // d1 | ram 0x106fe70a0 | stack - 0x2e0
  let mut v30: u64; // q1 | ram 0x106fe70a8 | stack - 0x2d8
  let mut v31: u64; // stack - 0x2d0
  let mut v32: u64; // stack - 0x2c8
  let mut v33: u64; // stack - 0x2c0
  let mut v34: u64; // stack - 0x2b8
  let mut v35: u64; // stack - 0x2b0
  let mut v36: u64; // stack - 0x2a8
  let mut v37: u64; // stack - 0x2a0
  let mut v38: u64; // stack - 0x298
  let mut v39: u64; // stack - 0x290
  let mut v40: u64; // stack - 0x288
  let mut v41: u64; // stack - 0x280
  let mut v42: u8; // stack - 0x278
  let mut v43: u64; // stack - 0x270
  let mut v44: u64; // stack - 0x268
  let mut v45: u64; // stack - 0x260
  let mut v46: u64; // stack - 0x258
  let mut v47: [u8; 16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x248 | stack - 0x840
  let mut v48: u64; // stack - 0x228
  let mut v49: u64; // stack - 0x210
  let mut v50: u64; // stack - 0x1f8
  let mut v51: u64; // stack - 0x1c8
  let mut v52: u8; // stack - 0x1b0
  let mut v53: u64; // stack - 0x1a8
  let mut v54: u64; // stack - 0x198
  let mut v55: u64; // stack - 0x190
  let mut v56: u64; // stack - 0x180
  let mut v57: u64; // d1 | ram 0x1086b32a8 | stack - 0x178
  let mut v58: u64; // stack - 0x170
  let mut v59: u64; // stack - 0x160
  let mut v60: u32; // stack - 0x158
  let mut v61: u16; // stack - 0x150
  let mut v62: u8; // stack - 0x14e
  let mut v63: u32; // stack - 0x14c
  let mut v64: u64; // stack - 0x148
  let mut v65: [u8; 16]; // q1 | ram 0x1086b3290 | stack - 0x140
  let mut v66: u16; // stack - 0x130
  let mut v67: u64; // stack - 0x128
  let mut v68: u64; // stack - 0x120
  let mut v69: [u8; 16]; // q2 | q4 | ram 0x106fe71c0 | stack - 0x118 | stack - 0x840
  let mut v70: u64; // stack - 0xf8
  let mut v71: u64; // stack - 0xe0
  let mut v72: u64; // stack - 0xc8
  let mut v73: u64; // stack - 0xb8
  let mut v74: u64; // stack - 0xb0
  let mut v75: u64; // stack - 0xa0
  let mut v76: u32; // s0 | stack - 0x98
  let mut v77: u16; // stack - 0x94
  let mut v78: u8; // stack - 0x92
  let mut v79: u8; // stack - 0x90
  let mut v80: *mut *const (); // q0 | stack - 0x2f8 | stack - 0x68
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut [u8; 16];
  v3 = dat_106fe71c0;
  if v12 != core::ptr::null_mut__ { // branch-flip
    *v12 = dat_106fe71c0;
    if *((a2 as i64 + 0x408) as *mut i64) != 0 {
      v13 = 0;
      v14 = *((a2 as i64 + 0x3f8) as *mut u64);
      v15 = *((a2 as i64 + 0x3f0) as *mut i64);
      v20 = ZEXT816(0x6363636363636363);
      v16 = v14 & 0xc71ac4e68ddd59f2;
      v21._0_8_ = *((v15 + v16) as *mut u64);
      v21._8_8_ = 0;
      v1 = CONCAT17(-((v21._0_8_ >> 0x38) as u8 == SUB161(v20,7)),CONCAT16(-((v21._0_8_ >> 0x30) as u8 == SUB161(v20,6)),CONCAT15(-((v21._0_8_ >> 0x28) as u8 == SUB161(v20,5)),CONCAT14(-((v21._0_8_ >> 0x20) as u8 == SUB161(v20,4)),CONCAT13(-((v21._0_8_ >> 0x18) as u8 == SUB161(v20,3)),CONCAT12(-((v21._0_8_ >> 0x10) as u8 == SUB161(v20,2)),CONCAT11(-((v21._0_8_ >> 8) as u8 == SUB161(v20,1)),-(v21._0_8_ as u8 == SUB161(v20,0))))))))) & 0x8080808080808080;
// label_104a5c490:
      if v1 != 0 {
        v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v17 = v15 + (v16 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v14) * -0x20;
        if *((v17 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v17 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
          *(&mut a0[3] as *mut u8) = 3;
          *a0 = -1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x20,8);
          v13 = *a1;
          if v13 == 0 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v13,1); // return-dupe
          return;
        }
        v1 = v1 - 1 & v1;
        /* kuna: unstructured goto to label_104a5c490 */ panic!("kuna: unstructured goto to label_104a5c490");
      }
      if NEON_umaxv(CONCAT17(-(SUB161(v21._0_16_,7) == 0xff),CONCAT16(-(SUB161(v21._0_16_,6) == 0xff),CONCAT15(-(SUB161(v21._0_16_,5) == 0xff),CONCAT14(-(SUB161(v21._0_16_,4) == 0xff),CONCAT13(-(SUB161(v21._0_16_,3) == 0xff),CONCAT12(-(SUB161(v21._0_16_,2) == 0xff),CONCAT11(-(SUB161(v21._0_16_,1) == 0xff),-(SUB161(v21._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v13 += 8;
        v16 = v16 + v13 & v14;
        v21._0_8_ = *((v15 + v16) as *mut u64);
        v21._8_8_ = 0;
        v1 = CONCAT17(-((v21._0_8_ >> 0x38) as u8 == SUB161(v20,7)),CONCAT16(-((v21._0_8_ >> 0x30) as u8 == SUB161(v20,6)),CONCAT15(-((v21._0_8_ >> 0x28) as u8 == SUB161(v20,5)),CONCAT14(-((v21._0_8_ >> 0x20) as u8 == SUB161(v20,4)),CONCAT13(-((v21._0_8_ >> 0x18) as u8 == SUB161(v20,3)),CONCAT12(-((v21._0_8_ >> 0x10) as u8 == SUB161(v20,2)),CONCAT11(-((v21._0_8_ >> 8) as u8 == SUB161(v20,1)),-(v21._0_8_ as u8 == SUB161(v20,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a5c490 */ panic!("kuna: unstructured goto to label_104a5c490");
      }
    }
    __RNvXsB_Cse8sEpx4w0MC_14delta_settingsNtB5_21MemorySettingsStorageNtB5_20LocalSettingsStorage4load(&mut v6,v12);
    if v6 != -1 {
      memcpy(&mut v7,&mut v6,0x290);
      if v23 != 0x1 { // branch-flip
// label_104a5c7bc:
        v13 = -1;
      }
      else {
        if *(*v12 as *mut i64) != 0 {
          /* kuna: unstructured goto to label_104a5c83c */ panic!("kuna: unstructured goto to label_104a5c83c");
        }
        __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v8,&mut v7);
        v4 = v25;
        v13 = v8;
        if v8 != -1 { // branch-flip
          v5 = v26;
          v15 = *(&mut (*v12)[8] as *mut i64);
          if (v15 != -1 && (v15 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(v12[1] as *mut u64),v15,1);
          }
          *(v12[1] as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v4;
          *(&mut v12[1][8] as *mut *mut *const ()) = v5;
          *(*v12 as *mut u64) = 0;
          *(&mut (*v12)[8] as *mut i64) = v13;
          v13 = -1;
        }
        else {
          *(*v12 as *mut u64) = 0;
          if v25 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104a5c7bc */ panic!("kuna: unstructured goto to label_104a5c7bc");
          }
          v9 = v25;
          v10 = &mut v9 as *mut *mut *mut *mut *mut *mut *mut u64;
          v80 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x1086b3adc,&mut v10);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v9);
          v10 = v25;
          v80 = v26;
          v13 = v8;
        }
      }
      memcpy(&mut v8,&mut v6,0x290);
      v19 = &mut v10 as *mut [u8; 16];
      v18 = v24;
// label_104a5c7d4:
      __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document18initialize_storage(v12,0x109875388,&mut v8,a2);
      *(&mut a0[3] as *mut u8) = v18;
      *a0 = v13;
      *(&mut a0[1] as *mut [u8; 16]) = *v19;
      v13 = *a1;
      if v13 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v13,1);
      return;
    }
    v9 = v22;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xf,1) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v25 != core::ptr::null_mut__ {
      *v25 = CONCAT17(s_1086b43d6[0x620],s_1086b43d6._1561_7_) as *mut *mut *mut *mut *mut *mut u64;
      *((v25 as i64 + 7) as *mut u64) = CONCAT71(s_1086b43d6._1569_7_,s_1086b43d6[0x620]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
      if v28 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v28 = CONCAT26(s_1086b4be3._67_2_,s_1086b4be3._61_6_);
      *((v28 as i64 + 6) as *mut u64) = CONCAT62(s_1086b4be3._69_6_,s_1086b4be3._67_2_);
      v32 = 0;
      v33 = 0;
      v35 = 0;
      v36 = 0;
      v38 = 0;
      v39 = 0;
      v45 = 0;
      v46 = 0;
      v8 = 0xf;
      v26 = dat_1085f5420;
      v27 = dat_1085f5428;
      v29 = dat_106fe70a0;
      v30 = dat_106fe70a8;
      v31 = 8;
      v34 = 8;
      v37 = 8;
      v40 = 8;
      v41 = 0;
      v42 = 0;
      v43 = 0;
      v44 = 8;
      v47._0_16_ = v3;
      v48 = 0xffffffffffffffff;
      v49 = 0xffffffffffffffff;
      v50 = 0xffffffffffffffff;
      v51 = 0xffffffffffffffff;
      v52 = 1;
      v53 = 0;
      v56 = 0;
      v54 = 0;
      v55 = 0;
      v57 = dat_1086b32a8;
      v58 = 0;
      v59 = 0;
      v60 = 0;
      v61 = 0;
      v62 = 0;
      v63 = 0x10;
      v64 = 0xf0000000f;
      v65._0_16_ = dat_1086b3290;
      v66 = 1;
      v67 = 0;
      v68 = 8;
      v69._0_16_ = v3;
      v70 = 0xffffffffffffffff;
      v71 = 0xffffffffffffffff;
      v72 = 0;
      v75 = 0;
      v73 = 0;
      v74 = 0;
      v76 = dat_107397d18 as u32;
      v77 = 0x101;
      v78 = 0;
      v79 = 0xff;
      v10 = &mut v9 as *mut *mut *mut *mut *mut *mut *mut u64;
      v80 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x1086b3b61,&mut v10);
      v19 = v11 as *mut [u8; 16];
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v9);
      v18 = 2;
      v13 = v7;
      /* kuna: unstructured goto to label_104a5c7d4 */ panic!("kuna: unstructured goto to label_104a5c7d4");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_104a5c83c:
    __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098754c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xf);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
}
