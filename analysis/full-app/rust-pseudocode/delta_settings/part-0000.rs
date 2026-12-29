// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dc83dc; symbol: __RINvMss_Cse8sEpx4w0MC_14delta_settingsNtB6_14NativeSettings26set_model_provider_api_keyNtNtCshxvaOLs88l5_5alloc6string6StringECshdRJxU4jLHg_21delta_model_providers
// Demangled: <delta_settings::NativeSettings>::set_model_provider_api_key::<alloc::string::String>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMss_Cse8sEpx4w0MC_14delta_settingsNtB6_14NativeSettings26set_model_provider_api_keyNtNtCshxvaOLs88l5_5alloc6string6StringECshdRJxU4jLHg_21delta_model_providers(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64) // return-dupe x2
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut u64; // x20 | x8
  let mut v3: i64; // x28
  let mut v4: *mut u64; // stack - 0x90 | x21
  let mut v5: u64; // x8
  let mut v6: u16; // w26 | w27
  let mut v7: u64; // stack - 0x98 | stack - 0xc0 | x1 | x8
  let mut v8: u64; // d0 | stack - 0xb0 | x1
  let mut v9: i32; // w0
  let mut v10: *mut i64; // x0 | x20 | x24
  let mut v11: u64; // stack - 0x88 | stack - 0xa0 | x2 | x23 | x8
  let mut v12: *mut u64; // x20 | x8
  let mut v13: i64; // x19 | x28 | x8
  let mut v14: *mut u64; // stack - 0x78 | stack - 0x80 | x22
  let mut v15: i64; // x19 | x22 | x8
  let mut v16: u64; // stack - 0x88 | stack - 0xa0 | x2 | x23 | x8
  let mut v17: *mut u64; // stack - 0x78 | stack - 0x90 | x24
  let mut v18: *mut i64; // x24
  let mut v19: u64; // stack - 0x88 | x25 | x8
  let mut v20: u64; // stack - 0x98 | stack - 0xc0 | x1 | x25 | x26 | x8
  let mut v21: *mut u64; // stack - 0x68 | stack - 0x80 | x26 | x27
  let mut v22: i64; // x27
  let mut v23: i64; // q0 | x1 | x21 | x28
  let mut v24: *mut (); // q0 | stack - 0xa8 | x20
  let mut v25: *mut (); // q0 | stack - 0xa8 | x20
  let mut v26: u64; // stack - 0xa0 | x23 | x8
  let mut v27: *mut u64; // stack - 0x78 | stack - 0x90 | x21 | x24
  let mut v28: u64; // stack - 0x88 | x23 | x25
  let mut v29: *mut u64; // stack - 0x78 | stack - 0x80 | x22 | x26
  let mut v30: *mut u64; // stack - 0x78 | stack - 0x80 | stack - 0x90 | x22 | x24
  let mut v31: u64; // stack - 0x70
  let mut v32: *mut u64; // stack - 0x68 | stack - 0x80 | x26 | x27
  
  v8 = *a1;
  v24 = a1[1] as *mut ();
  v11 = a1[2];
  v25 = v24;
  v26 = v11;
  if *a2 == -1 {
    v23 = *((a0 as i64 + 0x60) as *mut i64);
    if v23 != 0 {
      v15 = *((a0 as i64 + 0x68) as *mut i64);
      loop {
        v6 = *((v23 + 0x21a) as *mut u16);
        v22 = v6 as u64 * 0x18;
        v20 = 0xffffffffffffffff;
        v13 = v23 + 8;
        v10 = (v23 + 0xf8) as *mut i64;
        loop {
          v18 = v10;
          if v22 == 0 {
            v20 = v6 as u64;
            /* kuna: unstructured goto to label_102dc8544 */ panic!("kuna: unstructured goto to label_102dc8544");
          }
          v3 = v13 + 0x18;
          v19 = *((v13 + 0x10) as *mut u64);
          v16 = v11;
          if v19 <= v11 {
            v16 = v19;
          }
          v9 = memcmp(v24,*((v13 + 8) as *mut *mut ()),v16);
          v13 = v11 - v19;
          if v9 != 0 {
            v13 = v9 as i64;
          }
          v1 = 0 < v13;
          if v13 <= -1 {
            v1 = 0xff;
          }
          v10 = &mut v18[3];
          v20 += 1;
          v22 -= 0x18;
          v13 = v3;
          if !(v1 == 0x1) {
            break;
          }
        }
        if v1 == b'\0' {
          break;
        }
// label_102dc8544:
        if v15 == 0 {
          /* kuna: unstructured goto to label_102dc8618 */ panic!("kuna: unstructured goto to label_102dc8618");
        }
        v23 = *((v23 + v20 * 8 + 0x220) as *mut i64);
        v15 -= 1;
      }
      v23 = *v10;
      if (v23 != -1 && (v23 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18[4],v23,1);
      }
      *v10 = -1;
      __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringNtCse8sEpx4w0MC_14delta_settings21ModelProviderSettingsE6removeB18_ECshdRJxU4jLHg_21delta_model_providers(&mut v7,(a0 as i64 + 0x60) as *mut i64,&mut v8);
      if (v7 <= 0xfffffffffffffffd && (v7 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v7,1);
      }
    }
// label_102dc8618:
    if v8 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v8,1);
    return;
  }
  v14 = (a0 as i64 + 0x60) as *mut u64;
  v17 = *v14 as *mut u64;
  v20 = *a1;
  v4 = a1[1] as *mut u64;
  v16 = a1[2];
  v7 = v20;
  v27 = v4;
  v28 = v16;
  v29 = v14;
  if v17 != core::ptr::null_mut__ {
    v19 = *((a0 as i64 + 0x68) as *mut u64);
    loop {
      v6 = *((v17 as i64 + 0x21a) as *mut u16);
      v23 = ((v6 as u64) as *mut u64) as i64 * 0x18;
      v21 = 0xffffffffffffffff as *mut u64;
      v12 = &mut v17[1];
      loop {
        if v23 == 0 {
          v21 = (v6 as u64) as *mut u64;
          /* kuna: unstructured goto to label_102dc84a4 */ panic!("kuna: unstructured goto to label_102dc84a4");
        }
        v2 = &mut v12[3];
        v5 = v12[2];
        v11 = v16;
        if v5 <= v16 {
          v11 = v5;
        }
        v9 = memcmp(v4,v12[1] as *mut (),v11);
        v15 = v16 - v5;
        if v9 != 0 {
          v15 = v9 as i64;
        }
        v1 = 0 < v15;
        if v15 <= -1 {
          v1 = 0xff;
        }
        v21 = (v21 as i64 + 1) as *mut u64;
        v23 -= 0x18;
        v12 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        v7 = 0xffffffffffffffff;
        v27 = v17;
        v28 = v19;
        v29 = v21;
        v30 = v14;
        if v20 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v20,1);
        }
        /* kuna: unstructured goto to label_102dc858c */ panic!("kuna: unstructured goto to label_102dc858c");
      }
// label_102dc84a4:
      if v19 == 0 {
        /* kuna: unstructured goto to label_102dc864c */ panic!("kuna: unstructured goto to label_102dc864c");
      }
      v17 = v17[v21 as i64 + 0x44] as *mut u64;
      v19 -= 1;
    }
  }
  v30 = core::ptr::null_mut__;
// label_102dc858c:
  v10 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtCse8sEpx4w0MC_14delta_settings21ModelProviderSettingsE10or_defaultCshdRJxU4jLHg_21delta_model_providers(&mut v7) as *mut i64;
  v23 = *v10;
  if v23 != -1 && v23 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[1],v23,1);
  }
  v23 = a2[1];
  *v10 = *a2;
  v10[1] = v23;
  v10[2] = a2[2];
  return;
// label_102dc864c:
  v31 = 0;
  v30 = v17;
  v32 = v21;
  /* kuna: unstructured goto to label_102dc858c */ panic!("kuna: unstructured goto to label_102dc858c");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5a32c; symbol: __RNvCse8sEpx4w0MC_14delta_settings12ui_font_size
// Demangled: delta_settings::ui_font_size
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings12ui_font_size(mut a0: *mut ()) -> f32
{
  let mut v1: u64; // x12
  let mut v2: u32; // w8
  let mut v3: u64; // tmp
  let mut v4: i64; // stack - 0x40 | x8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 16.0;
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 16.0;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,0x41800000,v5);
      if v11 == -0x38e53b197222a60e && v4 == -0x2d620ed814110a65 {
        v2 = *((v5 + 0x1bc) as *mut u32);
        if v2 <= 6 {
          v2 = 6;
        }
        if 100 <= v2 {
          v2 = 100;
        }
        return v2 as f32;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5a460; symbol: __RNvCse8sEpx4w0MC_14delta_settings13font_features
// Demangled: delta_settings::font_features
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings13font_features(mut a0: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: *mut u64; // x0
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) != 0 {
    v5 = 0;
    v6 = *((a0 as i64 + 0x3f8) as *mut u64);
    v7 = *((a0 as i64 + 0x3f0) as *mut i64);
    v8 = v6 & 0xc71ac4e68ddd59f2;
    v10 = *((v7 + v8) as *mut u64);
    v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
// label_104a5a4c4:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a5a4c4 */ panic!("kuna: unstructured goto to label_104a5a4c4");
      }
      /* kuna: unstructured goto to label_104a5a558 */ panic!("kuna: unstructured goto to label_104a5a558");
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v9 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5a4c4 */ panic!("kuna: unstructured goto to label_104a5a4c4");
    }
    v5 = *((v9 + -0x10) as *mut i64);
    (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
    if v11 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
    if *((v5 + 0x1ca) as *mut u8) & 1 == 0 {
      __RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures(); // tail-call
      return;
    }
  }
// label_104a5a558:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
  if v4 != core::ptr::null_mut__ {
    *v4 = 1;
    v4[1] = 1;
    v4[2] = 0;
    v4[3] = 8;
    v4[4] = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5a5c4; symbol: __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles
// Demangled: delta_settings::agent_profiles
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // d1 | stack - 0x80 | x8
  let mut v4: i64; // q1 | stack - 0x78 | x9
  let mut v5: i64; // x20 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: [u8; 16]; // q0
  let mut v11: u64; // d2
  let mut v12: i64; // d0 | stack - 0x70
  let mut v13: i64; // q0 | stack - 0x68
  let mut v14: i64; // d0 | stack - 0x60
  let mut v15: i64; // q0 | stack - 0x58
  let mut v16: i64; // d1 | stack - 0x50
  let mut v17: i64; // q1 | stack - 0x48
  let mut v18: i64; // stack - 0x40 | x8
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v5 = 0;
    v6 = *((a1 as i64 + 0x3f8) as *mut u64);
    v7 = *((a1 as i64 + 0x3f0) as *mut i64);
    v10 = ZEXT816(0x6363636363636363);
    v8 = v6 & 0xc71ac4e68ddd59f2;
    v11 = *((v7 + v8) as *mut u64);
    v1 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v10,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v10,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v10,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v10,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v10,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v10,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v10,1)),-(v11 as u8 == SUB161(v10,0))))))))) & 0x8080808080808080;
// label_104a5a62c:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
      if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v5 = *((v9 + -0x10) as *mut i64);
        (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
        if v4 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v3,v5 + 0x198);
        /* kuna: unstructured goto to label_104a5a6a4 */ panic!("kuna: unstructured goto to label_104a5a6a4");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5a62c */ panic!("kuna: unstructured goto to label_104a5a62c");
    }
    if NEON_umaxv(CONCAT17(-(((v11 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v11 as u64) >> 8) as u8 == 0xff),-(v11 as u8 == 0xff)))))))),1) & 1 == 0 {
      v5 += 8;
      v8 = v8 + v5 & v6;
      v11 = *((v7 + v8) as *mut u64);
      v1 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v10,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v10,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v10,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v10,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v10,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v10,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v10,1)),-(v11 as u8 == SUB161(v10,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5a62c */ panic!("kuna: unstructured goto to label_104a5a62c");
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v3);
// label_104a5a6a4:
  if v3 != -1 {
    a0[4] = v14;
    a0[5] = v15;
    a0[6] = v16;
    a0[7] = v17;
    a0[8] = v18;
    *a0 = v3;
    a0[1] = v4;
    a0[2] = v12;
    a0[3] = v13;
    return;
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(a0);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v4);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5a744; symbol: __RNvCse8sEpx4w0MC_14delta_settings14code_font_size
// Demangled: delta_settings::code_font_size
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings14code_font_size(mut a0: *mut ()) -> f32
{
  let mut v1: u64; // x12
  let mut v2: u32; // w8
  let mut v3: u64; // tmp
  let mut v4: i64; // stack - 0x40 | x8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 15.0;
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 15.0;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,0x41700000,v5);
      if v11 == -0x38e53b197222a60e && v4 == -0x2d620ed814110a65 {
        v2 = *((v5 + 0x1c4) as *mut u32);
        if v2 <= 6 {
          v2 = 6;
        }
        if 100 <= v2 {
          v2 = 100;
        }
        return v2 as f32;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ba14; symbol: __RNvCse8sEpx4w0MC_14delta_settings15encode_settings
// Demangled: delta_settings::encode_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(mut a0: *mut [u8; 16], mut a1: i64)
{
  let mut v1: [u8; 16]; // q0
  let mut v2: *mut *mut *mut *mut u64; // tmp
  let mut v3: [u8; 480]; // stack - 0x320
  let mut v4: [u8; 152]; // stack - 0x140
  let mut v5: *mut *mut *mut *mut u64; // stack - 0xa0 | x1 | x8
  let mut v6: *mut *mut *mut *mut u64; // stack - 0x88 | stack - 0xa0 | x1 | x8
  let mut v7: u64; // stack - 0x60 | w8 | x8
  let mut v8: [u32; 2]; // stack - 0xa8
  let mut v9: *mut u8; // stack - 0x98 | x0 | x20
  let mut v10: u64; // x0
  let mut v11: *mut *mut *mut u64; // x20
  let mut v12: *mut *mut *mut u64; // x21
  let mut v13: *mut *mut *mut u64; // x22
  let mut v14: *mut *mut u64; // x23
  let mut v15: *mut *mut *mut u64; // x25
  let mut v16: *mut u8; // stack - 0x98 | x0 | x20 | x8
  let mut v17: u64; // stack - 0x78 | stack - 0x90 | x8 | x9
  let mut v18: *mut u8; // stack - 0x80 | stack - 0x98 | x0
  let mut v19: [u8; 16]; // q0 | ram 0x106fe7120 | stack - 0x78 | stack - 0x90 | x9
  let mut v20: u8; // stack - 0x68
  let mut v21: *mut *mut *mut *mut u64; // stack - 0x58 | x22 | x8
  
  __RNvXs3X_Cse8sEpx4w0MC_14delta_settingsNtB6_16PortableSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,a1);
  __RNvXs4F_Cse8sEpx4w0MC_14delta_settingsNtB6_14NativeSettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,a1 + 0x1e0);
  v8[0] = 1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut u8;
  if v16 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v5 = 0x80 as *mut *mut *mut *mut u64;
  v6 = &mut v5 as *mut *mut *mut *mut u64;
  v18 = ___AppearanceModesystemlightdark_;
  v19._0_16_ = dat_106fe7120;
  v20 = 0;
  *v16 = b'{';
  v17 = 1;
  v7 = CONCAT62(v7._2_6_,0x100) as *mut *mut *mut *mut u64;
  v21 = &mut v6 as *mut *mut *mut *mut u64;
  v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryemECse8sEpx4w0MC_14delta_settings(&mut v7,_versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,7,v8) as *mut u8;
  if v9 != core::ptr::null_mut__ { // branch-flip
// label_104a5bc54:
    if v5 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v5,1);
    }
// label_104a5bc74:
    v5 = 0xffffffffffffffff as *mut *mut *mut *mut u64;
    v16 = v9;
  }
  else {
    if v7 as u64 & 1 != 0 {
// label_104a5bc50:
      v9 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut u8;
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEB2O_(&mut v7,_portable_,8,v3) as *mut u8;
    if v9 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    if v7 as u64 & 1 != 0 {
      /* kuna: unstructured goto to label_104a5bc50 */ panic!("kuna: unstructured goto to label_104a5bc50");
    }
    v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_15PrettyFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEB2O_(&mut v7,_nativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,6,v4) as *mut u8;
    if v9 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5bc54 */ panic!("kuna: unstructured goto to label_104a5bc54");
    }
    v2 = v21 as *mut *mut *mut *mut u64;
    if (v7 as u64 & 1 == 0 && (v7._1_1_ != b'\0')) {
      v11 = *(v21 as *mut *mut *mut *mut u64);
      v15 = (*((v21 as i64 + 0x18) as *mut *mut *mut *mut u64) as i64 + -1) as *mut *mut *mut u64;
      *((v21 as i64 + 0x18) as *mut *mut *mut *mut u64) = v15;
      if (*((v21 as i64 + 0x20) as *mut u8) == 0x1 && ((__RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,__n__,1), v15 != core::ptr::null_mut__ && (v12 = v2[2], v12 != core::ptr::null_mut__)))) {
        v13 = v2[1];
        v14 = v11[2];
        loop {
          if ((*v11 as i64 - v14 as i64) as *mut *mut *mut u64) < v12 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v11,v14,v12,1,1);
            v14 = v11[2];
          }
          memcpy((v11[1] as i64 + v14 as i64) as *mut (),v13,v12 as u64);
          v14 = (v14 as i64 + v12 as i64) as *mut *mut u64;
          v11[2] = v14;
          v15 = (v15 as i64 + -1) as *mut *mut *mut u64;
          if !(v15 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCse8sEpx4w0MC_14delta_settings(v11,___,1);
    }
    v9 = v16;
    if v5 == 0xffffffffffffffff as *mut *mut *mut *mut u64 {
      /* kuna: unstructured goto to label_104a5bc74 */ panic!("kuna: unstructured goto to label_104a5bc74");
    }
    v6 = v5;
    v18 = v16;
    v19._0_8_ = v17;
    v7 = &mut v6 as *mut *mut *mut *mut u64;
    v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10935a902,&mut v7);
    if v6 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v6,1);
    }
    if v5 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
      v1._8_8_ = v16 as u64;
      v1._0_8_ = v5 as u64;
      *a0 = v1._0_16_;
      *(a0[1] as *mut u64) = v17;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3); // return-dupe
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
      return;
    }
    v9 = v16;
  }
  v10 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCsiplOEWqr4uH_10serde_json5error5ErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v9,_serializing_settingsIBM_Plex_Sanssettings_persistence_is_unavailable_,0x14);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v10;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(v3);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v4);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5bcd4; symbol: __RNvCse8sEpx4w0MC_14delta_settings15prose_font_size
// Demangled: delta_settings::prose_font_size
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings15prose_font_size(mut a0: *mut ()) -> f32
{
  let mut v1: u64; // x12
  let mut v2: u32; // w8
  let mut v3: u64; // tmp
  let mut v4: i64; // stack - 0x40 | x8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 15.0;
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 15.0;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,0x41700000,v5);
      if v11 == -0x38e53b197222a60e && v4 == -0x2d620ed814110a65 {
        v2 = *((v5 + 0x1c0) as *mut u32);
        if v2 <= 6 {
          v2 = 6;
        }
        if 100 <= v2 {
          v2 = 100;
        }
        return v2 as f32;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5be08; symbol: __RNvCse8sEpx4w0MC_14delta_settings16diff_stat_colors
// Demangled: delta_settings::diff_stat_colors
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings16diff_stat_colors(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x23
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x80 | x8
  let mut v4: *mut i64; // x0 | x20
  let mut v5: *mut (); // x1
  let mut v6: u8; // b8 | d8 | h8 | s8 | w8
  let mut v7: i64; // x21 | x24 | x8
  let mut v8: *mut u64; // x8
  let mut v9: u64; // x11 | x25 | x9
  let mut v10: u64; // x0 | x27 | x9
  let mut v11: i64; // x10 | x23
  let mut v12: u64; // x11 | x12 | x28
  let mut v13: i64; // x13 | x26 | x9
  let mut v14: u64; // x12 | x21
  let mut v15: *mut (); // x22
  let mut v16: [u8; 16]; // q0
  let mut v17: u64; // d2 | d9 | q0
  let mut v18: i64; // stack - 0x78 | x9
  
  v4 = __RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme() as *mut i64;
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v7 = 0;
    v9 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v16 = ZEXT816(0x6363636363636363);
    v12 = v9 & 0xc71ac4e68ddd59f2;
    v17 = *((v11 + v12) as *mut u64);
    v14 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
    loop {
      if v14 == 0 {
        if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
          v7 += 8;
          v12 = v12 + v7 & v9;
          v17 = *((v11 + v12) as *mut u64);
          v14 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
          continue;
        }
        /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
      }
      v10 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
      v10 = (v10 & 0xffff0000ffff0000) >> 0x10 | (v10 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v10 >> 0x20 | v10 << 0x20) as u64) >> 3) & v9) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v7 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v7);
        if v18 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
        }
        v13 = *v4;
        v14 = *((v13 + 0xc40) as *mut u8) as u64;
        v11 = v14 - 0x17;
        if *((v13 + 0xc40) as *mut u8) <= 0x17 {
          v11 = 0;
        }
        if v11 != 0 { // branch-flip
          if v11 != 1 { // branch-flip
            v14 = *((v13 + 0xc50) as *mut u64);
            v15 = (*((v13 + 0xc48) as *mut i64) + 0x10) as *mut ();
          }
          else {
            v15 = *((v13 + 0xc48) as *mut *mut ());
            v14 = *((v13 + 0xc50) as *mut u64);
          }
        }
        else {
          v15 = (v13 + 0xc41) as *mut ();
        }
        if (*((v7 + 0x1d3) as *mut u8) != b'\0' && (*((a1 as i64 + 0x408) as *mut i64) != 0)) {
          v7 = 0;
          v10 = *((a1 as i64 + 0x3f8) as *mut u64);
          v11 = *((a1 as i64 + 0x3f0) as *mut i64);
          v16 = ZEXT816(0x4b4b4b4b4b4b4b4b);
          v9 = v10 & 0x96d6934e0a865f8e;
          v17 = *((v11 + v9) as *mut u64);
          v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
        }
        /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
      }
      v14 = v14 - 1 & v14;
    }
  }
  /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
// label_104a5bfb8:
  if v12 == 0 {
    if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
      v7 += 8;
      v9 = v9 + v7 & v10;
      v17 = *((v11 + v9) as *mut u64);
      v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
    }
    /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
  }
  v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
  v13 = v11 + (v9 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
  if *((v13 + -0x18) as *mut i64) != -0x69296cb1f579a072 || *((v13 + -0x20) as *mut i64) != -0x40a64ff8c024039 {
    v12 = v12 - 1 & v12;
    /* kuna: unstructured goto to label_104a5bfb8 */ panic!("kuna: unstructured goto to label_104a5bfb8");
  }
  v1 = *((v13 + -0x10) as *mut *mut i64);
  (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v1);
  if v18 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  }
  if v1[3] != 0 {
    v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&mut v1[4],v15,v14);
    v7 = 0;
    v11 = *v1;
    v9 = v1[1];
    v6 = (v10 >> 0x39) as u8;
    v10 &= v9;
    v17 = *((v11 + v10) as *mut u64);
    v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == v6),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == v6),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == v6),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == v6),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == v6),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == v6),CONCAT11(-(((v17 as u64) >> 8) as u8 == v6),-(v17 as u8 == v6)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
  /* kuna: unstructured goto to label_104a5c10c */ panic!("kuna: unstructured goto to label_104a5c10c");
// label_104a5c088:
  if v12 != 0 {
    v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v10 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x98;
    if (v14 == *((v13 + -0x88) as *mut u64) && (v5 = *((v13 + -0x90) as *mut *mut ()), memcmp(v15,v5,v14) == 0)) {
      v17 = *((v13 + -0x18) as *mut u64);
      *a0 = *((v13 + -0x20) as *mut u64);
      a0[1] = v17;
      v8 = (v13 + -0x10) as *mut u64;
      /* kuna: unstructured goto to label_104a5c120 */ panic!("kuna: unstructured goto to label_104a5c120");
    }
    v12 = v12 - 1 & v12;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
  if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
    v7 += 8;
    v10 = v10 + v7 & v9;
    v17 = *((v11 + v10) as *mut u64);
    v12 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == v6),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == v6),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == v6),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == v6),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == v6),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == v6),CONCAT11(-(((v17 as u64) >> 8) as u8 == v6),-(v17 as u8 == v6)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a5c088 */ panic!("kuna: unstructured goto to label_104a5c088");
  }
// label_104a5c10c:
  v7 = *v4;
  v17 = *((v7 + 0x2b0) as *mut u64);
  *a0 = *((v7 + 0x2a8) as *mut u64);
  a0[1] = v17;
  v8 = (v7 + 0x128) as *mut u64;
// label_104a5c120:
  v17 = v8[1];
  a0[2] = *v8;
  a0[3] = v17;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5c168; symbol: __RNvCse8sEpx4w0MC_14delta_settings16install_settings
// Demangled: delta_settings::install_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings16install_settings(mut a0: *mut (), mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: *mut u8; // stack - 0x4b0 | x0 | x8 | x9
  let mut v3: u64; // tmp
  let mut v4: [u64; 25]; // stack - 0x580
  let mut v5: u8; // stack - 0x2d0 | w20
  let mut v6: *mut i64; // stack - 0x300 | x8
  let mut v7: *mut u64; // x0
  let mut v8: i64; // tmp_ldxn | x20 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: u8; // stack - 0x2d0 | stack - 0x308 | w20
  let mut v14: [u8; 16]; // d0 | q0
  let mut v15: u64; // d2 | stack - 0x4a8 | x1 | x10
  let mut v16: i64; // stack - 0x4b8 | x8
  let mut v17: *mut u8; // stack - 0x4b0 | x9
  let mut v18: u64; // stack - 0x4a8 | x10
  let mut v19: u8; // stack - 0x2d0 | stack - 0x308 | w20 | w8
  let mut v20: [u8; 7]; // stack - 0x307
  let mut v21: u8; // stack - 0x2c0 | stack - 0x2e1 | stack - 0x2f8
  let mut v22: [u8; 7]; // stack - 0x2bf | stack - 0x2e0 | stack - 0x2f7
  let mut v23: u64; // d0 | stack - 0x2f0
  let mut v24: [u8; 7]; // stack - 0x2c7 | stack - 0x2e8
  let mut v25: u8; // stack - 0x2c0 | stack - 0x2e1
  let mut v26: [u8; 7]; // stack - 0x2bf | stack - 0x2e0
  let mut v27: [u8; 7]; // stack - 0x2cf
  let mut v28: u8; // stack - 0x2c8
  let mut v29: [u8; 7]; // stack - 0x2c7
  let mut v30: u8; // stack - 0x2c0
  let mut v31: [u8; 7]; // stack - 0x2bf
  let mut v32: *mut [u8; 16]; // stack - 0x2b8 | x0
  let mut v33: u64; // stack - 0x2b0
  let mut v34: u32; // stack - 0x2a8
  let mut v35: u8; // stack - 0x2a4
  
  v4[0] = 0;
  memcpy(v4,a0,0x290);
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v8 = 0;
    v9 = *((a1 as i64 + 0x3f8) as *mut u64);
    v10 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14._0_16_ = ZEXT816(0x6363636363636363);
    v11 = v9 & 0xc71ac4e68ddd59f2;
    v15 = *((v10 + v11) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14._0_16_,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14._0_16_,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14._0_16_,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14._0_16_,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14._0_16_,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14._0_16_,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14._0_16_,1)),-(v15 as u8 == SUB161(v14._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5c1ec:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v15 = *((v10 + v11) as *mut u64);
        v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14._0_16_,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14._0_16_,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14._0_16_,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14._0_16_,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14._0_16_,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14._0_16_,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14._0_16_,1)),-(v15 as u8 == SUB161(v14._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a5c1ec */ panic!("kuna: unstructured goto to label_104a5c1ec");
      }
      /* kuna: unstructured goto to label_104a5c288 */ panic!("kuna: unstructured goto to label_104a5c288");
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v12 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v12 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5c1ec */ panic!("kuna: unstructured goto to label_104a5c1ec");
    }
    v8 = *((v12 + -0x10) as *mut i64);
    (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v8);
    if CONCAT71(v29,v28) != -0x38e53b197222a60e || CONCAT71(v27,v5) != -0x2d620ed814110a65 {
      /* kuna: unstructured goto to label_104a5c3d4 */ panic!("kuna: unstructured goto to label_104a5c3d4");
    }
    if *((v8 + 0x278) as *mut u8) != 0xff {
      v7 = (v8 + 0x278) as *mut u64;
      if *((v8 + 0x278) as *mut u8) == 0x19 {
        /* kuna: unstructured goto to label_104a5c3e0 */ panic!("kuna: unstructured goto to label_104a5c3e0");
      }
      v27 = ((*v7 as u64) >> 8) as [u8; 7];
      v5 = *v7 as u8;
      v29 = ((*((v8 + 0x280) as *mut u64) as u64) >> 8) as [u8; 7];
      v28 = *((v8 + 0x280) as *mut u64) as u8;
      v31 = ((*((v8 + 0x288) as *mut u64) as u64) >> 8) as [u8; 7];
      v30 = *((v8 + 0x288) as *mut u64) as u8;
      /* kuna: unstructured goto to label_104a5c37c */ panic!("kuna: unstructured goto to label_104a5c37c");
    }
  }
// label_104a5c288:
  v13 = 0xff;
  if v19 != 0xff && 0x18 < v19 {
    /* kuna: unstructured goto to label_104a5c3a0 */ panic!("kuna: unstructured goto to label_104a5c3a0");
  }
  loop {
    v6 = CONCAT71(v24,((v23 as u64) >> 0x38) as u8) as *mut i64;
    v20 = v23 as [u8; 7];
    v22 = v26;
    v21 = v25;
    v15 = 0xd;
    if v16 != -1 {
      v15 = v18;
    }
    v2 = _IBM_Plex_Sanssettings_persistence_is_unavailable_;
    if v16 != -1 {
      v2 = v17;
    }
    v19 = v13;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v5,v2,v15);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
    if v32 != core::ptr::null_mut__ {
      break;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
// label_104a5c3d4:
    v7 = __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968) as *mut u64;
// label_104a5c3e0:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v5,v7);
// label_104a5c37c:
    v23 = CONCAT17(v28,v27);
    v24 = v29;
    v26 = v31;
    v25 = v30;
    v13 = v5;
    if v19 != 0xff && 0x19 <= v19 {
// label_104a5c3a0:
      v8 = *v6;
      *v6 = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v6);
      }
    }
  }
  v14._8_8_ = 1;
  v14._0_8_ = 1;
  *v32 = v14._0_16_;
  *(v32[1] as *mut u64) = 0;
  *(&mut v32[1][8] as *mut u64) = 8;
  *(v32[2] as *mut u64) = 0;
  v33 = 0;
  v34 = 0x43c80000;
  v35 = 0;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings16AppliedProseFontEBS_(a1,&mut v5);
  memcpy(&mut v5,v4,0x290);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBS_(a1,&mut v5);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5c3ec; symbol: __RNvCse8sEpx4w0MC_14delta_settings17initialize_native
// Demangled: delta_settings::initialize_native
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

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5c860; symbol: __RNvCse8sEpx4w0MC_14delta_settings17legacy_font_sizes
// Demangled: delta_settings::legacy_font_sizes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings17legacy_font_sizes(mut a0: *mut u64, mut a1: u8, mut a2: u8)
{
  let mut v1: f32; // s0
  let mut v2: i32; // s0
  let mut v3: i32; // d0
  let mut v4: f32; // s1
  
  v1 = *((a1 as u64 * 4 + 0x1086b4c90) as *mut f32);
  v4 = *(&mut _fff_33s__[a2 as u64 * 4] as *mut f32);
  v2 = (dat_1086b32a0 as f32 * v1) as i32;
  v3 = (((dat_1086b32a0 as u64) >> 0x20) as f32 * v1) as i32;
  *a0 = CONCAT44(f32::from_bits(v3 as u32) as i32,f32::from_bits(v2 as u32) as i32);
  *(&mut a0[1] as *mut i32) = (v1 * 15.0 * v4) as i32;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5c8b0; symbol: __RNvCse8sEpx4w0MC_14delta_settings18diff_signs_enabled
// Demangled: delta_settings::diff_signs_enabled
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings18diff_signs_enabled(mut a0: *mut ()) -> u8
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: u8; // w8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: i64; // stack - 0x38 | x9
  
  v4 = 0;
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return v4 & 1; // return-dupe
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
      if v11 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v4 = *((v5 + 0x1d4) as *mut u8);
      return v4 & 1;
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5c9e4; symbol: __RNvCse8sEpx4w0MC_14delta_settings19code_font_size_rems
// Demangled: delta_settings::code_font_size_rems
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings19code_font_size_rems(mut a0: *mut ()) -> u64 // early-return x2
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: f32; // d0 | d1 | s1
  let mut v10: u64; // d0 | d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 0x3f700000;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v10 = *((v6 + v7) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v4 += 8;
        v7 = v7 + v4 & v5;
        v10 = *((v6 + v7) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0x3f700000;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v8 = v6 + (v7 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v5) * -0x20;
    if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v4 = *((v8 + -0x10) as *mut i64);
      (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,0x3f700000,v4);
      if v11 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
        v10 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*((v4 + 0x1bc) as *mut u32),*((v4 + 0x1c4) as *mut u32)),0x600000006,4),0x6400000064,4),4);
        v9 = ((v10 as u64) >> 0x20) as f32;
        return CONCAT44(v9 / v9,v10 as f32 / v9);
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5cb20; symbol: __RNvCse8sEpx4w0MC_14delta_settings19subagent_delegation
// Demangled: delta_settings::subagent_delegation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings19subagent_delegation(mut a0: *mut ()) -> u8 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: u64; // d2
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 1;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *((v6 + v7) as *mut u64);
  v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  loop {
    v2 &= 0x8080808080808080;
    while v2 != 0 {
      v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
      if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v4 = *((v8 + -0x10) as *mut i64);
        (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
        if v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
          return *((v4 + 0x1d8) as *mut u8);
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v2 - 1 & v2;
    }
    if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v4 += 8;
    v7 = v7 + v4 & v5;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5cc4c; symbol: __RNvCse8sEpx4w0MC_14delta_settings19subagents_available
// Demangled: delta_settings::subagents_available
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings19subagents_available(mut a0: *mut ()) -> bool // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: u64; // d2
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 1;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *((v6 + v7) as *mut u64);
  v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  loop {
    v2 &= 0x8080808080808080;
    while v2 != 0 {
      v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
      if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v4 = *((v8 + -0x10) as *mut i64);
        (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
        if v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
          return *((v4 + 0x1d8) as *mut u8) != b'\0';
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v2 - 1 & v2;
    }
    if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v4 += 8;
    v7 = v7 + v4 & v5;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5cd80; symbol: __RNvCse8sEpx4w0MC_14delta_settings20prose_font_size_rems
// Demangled: delta_settings::prose_font_size_rems
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings20prose_font_size_rems(mut a0: *mut ()) -> u64 // early-return x2
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: f32; // d0 | d1 | s1
  let mut v10: u64; // d0 | d3
  let mut v11: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 0x3f700000;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v10 = *((v6 + v7) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v4 += 8;
        v7 = v7 + v4 & v5;
        v10 = *((v6 + v7) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0x3f700000;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v8 = v6 + (v7 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v5) * -0x20;
    if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v4 = *((v8 + -0x10) as *mut i64);
      (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,0x3f700000,v4);
      if v11 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
        v10 = NEON_ucvtf(NEON_umin(NEON_umax(*((v4 + 0x1bc) as *mut u64),0x600000006,4),0x6400000064,4),4);
        v9 = ((v10 as u64) >> 0x20) as f32;
        return CONCAT44(v9 / v9,v9 / v10 as f32);
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ceb8; symbol: __RNvCse8sEpx4w0MC_14delta_settings20save_settings_update
// Demangled: delta_settings::save_settings_update
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings20save_settings_update(mut a0: u64, mut a1: u64, mut a2: *mut ()) -> u64
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0xb0 | x8
  let mut v4: u64; // stack - 0x88 | x0 | x21
  let mut v5: u64; // stack - 0x78
  let mut v6: *mut u64; // stack - 0x68 | x8
  let mut v7: i64; // tmp_ldxn | x22 | x8
  let mut v8: u64; // x9
  let mut v9: i64; // x10
  let mut v10: u64; // x11
  let mut v11: i64; // x13
  let mut v12: u64; // d2
  let mut v13: i64; // stack - 0xa8 | x0 | x9
  let mut v14: u64; // stack - 0x80 | x1 | x20
  let mut v15: u64; // stack - 0x70 | x19
  let mut v16: *mut u8; // sp | stack - 0x60
  let mut v17: *mut u64; // stack - 0x58 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v7 = 0;
    v8 = *((a2 as i64 + 0x3f8) as *mut u64);
    v9 = *((a2 as i64 + 0x3f0) as *mut i64);
    v10 = v8 & 0xdc302396a8f106eb;
    v12 = *((v9 + v10) as *mut u64);
    v2 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n'))))))));
    loop {
      v2 &= 0x8080808080808080;
      while v2 != 0 {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v11 = v9 + (v10 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v8) * -0x20;
        if *((v11 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v11 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
          v7 = *((v11 + -0x10) as *mut i64);
          (**((*((v11 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v7);
          if v13 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b { // branch-flip
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          }
          else {
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v7 + 0x18);
            v5 = 0;
            v6 = &mut v4;
            v17 = &mut v5;
            v4 = a0;
            v14 = a1;
            v16 = &mut v3;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,_delta_settings::settings_document::SettingsStore_n__,0x30,&mut v6,0x109875318);
            if v5 & 1 != 0 {
              __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
              if v13 != -1 {
                v7 = *((v13 + 8) as *mut i64);
                *((v13 + 8) as *mut i64) = v7 + -1;
                LORelease();
                if v7 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
                }
              }
              return v15;
            }
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109875340); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2 = v2 - 1 & v2;
      }
      if NEON_umaxv(CONCAT17(-(((v12 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v12 as u64) >> 8) as u8 == 0xff),-(v12 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v7 += 8;
      v10 = v10 + v7 & v8;
      v12 = *((v9 + v10) as *mut u64);
      v2 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n'))))))));
    }
  }
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_settings_persistence_is_unavailable_,0x23); // tail-call
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5d0ac; symbol: __RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id
// Demangled: delta_settings::is_custom_provider_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings21is_custom_provider_id(mut a0: *mut i32, mut a1: u64) -> bool
{
  if a1 <= 6 {
    return 0;
  }
  return *a0 == 0x74737563 && *((a0 as i64 + 3) as *mut i32) == 0x3a6d6f74;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5d0e4; symbol: __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes
// Demangled: delta_settings::apply_settings_changes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut u64) // return-dupe x4
{
  let mut v1: i64; // q1 | ram 0x109875010 | x24 | x28 | x8
  let mut v2: i64; // x8
  let mut v3: [u8; 16]; // q0 | stack - 0x137 | stack - 0x138 | stack - 0x140 | stack - 0xb0 | x1:x0 | x8
  let mut v4: i64; // d0 | d1 | stack - 0x140 | stack - 0xb0 | x8
  let mut v5: i64; // d0 | stack - 0x140 | stack - 0xb0 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x158
  let mut v7: [u8; 16]; // q0 | stack - 0x158 | stack - 0xf0
  let mut v8: [u8; 16]; // q0 | stack - 0x158 | stack - 0xd0
  let mut v9: *mut (); // x0
  let mut v10: *mut i64; // x0 | x22
  let mut v11: u64; // x0
  let mut v12: *mut (); // x1
  let mut v13: u64; // x22 | x8
  let mut v14: i64; // x0 | x21 | x23 | x24
  let mut v15: i64; // d1 | ram 0x109875008 | x21 | x23 | x24
  let mut v16: i64; // x1 | x22 | x26
  let mut v17: u64; // x27
  let mut v18: u64; // x0 | x1 | x2 | x28 | x8 | x9
  let mut v19: u64; // stack - 0x148 | x8
  let mut v20: u8; // stack - 0x138 | w8
  let mut v21: [u8; 7]; // stack - 0x137
  let mut v22: i64; // d0 | d1 | stack - 0x130 | stack - 0xa0
  let mut v23: i64; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  let mut v24: i64; // d0 | stack - 0x120 | stack - 0x90 | x8
  let mut v25: i64; // q0 | stack - 0x118 | stack - 0x88
  let mut v26: i64; // d1 | stack - 0x110 | stack - 0x80 | x8
  let mut v27: [u8; 16]; // q0 | q1 | stack - 0x108 | x8
  let mut v28: u64; // stack - 0x148 | stack - 0xe0 | x8
  let mut v29: u64; // stack - 0x148 | stack - 0xc0 | x8
  let mut v30: u64; // q0 | stack - 0x138 | stack - 0xa8
  let mut v31: i64; // d1 | stack - 0xa0
  let mut v32: [u8; 16]; // d0 | q0 | q1 | ram 0x109879d10 | stack - 0x120 | stack - 0x128 | stack - 0x90 | stack - 0x98 | x8
  let mut v33: [u8; 16]; // q0 | q1 | ram 0x109879d20 | stack - 0x88 | x8
  
  if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,a2) & 1 != 0 {
    return;
  }
  v13 = *a2;
  if (*a1 < 0 || ((v13 as i64) < 0)) {
    v18 = v13 ^ 0x8000000000000000;
    if 0 <= (v13 as i64) {
      v18 = 5;
    }
    if 3 <= (v18 as i64) { // branch-flip
      if v18 != 3 { // branch-flip
        if v18 != 4 { // branch-flip
          v32._0_16_ = dat_109879d10;
          v33._0_16_ = dat_109879d20;
          v5 = 0;
          v30 = 8;
          v31 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v5,a2);
          v4 = v5;
          v21 = ((v30 as u64) >> 8) as [u8; 7];
          v20 = v30 as u8;
          v22 = v31;
          v23 = v32._0_8_;
          v24 = v32._8_8_;
          v25 = v33._0_8_;
          v26 = v33._8_8_;
          v27._0_16_ = *(&mut a2[7] as *mut [u8; 16]);
        }
        else {
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v4 as u64 | 8,a2[2],a2[3]);
          v4 = -0x7ffffffffffffffc;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4 as u64 | 8,&mut a2[1]);
        v4 = -0x7ffffffffffffffd;
      }
    }
    else if v18 != 0 { // branch-flip
      if v18 != 1 { // branch-flip
        v3._0_16_ = *(&mut a2[1] as *mut [u8; 16]);
        v22 = SUB168(v3._0_16_,8);
        v21 = SUB167(v3._0_16_,1);
        v20 = SUB161(v3._0_16_,0);
        v4 = -0x7ffffffffffffffe;
      }
      else {
        v20 = *(&mut a2[1] as *mut u8);
        v4 = -0x7fffffffffffffff;
      }
    }
    else {
      v4 = -0x8000000000000000;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    a0[4] = v24;
    a0[5] = v25;
    a0[6] = v26;
    a0[7] = v27._0_8_;
    a0[8] = v27._8_8_;
    *a0 = v4;
    a0[1] = CONCAT71(v21,v20);
    a0[2] = v22;
    a0[3] = v23;
    return;
  }
  if 0 <= *a0 { // branch-flip
    v14 = a1[1];
    v13 = a1[2];
    if v13 == 0 {
      /* kuna: unstructured goto to label_104a5d2b8 */ panic!("kuna: unstructured goto to label_104a5d2b8");
    }
// label_104a5d144:
    v16 = v13 * 0x68;
    v18 = a2[2];
    if v18 == 0 {
      loop {
        __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v4,a0,v14);
        if v4 != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v4);
        }
        v14 += 0x68;
        v16 -= 0x68;
        if !(v16 != 0) {
          break;
        }
      }
      return;
    }
    v17 = a2[1];
    if v18 == 1 {
      v15 = v14;
      loop {
        v18 = *((v15 + 0x10) as *mut u64);
        if ((v18 != *((v17 + 0x10) as *mut u64) || (v12 = *((v17 + 8) as *mut *mut ()), v9 = *((v15 + 8) as *mut *mut ()), memcmp(v9,v12,v18) != 0)) && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v4,a0,v15), v4 != -1)) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v4);
        }
        v15 += 0x68;
        v16 -= 0x68;
        if !(v16 != 0) {
          break;
        }
      }
      v16 = v17 + 0x68;
      /* kuna: unstructured goto to label_104a5d2d0 */ panic!("kuna: unstructured goto to label_104a5d2d0");
    }
    v15 = v14;
    loop {
      v11 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a2[7],v15);
      if (__RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a2,v11,v15) != 1 && (__RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v4,a0,v15), v4 != -1)) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v4);
      }
      v15 += 0x68;
      v16 -= 0x68;
      if !(v16 != 0) {
        break;
      }
    }
  }
  else {
    v10 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v10[2] as *mut u8) != 0x1 { // branch-flip
      v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v16 = SUB168(v3._0_16_,8);
      v14 = SUB168(v3._0_16_,0);
      v10[1] = v16;
      *(&mut v10[2] as *mut u8) = 1;
    }
    else {
      v14 = *v10;
      v16 = v10[1];
    }
    *v10 = v14 + 1;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0);
    *a0 = 0;
    a0[1] = 8;
    a0[2] = 0;
    v1 = dat_109875010;
    v15 = dat_109875008;
    *(&mut a0[3] as *mut [u8; 16]) = dat_109874ff8;
    a0[5] = v15;
    a0[6] = v1;
    a0[7] = v14;
    a0[8] = v16;
    v14 = a1[1];
    v13 = a1[2];
    if v13 != 0 {
      /* kuna: unstructured goto to label_104a5d144 */ panic!("kuna: unstructured goto to label_104a5d144");
    }
// label_104a5d2b8:
    v17 = a2[1];
    v18 = a2[2];
  }
  if v18 == 0 {
    return;
  }
  v16 = v17 + v18 * 0x68;
// label_104a5d2d0:
  v15 = v17 + 0x18;
  loop {
    if v13 != 0 { // branch-flip
      if v13 != 1 { // branch-flip
        v3._0_16_ = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a1,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a1[7],v15 + -0x18),v15 + -0x18);
        v18 = SUB168(v3._0_16_,8);
        if SUB168(v3._0_16_,0) & 1 == 0 {
          /* kuna: unstructured goto to label_104a5d3b4 */ panic!("kuna: unstructured goto to label_104a5d3b4");
        }
        if v13 <= v18 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v18,v13,0x109879708); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v18 = *((v15 + -8) as *mut u64);
        if (v18 != *((v14 + 0x10) as *mut u64) || (v12 = *((v14 + 8) as *mut *mut ()), v9 = *((v15 + -0x10) as *mut *mut ()), memcmp(v9,v12,v18) != 0)) {
          /* kuna: unstructured goto to label_104a5d3b4 */ panic!("kuna: unstructured goto to label_104a5d3b4");
        }
        v18 = 0;
      }
      v2 = v14 + v18 * 0x68 + 0x18;
      v1 = 0x1086b3c20;
      if v2 != 0 {
        v1 = v2;
      }
      v18 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v1,v15);
    }
    else {
// label_104a5d3b4:
      v1 = 0x1086b3c20;
      v18 = __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(0x1086b3c20,v15);
    }
    if v18 & 1 == 0 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v6,v15 + -0x18);
      v7._0_16_ = v6._0_16_;
      v28 = v19;
      v11 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a0[7],v7);
      v8._0_16_ = v6._0_16_;
      v29 = v19;
      __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3newCse8sEpx4w0MC_14delta_settings(&mut v4,a0,v11,v8);
      if v4 != -1 { // branch-flip
        v3[8] = v20;
        v3._0_8_ = v4;
        v3._9_7_ = v21;
        v30 = SUB168(v3._0_16_,8);
        v5 = v4;
        v32._8_8_ = v24;
      }
      else {
        v30 = CONCAT71(v21,v20);
        v5 = -1;
      }
      v32._0_8_ = v23;
      v4 = -0x8000000000000000;
      __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(__RNvMsd_NtCsiplOEWqr4uH_10serde_json3mapNtB5_5Entry9or_insert(&mut v5,&mut v4),v1,v15);
    }
    v1 = v15 + 0x50;
    v15 += 0x68;
    if v1 == v16 {
      return;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5d5a0; symbol: __RNvCse8sEpx4w0MC_14delta_settings22collapse_tool_activity
// Demangled: delta_settings::collapse_tool_activity
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22collapse_tool_activity(mut a0: *mut ()) -> u8
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: u8; // w8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: i64; // stack - 0x38 | x9
  
  v4 = 0;
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return v4 & 1; // return-dupe
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
      if v11 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v4 = *((v5 + 0x1cf) as *mut u8);
      return v4 & 1;
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5d6d4; symbol: __RNvCse8sEpx4w0MC_14delta_settings22constrain_wide_content
// Demangled: delta_settings::constrain_wide_content
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22constrain_wide_content(mut a0: *mut ()) -> u8
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: u8; // w8
  let mut v5: i64; // x19 | x8
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: i64; // stack - 0x38 | x9
  
  v4 = 0;
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return v4 & 1; // return-dupe
  }
  v5 = 0;
  v6 = *((a0 as i64 + 0x3f8) as *mut u64);
  v7 = *((a0 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xc71ac4e68ddd59f2;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v8 = v8 + v5 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'c'),-(v10 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v9 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v5 = *((v9 + -0x10) as *mut i64);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
      if v11 != -0x38e53b197222a60e || v3 != -0x2d620ed814110a65 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v4 = *((v5 + 0x1b9) as *mut u8);
      return v4 & 1;
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5d808; symbol: __RNvCse8sEpx4w0MC_14delta_settings22file_editor_base_style
// Demangled: delta_settings::file_editor_base_style
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22file_editor_base_style(mut a0: *mut [u8; 16], mut a1: u8, mut a2: *mut ()) // return-dupe
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q1 | stack - 0x158 | stack - 0x160
  let mut v4: i64; // stack - 0x160 | x8
  let mut v5: [*mut i64; 2]; // stack - 0x100 | x8
  let mut v6: [*mut i64; 3]; // stack - 0xf0 | x8
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x90
  let mut v8: *mut [u8; 16]; // x0 | x22
  let mut v9: i64; // tmp_ldxn | x22 | x23 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // x10
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: u64; // x24
  let mut v15: u64; // d0 | q0
  let mut v16: [u8; 16]; // d0 | q0
  let mut v17: [u8; 16]; // d2 | q0 | q2
  let mut v18: [u8; 16]; // d2 | q0 | q2
  let mut v19: [u8; 16]; // d2 | q0 | q2 | x1:x0
  let mut v20: [u8; 16]; // d2 | q2
  let mut v21: f32; // s0 | s1 | stack - 0x170
  let mut v22: i64; // stack - 0x158 | x9
  let mut v23: [u8; 16]; // q0 | stack - 0x150
  let mut v24: [u8; 16]; // q2 | stack - 0x140
  let mut v25: u64; // d0 | stack - 0x120
  let mut v26: u64; // q0 | stack - 0x118
  let mut v27: u64; // stack - 0x110 | x8
  let mut v28: u8; // stack - 0x108 | w8
  let mut v29: u64; // stack - 0xd8 | x8
  let mut v30: u64; // d0 | stack - 0xd0
  let mut v31: u64; // q0 | stack - 0xc8
  let mut v32: u32; // stack - 0xc0 | w8
  let mut v33: u64; // d0 | stack - 0xbc
  let mut v34: u32; // stack - 0xb4
  let mut v35: u32; // stack - 0xb0
  let mut v36: u32; // stack - 0xac
  let mut v37: u64; // q0 | stack - 0xa8
  let mut v38: u32; // s0 | stack - 0xa0
  let mut v39: u8; // stack - 0x9b | w8
  let mut v40: u8; // stack - 0x9a | w8
  let mut v41: u64; // stack - 0x80 | x8
  
  v14 = 0xc71ac4e68ddd59f2;
  v19._0_16_ = __RNvNtCsl6pDUPZQ0oq_5theme23theme_settings_provider14theme_settings(a2);
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a2 as i64 + 0x3f8) as *mut u64);
    v11 = *((a2 as i64 + 0x3f0) as *mut i64);
    v17._0_16_ = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    v18._0_8_ = *((v11 + v12) as *mut u64);
    v18._8_8_ = 0;
    v1 = CONCAT17(-((v18._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v18._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v18._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v18._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v18._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v18._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v18._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v18._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(SUB161(v18._0_16_,7) == 0xff),CONCAT16(-(SUB161(v18._0_16_,6) == 0xff),CONCAT15(-(SUB161(v18._0_16_,5) == 0xff),CONCAT14(-(SUB161(v18._0_16_,4) == 0xff),CONCAT13(-(SUB161(v18._0_16_,3) == 0xff),CONCAT12(-(SUB161(v18._0_16_,2) == 0xff),CONCAT11(-(SUB161(v18._0_16_,1) == 0xff),-(SUB161(v18._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v9 += 8;
          v12 = v12 + v9 & v10;
          v18._0_8_ = *((v11 + v12) as *mut u64);
          v18._8_8_ = 0;
          v1 = CONCAT17(-((v18._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v18._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v18._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v18._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v18._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v18._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v18._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v18._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
          continue;
        }
        v9 = 0;
        /* kuna: unstructured goto to label_104a5d980 */ panic!("kuna: unstructured goto to label_104a5d980");
      }
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v9 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v9);
        if v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65 {
          /* kuna: unstructured goto to label_104a5de08 */ panic!("kuna: unstructured goto to label_104a5de08");
        }
        /* kuna: unstructured goto to label_104a5d980 */ panic!("kuna: unstructured goto to label_104a5d980");
      }
      v1 = v1 - 1 & v1;
    }
  }
  v9 = 0;
// label_104a5d980:
  if a1 & 1 == 0 {
    if v9 != 0 { // branch-flip
      v15 = NEON_ucvtf(NEON_umin(NEON_umax(CONCAT44(*((v9 + 0x1bc) as *mut u32),*((v9 + 0x1c4) as *mut u32)),0x600000006,4),0x6400000064,4),4);
      v21 = v15 as f32 / ((v15 as u64) >> 0x20) as f32;
    }
    else {
      v21 = 0.9375;
    }
    v8 = (**((SUB168(v19._0_16_,8) + 0x20) as *mut *mut *const ()))(SUB168(v19._0_16_,0),a2) as *mut [u8; 16];
    if (*v8)[0] == 0x19 {
      /* kuna: unstructured goto to label_104a5de20 */ panic!("kuna: unstructured goto to label_104a5de20");
    }
    v7._0_16_ = *v8;
    v41 = *(v8[1] as *mut u64);
    if *((a2 as i64 + 0x408) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
    }
    /* kuna: unstructured goto to label_104a5dbb8 */ panic!("kuna: unstructured goto to label_104a5dbb8");
  }
  if v9 != 0 { // branch-flip
    v15 = NEON_ucvtf(NEON_umin(NEON_umax(*((v9 + 0x1bc) as *mut u64),0x600000006,4),0x6400000064,4),4);
    v21 = ((v15 as u64) >> 0x20) as f32 / v15 as f32;
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  else {
    v21 = 0.9375;
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  if v9 != 0 {
    v9 = 0;
    v10 = *((a2 as i64 + 0x3f8) as *mut u64);
    v11 = *((a2 as i64 + 0x3f0) as *mut i64);
    v18._0_16_ = ZEXT816(0x7e7e7e7e7e7e7e7e);
    v12 = v10 & 0xfd395474feef476b;
    v17._0_8_ = *((v11 + v12) as *mut u64);
    v17._8_8_ = 0;
    v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5da0c:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x2c6ab8b0110b895 && *((v13 + -0x20) as *mut i64) == -0x4a972f88a701e5d8 {
        v8 = *((v13 + -0x10) as *mut *mut [u8; 16]);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v8);
        if v22 != -0x2c6ab8b0110b895 || v4 != -0x4a972f88a701e5d8 {
          /* kuna: unstructured goto to label_104a5de08 */ panic!("kuna: unstructured goto to label_104a5de08");
        }
        /* kuna: unstructured goto to label_104a5daac */ panic!("kuna: unstructured goto to label_104a5daac");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5da0c */ panic!("kuna: unstructured goto to label_104a5da0c");
    }
    if NEON_umaxv(CONCAT17(-(SUB161(v17._0_16_,7) == 0xff),CONCAT16(-(SUB161(v17._0_16_,6) == 0xff),CONCAT15(-(SUB161(v17._0_16_,5) == 0xff),CONCAT14(-(SUB161(v17._0_16_,4) == 0xff),CONCAT13(-(SUB161(v17._0_16_,3) == 0xff),CONCAT12(-(SUB161(v17._0_16_,2) == 0xff),CONCAT11(-(SUB161(v17._0_16_,1) == 0xff),-(SUB161(v17._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v17._0_8_ = *((v11 + v12) as *mut u64);
      v17._8_8_ = 0;
      v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5da0c */ panic!("kuna: unstructured goto to label_104a5da0c");
    }
  }
  v8 = (**((SUB168(v19._0_16_,8) + 0x18) as *mut *mut *const ()))(SUB168(v19._0_16_,0),a2) as *mut [u8; 16];
// label_104a5daac:
  if (*v8)[0] != 0x19 { // branch-flip
    v7._0_16_ = *v8;
    v41 = *(v8[1] as *mut u64);
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  else {
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
    v9 = *((a2 as i64 + 0x408) as *mut i64);
  }
  if v9 == 0 {
    /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
  }
  v9 = 0;
  v10 = *((a2 as i64 + 0x3f8) as *mut u64);
  v11 = *((a2 as i64 + 0x3f0) as *mut i64);
  v18._0_16_ = ZEXT816(0x6363636363636363);
  v12 = v10 & 0xc71ac4e68ddd59f2;
  v19._0_8_ = *((v11 + v12) as *mut u64);
  v19._8_8_ = 0;
  v1 = CONCAT17(-((v19._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v19._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v19._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v19._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v19._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v19._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v19._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v19._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
  loop {
    while v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v19._0_16_,7) == 0xff),CONCAT16(-(SUB161(v19._0_16_,6) == 0xff),CONCAT15(-(SUB161(v19._0_16_,5) == 0xff),CONCAT14(-(SUB161(v19._0_16_,4) == 0xff),CONCAT13(-(SUB161(v19._0_16_,3) == 0xff),CONCAT12(-(SUB161(v19._0_16_,2) == 0xff),CONCAT11(-(SUB161(v19._0_16_,1) == 0xff),-(SUB161(v19._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
      }
      v9 += 8;
      v14 = v12 + v9;
      v12 = v14 & v10;
      v19._0_8_ = *((v11 + v12) as *mut u64);
      v19._8_8_ = 0;
      v1 = CONCAT17(-((v19._0_8_ >> 0x38) as u8 == SUB161(v18._0_16_,7)),CONCAT16(-((v19._0_8_ >> 0x30) as u8 == SUB161(v18._0_16_,6)),CONCAT15(-((v19._0_8_ >> 0x28) as u8 == SUB161(v18._0_16_,5)),CONCAT14(-((v19._0_8_ >> 0x20) as u8 == SUB161(v18._0_16_,4)),CONCAT13(-((v19._0_8_ >> 0x18) as u8 == SUB161(v18._0_16_,3)),CONCAT12(-((v19._0_8_ >> 0x10) as u8 == SUB161(v18._0_16_,2)),CONCAT11(-((v19._0_8_ >> 8) as u8 == SUB161(v18._0_16_,1)),-(v19._0_8_ as u8 == SUB161(v18._0_16_,0))))))))) & 0x8080808080808080;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
    if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      break;
    }
    v1 = v1 - 1 & v1;
  }
// label_104a5dc68:
  v9 = *((v13 + -0x10) as *mut i64);
  (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v9);
  if v22 != -0x38e53b197222a60e || v4 != -0x2d620ed814110a65 { // branch-flip
// label_104a5de08:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
    loop {
      v8 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28) as *mut [u8; 16];
// label_104a5de20:
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v7,v8);
      if *((a2 as i64 + 0x408) as *mut i64) != 0 {
// label_104a5dbb8:
        v9 = 0;
        v10 = *((a2 as i64 + 0x3f8) as *mut u64);
        v11 = *((a2 as i64 + 0x3f0) as *mut i64);
        v19._0_16_ = ZEXT816(0x6363636363636363);
        v12 = v14 & v10;
        v20._0_8_ = *((v11 + v12) as *mut u64);
        v20._8_8_ = 0;
        v1 = CONCAT17(-((v20._0_8_ >> 0x38) as u8 == SUB161(v19._0_16_,7)),CONCAT16(-((v20._0_8_ >> 0x30) as u8 == SUB161(v19._0_16_,6)),CONCAT15(-((v20._0_8_ >> 0x28) as u8 == SUB161(v19._0_16_,5)),CONCAT14(-((v20._0_8_ >> 0x20) as u8 == SUB161(v19._0_16_,4)),CONCAT13(-((v20._0_8_ >> 0x18) as u8 == SUB161(v19._0_16_,3)),CONCAT12(-((v20._0_8_ >> 0x10) as u8 == SUB161(v19._0_16_,2)),CONCAT11(-((v20._0_8_ >> 8) as u8 == SUB161(v19._0_16_,1)),-(v20._0_8_ as u8 == SUB161(v19._0_16_,0))))))))) & 0x8080808080808080;
// label_104a5dc00:
        if v1 != 0 {
          v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
          v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
          v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
          if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
            /* kuna: unstructured goto to label_104a5dc68 */ panic!("kuna: unstructured goto to label_104a5dc68");
          }
          v1 = v1 - 1 & v1;
          /* kuna: unstructured goto to label_104a5dc00 */ panic!("kuna: unstructured goto to label_104a5dc00");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v20._0_16_,7) == 0xff),CONCAT16(-(SUB161(v20._0_16_,6) == 0xff),CONCAT15(-(SUB161(v20._0_16_,5) == 0xff),CONCAT14(-(SUB161(v20._0_16_,4) == 0xff),CONCAT13(-(SUB161(v20._0_16_,3) == 0xff),CONCAT12(-(SUB161(v20._0_16_,2) == 0xff),CONCAT11(-(SUB161(v20._0_16_,1) == 0xff),-(SUB161(v20._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v9 += 8;
          v14 = v12 + v9;
          v12 = v14 & v10;
          v20._0_8_ = *((v11 + v12) as *mut u64);
          v20._8_8_ = 0;
          v1 = CONCAT17(-((v20._0_8_ >> 0x38) as u8 == SUB161(v19._0_16_,7)),CONCAT16(-((v20._0_8_ >> 0x30) as u8 == SUB161(v19._0_16_,6)),CONCAT15(-((v20._0_8_ >> 0x28) as u8 == SUB161(v19._0_16_,5)),CONCAT14(-((v20._0_8_ >> 0x20) as u8 == SUB161(v19._0_16_,4)),CONCAT13(-((v20._0_8_ >> 0x18) as u8 == SUB161(v19._0_16_,3)),CONCAT12(-((v20._0_8_ >> 0x10) as u8 == SUB161(v19._0_16_,2)),CONCAT11(-((v20._0_8_ >> 8) as u8 == SUB161(v19._0_16_,1)),-(v20._0_8_ as u8 == SUB161(v19._0_16_,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_104a5dc00 */ panic!("kuna: unstructured goto to label_104a5dc00");
        }
      }
// label_104a5dc94:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if !(v8 == core::ptr::null_mut__) {
        break;
      }
    }
    v16._8_8_ = 1;
    v16._0_8_ = 1;
    *v8 = v16._0_16_;
    *(v8[1] as *mut u64) = 0;
    *(&mut v8[1][8] as *mut u64) = 8;
    *(v8[2] as *mut u64) = 0;
  }
  else {
    if *((v9 + 0x1ca) as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_104a5dc94 */ panic!("kuna: unstructured goto to label_104a5dc94");
    }
    v8 = __RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures() as *mut [u8; 16];
  }
  v9 = *(__RNvMsa_Csl6pDUPZQ0oq_5themeNtB5_11GlobalTheme5theme(a2) as *mut i64);
  v15 = *((v9 + 0x4b4) as *mut u64);
  *(&mut a0[7][8] as *mut u64) = *((v9 + 0x4ac) as *mut u64);
  *(a0[8] as *mut u64) = v15;
  __RNvXs2_NtCsknDSj2gI8Pz_4gpui5styleNtB5_9TextStyleNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v4);
  *(&mut a0[5][8] as *mut u64) = v7._0_8_;
  *(a0[6] as *mut u64) = v7._8_8_;
  *(&mut a0[6][8] as *mut u64) = v41;
  *(a0[7] as *mut *mut [u8; 16]) = v8;
  *(&mut a0[8][8] as *mut u64) = v29;
  *(a0[3] as *mut u32) = 1;
  *(&mut a0[3][4] as *mut f32) = v21;
  *(&mut a0[3][8] as *mut u32) = 1;
  *(&mut a0[3][0xc] as *mut f32) = v21 * 1.4;
  *(a0[0xc] as *mut u32) = v38;
  a0[0xc][5] = v39;
  *(a0[9] as *mut u64) = v30;
  *(&mut a0[9][8] as *mut u64) = v31;
  *(a0[10] as *mut u32) = v32;
  *(&mut a0[10][4] as *mut u64) = v33;
  *(&mut a0[10][0xc] as *mut u64) = CONCAT44(v35,v34);
  *(a0[0xb] as *mut u64) = CONCAT44(v36,v35);
  *(&mut a0[0xb][8] as *mut u64) = v37;
  *(a0[4] as *mut u64) = v25;
  *(&mut a0[4][8] as *mut u64) = v26;
  *(a0[5] as *mut u64) = v27;
  a0[0xc][4] = a1 ^ 1;
  a0[0xc][6] = v40;
  v3._8_8_ = v22;
  v3._0_8_ = v4;
  a0[1] = v23._0_16_;
  a0[2] = v24._0_16_;
  *a0 = v3._0_16_;
  if 0x19 <= v28 {
    v9 = *v5[0];
    *v5[0] = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v5);
    }
  }
  v9 = *v6[0];
  *v6[0] = v9 + -1;
  LORelease();
  if v9 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtB7_3vec3VecTNtNtB7_6string6StringmEEE9drop_slowCsknDSj2gI8Pz_4gpui(v6);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5de4c; symbol: __RNvCse8sEpx4w0MC_14delta_settings22prose_line_height_rems
// Demangled: delta_settings::prose_line_height_rems
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22prose_line_height_rems(mut a0: *mut ()) -> f32 // early-return x2
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: u64; // d0 | d3
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 1.3125;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *((v6 + v7) as *mut u64);
  v1 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 == 0 {
        v4 += 8;
        v7 = v7 + v4 & v5;
        v9 = *((v6 + v7) as *mut u64);
        v1 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c')))))))) & 0x8080808080808080;
        continue;
      }
      return 1.3125;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v8 = v6 + (v7 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v5) * -0x20;
    if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v4 = *((v8 + -0x10) as *mut i64);
      (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,0x3fa80000,v4);
      if v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
        v9 = NEON_ucvtf(NEON_umin(NEON_umax(*((v4 + 0x1bc) as *mut u64),0x600000006,4),0x6400000064,4),4);
        return (((v9 as u64) >> 0x20) as f32 / v9 as f32) * 1.4;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5df94; symbol: __RNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profile
// Demangled: delta_settings::recorded_agent_profile
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profile(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: *mut ()) // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: u32; // stack - 0x170 | w28
  let mut v3: u8; // stack - 0x16c | w27
  let mut v4: u8; // stack - 0x16b | w20
  let mut v5: u64; // tmp
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x108 | stack - 0x110 | stack - 0x238 | stack - 0x240 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x280 | x9
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x98
  let mut v9: [u8; 6]; // tmp
  let mut v10: *mut u64; // stack - 0x160 | stack - 0x2c0 | x8
  let mut v11: [u8; 16]; // q1 | stack - 0x290 | w8 | x8 | x9
  let mut v12: *mut u64; // d1 | q0 | stack - 0x160 | stack - 0x1d8 | x25 | x8
  let mut v13: *mut i64; // stack - 0x2a0 | x8
  let mut v14: i64; // d0 | stack - 0x110 | stack - 0x240 | x8
  let mut v15: u64; // d0 | q1 | stack - 0x228 | stack - 0xf8
  let mut v16: *mut *const (); // d0 | d1 | q1 | stack - 0x158 | stack - 0x1d0 | x9
  let mut v17: u8; // stack - 0x288 | stack - 0x88 | w8
  let mut v18: u64; // d0 | stack - 0x1e0 | stack - 0xb8 | x26
  let mut v19: u64; // q0 | stack - 0x198
  let mut v20: u64; // stack - 0x2b0 | x0
  let mut v21: i64; // tmp_ldxn | x0 | x1 | x21 | x8
  let mut v22: u64; // x9
  let mut v23: i64; // tmp_ldxn | x10 | x8
  let mut v24: u64; // x11
  let mut v25: i64; // x13
  let mut v26: *mut i64; // d0 | stack - 0x180 | x22
  let mut v27: *mut u64; // d1 | stack - 0x160 | stack - 0x1b0 | x25
  let mut v28: u64; // stack - 0xb8 | x26
  let mut v29: u64; // d2 | q0 | stack - 0x178 | stack - 0x2b8 | x0 | x20 | x8
  let mut v30: *mut u64; // q0 | stack - 0x160 | stack - 0x1f8 | stack - 0x2c8 | x8
  let mut v31: *mut u64; // d1 | stack - 0x160 | stack - 0x210 | stack - 0x2c0 | x10 | x8
  let mut v32: u64; // stack - 0x2a8 | x1
  let mut v33: u64; // stack - 0x288 | stack - 0x298 | x9
  let mut v34: i64; // d0 | stack - 0x140 | stack - 0x270 | x9
  let mut v35: i64; // d0 | stack - 0x110 | stack - 0x240 | x8
  let mut v36: *mut u64; // d1 | stack - 0x160 | stack - 0x210 | stack - 0x2c0 | x10 | x8
  let mut v37: u64; // d1 | q1 | stack - 0x208 | stack - 0xe0
  let mut v38: u64; // d0 | q1 | stack - 0x200 | stack - 0xd8
  let mut v39: *mut u64; // q0 | stack - 0x160 | stack - 0x1f8 | stack - 0x2c8 | x8
  let mut v40: u64; // d0 | d1 | stack - 0x1f0 | stack - 0xd0
  let mut v41: u64; // q0 | q1 | stack - 0x1e8 | stack - 0xc8
  let mut v42: u64; // d0 | stack - 0x1e0 | stack - 0xb8 | x26
  let mut v43: *mut u64; // d1 | q0 | stack - 0x160 | stack - 0x1d8 | x8
  let mut v44: *mut *const (); // d1 | q1 | stack - 0x158 | stack - 0x1d0
  let mut v45: u64; // d0 | q0 | q1 | stack - 0x148 | stack - 0x1c0
  let mut v46: i64; // q0 | stack - 0x140 | stack - 0x1b8 | stack - 0x78 | x8
  let mut v47: *mut u64; // d1 | stack - 0x160 | stack - 0x1b0 | x25
  let mut v48: u64; // d1 | stack - 0x190
  let mut v49: u64; // q1 | stack - 0x188
  let mut v50: *mut i64; // d0 | stack - 0x180 | x22
  let mut v51: u64; // q0 | stack - 0x178 | stack - 0x2b8 | x20 | x8
  let mut v52: u32; // stack - 0x170 | w28
  let mut v53: u8; // stack - 0x16c | w27
  let mut v54: u8; // stack - 0x16b | w20
  let mut v55: u16; // stack - 0x16a
  let mut v56: *mut u8; // d0 | d1 | q0 | q1 | stack - 0x150 | stack - 0x1c8 | x8
  let mut v57: *mut *const (); // d0 | q0 | q1 | stack - 0x148 | stack - 0x1c0
  let mut v58: i64; // d0 | q0 | stack - 0x140 | stack - 0x1b8 | stack - 0x270 | stack - 0x78 | x8
  let mut v59: u64; // q0 | stack - 0x108 | stack - 0x238
  let mut v60: u64; // d1 | stack - 0x100 | stack - 0x230 | x8
  let mut v61: u64; // d0 | q0 | stack - 0x220 | stack - 0xf0
  let mut v62: u64; // q0 | stack - 0x218 | stack - 0xe8 | x9
  let mut v63: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x200 | stack - 0x208 | stack - 0xe0
  let mut v64: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x1e8 | stack - 0x1f0 | stack - 0xd0
  let mut v65: [u8; 16]; // q0 | stack - 0x160 | stack - 0xb0
  let mut v66: *mut *const (); // d0 | q1 | stack - 0x158 | stack - 0x1a8 | stack - 0xa0
  let mut v67: u64; // d0 | stack - 0x1a0 | stack - 0x98
  let mut v68: [u8; 7]; // stack - 0x87
  let mut v69: u64; // q1 | stack - 0x148 | stack - 0x80
  let mut v70: i64; // stack - 0x140 | stack - 0x78 | x8
  
  v20 = a1;
  v32 = a2;
  __RNvXs0_CshTRkAf01xzq_14agent_profilesNtB5_14AgentProfileIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(v11);
  if v11._0_8_ as *mut i64 == core::ptr::null_mut__ {
    v17 = v11[8];
    v12 = &mut v20;
    v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
    v56 = &mut v17;
    v57 = __RNvXsm_CshTRkAf01xzq_14agent_profilesNtB5_16InvalidProfileIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v29 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edcc4,&mut v12);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v29;
    return;
  }
  v13 = v11._0_8_ as *mut i64;
  v33 = v11._8_8_;
  if *((a3 as i64 + 0x408) as *mut i64) != 0 {
    v21 = 0;
    v22 = *((a3 as i64 + 0x3f8) as *mut u64);
    v23 = *((a3 as i64 + 0x3f0) as *mut i64);
    v6._0_16_ = ZEXT816(0x6363636363636363);
    v24 = v22 & 0xc71ac4e68ddd59f2;
    v29 = *((v23 + v24) as *mut u64);
    v1 = CONCAT17(-(((v29 as u64) >> 0x38) as u8 == SUB161(v6._0_16_,7)),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == SUB161(v6._0_16_,6)),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == SUB161(v6._0_16_,5)),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == SUB161(v6._0_16_,4)),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == SUB161(v6._0_16_,3)),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == SUB161(v6._0_16_,2)),CONCAT11(-(((v29 as u64) >> 8) as u8 == SUB161(v6._0_16_,1)),-(v29 as u8 == SUB161(v6._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v1 != 0 {
        v5 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v5 = (v5 & 0xffff0000ffff0000) >> 0x10 | (v5 & 0xffff0000ffff) << 0x10;
        v25 = v23 + (v24 + ((LZCOUNT(v5 >> 0x20 | v5 << 0x20) as u64) >> 3) & v22) * -0x20;
        if !(*((v25 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v25 + -0x20) as *mut i64) == -0x2d620ed814110a65) {
          v1 = v1 - 1 & v1;
          continue;
        }
        v21 = *((v25 + -0x10) as *mut i64);
        (**((*((v25 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v12,v21);
        if !(v16 != 0xc71ac4e68ddd59f2 as *mut *const () || v12 != 0xd29df127ebeef59b as *mut u64) {
          __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v12,v21 + 0x198);
          /* kuna: unstructured goto to label_104a5e194 */ panic!("kuna: unstructured goto to label_104a5e194");
        }
        /* kuna: unstructured goto to label_104a5e45c */ panic!("kuna: unstructured goto to label_104a5e45c");
      }
      if NEON_umaxv(CONCAT17(-(((v29 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v29 as u64) >> 8) as u8 == 0xff),-(v29 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v21 += 8;
      v24 = v24 + v21 & v22;
      v29 = *((v23 + v24) as *mut u64);
      v1 = CONCAT17(-(((v29 as u64) >> 0x38) as u8 == SUB161(v6._0_16_,7)),CONCAT16(-(((v29 as u64) >> 0x30) as u8 == SUB161(v6._0_16_,6)),CONCAT15(-(((v29 as u64) >> 0x28) as u8 == SUB161(v6._0_16_,5)),CONCAT14(-(((v29 as u64) >> 0x20) as u8 == SUB161(v6._0_16_,4)),CONCAT13(-(((v29 as u64) >> 0x18) as u8 == SUB161(v6._0_16_,3)),CONCAT12(-(((v29 as u64) >> 0x10) as u8 == SUB161(v6._0_16_,2)),CONCAT11(-(((v29 as u64) >> 8) as u8 == SUB161(v6._0_16_,1)),-(v29 as u8 == SUB161(v6._0_16_,0))))))))) & 0x8080808080808080;
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v12);
// label_104a5e194:
  if v12 != 0xffffffffffffffff as *mut u64 { // branch-flip
    v11._8_8_ = v16 as u64;
    v11._0_8_ = v12 as u64;
    v7._8_8_ = v57 as u64;
    v7._0_8_ = v56 as u64;
    v34 = v58;
    v21 = __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get(v11,&mut v13);
    if v21 == 0 {
      /* kuna: unstructured goto to label_104a5e1bc */ panic!("kuna: unstructured goto to label_104a5e1bc");
    }
// label_104a5e0d0:
    v26 = *((v21 + 0xc0) as *mut *mut i64);
    v23 = *v26;
    *v26 = v23 + 1;
    if v23 < 0 {
      (*(SoftwareBreakpoint(1,0x104a5e46c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v29 = *((v21 + 200) as *mut u64);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,v21);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,v21 + 0x18);
    if *((v21 + 0x30) as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(v21 + 0x30) as *mut i64);
      v31 = v12;
      v63._8_8_ = v56 as u64;
      v63._0_8_ = v16 as u64;
      v30 = *((v21 + 0x48) as *mut *mut u64);
      v10 = v31;
      if v30 != 0xffffffffffffffff as *mut u64 {
// label_104a5e13c:
        v31 = v10;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v21 + 0x48);
        v30 = v12;
        v64._8_8_ = v56 as u64;
        v64._0_8_ = v16 as u64;
      }
    }
    else {
      v30 = *((v21 + 0x48) as *mut *mut u64);
      v31 = 0xffffffffffffffff as *mut u64;
      v10 = 0xffffffffffffffff as *mut u64;
      if v30 != 0xffffffffffffffff as *mut u64 {
        /* kuna: unstructured goto to label_104a5e13c */ panic!("kuna: unstructured goto to label_104a5e13c");
      }
    }
    v3 = *((v21 + 0xd4) as *mut u8);
    v2 = *(((v21 + 0xd0) as *mut [u8; 6]) as *mut u32);
    v4 = *((v21 + 0xd5) as *mut u8);
    v9 = *((v21 + 0xd0) as *mut [u8; 6]);
    if *((v21 + 0x60) as *mut i64) != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,(v21 + 0x60) as *mut i64);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,v21 + 0x78);
      if *((v21 + 0x90) as *mut i64) != -1 { // branch-flip
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(v21 + 0x90) as *mut i64);
        v66 = v16;
        v67 = v56 as u64;
        v27 = v12;
      }
      else {
        v27 = 0xffffffffffffffff as *mut u64;
      }
      v56 = CONCAT71(v68,v17) as u64;
      v57 = v69 as *mut *const ();
      v16 = SUB168(v65._0_16_,8);
      v12 = SUB168(v65._0_16_,0);
      v58 = v70;
      v28 = v18;
      if *((v21 + 0xb8) as *mut i64) == 0 {
        /* kuna: unstructured goto to label_104a5e27c */ panic!("kuna: unstructured goto to label_104a5e27c");
      }
// label_104a5e2ac:
      if *((v21 + 0xa8) as *mut i64) == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109876158);
// label_104a5e45c:
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
        (*(SoftwareBreakpoint(1,0x104a5e46c) as *mut *const ()))();
        return;
      }
      __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceNtNtBe_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v19,*((v21 + 0xa8) as *mut i64),*((v21 + 0xb0) as *mut u64));
      v18 = v28;
    }
    else {
      v18 = 0xffffffffffffffff;
      v28 = v18;
      if *((v21 + 0xb8) as *mut i64) != 0 {
        /* kuna: unstructured goto to label_104a5e2ac */ panic!("kuna: unstructured goto to label_104a5e2ac");
      }
// label_104a5e27c:
      v19 = 0;
      v49 = 0;
    }
    v35 = v14;
    v37 = v63._0_8_;
    v38 = v63._8_8_;
    v40 = v64._0_8_;
    v41 = v64._8_8_;
    v43 = v12;
    v44 = v16;
    v45 = v57;
    v39 = v30;
    v36 = v31;
    v46 = v58;
    v8._8_8_ = v67;
    v8._0_8_ = v66 as u64;
    v42 = v18;
    v47 = v27;
    v50 = v26;
    v51 = v29;
    v52 = v2;
    v53 = v3;
    v54 = v4;
    if v14 != -1 {
      *(a0[10] as *mut u64) = v67;
      *(&mut a0[10][8] as *mut u64) = v19;
      *(a0[0xb] as *mut u64) = v48;
      *(&mut a0[0xb][8] as *mut u64) = v49;
      *(a0[0xc] as *mut *mut i64) = v26;
      *(&mut a0[0xc][8] as *mut u64) = v29;
      *(a0[0xd] as *mut u64) = CONCAT26(v55,v9);
      *(a0[6] as *mut u64) = v18;
      *(&mut a0[6][8] as *mut *mut u64) = v12;
      *(a0[7] as *mut *mut *const ()) = v16;
      *(&mut a0[7][8] as *mut *mut u8) = v56;
      *(a0[8] as *mut *mut *const ()) = v57;
      *(&mut a0[8][8] as *mut i64) = v58;
      *(a0[9] as *mut *mut u64) = v27;
      *(&mut a0[9][8] as *mut *mut *const ()) = v66;
      *(a0[2] as *mut u64) = v61;
      *(&mut a0[2][8] as *mut u64) = v62;
      *(a0[3] as *mut *mut u64) = v31;
      *(&mut a0[3][8] as *mut u64) = v63._0_8_;
      *(a0[4] as *mut u64) = v63._8_8_;
      *(&mut a0[4][8] as *mut *mut u64) = v30;
      *(a0[5] as *mut u64) = v64._0_8_;
      *(&mut a0[5][8] as *mut u64) = v64._8_8_;
      v6._8_8_ = v59;
      v6._0_8_ = v14;
      *a0 = v6._0_16_;
      *(a0[1] as *mut u64) = v60;
      *(&mut a0[1][8] as *mut u64) = v15;
      /* kuna: unstructured goto to label_104a5e37c */ panic!("kuna: unstructured goto to label_104a5e37c");
    }
  }
  else {
    __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(v11);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v16);
    v21 = __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet3get(v11,&mut v13);
    if v21 != 0 {
      /* kuna: unstructured goto to label_104a5e0d0 */ panic!("kuna: unstructured goto to label_104a5e0d0");
    }
// label_104a5e1bc:
    v35 = -1;
  }
  __RNCNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profiles_0B3_(&mut v17,a3,&mut v13);
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v12);
  v29 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECse8sEpx4w0MC_14delta_settings(&mut v17,&mut v12);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v29;
// label_104a5e37c:
  if v34 != 0 {
    v23 = v34 * 8 + 8;
    v21 = v34 + v23 + 9;
    if v21 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_ - v23,v21,8);
    }
  }
  __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v11);
  if v11._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._8_8_,v11._0_8_ * 0xf0,8);
  }
  v21 = *v13;
  *v13 = v21 + -1;
  LORelease();
  if v21 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v13);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5e46c; symbol: __RNvCse8sEpx4w0MC_14delta_settings25agent_profiles_load_error
// Demangled: delta_settings::agent_profiles_load_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25agent_profiles_load_error(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: *mut i64; // stack - 0xf0 | x20 | x21
  let mut v3: u64; // tmp
  let mut v4: *mut i64; // stack - 0xf0 | x21 | x8
  let mut v5: i64; // stack - 0xa0 | x8
  let mut v6: i64; // stack - 0x60 | x22
  let mut v7: u8; // stack - 0x41
  let mut v8: i32; // w0
  let mut v9: i64; // d0 | stack - 0x100 | stack - 0x58 | x1 | x21 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // q0 | stack - 0x50 | stack - 0xf8 | x10 | x8
  let mut v12: u64; // x11
  let mut v13: i64; // stack - 0x60 | x13 | x22
  let mut v14: [u8; 16]; // q0
  let mut v15: u64; // d2
  let mut v16: i64; // d0 | stack - 0xa0 | stack - 0xe8 | x9
  let mut v17: u64; // q0 | stack - 0x98 | stack - 0xe0
  let mut v18: i64; // stack - 0xd8 | x9
  let mut v19: i64; // stack - 0xd0 | x9
  let mut v20: i64; // stack - 0x98 | x9
  let mut v21: i64; // d0 | stack - 0x100 | stack - 0x58
  let mut v22: i64; // q0 | stack - 0x50 | stack - 0xf8
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14 = ZEXT816(0x6363636363636363);
    v12 = v10 & 0xc71ac4e68ddd59f2;
    v15 = *((v11 + v12) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
// label_104a5e4dc:
    if v1 != 0 {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v9 = *((v13 + -0x10) as *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v9);
        if v20 != -0x38e53b197222a60e || v5 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet13from_settings(&mut v4,v9 + 0x198);
        v2 = v4;
        /* kuna: unstructured goto to label_104a5e554 */ panic!("kuna: unstructured goto to label_104a5e554");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5e4dc */ panic!("kuna: unstructured goto to label_104a5e4dc");
    }
    if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *((v11 + v12) as *mut u64);
      v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5e4dc */ panic!("kuna: unstructured goto to label_104a5e4dc");
    }
  }
  __RNvMs7_CshTRkAf01xzq_14agent_profilesNtB5_15AgentProfileSet8built_in(&mut v4);
  v2 = v4;
// label_104a5e554:
  if v2 != 0xffffffffffffffff as *mut i64 { // branch-flip
    v4 = v2;
    if v19 != 0 {
      v11 = v19 * 8 + 8;
      v9 = v19 + v11 + 9;
      if v9 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18 - v11,v9,8);
      }
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v4);
    if v2 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2 as i64 * 0xf0,8);
    }
  }
  else {
    v4 = &mut v6;
    v6 = 0;
    v21 = 1;
    v22 = 0;
    v17 = 0x60000020;
    v16 = 0x1098754d8;
    v8 = __RNvXs1q_CshTRkAf01xzq_14agent_profilesNtB6_20ProfileSettingsErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v5,&mut v4);
    v11 = v22;
    v9 = v21;
    if v8 != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
    }
    v13 = v6;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorECse8sEpx4w0MC_14delta_settings(&mut v5);
    if v13 != -1 {
      *a0 = v13;
      a0[1] = v9;
      a0[2] = v11;
      return;
    }
  }
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v14 = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v12 = v10 & 0xdc302396a8f106eb;
    v15 = *((v11 + v12) as *mut u64);
    v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
// label_104a5e6cc:
    if v1 != 0 {
      v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v13 = v11 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v10) * -0x20;
      if *((v13 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v13 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
        v2 = *((v13 + -0x10) as *mut *mut i64);
        (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v2);
        if v16 != -0x23cfdc69570ef915 || v4 != 0xf31ebd8273f576b as *mut i64 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
        }
        v9 = *v2;
        if v9 != -1 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v2);
          return;
        }
        /* kuna: unstructured goto to label_104a5e738 */ panic!("kuna: unstructured goto to label_104a5e738");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a5e6cc */ panic!("kuna: unstructured goto to label_104a5e6cc");
    }
    if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
      v9 += 8;
      v12 = v12 + v9 & v10;
      v15 = *((v11 + v12) as *mut u64);
      v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a5e6cc */ panic!("kuna: unstructured goto to label_104a5e6cc");
    }
  }
  v9 = -1;
// label_104a5e738:
  *a0 = v9;
  return;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v7,0x109875458,0x109875508);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5e7d8; symbol: __RNvCse8sEpx4w0MC_14delta_settings25default_settings_document
// Demangled: delta_settings::default_settings_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25default_settings_document(mut a0: *mut u64)
{
  let mut v1: i64; // q1 | stack - 0x140 | x0
  let mut v2: u64; // stack - 0xe8
  let mut v3: [u8; 8]; // stack - 0x80
  let mut v4: u64; // d1 | stack - 0x178
  let mut v5: u64; // d0 | stack - 0x130 | stack - 0xe8
  let mut v6: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0xd0
  let mut v7: *mut i64; // x0 | x20
  let mut v8: u64; // x0
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: u64; // q1 | stack - 0x170
  let mut v11: u64; // d0 | stack - 0x168
  let mut v12: [u8; 16]; // d0 | q0 | ram 0x109874ff8 | stack - 0x160
  let mut v13: [u8; 16]; // d1 | q0 | q1 | ram 0x109875008 | stack - 0x150
  let mut v14: i64; // stack - 0x138 | x1 | x8
  let mut v15: *mut u32; // q0 | stack - 0x128 | stack - 0xe0
  let mut v16: u64; // d1 | stack - 0x120 | stack - 0x68 | stack - 0xd8 | x8
  let mut v17: u64; // q1 | stack - 0x118 | stack - 0x60
  let mut v18: [u8; 16]; // q0 | stack - 0x110 | stack - 0x58
  let mut v19: [u8; 16]; // q1 | stack - 0x100 | stack - 0x48
  let mut v20: u64; // stack - 0x38 | stack - 0xf0 | x8
  let mut v21: *mut u32; // stack - 0xe0 | x0
  let mut v22: u64; // stack - 0xd8 | x8
  let mut v23: u64; // stack - 0xc0
  let mut v24: i64; // d0 | stack - 0x130 | stack - 0x78 | x8
  let mut v25: u64; // d1 | stack - 0x68
  let mut v26: u64; // q1 | stack - 0x60
  let mut v27: [u8; 16]; // q0 | stack - 0x58
  let mut v28: [u8; 16]; // q1 | stack - 0x48
  let mut v29: u64; // stack - 0x38 | x8
  
  v7 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v7[2] as *mut u8) != 0x1 { // branch-flip
    v9 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v14 = SUB168(v9,8);
    v1 = SUB168(v9,0);
    v7[1] = v14;
    *(&mut v7[2] as *mut u8) = 1;
  }
  else {
    v1 = *v7;
    v14 = v7[1];
  }
  *v7 = v1 + 1;
  v4 = 0;
  v10 = 8;
  v11 = 0;
  v12._0_16_ = dat_109874ff8;
  v13._0_16_ = dat_109875008;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(7,1) as *mut u32;
  if v21 != core::ptr::null_mut__ {
    *((v21 as i64 + 3) as *mut u32) = 0x6e6f6973;
    *v21 = 0x73726576;
    v2 = 7;
    v22 = 7;
    v6._0_16_ = dat_10774e700;
    v23 = 1;
    v8 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v1,&mut v2);
    v5 = v2;
    v15 = v21;
    v16 = v22;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(v3,&mut v4,v8,&mut v5,v6);
    v16 = v25;
    v17 = v26;
    v18._0_16_ = v27._0_16_;
    v19._0_16_ = v28._0_16_;
    v20 = v29;
    if v24 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v5);
    }
    a0[4] = v12._8_8_;
    a0[5] = v13._0_8_;
    a0[6] = v13._8_8_;
    a0[7] = v1;
    a0[8] = v14;
    *a0 = v4;
    a0[1] = v10;
    a0[2] = v11;
    a0[3] = v12._0_8_;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,7); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5e94c; symbol: __RNvCse8sEpx4w0MC_14delta_settings25validate_custom_providers
// Demangled: delta_settings::validate_custom_providers
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings25validate_custom_providers(mut a0: *mut (), mut a1: i64) -> *mut *const ()
{
  let mut v1: *mut (); // x20
  let mut v2: *mut *mut *mut u64; // stack - 0x38 | x8
  let mut v3: *mut *mut *mut u64; // stack - 0x38 | stack - 0x50 | x1 | x8
  let mut v4: [u64; 2]; // stack - 0x68
  let mut v5: *mut *const (); // stack - 0x30 | x0 | x19
  let mut v6: u64; // stack - 0x58
  let mut v7: *mut *const (); // stack - 0x30 | stack - 0x48 | x0 | x8
  let mut v8: u64; // stack - 0x28 | stack - 0x40 | x9
  let mut v9: *mut *const (); // stack - 0x30 | x0
  let mut v10: u64; // stack - 0x28 | x9
  
  v4[0] = 0;
  v6 = 0;
  if a1 != 0 {
    v1 = (a0 as i64 + a1 * 0x80) as *mut ();
    loop {
      v5 = __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate(a0) as *mut *const ();
      if v5 != core::ptr::null_mut__ {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4); // return-dupe
        return v5;
      }
      __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(&mut v2,*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64));
      v5 = v9;
      if v2 == 0xffffffffffffffff as *mut *mut *mut u64 {
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      v3 = v2;
      v7 = v9;
      v8 = v10;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,&mut v3);
      if __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE6insertCse8sEpx4w0MC_14delta_settings(v4,&mut v2) != 0 {
        v2 = &mut v3 as *mut *mut *mut u64;
        v9 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edd30,&mut v2) as *mut *const ();
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
        }
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
        return v5;
      }
      if v3 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
      }
      a0 = (a0 as i64 + 0x80) as *mut ();
      if !(a0 != v1) {
        break;
      }
    }
  }
  v5 = core::ptr::null_mut__;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v4);
  return v5;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ea4c; symbol: __RNvCse8sEpx4w0MC_14delta_settings29agent_thread_creation_enabled
// Demangled: delta_settings::agent_thread_creation_enabled
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings29agent_thread_creation_enabled(mut a0: *mut ()) -> u8 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: u64; // d2
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 1;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *((v6 + v7) as *mut u64);
  v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  loop {
    v2 &= 0x8080808080808080;
    while v2 != 0 {
      v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
      if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v4 = *((v8 + -0x10) as *mut i64);
        (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
        if v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
          return *((v4 + 0x1d1) as *mut u8) & 1;
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v2 - 1 & v2;
    }
    if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v4 += 8;
    v7 = v7 + v4 & v5;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5eb80; symbol: __RNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document
// Demangled: delta_settings::read_native_migration_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe x3
{
  let mut v1: i64; // x19
  let mut v2: [u8; 16]; // q1 | stack - 0x690 | stack - 0x698 | x1:x0
  let mut v3: [u8; 16]; // q0 | stack - 0x680 | stack - 0x688
  let mut v4: [u8; 16]; // q1 | stack - 0x100 | stack - 0xb0 | stack - 0xb8
  let mut v5: u64; // stack - 0x648 | x21
  let mut v6: i64; // stack - 0x88 | x25
  let mut v7: i64; // stack - 0x3b8 | stack - 0x650 | x22 | x27 | x8
  let mut v8: u64; // stack - 0x648 | stack - 0xd8 | x21 | x8
  let mut v9: i64; // stack - 0x3b8 | x27
  let mut v10: i64; // d0 | stack - 0x640 | x24
  let mut v11: [u8; 648]; // stack - 0x3a8
  let mut v12: i64; // stack - 0x650 | stack - 0x698 | x8
  let mut v13: i64; // stack - 0x88 | stack - 0x90 | x24 | x25
  let mut v14: u64; // stack - 0x120 | stack - 0xd8 | x8
  let mut v15: [u8; 152]; // stack - 0x470
  let mut v16: [*mut i64; 3]; // stack - 0x3d0 | x8
  let mut v17: i64; // stack - 0x640 | stack - 0xd0 | x0 | x24 | x8
  let mut v18: i64; // stack - 0x640 | stack - 0x90 | tmp_ldxn | x24 | x8
  let mut v19: *mut i64; // x0 | x24
  let mut v20: u64; // x0 | x22
  let mut v21: u64; // x0
  let mut v22: i64; // stack - 0x650 | x1 | x22
  let mut v23: u64; // x24
  let mut v24: u64; // stack - 0x648 | stack - 0x690 | x0
  let mut v25: i64; // d0 | stack - 0x640 | stack - 0x688
  let mut v26: u64; // q0 | stack - 0x638 | stack - 0x680
  let mut v27: [u8; 16]; // d0 | q0 | q1 | stack - 0x630 | stack - 0x678
  let mut v28: [u8; 16]; // d1 | q0 | q1 | stack - 0x620 | stack - 0x668
  let mut v29: u64; // stack - 0x610 | stack - 0x658 | x8 | x9
  let mut v30: u64; // stack - 0x3b0 | stack - 0x648 | x0 | x21 | x24
  let mut v31: u64; // q0 | stack - 0x638
  let mut v32: [u8; 16]; // q1 | stack - 0x630
  let mut v33: [u8; 16]; // q0 | stack - 0x620
  let mut v34: u64; // stack - 0x610 | x9
  let mut v35: u8; // stack - 0x3d8 | w8
  let mut v36: u64; // stack - 0x3b0 | x24
  let mut v37: i64; // stack - 0x118 | stack - 0xd0 | x0
  let mut v38: u64; // d0 | stack - 0x110 | stack - 0xc8
  let mut v39: u64; // q0 | stack - 0x108 | stack - 0xc0
  let mut v40: i64; // stack - 0x98 | stack - 0xe0 | x9
  let mut v41: u64; // d0 | stack - 0xc8
  let mut v42: u64; // q0 | stack - 0xc0
  let mut v43: u64; // stack - 0x648 | stack - 0xb8 | x21
  let mut v44: i64; // stack - 0x640 | stack - 0xb0 | x24
  let mut v45: u64; // stack - 0xa8
  let mut v46: i64; // stack - 0xa0 | x0
  let mut v47: i64; // stack - 0x98 | x1 | x9
  let mut v48: i64; // stack - 0x80 | stack - 0x88 | x25 | x8
  let mut v49: i64; // stack - 0x80 | x8
  let mut v50: u64; // stack - 0x78
  let mut v51: i64; // stack - 0x70 | stack - 0x88 | x25
  let mut v52: i64; // stack - 0x68 | stack - 0x80 | x8
  
  v1 = a1[1];
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v7,v1,a1[2]);
  v5 = v30;
  v22 = v7;
  if v7 == -1 {
    v23 = v30 & 3;
    if 2 <= v23 { // branch-flip
      if v23 != 2 { // branch-flip
        v20 = v30 >> 0x20;
      }
      else {
        v20 = v30 >> 0x20;
        v20 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v20);
      }
    }
    else if v23 != 0 { // branch-flip
      v20 = *((v30 + 0x1f) as *mut u8) as u64;
    }
    else {
      v20 = *((v30 + 0x10) as *mut u8) as u64;
    }
    if v20 & 0xff != 0 { // branch-flip
      v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_the_legacy_settings_document_could_not_be_read___custom_provider_base_URL_is_invalid_,0x2e);
      *(*a0 as *mut u64) = 0xfffffffffffffffe;
      *(&mut (*a0)[8] as *mut u64) = v21;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECse8sEpx4w0MC_14delta_settings(v5);
      v22 = *a1;
      if v22 == 0 {
        return;
      }
    }
    else {
      if 2 <= v23 - 2 && v23 != 0 {
        v17 = v5 - 1;
        v8 = CONCAT71(v8._1_7_,3);
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v17);
      }
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      v22 = *a1;
      if v22 == 0 {
        return;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v22,1); // return-dupe
    return;
  }
  v18 = v10;
  v8 = v30;
  v17 = v10;
  v41 = 0;
  v42 = 0;
  v43 = v30;
  v44 = v10;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v7,&mut v8);
  if v7 != -1 { // branch-flip
    v25 = v10;
    v26 = v31;
    v27._0_16_ = v32._0_16_;
    v28._0_16_ = v33._0_16_;
    v29 = v34;
    v12 = v7;
    v24 = v30;
    __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(&mut v9,v5,v18);
    if v9 != -1 { // branch-flip
      memcpy(&mut v10,v11,0x288);
      v7 = v9;
      v30 = v36;
      if __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_versionnativeappearancefont_sizesend_message_with_modifierCompactionMethodsoftproviderDiffColorSchemegreen_redblue_orangeThreadContentWidthfullcustom_,7,&mut v12) != 0 {
// label_104a5ed4c:
        *(a0[2] as *mut u64) = v27._0_8_;
        *(&mut a0[2][8] as *mut u64) = v27._8_8_;
        *(a0[3] as *mut u64) = v28._0_8_;
        *(&mut a0[3][8] as *mut u64) = v28._8_8_;
        *(a0[4] as *mut u64) = v29;
        v3._8_8_ = v26;
        v3._0_8_ = v25;
        v2._8_8_ = v24;
        v2._0_8_ = v12;
        *a0 = v2._0_16_;
        a0[1] = v3._0_16_;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&mut v7);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
        if (v35 != 0xff && (0x19 <= v35)) {
          v18 = *v16[0];
          *v16[0] = v18 + -1;
          LORelease();
          if v18 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
          }
        }
        /* kuna: unstructured goto to label_104a5eec4 */ panic!("kuna: unstructured goto to label_104a5eec4");
      }
      __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v13,&mut v7);
      v6 = v48;
      v18 = v13;
      if v13 != -1 { // branch-flip
        v52 = v49;
        v13 = v48;
        v48 = v49;
        v49 = 0;
        v50 = 0;
        v51 = v6;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v8,&mut v13);
        if v8 != 0xffffffffffffffff {
          v4._8_8_ = v44;
          v4._0_8_ = v43;
          v38 = v41;
          v39 = v42;
          v40 = v47;
          v14 = v8;
          v37 = v17;
          if v18 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
          }
          v19 = (*dat_1099fcff8)() as *mut i64;
          if *(&mut v19[2] as *mut u8) != 0x1 { // branch-flip
            v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v47 = SUB168(v2._0_16_,8);
            v46 = SUB168(v2._0_16_,0);
            v19[1] = v47;
            *(&mut v19[2] as *mut u8) = 1;
          }
          else {
            v46 = *v19;
            v47 = v19[1];
          }
          *v19 = v46 + 1;
          v8 = 0;
          v17 = 8;
          v43 = SUB168(dat_109874ff8,8);
          v42 = SUB168(dat_109874ff8,0);
          v45 = SUB168(dat_109875008,8);
          v44 = SUB168(dat_109875008,0);
          v41 = 0;
          __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(&mut v12,&mut v8,&mut v14);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v8);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v14);
          /* kuna: unstructured goto to label_104a5ed4c */ panic!("kuna: unstructured goto to label_104a5ed4c");
        }
        v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v17);
        *(*a0 as *mut u64) = 0xfffffffffffffffe;
        *(&mut (*a0)[8] as *mut u64) = v21;
        if v18 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v18,1);
        }
      }
      else {
        *(*a0 as *mut u64) = 0xfffffffffffffffe;
        *(&mut (*a0)[8] as *mut i64) = v48;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings16PortableSettingsEBD_(&mut v7);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings14NativeSettingsEBD_(v15);
      if (v35 != 0xff && (0x19 <= v35)) {
        v18 = *v16[0];
        *v16[0] = v18 + -1;
        LORelease();
        if v18 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v16);
        }
      }
    }
    else {
      v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_documents_0B3_(v36);
      *(*a0 as *mut u64) = 0xfffffffffffffffe;
      *(&mut (*a0)[8] as *mut u64) = v21;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v12);
  }
  else {
    v21 = __RNCNvCse8sEpx4w0MC_14delta_settings30read_native_migration_document0B3_(v30);
    *(*a0 as *mut u64) = 0xfffffffffffffffe;
    *(&mut (*a0)[8] as *mut u64) = v21;
  }
// label_104a5eec4:
  if v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v22,1);
  }
  v22 = *a1;
  if v22 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v22,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ef70; symbol: __RNvCse8sEpx4w0MC_14delta_settings31set_agent_profiles_import_error
// Demangled: delta_settings::set_agent_profiles_import_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings31set_agent_profiles_import_error(mut a0: *mut [u8; 16], mut a1: u64) // return-dupe
{
  let mut v1: *mut i64; // x0
  let mut v2: *mut (); // x0
  let mut v3: *mut [u8; 16]; // x0 | x21
  let mut v4: u64; // x2
  let mut v5: i64; // x1 | x21
  let mut v6: *mut (); // x22
  
  v1 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBN_(a1,0x1098753c0) as *mut i64;
  v5 = *(*a0 as *mut i64);
  if *v1 != -1 { // branch-flip
    if (v5 != -1 && (v4 = v1[2], v4 == *(a0[1] as *mut u64))) {
      v6 = *((*a0 as i64 + 8) as *mut *mut ());
      v2 = v1[1] as *mut ();
      if memcmp(v2,v6,v4) == 0 {
        if v5 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1); // tail-call
          return;
        }
        return;
      }
    }
  }
  else if v5 == -1 {
    return;
  }
  v3 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10global_mutNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBS_(a1,0x1098753d8) as *mut [u8; 16];
  v5 = *(*v3 as *mut i64);
  if v5 != -1 && v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut (*v3)[8] as *mut u64),v5,1);
  }
  *v3 = *a0;
  *(v3[1] as *mut u64) = *(a0[1] as *mut u64);
  __RINvXs_CsknDSj2gI8Pz_4gpuiNtNtB5_3app3AppNtB5_16BorrowAppContext13update_globalNtCse8sEpx4w0MC_14delta_settings8SettingsuNCNvB1h_31set_agent_profiles_import_error0EB1h_(a1,0x1098753f0); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5f068; symbol: __RNvCse8sEpx4w0MC_14delta_settings33pull_request_thread_links_enabled
// Demangled: delta_settings::pull_request_thread_links_enabled
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings33pull_request_thread_links_enabled(mut a0: *mut ()) -> u8 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x19 | x8
  let mut v5: u64; // x9
  let mut v6: i64; // x10
  let mut v7: u64; // x11
  let mut v8: i64; // x13
  let mut v9: u64; // d2
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a0 as i64 + 0x408) as *mut i64) == 0 {
    return 1;
  }
  v4 = 0;
  v5 = *((a0 as i64 + 0x3f8) as *mut u64);
  v6 = *((a0 as i64 + 0x3f0) as *mut i64);
  v7 = v5 & 0xc71ac4e68ddd59f2;
  v9 = *((v6 + v7) as *mut u64);
  v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  loop {
    v2 &= 0x8080808080808080;
    while v2 != 0 {
      v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
      v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
      v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
      if *((v8 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v8 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v4 = *((v8 + -0x10) as *mut i64);
        (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
        if v10 == -0x38e53b197222a60e && v3 == -0x2d620ed814110a65 {
          return *((v4 + 0x1d5) as *mut u8) & 1;
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v2 = v2 - 1 & v2;
    }
    if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v4 += 8;
    v7 = v7 + v4 & v5;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'c'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'c'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'c'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'c'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'c'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'c'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'c'),-(v9 as u8 == b'c'))))))));
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5f19c; symbol: __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url
// Demangled: delta_settings::normalize_custom_provider_base_url
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(mut a0: *mut u64) // return-dupe x2
{
  let mut v1: *mut [u8; 16]; // x8
  let mut v2: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x180 | w10 | w11
  let mut v3: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x17f | w10 | w12 | w13 | w9
  let mut v4: [u8; 7]; // tmp
  let mut v5: [u8; 16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x130 | stack - 0xd0 | stack - 0xd7 | stack - 0xd8 | x1
  let mut v6: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x17e
  let mut v7: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x17d
  let mut v8: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x17c
  let mut v9: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x17b
  let mut v10: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x17a
  let mut v11: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x179
  let mut v12: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x178
  let mut v13: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x177
  let mut v14: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x176
  let mut v15: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x175
  let mut v16: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x174
  let mut v17: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x173
  let mut v18: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x172
  let mut v19: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x171
  let mut v20: u8; // stack - 0xe8 | w8
  let mut v21: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x170 | stack - 0xe8 | x0 | x11 | x22
  let mut v22: *mut *mut *mut *mut *mut *mut *mut i32; // d0 | stack - 0x160 | stack - 0x90 | x1 | x22
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x88 | stack - 0x90 | stack - 0xe0 | x1 | x20 | x21 | x8
  let mut v24: *mut *const (); // stack - 0x140 | x1 | x20 | x8
  let mut v25: u8; // stack - 0x61
  let mut v26: i32; // w0
  let mut v27: *mut u8; // x0
  let mut v28: u64; // x0 | x1 | x23
  let mut v29: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x90 | x1 | x26
  let mut v30: u64; // x0 | x20 | x3
  let mut v31: u32; // w10 | w12 | w8 | w9
  let mut v32: *mut *const (); // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | x0 | x20 | x23 | x24 | x8
  let mut v33: *mut *mut *mut *mut *mut *mut *mut i32; // x8
  let mut v34: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x80 | x10 | x24 | x8
  let mut v35: u32; // w9
  let mut v36: *mut *const (); // q0 | stack - 0x140 | stack - 0x158 | stack - 0x88 | stack - 0xe0 | x0 | x11 | x20 | x23 | x24 | x25 | x8 | x9
  let mut v37: *mut *const (); // x10 | x12
  let mut v38: u32; // w11 | w13
  let mut v39: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x170 | stack - 0x80 | stack - 0xe8 | x0 | x1 | x10 | x11 | x22
  let mut v40: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x138 | stack - 0x150 | stack - 0x160 | stack - 0x168 | stack - 0x80 | stack - 0xe0 | x1 | x21 | x8
  let mut v41: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x160 | stack - 0x170 | stack - 0x90 | stack - 0xe8 | x0 | x1 | x11 | x22
  let mut v42: *mut (); // x0 | x23
  let mut v43: *mut *const (); // stack - 0xe0 | x23 | x24
  let mut v44: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v45: u8; // b0 | tmps1
  let mut v46: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v47: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2 | x1:x0
  let mut v48: u8; // b0 | tmps1
  let mut v49: u8; // b0 | tmps1
  let mut v50: u8; // b0 | tmps1
  let mut v51: u8; // b0 | tmps1
  let mut v52: u8; // b0 | tmps1
  let mut v53: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v54: [u8; 16]; // h0 | q0
  let mut v55: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v56: [u8; 16]; // h0 | q0
  let mut v57: i16; // h0 | w2
  let mut v58: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x1b0 | tmpd1 | tmpq1 | tmps1
  let mut v59: [u8; 16]; // h0 | q0
  let mut v60: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0x180 | tmpd1 | tmpq1 | tmps1
  let mut v61: [u8; 16]; // h0 | q0 | q6 | stack - 0x190
  let mut v62: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v63: [u8; 16]; // h0 | q0
  let mut v64: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v65: [u8; 16]; // h0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // q0 | s0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // q0 | s0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // q0 | s0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // q0 | s0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // q0 | s0
  let mut v76: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v77: [u8; 16]; // q0 | s0
  let mut v78: [u8; 16]; // d0 | q0
  let mut v79: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v80: [u8; 16]; // d0 | q0
  let mut v81: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v82: [u8; 16]; // d0 | q0
  let mut v83: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v84: [u8; 16]; // d0 | q0
  let mut v85: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v90: [u8; 16]; // d0 | q0
  let mut v91: [u8; 16]; // d0 | q0 | tmpd1
  let mut v92: [u8; 16]; // d0 | q0
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0
  let mut v97: [u8; 16]; // d0 | q0 | tmpd1
  let mut v98: [u8; 16]; // d0 | q0
  let mut v99: [u8; 16]; // d0 | q0 | tmpd1
  let mut v100: [u8; 16]; // d0 | q0
  let mut v101: [u8; 16]; // d0 | q0 | tmpd1
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // q0 | tmpd2
  let mut v104: [u8; 16]; // q0 | tmpd2
  let mut v105: [u8; 16]; // q0 | tmpd2
  let mut v106: [u8; 16]; // q0 | tmpd2
  let mut v107: [u8; 16]; // q0 | tmpd2
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // d0 | q0 | tmpd1
  let mut v111: [u8; 16]; // d0 | q0 | tmpd1
  let mut v112: [u8; 16]; // d0 | q0 | tmpd1
  let mut v113: [u8; 16]; // d0 | q0 | tmpd1
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // q0 | tmpd2
  let mut v117: [u8; 16]; // q0 | tmpd2
  let mut v118: [u8; 16]; // q0 | tmpd2
  let mut v119: [u8; 16]; // q0 | tmpd2
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // d0 | q0 | tmpd1
  let mut v123: [u8; 16]; // d0 | q0 | tmpd1
  let mut v124: [u8; 16]; // d0 | q0 | tmpd1
  let mut v125: [u8; 16]; // d0 | q0 | tmpd1
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // q0 | tmpd2
  let mut v129: [u8; 16]; // q0 | tmpd2
  let mut v130: [u8; 16]; // q0 | tmpd2
  let mut v131: [u8; 16]; // q0 | tmpd2
  let mut v132: [u8; 16]; // d0 | q0 | tmpd1
  let mut v133: [u8; 16]; // d0 | q0 | tmpd1
  let mut v134: [u8; 16]; // d0 | q0 | tmpd1
  let mut v135: [u8; 16]; // d0 | q0 | tmpd1
  let mut v136: [u8; 16]; // d0 | q0 | tmpd1
  let mut v137: [u8; 16]; // d0 | q0 | tmpd1
  let mut v138: [u8; 16]; // q0 | tmpd2
  let mut v139: [u8; 16]; // q0 | tmpd2
  let mut v140: [u8; 16]; // q0 | tmpd2
  let mut v141: [u8; 16]; // q0 | tmpd2
  let mut v142: [u8; 16]; // q0 | tmpd2
  let mut v143: [u8; 16]; // q0 | tmpd2
  let mut v144: [u8; 16]; // b1 | q1
  let mut v145: [u8; 16]; // b1 | q1
  let mut v146: [u8; 16]; // b1 | q1
  let mut v147: u8; // d1
  let mut v148: u8; // q1
  let mut v149: u8; // q1
  let mut v150: u8; // q1
  let mut v151: u8; // q1
  let mut v152: u8; // q1
  let mut v153: u8; // q1
  let mut v154: u8; // q1
  let mut v155: u8; // q1
  let mut v156: u8; // b16 | stack - 0x1c0 | w8
  let mut v157: u8; // h16 | stack - 0x1bf
  let mut v158: u8; // s16 | stack - 0x1be
  let mut v159: u8; // s16 | stack - 0x1bd
  let mut v160: u8; // d16 | stack - 0x1bc
  let mut v161: u8; // d16 | stack - 0x1bb
  let mut v162: u8; // d16 | stack - 0x1ba
  let mut v163: u8; // d16 | stack - 0x1b9
  let mut v164: u8; // q16 | stack - 0x1b8
  let mut v165: u8; // q16 | stack - 0x1b7
  let mut v166: u8; // q16 | stack - 0x1b6
  let mut v167: u8; // q16 | stack - 0x1b5
  let mut v168: u8; // q16 | stack - 0x1b4
  let mut v169: u8; // q16 | stack - 0x1b3
  let mut v170: u8; // q16 | stack - 0x1b2
  let mut v171: u8; // q16 | stack - 0x1b1
  let mut v172: u8; // b17 | stack - 0x1d0
  let mut v173: u8; // h17 | stack - 0x1cf
  let mut v174: u8; // s17 | stack - 0x1ce
  let mut v175: u8; // s17 | stack - 0x1cd
  let mut v176: u8; // d17 | stack - 0x1cc
  let mut v177: u8; // d17 | stack - 0x1cb
  let mut v178: u8; // d17 | stack - 0x1ca
  let mut v179: u8; // d17 | stack - 0x1c9
  let mut v180: u8; // q17 | stack - 0x1c8
  let mut v181: u8; // q17 | stack - 0x1c7
  let mut v182: u8; // q17 | stack - 0x1c6
  let mut v183: u8; // q17 | stack - 0x1c5
  let mut v184: u8; // q17 | stack - 0x1c4
  let mut v185: u8; // q17 | stack - 0x1c3
  let mut v186: u8; // q17 | stack - 0x1c2
  let mut v187: u8; // q17 | stack - 0x1c1
  let mut v188: u8; // b18 | stack - 0x1e0
  let mut v189: u8; // h18 | stack - 0x1df
  let mut v190: u8; // s18 | stack - 0x1de
  let mut v191: u8; // s18 | stack - 0x1dd
  let mut v192: u8; // d18 | stack - 0x1dc
  let mut v193: u8; // d18 | stack - 0x1db
  let mut v194: u8; // d18 | stack - 0x1da
  let mut v195: u8; // d18 | stack - 0x1d9
  let mut v196: u8; // q18 | stack - 0x1d8
  let mut v197: u8; // q18 | stack - 0x1d7
  let mut v198: u8; // q18 | stack - 0x1d6
  let mut v199: u8; // q18 | stack - 0x1d5
  let mut v200: u8; // q18 | stack - 0x1d4
  let mut v201: u8; // q18 | stack - 0x1d3
  let mut v202: u8; // q18 | stack - 0x1d2
  let mut v203: u8; // q18 | stack - 0x1d1
  let mut v204: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x160 | stack - 0x168 | stack - 0xe0 | x1 | x21
  let mut v205: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x150 | stack - 0x80 | x21 | x8
  let mut v206: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x138 | x0 | x21
  let mut v207: u32; // stack - 0x114 | w3
  let mut v208: u64; // stack - 0x98 | stack - 0xf0 | x8 | x9
  let mut v209: u8; // stack - 0xe7 | w8
  let mut v210: u8; // stack - 0xe6 | w9
  let mut v211: [u8; 5]; // stack - 0xe5
  let mut v212: u8; // stack - 0xe0
  let mut v213: [u8; 7]; // stack - 0xdf
  let mut v214: u8; // stack - 0xd8
  let mut v215: [u8; 7]; // stack - 0xd7
  let mut v216: u64; // q0 | stack - 0x128 | stack - 0xd0
  let mut v217: u64; // q1 | stack - 0x118 | stack - 0xc0
  let mut v218: u64; // stack - 0x98 | x8 | x9
  let mut v219: *mut *const (); // q0 | stack - 0x158 | stack - 0x88 | x0 | x23
  let mut v220: *mut *mut *mut *mut *mut *mut *mut i32; // stack - 0x150 | stack - 0x80 | x10 | x8
  let mut v221: u64; // stack - 0x70
  
  v47._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings();
  v19 = dat_10774e81f;
  v18 = dat_10774e81e;
  v17 = dat_10774e81d;
  v16 = dat_10774e81c;
  v15 = dat_10774e81b;
  v14 = dat_10774e81a;
  v13 = dat_10774e819;
  v12 = dat_10774e818;
  v11 = dat_10774e817;
  v10 = dat_10774e816;
  v9 = dat_10774e815;
  v8 = dat_10774e814;
  v7 = dat_10774e813;
  v6 = dat_10774e812;
  v3 = dat_10774e811;
  v2 = dat_10774e810;
  v40 = SUB168(v47._0_16_,8);
  v41 = SUB168(v47._0_16_,0);
  v21 = v41; // branch-flip
  v204 = v40;
  if 4 <= v40 {
    if 0x12 <= v40 { // branch-flip
      v211 = SUB165(v47._0_16_,3);
      v210 = SUB161(v47._0_16_,2);
      v209 = SUB161(v47._0_16_,1);
      v20 = SUB161(v47._0_16_,0);
      v213 = SUB167(v47._0_16_,9);
      v212 = SUB161(v47._0_16_,8);
      v215 = 0x1086b3d;
      v214 = 0x14;
      v216 = 2;
      if 0x43 <= v40 { // branch-flip
        v32 = core::ptr::null_mut__;
        loop {
          v1 = (v41 as i64 + &mut v32[0x20] as i64) as *mut [u8; 16];
          v172 = v1[-1][0];
          v173 = v1[-1][1];
          v174 = v1[-1][2];
          v175 = v1[-1][3];
          v176 = v1[-1][4];
          v177 = v1[-1][5];
          v178 = v1[-1][6];
          v179 = v1[-1][7];
          v180 = v1[-1][8];
          v181 = v1[-1][9];
          v182 = v1[-1][10];
          v183 = v1[-1][0xb];
          v184 = v1[-1][0xc];
          v185 = v1[-1][0xd];
          v186 = v1[-1][0xe];
          v187 = v1[-1][0xf];
          v147 = -(v1[-2][9] == b'/');
          v148 = -(v1[-2][10] == b'/');
          v149 = -(v1[-2][0xb] == b'/');
          v150 = -(v1[-2][0xc] == b'/');
          v151 = -(v1[-2][0xd] == b'/');
          v152 = -(v1[-2][0xe] == b'/');
          v153 = -(v1[-2][0xf] == b'/');
          v154 = -(v1[-1][0] == b'/');
          v155 = -(v1[-1][1] == b'/');
          v47[0] = -(v1[-2][0] == b':') & -(v1[-2][2] == b'/');
          v47[1] = -(v1[-2][1] == b':') & -(v1[-2][3] == b'/');
          v47[2] = -(v1[-2][2] == b':') & -(v1[-2][4] == b'/');
          v47[3] = -(v1[-2][3] == b':') & -(v1[-2][5] == b'/');
          v47[4] = -(v1[-2][4] == b':') & -(v1[-2][6] == b'/');
          v47[5] = -(v1[-2][5] == b':') & -(v1[-2][7] == b'/');
          v47[6] = -(v1[-2][6] == b':') & -(v1[-2][8] == b'/');
          v47[7] = -(v1[-2][7] == b':') & v147;
          v47[8] = -(v1[-2][8] == b':') & v148;
          v47[9] = -(v1[-2][9] == b':') & v149;
          v47[10] = -(v1[-2][10] == b':') & v150;
          v47[0xb] = -(v1[-2][0xb] == b':') & v151;
          v47[0xc] = -(v1[-2][0xc] == b':') & v152;
          v47[0xd] = -(v1[-2][0xd] == b':') & v153;
          v47[0xe] = -(v1[-2][0xe] == b':') & v154;
          v47[0xf] = -(v1[-2][0xf] == b':') & v155;
          v188 = v1[-1][2];
          v189 = v1[-1][3];
          v190 = v1[-1][4];
          v191 = v1[-1][5];
          v192 = v1[-1][6];
          v193 = v1[-1][7];
          v194 = v1[-1][8];
          v195 = v1[-1][9];
          v196 = v1[-1][10];
          v197 = v1[-1][0xb];
          v198 = v1[-1][0xc];
          v199 = v1[-1][0xd];
          v200 = v1[-1][0xe];
          v201 = v1[-1][0xf];
          v202 = (*v1)[0];
          v203 = (*v1)[1];
          v58._0_16_ = *v1;
          v60._0_16_ = v1[1];
          v156 = (*v1)[2];
          v157 = (*v1)[3];
          v158 = (*v1)[4];
          v159 = (*v1)[5];
          v160 = (*v1)[6];
          v161 = (*v1)[7];
          v162 = (*v1)[8];
          v163 = (*v1)[9];
          v164 = (*v1)[10];
          v165 = (*v1)[0xb];
          v166 = (*v1)[0xc];
          v167 = (*v1)[0xd];
          v168 = (*v1)[0xe];
          v169 = (*v1)[0xf];
          v170 = v1[1][0];
          v171 = v1[1][1];
          v61._0_16_ = *(&mut v1[1][2] as *mut [u8; 16]);
          v146._1_15_ = SUB1615(ZEXT916(CONCAT18(v155,CONCAT17(v154,CONCAT16(v153,CONCAT15(v152,CONCAT14(v151,CONCAT13(v150,CONCAT12(v149,CONCAT11(v148,v147))))))))) << 0x38,1);
          v146[0] = NEON_umaxv(v47._0_16_,1);
          if SUB164(v146._0_16_,0) & 1 != 0 { // branch-flip
            v51 = v47[0] & v2;
            v62[1] = v47[1] & v3;
            v62[2] = v47[2] & v6;
            v62[3] = v47[3] & v7;
            v62[4] = v47[4] & v8;
            v62[5] = v47[5] & v9;
            v62[6] = v47[6] & v10;
            v62[7] = v47[7] & v11;
            v62[8] = v47[8] & v12;
            v62[9] = v47[9] & v13;
            v62[10] = v47[10] & v14;
            v62[0xb] = v47[0xb] & v15;
            v62[0xc] = v47[0xc] & v16;
            v62[0xd] = v47[0xd] & v17;
            v62[0xe] = v47[0xe] & v18;
            v62[0xf] = v47[0xf] & v19;
            v47._0_16_ = NEON_ext(v62._0_16_,v62._0_16_,8,1);
            v74._0_4_ = (v62[1] as u32) << 0x10;
            v74._5_11_ = SUB1611(v62._0_16_,5);
            v74[4] = v62[2];
            v87._7_9_ = SUB169(v62._0_16_,7);
            v87._0_6_ = SUB166(v74._0_16_,0);
            v87[6] = v62[3];
            v99._9_7_ = SUB167(v62._0_16_,9);
            v99._0_8_ = SUB168(v87._0_16_,0);
            v99[8] = v62[4];
            v112._11_5_ = SUB165(v62._0_16_,0xb);
            v112._0_10_ = SUB1610(v99._0_16_,0);
            v112[10] = v62[5];
            v124._13_3_ = SUB163(v62._0_16_,0xd);
            v124._0_12_ = SUB1612(v112._0_16_,0);
            v124[0xc] = v62[6];
            v136._0_14_ = SUB1614(v124._0_16_,0);
            v136[0xe] = v62[7];
            v136[0xf] = v62[0xf];
            v63._2_14_ = SUB1614(v136._0_16_,2);
            v63._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v51);
            v75._4_12_ = SUB1612(v136._0_16_,4);
            v75._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v63._0_16_,0));
            v86._6_10_ = SUB1610(v136._0_16_,6);
            v86._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v75._0_16_,0));
            v98._8_8_ = SUB168(v136._0_16_,8);
            v98._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v86._0_16_,0));
            v106._10_6_ = SUB166(v136._0_16_,10);
            v106._0_9_ = SUB169(v98._0_16_,0);
            v106[9] = SUB161(v47._0_16_,4);
            v118._12_4_ = SUB164(v136._0_16_,0xc);
            v118._0_11_ = SUB1611(v106._0_16_,0);
            v118[0xb] = SUB161(v47._0_16_,5);
            v130._14_2_ = SUB162(v136._0_16_,0xe);
            v130._0_13_ = SUB1613(v118._0_16_,0);
            v130[0xd] = SUB161(v47._0_16_,6);
            v142._0_15_ = SUB1615(v130._0_16_,0);
            v142[0xf] = SUB161(v47._0_16_,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,v32,v63._0_2_ + ((v75._0_4_ as u32) >> 0x10) as i16 + ((v86._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v98._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v62[4]) + CONCAT11(SUB161(v47._0_16_,5),v62[5]) + CONCAT11(SUB161(v47._0_16_,6),v62[6]) + SUB162(v142._0_16_,0xe),0);
          }
          else {
            v30 = 0;
          }
          v48 = -(v172 == b':') & -(v188 == b'/') & v2;
          v55[1] = -(v173 == b':') & -(v189 == b'/') & v3;
          v55[2] = -(v174 == b':') & -(v190 == b'/') & v6;
          v55[3] = -(v175 == b':') & -(v191 == b'/') & v7;
          v55[4] = -(v176 == b':') & -(v192 == b'/') & v8;
          v55[5] = -(v177 == b':') & -(v193 == b'/') & v9;
          v55[6] = -(v178 == b':') & -(v194 == b'/') & v10;
          v55[7] = -(v179 == b':') & -(v195 == b'/') & v11;
          v55[8] = -(v180 == b':') & -(v196 == b'/') & v12;
          v55[9] = -(v181 == b':') & -(v197 == b'/') & v13;
          v55[10] = -(v182 == b':') & -(v198 == b'/') & v14;
          v55[0xb] = -(v183 == b':') & -(v199 == b'/') & v15;
          v55[0xc] = -(v184 == b':') & -(v200 == b'/') & v16;
          v55[0xd] = -(v185 == b':') & -(v201 == b'/') & v17;
          v55[0xe] = -(v186 == b':') & -(v202 == b'/') & v18;
          v55[0xf] = -(v187 == b':') & -(v203 == b'/') & v19;
          v47._0_16_ = NEON_ext(v55._0_16_,v55._0_16_,8,1);
          v68._0_4_ = (v55[1] as u32) << 0x10;
          v68._5_11_ = SUB1611(v55._0_16_,5);
          v68[4] = v55[2];
          v81._7_9_ = SUB169(v55._0_16_,7);
          v81._0_6_ = SUB166(v68._0_16_,0);
          v81[6] = v55[3];
          v93._9_7_ = SUB167(v55._0_16_,9);
          v93._0_8_ = SUB168(v81._0_16_,0);
          v93[8] = v55[4];
          v109._11_5_ = SUB165(v55._0_16_,0xb);
          v109._0_10_ = SUB1610(v93._0_16_,0);
          v109[10] = v55[5];
          v121._13_3_ = SUB163(v55._0_16_,0xd);
          v121._0_12_ = SUB1612(v109._0_16_,0);
          v121[0xc] = v55[6];
          v133._0_14_ = SUB1614(v121._0_16_,0);
          v133[0xe] = v55[7];
          v133[0xf] = v55[0xf];
          v56._2_14_ = SUB1614(v133._0_16_,2);
          v56._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v48);
          v69._4_12_ = SUB1612(v133._0_16_,4);
          v69._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v56._0_16_,0));
          v80._6_10_ = SUB1610(v133._0_16_,6);
          v80._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v69._0_16_,0));
          v92._8_8_ = SUB168(v133._0_16_,8);
          v92._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v80._0_16_,0));
          v103._10_6_ = SUB166(v133._0_16_,10);
          v103._0_9_ = SUB169(v92._0_16_,0);
          v103[9] = SUB161(v47._0_16_,4);
          v115._12_4_ = SUB164(v133._0_16_,0xc);
          v115._0_11_ = SUB1611(v103._0_16_,0);
          v115[0xb] = SUB161(v47._0_16_,5);
          v127._14_2_ = SUB162(v133._0_16_,0xe);
          v127._0_13_ = SUB1613(v115._0_16_,0);
          v127[0xd] = SUB161(v47._0_16_,6);
          v139._0_15_ = SUB1615(v127._0_16_,0);
          v139[0xf] = SUB161(v47._0_16_,7);
          v57 = v56._0_2_ + ((v69._0_4_ as u32) >> 0x10) as i16 + ((v80._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v92._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v55[4]) + CONCAT11(SUB161(v47._0_16_,5),v55[5]) + CONCAT11(SUB161(v47._0_16_,6),v55[6]) + SUB162(v139._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x10],v57,v30)) as u64;
          }
          v49 = -(SUB161(v58._0_16_,0) == b':') & -(v156 == b'/') & v2;
          v58[1] = -(SUB161(v58._0_16_,1) == b':') & -(v157 == b'/') & v3;
          v58[2] = -(SUB161(v58._0_16_,2) == b':') & -(v158 == b'/') & v6;
          v58[3] = -(SUB161(v58._0_16_,3) == b':') & -(v159 == b'/') & v7;
          v58[4] = -(SUB161(v58._0_16_,4) == b':') & -(v160 == b'/') & v8;
          v58[5] = -(SUB161(v58._0_16_,5) == b':') & -(v161 == b'/') & v9;
          v58[6] = -(SUB161(v58._0_16_,6) == b':') & -(v162 == b'/') & v10;
          v58[7] = -(SUB161(v58._0_16_,7) == b':') & -(v163 == b'/') & v11;
          v58[8] = -(SUB161(v58._0_16_,8) == b':') & -(v164 == b'/') & v12;
          v58[9] = -(SUB161(v58._0_16_,9) == b':') & -(v165 == b'/') & v13;
          v58[10] = -(SUB161(v58._0_16_,10) == b':') & -(v166 == b'/') & v14;
          v58[0xb] = -(SUB161(v58._0_16_,0xb) == b':') & -(v167 == b'/') & v15;
          v58[0xc] = -(SUB161(v58._0_16_,0xc) == b':') & -(v168 == b'/') & v16;
          v58[0xd] = -(SUB161(v58._0_16_,0xd) == b':') & -(v169 == b'/') & v17;
          v58[0xe] = -(SUB161(v58._0_16_,0xe) == b':') & -(v170 == b'/') & v18;
          v58[0xf] = -(SUB161(v58._0_16_,0xf) == b':') & -(v171 == b'/') & v19;
          v47._0_16_ = NEON_ext(v58._0_16_,v58._0_16_,8,1);
          v70._0_4_ = (v58[1] as u32) << 0x10;
          v70._5_11_ = SUB1611(v58._0_16_,5);
          v70[4] = v58[2];
          v83._7_9_ = SUB169(v58._0_16_,7);
          v83._0_6_ = SUB166(v70._0_16_,0);
          v83[6] = v58[3];
          v95._9_7_ = SUB167(v58._0_16_,9);
          v95._0_8_ = SUB168(v83._0_16_,0);
          v95[8] = v58[4];
          v110._11_5_ = SUB165(v58._0_16_,0xb);
          v110._0_10_ = SUB1610(v95._0_16_,0);
          v110[10] = v58[5];
          v122._13_3_ = SUB163(v58._0_16_,0xd);
          v122._0_12_ = SUB1612(v110._0_16_,0);
          v122[0xc] = v58[6];
          v134._0_14_ = SUB1614(v122._0_16_,0);
          v134[0xe] = v58[7];
          v134[0xf] = v58[0xf];
          v59._2_14_ = SUB1614(v134._0_16_,2);
          v59._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v49);
          v71._4_12_ = SUB1612(v134._0_16_,4);
          v71._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v59._0_16_,0));
          v82._6_10_ = SUB1610(v134._0_16_,6);
          v82._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v71._0_16_,0));
          v94._8_8_ = SUB168(v134._0_16_,8);
          v94._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v82._0_16_,0));
          v104._10_6_ = SUB166(v134._0_16_,10);
          v104._0_9_ = SUB169(v94._0_16_,0);
          v104[9] = SUB161(v47._0_16_,4);
          v116._12_4_ = SUB164(v134._0_16_,0xc);
          v116._0_11_ = SUB1611(v104._0_16_,0);
          v116[0xb] = SUB161(v47._0_16_,5);
          v128._14_2_ = SUB162(v134._0_16_,0xe);
          v128._0_13_ = SUB1613(v116._0_16_,0);
          v128[0xd] = SUB161(v47._0_16_,6);
          v140._0_15_ = SUB1615(v128._0_16_,0);
          v140[0xf] = SUB161(v47._0_16_,7);
          v57 = v59._0_2_ + ((v71._0_4_ as u32) >> 0x10) as i16 + ((v82._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v94._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v58[4]) + CONCAT11(SUB161(v47._0_16_,5),v58[5]) + CONCAT11(SUB161(v47._0_16_,6),v58[6]) + SUB162(v140._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x20],v57,v30)) as u64;
          }
          v50 = -(SUB161(v60._0_16_,0) == b':') & -(SUB161(v61._0_16_,0) == b'/') & v2;
          v60[1] = -(SUB161(v60._0_16_,1) == b':') & -(SUB161(v61._0_16_,1) == b'/') & v3;
          v60[2] = -(SUB161(v60._0_16_,2) == b':') & -(SUB161(v61._0_16_,2) == b'/') & v6;
          v60[3] = -(SUB161(v60._0_16_,3) == b':') & -(SUB161(v61._0_16_,3) == b'/') & v7;
          v60[4] = -(SUB161(v60._0_16_,4) == b':') & -(SUB161(v61._0_16_,4) == b'/') & v8;
          v60[5] = -(SUB161(v60._0_16_,5) == b':') & -(SUB161(v61._0_16_,5) == b'/') & v9;
          v60[6] = -(SUB161(v60._0_16_,6) == b':') & -(SUB161(v61._0_16_,6) == b'/') & v10;
          v60[7] = -(SUB161(v60._0_16_,7) == b':') & -(SUB161(v61._0_16_,7) == b'/') & v11;
          v60[8] = -(SUB161(v60._0_16_,8) == b':') & -(SUB161(v61._0_16_,8) == b'/') & v12;
          v60[9] = -(SUB161(v60._0_16_,9) == b':') & -(SUB161(v61._0_16_,9) == b'/') & v13;
          v60[10] = -(SUB161(v60._0_16_,10) == b':') & -(SUB161(v61._0_16_,10) == b'/') & v14;
          v60[0xb] = -(SUB161(v60._0_16_,0xb) == b':') & -(SUB161(v61._0_16_,0xb) == b'/') & v15;
          v60[0xc] = -(SUB161(v60._0_16_,0xc) == b':') & -(SUB161(v61._0_16_,0xc) == b'/') & v16;
          v60[0xd] = -(SUB161(v60._0_16_,0xd) == b':') & -(SUB161(v61._0_16_,0xd) == b'/') & v17;
          v60[0xe] = -(SUB161(v60._0_16_,0xe) == b':') & -(SUB161(v61._0_16_,0xe) == b'/') & v18;
          v60[0xf] = -(SUB161(v60._0_16_,0xf) == b':') & -(SUB161(v61._0_16_,0xf) == b'/') & v19;
          v47._0_16_ = NEON_ext(v60._0_16_,v60._0_16_,8,1);
          v72._0_4_ = (v60[1] as u32) << 0x10;
          v72._5_11_ = SUB1611(v60._0_16_,5);
          v72[4] = v60[2];
          v85._7_9_ = SUB169(v60._0_16_,7);
          v85._0_6_ = SUB166(v72._0_16_,0);
          v85[6] = v60[3];
          v97._9_7_ = SUB167(v60._0_16_,9);
          v97._0_8_ = SUB168(v85._0_16_,0);
          v97[8] = v60[4];
          v111._11_5_ = SUB165(v60._0_16_,0xb);
          v111._0_10_ = SUB1610(v97._0_16_,0);
          v111[10] = v60[5];
          v123._13_3_ = SUB163(v60._0_16_,0xd);
          v123._0_12_ = SUB1612(v111._0_16_,0);
          v123[0xc] = v60[6];
          v135._0_14_ = SUB1614(v123._0_16_,0);
          v135[0xe] = v60[7];
          v135[0xf] = v60[0xf];
          v61._2_14_ = SUB1614(v135._0_16_,2);
          v61._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v50);
          v73._4_12_ = SUB1612(v135._0_16_,4);
          v73._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v61._0_16_,0));
          v84._6_10_ = SUB1610(v135._0_16_,6);
          v84._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v73._0_16_,0));
          v96._8_8_ = SUB168(v135._0_16_,8);
          v96._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v84._0_16_,0));
          v105._10_6_ = SUB166(v135._0_16_,10);
          v105._0_9_ = SUB169(v96._0_16_,0);
          v105[9] = SUB161(v47._0_16_,4);
          v117._12_4_ = SUB164(v135._0_16_,0xc);
          v117._0_11_ = SUB1611(v105._0_16_,0);
          v117[0xb] = SUB161(v47._0_16_,5);
          v129._14_2_ = SUB162(v135._0_16_,0xe);
          v129._0_13_ = SUB1613(v117._0_16_,0);
          v129[0xd] = SUB161(v47._0_16_,6);
          v141._0_15_ = SUB1615(v129._0_16_,0);
          v141[0xf] = SUB161(v47._0_16_,7);
          v57 = v61._0_2_ + ((v73._0_4_ as u32) >> 0x10) as i16 + ((v84._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v96._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v60[4]) + CONCAT11(SUB161(v47._0_16_,5),v60[5]) + CONCAT11(SUB161(v47._0_16_,6),v60[6]) + SUB162(v141._0_16_,0xe);
          if v57 != 0 {
            v30 = (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,&mut v32[0x30],v57,v30)) as u64;
          }
          v43 = &mut v32[0x40];
          if &mut v32[0x82] >= v40 {
            break;
          }
          v32 = &mut v32[0x40];
          v43 = v32;
          if !(v30 & 1 == 0) {
            break;
          }
        }
      }
      else {
        v30 = 0;
        v43 = core::ptr::null_mut__;
      }
      v19 = dat_10774e81f;
      v18 = dat_10774e81e;
      v17 = dat_10774e81d;
      v16 = dat_10774e81c;
      v15 = dat_10774e81b;
      v14 = dat_10774e81a;
      v13 = dat_10774e819;
      v12 = dat_10774e818;
      v11 = dat_10774e817;
      v10 = dat_10774e816;
      v9 = dat_10774e815;
      v8 = dat_10774e814;
      v7 = dat_10774e813;
      v6 = dat_10774e812;
      v3 = dat_10774e811;
      v2 = dat_10774e810;
      if (v30 & 1 == 0 && (&mut v43[0x12] < v40)) {
        loop {
          v32 = (v41 as i64 + v43 as i64) as *mut *const ();
          v44[0] = -(*v32 == 0x3a) & -(v32[2] == 0x2f);
          v44[1] = -(v32[1] == 0x3a) & -(v32[3] == 0x2f);
          v44[2] = -(v32[2] == 0x3a) & -(v32[4] == 0x2f);
          v44[3] = -(v32[3] == 0x3a) & -(v32[5] == 0x2f);
          v44[4] = -(v32[4] == 0x3a) & -(v32[6] == 0x2f);
          v44[5] = -(v32[5] == 0x3a) & -(v32[7] == 0x2f);
          v44[6] = -(v32[6] == 0x3a) & -(v32[8] == 0x2f);
          v44[7] = -(v32[7] == 0x3a) & -(v32[9] == 0x2f);
          v44[8] = -(v32[8] == 0x3a) & -(v32[10] == 0x2f);
          v44[9] = -(v32[9] == 0x3a) & -(v32[0xb] == 0x2f);
          v44[10] = -(v32[10] == 0x3a) & -(v32[0xc] == 0x2f);
          v44[0xb] = -(v32[0xb] == 0x3a) & -(v32[0xd] == 0x2f);
          v44[0xc] = -(v32[0xc] == 0x3a) & -(v32[0xe] == 0x2f);
          v44[0xd] = -(v32[0xd] == 0x3a) & -(v32[0xf] == 0x2f);
          v44[0xe] = -(v32[0xe] == 0x3a) & -(v32[0x10] == 0x2f);
          v44[0xf] = -(v32[0xf] == 0x3a) & -(v32[0x11] == 0x2f);
          v144._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v32[0x11] == 0x2f),CONCAT17(-(v32[0x10] == 0x2f),CONCAT16(-(v32[0xf] == 0x2f),CONCAT15(-(v32[0xe] == 0x2f),CONCAT14(-(v32[0xd] == 0x2f),CONCAT13(-(v32[0xc] == 0x2f),CONCAT12(-(v32[0xb] == 0x2f),CONCAT11(-(v32[10] == 0x2f),-(v32[9] == 0x2f)))))))))) << 0x38,1);
          v144[0] = NEON_umaxv(v44._0_16_,1);
          if SUB164(v144._0_16_,0) & 1 != 0 { // branch-flip
            v45 = v44[0] & v2;
            v53[1] = v44[1] & v3;
            v53[2] = v44[2] & v6;
            v53[3] = v44[3] & v7;
            v53[4] = v44[4] & v8;
            v53[5] = v44[5] & v9;
            v53[6] = v44[6] & v10;
            v53[7] = v44[7] & v11;
            v53[8] = v44[8] & v12;
            v53[9] = v44[9] & v13;
            v53[10] = v44[10] & v14;
            v53[0xb] = v44[0xb] & v15;
            v53[0xc] = v44[0xc] & v16;
            v53[0xd] = v44[0xd] & v17;
            v53[0xe] = v44[0xe] & v18;
            v53[0xf] = v44[0xf] & v19;
            v47._0_16_ = NEON_ext(v53._0_16_,v53._0_16_,8,1);
            v66._0_4_ = (v53[1] as u32) << 0x10;
            v66._5_11_ = SUB1611(v53._0_16_,5);
            v66[4] = v53[2];
            v79._7_9_ = SUB169(v53._0_16_,7);
            v79._0_6_ = SUB166(v66._0_16_,0);
            v79[6] = v53[3];
            v91._9_7_ = SUB167(v53._0_16_,9);
            v91._0_8_ = SUB168(v79._0_16_,0);
            v91[8] = v53[4];
            v108._11_5_ = SUB165(v53._0_16_,0xb);
            v108._0_10_ = SUB1610(v91._0_16_,0);
            v108[10] = v53[5];
            v120._13_3_ = SUB163(v53._0_16_,0xd);
            v120._0_12_ = SUB1612(v108._0_16_,0);
            v120[0xc] = v53[6];
            v132._0_14_ = SUB1614(v120._0_16_,0);
            v132[0xe] = v53[7];
            v132[0xf] = v53[0xf];
            v54._2_14_ = SUB1614(v132._0_16_,2);
            v54._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v45);
            v67._4_12_ = SUB1612(v132._0_16_,4);
            v67._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v54._0_16_,0));
            v78._6_10_ = SUB1610(v132._0_16_,6);
            v78._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v67._0_16_,0));
            v90._8_8_ = SUB168(v132._0_16_,8);
            v90._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v78._0_16_,0));
            v102._10_6_ = SUB166(v132._0_16_,10);
            v102._0_9_ = SUB169(v90._0_16_,0);
            v102[9] = SUB161(v47._0_16_,4);
            v114._12_4_ = SUB164(v132._0_16_,0xc);
            v114._0_11_ = SUB1611(v102._0_16_,0);
            v114[0xb] = SUB161(v47._0_16_,5);
            v126._14_2_ = SUB162(v132._0_16_,0xe);
            v126._0_13_ = SUB1613(v114._0_16_,0);
            v126[0xd] = SUB161(v47._0_16_,6);
            v138._0_15_ = SUB1615(v126._0_16_,0);
            v138[0xf] = SUB161(v47._0_16_,7);
            v30 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,v43,v54._0_2_ + ((v67._0_4_ as u32) >> 0x10) as i16 + ((v78._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v90._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v53[4]) + CONCAT11(SUB161(v47._0_16_,5),v53[5]) + CONCAT11(SUB161(v47._0_16_,6),v53[6]) + SUB162(v138._0_16_,0xe),0);
          }
          else {
            v30 = 0;
          }
          if !((&mut v43[0x22] < v40 && (v43 = &mut v43[0x10], v30 & 1 == 0))) {
            break;
          }
        }
      }
      v32 = (v41 as i64 + (v40 as i64 + -0x12) as i64) as *mut *const ();
      v46[0] = -(*v32 == 0x3a) & -(v32[2] == 0x2f);
      v46[1] = -(v32[1] == 0x3a) & -(v32[3] == 0x2f);
      v46[2] = -(v32[2] == 0x3a) & -(v32[4] == 0x2f);
      v46[3] = -(v32[3] == 0x3a) & -(v32[5] == 0x2f);
      v46[4] = -(v32[4] == 0x3a) & -(v32[6] == 0x2f);
      v46[5] = -(v32[5] == 0x3a) & -(v32[7] == 0x2f);
      v46[6] = -(v32[6] == 0x3a) & -(v32[8] == 0x2f);
      v46[7] = -(v32[7] == 0x3a) & -(v32[9] == 0x2f);
      v46[8] = -(v32[8] == 0x3a) & -(v32[10] == 0x2f);
      v46[9] = -(v32[9] == 0x3a) & -(v32[0xb] == 0x2f);
      v46[10] = -(v32[10] == 0x3a) & -(v32[0xc] == 0x2f);
      v46[0xb] = -(v32[0xb] == 0x3a) & -(v32[0xd] == 0x2f);
      v46[0xc] = -(v32[0xc] == 0x3a) & -(v32[0xe] == 0x2f);
      v46[0xd] = -(v32[0xd] == 0x3a) & -(v32[0xf] == 0x2f);
      v46[0xe] = -(v32[0xe] == 0x3a) & -(v32[0x10] == 0x2f);
      v46[0xf] = -(v32[0xf] == 0x3a) & -(v32[0x11] == 0x2f);
      v145._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v32[0x11] == 0x2f),CONCAT17(-(v32[0x10] == 0x2f),CONCAT16(-(v32[0xf] == 0x2f),CONCAT15(-(v32[0xe] == 0x2f),CONCAT14(-(v32[0xd] == 0x2f),CONCAT13(-(v32[0xc] == 0x2f),CONCAT12(-(v32[0xb] == 0x2f),CONCAT11(-(v32[10] == 0x2f),-(v32[9] == 0x2f)))))))))) << 0x38,1);
      v145[0] = NEON_umaxv(v46._0_16_,1);
      if SUB164(v145._0_16_,0) & 1 != 0 { // branch-flip
        v52 = v46[0] & dat_10774e810;
        v64[1] = v46[1] & dat_10774e811;
        v64[2] = v46[2] & dat_10774e812;
        v64[3] = v46[3] & dat_10774e813;
        v64[4] = v46[4] & dat_10774e814;
        v64[5] = v46[5] & dat_10774e815;
        v64[6] = v46[6] & dat_10774e816;
        v64[7] = v46[7] & dat_10774e817;
        v64[8] = v46[8] & dat_10774e818;
        v64[9] = v46[9] & dat_10774e819;
        v64[10] = v46[10] & dat_10774e81a;
        v64[0xb] = v46[0xb] & dat_10774e81b;
        v64[0xc] = v46[0xc] & dat_10774e81c;
        v64[0xd] = v46[0xd] & dat_10774e81d;
        v64[0xe] = v46[0xe] & dat_10774e81e;
        v64[0xf] = v46[0xf] & dat_10774e81f;
        v47._0_16_ = NEON_ext(v64._0_16_,v64._0_16_,8,1);
        v76._0_4_ = (v64[1] as u32) << 0x10;
        v76._5_11_ = SUB1611(v64._0_16_,5);
        v76[4] = v64[2];
        v89._7_9_ = SUB169(v64._0_16_,7);
        v89._0_6_ = SUB166(v76._0_16_,0);
        v89[6] = v64[3];
        v101._9_7_ = SUB167(v64._0_16_,9);
        v101._0_8_ = SUB168(v89._0_16_,0);
        v101[8] = v64[4];
        v113._11_5_ = SUB165(v64._0_16_,0xb);
        v113._0_10_ = SUB1610(v101._0_16_,0);
        v113[10] = v64[5];
        v125._13_3_ = SUB163(v64._0_16_,0xd);
        v125._0_12_ = SUB1612(v113._0_16_,0);
        v125[0xc] = v64[6];
        v137._0_14_ = SUB1614(v125._0_16_,0);
        v137[0xe] = v64[7];
        v137[0xf] = v64[0xf];
        v65._2_14_ = SUB1614(v137._0_16_,2);
        v65._0_2_ = CONCAT11(SUB161(v47._0_16_,0),v52);
        v77._4_12_ = SUB1612(v137._0_16_,4);
        v77._0_4_ = CONCAT13(SUB161(v47._0_16_,1),SUB163(v65._0_16_,0));
        v88._6_10_ = SUB1610(v137._0_16_,6);
        v88._0_6_ = CONCAT15(SUB161(v47._0_16_,2),SUB165(v77._0_16_,0));
        v100._8_8_ = SUB168(v137._0_16_,8);
        v100._0_8_ = CONCAT17(SUB161(v47._0_16_,3),SUB167(v88._0_16_,0));
        v107._10_6_ = SUB166(v137._0_16_,10);
        v107._0_9_ = SUB169(v100._0_16_,0);
        v107[9] = SUB161(v47._0_16_,4);
        v119._12_4_ = SUB164(v137._0_16_,0xc);
        v119._0_11_ = SUB1611(v107._0_16_,0);
        v119[0xb] = SUB161(v47._0_16_,5);
        v131._14_2_ = SUB162(v137._0_16_,0xe);
        v131._0_13_ = SUB1613(v119._0_16_,0);
        v131[0xd] = SUB161(v47._0_16_,6);
        v143._0_15_ = SUB1615(v131._0_16_,0);
        v143[0xf] = SUB161(v47._0_16_,7);
        if (v30 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0Cse8sEpx4w0MC_14delta_settings(&mut v20,(v40 as i64 + -0x12) as *mut *const (),v65._0_2_ + ((v77._0_4_ as u32) >> 0x10) as i16 + ((v88._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v100._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v47._0_16_,4),v64[4]) + CONCAT11(SUB161(v47._0_16_,5),v64[5]) + CONCAT11(SUB161(v47._0_16_,6),v64[6]) + SUB162(v143._0_16_,0xe),v30)) & 1 != 0 {
// label_104a5f33c:
          if 0 <= (v40 as i64) {
            /* kuna: unstructured goto to label_104a5f350 */ panic!("kuna: unstructured goto to label_104a5f350");
          }
          v28 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
// label_104a5f350:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = 1;
            v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut *const ();
            if !(v32 == core::ptr::null_mut__) {
              break;
            }
          }
          memcpy(v32,v41,v40 as u64);
          v23._0_8_ = v40;
          /* kuna: unstructured goto to label_104a5f7a0 */ panic!("kuna: unstructured goto to label_104a5f7a0");
        }
      }
      else if v30 & 1 != 0 {
        /* kuna: unstructured goto to label_104a5f33c */ panic!("kuna: unstructured goto to label_104a5f33c");
      }
    }
    else {
      v32 = (v40 as i64 + 1) as *mut *const ();
      v39 = v41;
      loop {
        if *(v39 as *mut i16) == 0x2f3a && *((v39 as i64 + 2) as *mut u8) == b'/' {
          /* kuna: unstructured goto to label_104a5f33c */ panic!("kuna: unstructured goto to label_104a5f33c");
        }
        v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i32;
        v32 = &mut v32[-1];
        if !((0x4 as *mut *const ()) <= v32) {
          break;
        }
      }
    }
  }
  else if (v40 == 0x3 as *mut *mut *mut *mut *mut *mut *mut i32 && (*(v41 as *mut i16) == 0x2f3a && *((v41 as i64 + 2) as *mut u8) == b'/')) {
    /* kuna: unstructured goto to label_104a5f350 */ panic!("kuna: unstructured goto to label_104a5f350");
  }
  v23._0_8_ = &mut v21 as *mut *mut *mut *mut *mut *mut *mut i32;
  v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  v23._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v22,0x109376255,v23);
  v40 = v220;
  v36 = v219;
  v41 = v22;
  v221 = 0;
  v22 = core::ptr::null_mut__;
  v220 = core::ptr::null_mut__;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v20,&mut v22,v219,v40);
  v32 = CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20))) as *mut *const ();
  if v32 != 0xffffffffffffffff as *mut *const () {
    v40 = CONCAT71(v213,v212) as *mut *mut *mut *mut *mut *mut *mut i32;
    v208 = v218;
    v5._1_7_ = v215;
    v5[0] = v214;
    v5._8_8_ = v216;
    v24 = v32;
    v206 = v40;
    if v41 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
    }
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&mut v20,&mut v24);
    v36 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings; // branch-flip
    if 2 <= v20 {
      if v20 != 2 {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
      v4 = CONCAT52(v211,CONCAT11(v210,v209));
      v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
      if CONCAT17(v212,v4) != 0 || CONCAT17(v214,v213) != 0x100000000000000 {
        v31 = v4 as u32;
        if (v31 & 0xfe != 0xfc && (((v31 & 0xff00ff00) >> 8 | (v31 & 0xff00ff) << 8) & 0xffc0 != 0xfe80)) {
          /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
        }
      }
    }
    else if v20 != 0 { // branch-flip
      if 0xa9 <= v209 { // branch-flip
        v31 = v210 as u32;
        if v209 != 0xa9 { // branch-flip
          if v209 == 0xac {
            /* kuna: unstructured goto to label_104a5f988 */ panic!("kuna: unstructured goto to label_104a5f988");
          }
          if v209 != 0xc0 {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
          if v31 != 0xa8 {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
        }
        else {
          v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
          if v31 != 0xfe {
            /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
          }
        }
      }
      else {
        v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
        if (v209 != 10 && (v209 != 0x7f)) {
          /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
        }
      }
    }
    else {
      v36 = v43;
      if CONCAT71(v215,v214) != 9 {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
      if *(CONCAT71(v213,v212) as *mut i64) != 0x736f686c61636f6c || *(&mut (CONCAT71(v213,v212) as *mut i64)[1] as *mut u8) != b't' {
        /* kuna: unstructured goto to label_104a5f76c */ panic!("kuna: unstructured goto to label_104a5f76c");
      }
    }
// label_104a5f6e4:
    v22 = core::ptr::null_mut__;
    v219 = 0x1 as *mut *const ();
    v220 = core::ptr::null_mut__;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = ((&mut v22 as u64) >> 0x18) as [u8; 5];
    v210 = ((&mut v22 as u64) >> 0x10) as u8;
    v209 = ((&mut v22 as u64) >> 8) as u8;
    v20 = &mut v22 as u8;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v40,v5._0_8_,&mut v20);
    if v26 != 0 {
      /* kuna: unstructured goto to label_104a5faec */ panic!("kuna: unstructured goto to label_104a5faec");
    }
    v205 = v220;
    v23._0_8_ = v22;
    v23._8_8_ = v219;
    loop {
      if v32 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v32,1);
      }
      v32 = v23._8_8_;
      v40 = v205;
// label_104a5f7a0:
      v221 = 0;
      v22 = core::ptr::null_mut__;
      v220 = core::ptr::null_mut__;
      __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v20,&mut v22,v32,v40);
      v36 = CONCAT53(v211,CONCAT12(v210,CONCAT11(v209,v20))) as *mut *const ();
      if v36 == 0xffffffffffffffff as *mut *const () {
        /* kuna: unstructured goto to label_104a5f938 */ panic!("kuna: unstructured goto to label_104a5f938");
      }
      v5._0_8_ = CONCAT71(v215,v214);
      v5._8_8_ = v216;
      v206 = CONCAT71(v213,v212) as *mut *mut *mut *mut *mut *mut *mut i32;
      v208 = v218;
      v207 = ((v217 as u64) >> 0x20) as u32;
      v30 = v207 as u64;
      v24 = v36;
      if v207 == 0 {
        if v206 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a5f978 */ panic!("kuna: unstructured goto to label_104a5f978");
        }
        /* kuna: unstructured goto to label_104a5f95c */ panic!("kuna: unstructured goto to label_104a5f95c");
      }
      if v5._0_8_ <= v30 { // branch-flip
        if (v5._0_8_ == v30 && (v206 != core::ptr::null_mut__)) {
// label_104a5f818:
          if v207 != 4 { // branch-flip
            if v207 == 5 {
              v26 = memcmp(v206,_httpscustom_provider_base_URL_must_use_HTTP_or_HTTPScustom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,5);
              if v26 == 0 {
                /* kuna: unstructured goto to label_104a5f854 */ panic!("kuna: unstructured goto to label_104a5f854");
              }
            }
// label_104a5f95c:
            v27 = _custom_provider_base_URL_must_use_HTTP_or_HTTPScustom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
            v28 = 0x2f;
          }
          else {
            if *(v206 as *mut i32) != 0x70747468 {
              /* kuna: unstructured goto to label_104a5f95c */ panic!("kuna: unstructured goto to label_104a5f95c");
            }
// label_104a5f854:
            __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&mut v20,&mut v24);
            if v20 != 0xff { // branch-flip
              if (SUB168(__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8username(&mut v24),8) != 0 || (__RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8password(&mut v24) != 0)) {
                v27 = _custom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x3a;
              }
              else if __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url5query(&mut v24) != 0 { // branch-flip
                v27 = _custom_provider_base_URL_must_not_include_a_querycustom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x31;
              }
              else {
                if __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8fragment(&mut v24) == 0 {
                  v47._0_16_ = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&mut v24);
                  v42 = SUB168(v47._0_16_,0);
                  v41 = 0x1 as *mut *mut *mut *mut *mut *mut *mut i32;
                  v39 = SUB168(v47._0_16_,8);
                  /* kuna: unstructured goto to label_104a5f8c4 */ panic!("kuna: unstructured goto to label_104a5f8c4");
                }
                v27 = _custom_provider_base_URL_must_not_include_a_fragmentcustom_provider_base_URL_must_not_include_user_informationcustom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
                v28 = 0x34;
              }
            }
            else {
              v27 = _custom_provider_base_URL_must_include_a_hostEnvironment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_;
              v28 = 0x2c;
            }
          }
          v28 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(v27,v28);
          *a0 = 0xffffffffffffffff;
          a0[1] = v28;
          /* kuna: unstructured goto to label_104a5fb80 */ panic!("kuna: unstructured goto to label_104a5fb80");
        }
      }
      else if 0xbf < *((v206 as i64 + v30) as *mut u8) {
        /* kuna: unstructured goto to label_104a5f818 */ panic!("kuna: unstructured goto to label_104a5f818");
      }
// label_104a5f978:
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v206,v5._0_8_,0,v30,0x109875408);
      v31 = v35;
// label_104a5f988:
      v36 = v43;
      if v31 & 0xf0 == 0x10 {
        /* kuna: unstructured goto to label_104a5f6e4 */ panic!("kuna: unstructured goto to label_104a5f6e4");
      }
// label_104a5f76c:
      v211 = ((&mut v21 as u64) >> 0x18) as [u8; 5];
      v210 = ((&mut v21 as u64) >> 0x10) as u8;
      v209 = ((&mut v21 as u64) >> 8) as u8;
      v20 = &mut v21 as u8;
      v213 = ((v36 as u64) >> 8) as [u8; 7];
      v212 = SUB81(v36,0);
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v23,0x10937afd8,&mut v20);
      v43 = v36;
    }
  }
  v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v212,_custom_provider_base_URL_is_invalid_,0x23);
  *a0 = 0xffffffffffffffff;
  a0[1] = v28;
  if v41 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1); // return-dupe
  return;
  loop {
    v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-1];
    v156 = *v36 as u8;
    v31 = v156 as u32;
    if v156 <= -1 {
      v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-2];
      v2 = *v36 as u8;
      if -0x40 <= v2 as u8 { // branch-flip
        v31 = (v2 as u8) as i32 & 0x1f;
      }
      else {
        v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-3];
        v3 = *v36 as u8;
        if 0xc0 <= (v3 as u8) { // branch-flip
          v31 = (v3 as u8) as i32 & 0xf;
        }
        else {
          v36 = &mut ((v42 as i64 + v40 as i64) as *mut *const ())[-4];
          v31 = v3 & 0x3f | (*v36 as u8 & 7) << 6;
        }
        v31 = v2 & 0x3f | v31 << 6;
      }
      v31 = v156 as i32 & 0x3f | v31 << 6;
    }
    v39 = &mut v36[-(v42 as i64)] as *mut *mut *mut *mut *mut *mut *mut i32;
    if v31 != 0x2f {
      break;
    }
// label_104a5f8c4:
    v40 = v39;
    if v40 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5fa08 */ panic!("kuna: unstructured goto to label_104a5fa08");
    }
  }
  if 0 <= (v40 as i64) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut *mut *mut *mut *mut *mut *mut i32;
    v28 = 1;
    if v41 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a5f930 */ panic!("kuna: unstructured goto to label_104a5f930");
    }
    memcpy(v41,v42,v40 as u64);
// label_104a5fa08:
    __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8set_path(&mut v24,v41,v40);
    v22 = core::ptr::null_mut__;
    v219 = 0x1 as *mut *const ();
    v220 = core::ptr::null_mut__;
    v215 = 0x600000;
    v214 = 0x20;
    v211 = ((&mut v22 as u64) >> 0x18) as [u8; 5];
    v210 = ((&mut v22 as u64) >> 0x10) as u8;
    v209 = ((&mut v22 as u64) >> 8) as u8;
    v20 = &mut v22 as u8;
    v213 = 0x1098754;
    v212 = 0xd8;
    v26 = __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v206,v5._0_8_,&mut v20);
    if v26 != 0 {
      /* kuna: unstructured goto to label_104a5faec */ panic!("kuna: unstructured goto to label_104a5faec");
    }
    v42 = 0x1 as *mut ();
    v39 = v220;
    loop {
      v34 = v39;
      v36 = v219;
      v29 = v22;
      if v34 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104a5fb58 */ panic!("kuna: unstructured goto to label_104a5fb58");
      }
      v37 = &mut (&mut v219[v34 as i64])[-1];
      v31 = (*v37 as u8) as u32;
      if (v31 as i32) <= -1 {
        v37 = &mut (&mut v219[v34 as i64])[-2];
        v2 = *v37 as u8;
        if -0x40 <= v2 as u8 { // branch-flip
          v38 = (v2 as u8) as i32 & 0x1f;
        }
        else {
          v37 = &mut (&mut v219[v34 as i64])[-3];
          v3 = *v37 as u8;
          if 0xc0 <= (v3 as u8) { // branch-flip
            v38 = (v3 as u8) as i32 & 0xf;
          }
          else {
            v37 = &mut (&mut v219[v34 as i64])[-4];
            v38 = v3 & 0x3f | (*v37 as u8 & 7) << 6;
          }
          v38 = v2 & 0x3f | v38 << 6;
        }
        v31 = v31 & 0x3f | v38 << 6;
      }
      v39 = &mut v37[-(v219 as i64)] as *mut *mut *mut *mut *mut *mut *mut i32;
      if !(v31 == 0x2f) {
        break;
      }
    }
    if 0 <= (v34 as i64) {
      /* kuna: unstructured goto to label_104a5fb10 */ panic!("kuna: unstructured goto to label_104a5fb10");
    }
    v28 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v34);
// label_104a5faec:
      v47._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b4c54,0x37,&mut v25,0x109875458,0x109875508);
      v29 = SUB168(v47._0_16_,8);
      v36 = SUB168(v47._0_16_,0);
      v34 = v33;
// label_104a5fb10:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v34,1) as *mut ();
      v28 = 1;
      if !(v42 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v42,v36,v34 as u64);
// label_104a5fb58:
    *a0 = v34 as u64;
    a0[1] = v42 as u64;
    a0[2] = v34 as u64;
    if v29 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v29,1);
    }
    if v40 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v40,1);
    }
// label_104a5fb80:
    v36 = v32;
    if v24 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v206,v24,1);
    }
  }
  else {
    v28 = 0;
// label_104a5f930:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v28,v40);
// label_104a5f938:
    v28 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCs3N5aYKVk5GD_3url6parser10ParseErrorNtB3_8StdError11ext_contextReECse8sEpx4w0MC_14delta_settings(v212,_custom_provider_base_URL_is_invalid_,0x23);
    *a0 = 0xffffffffffffffff;
    a0[1] = v28;
    v36 = v32;
  }
  if v23._0_8_ == core::ptr::null_mut__ {
    return;
  }
  v41 = v23._0_8_;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v41,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5fbc8; symbol: __RNvCse8sEpx4w0MC_14delta_settings36validate_runner_environment_variable
// Demangled: delta_settings::validate_runner_environment_variable
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings36validate_runner_environment_variable(mut a0: *mut u8, mut a1: i64, mut a2: *mut u8, mut a3: u64) -> u64 // return-dupe x2
{
  let mut v1: u8; // w10 | w8
  let mut v2: *mut u8; // x2
  
  if a1 == 0 {
    return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,0x74); // tail-call, return-dupe
  }
  v1 = *a0;
  if 0x1a <= v1 as u32 - 0x41 {
    if 0x61 <= v1 { // branch-flip
      if 0x7b <= v1 {
        return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,0x74);
      }
    }
    else if v1 != 0x5f {
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,0x74);
    }
  }
  loop {
    a0 = &mut a0[1];
    a1 -= 1;
    if a1 == 0 {
      if 0x10 <= a3 { // branch-flip
        if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0,a2,a3) != 1 {
          return 0;
        }
      }
      else {
        if a3 == 0 {
          return 0;
        }
        while  {
          v2 = &mut a2[1];
          *a2 != b'\0'
        } {
          a3 -= 1;
          a2 = v2;
          if a3 == 0 {
            return 0;
          }
        }
      }
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_Environment_variable_values_cannot_contain_a_NUL_character_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,0x3b); // tail-call
    }
    v1 = *a0;
    if !((v1 == 0x5f || 0xfffffff5 < v1 as u32 - 0x3a) || 0xffffffe5 < (v1 & 0xffffffdf) - 0x5b) {
      break;
    }
  }
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_Environment_variable_names_must_start_with_a_letter_or_underscore_and_contain_only_letters__digits__and_underscores_called__Result::unwrap____on_an__Err__valueacceptaccept_charsetaccept_encodingaccept_languageaccept_rangesaccess_control_allow_credentialsaccess_control_allow_headersaccess_control_allow_methodsaccess_control_allow_originaccess_control_expose_headersaccess_control_max_ageaccess_control_request_headersaccess_control_request_methodageallowalt_svcauthorizationcache_controlcache_statuscdn_cache_controlconnectioncontent_dispositioncontent_lengthcontent_rangecontent_security_policycontent_security_policy_report_onlycontent_typecookiedntexpectexpiresforwardedif_modified_sinceif_none_matchif_unmodified_sincelast_modifiedmax_forwardsoriginpragmaproxy_authenticateproxy_authorizationpublic_key_pinspublic_key_pins_report_onlyrangerefererreferrer_policyrefreshretry_aftersec_websocket_acceptsec_websocket_extensionssec_websocket_keysec_websocket_protocolsec_websocket_versionserverset_cookiestrict_transport_securitytetrailertransfer_encodinguser_agentupgradeupgrade_insecure_requestsviawarningx_content_type_optionsx_dns_prefetch_controlx_frame_optionscustom_provider_name_must_not_be_empty_,0x74);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5fc9c; symbol: __RNvCse8sEpx4w0MC_14delta_settings7current
// Demangled: delta_settings::current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings7current(mut a0: u64)
{
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBN_(a0,0x109875420); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5fca8; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings10hide_model
// Demangled: <delta_settings::ModelPickerSettings>::hide_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings10hide_model(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: *mut (); // x22
  let mut v2: *mut (); // x21
  let mut v3: i64; // x25
  let mut v4: u64; // x23
  let mut v5: u64; // x24
  let mut v6: *mut (); // x0
  let mut v7: *mut i64; // x8
  let mut v8: i64; // q0 | x26
  let mut v9: i64; // d1 | x27
  let mut v10: *mut u64; // x28
  let mut v11: i64; // q1
  
  v8 = *((a0 as i64 + 0x20) as *mut i64);
  v3 = *((a0 as i64 + 0x28) as *mut i64);
  if v3 != 0 {
    v9 = v3 * 0x30;
    v1 = a1[1] as *mut ();
    v4 = a1[2];
    v2 = a1[4] as *mut ();
    v5 = a1[5];
    v10 = (v8 + 0x20) as *mut u64;
    loop {
      if (((v10[-2] == v4 && (v6 = v10[-3] as *mut (), memcmp(v6,v1,v4) == 0)) && (v10[1] == v5)) && (v6 = *v10 as *mut (), memcmp(v6,v2,v5) == 0)) {
        if *a1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a1,1);
        }
        if a1[3] == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1[3],1); // tail-call
        return;
      }
      v10 = &mut v10[6];
      v9 -= 0x30;
      if !(v9 != 0) {
        break;
      }
    }
  }
  if v3 == *((a0 as i64 + 0x18) as *mut i64) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE8grow_oneBO_((a0 as i64 + 0x18) as *mut i64);
    v8 = *((a0 as i64 + 0x20) as *mut i64);
  }
  v7 = (v8 + v3 * 0x30) as *mut i64;
  v8 = a1[1];
  v9 = a1[2];
  v11 = a1[3];
  *v7 = *a1;
  v7[1] = v8;
  v7[2] = v9;
  v7[3] = v11;
  v8 = a1[5];
  v7[4] = a1[4];
  v7[5] = v8;
  *((a0 as i64 + 0x28) as *mut i64) = v3 + 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5fdcc; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings10show_model
// Demangled: <delta_settings::ModelPickerSettings>::show_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings10show_model(mut a0: i64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x18 | x1
  
  v1 = a1;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE6retainNCNvMs7_BH_NtBH_19ModelPickerSettings19remove_custom_models0_0EBH_(a0 + 0x18,&mut v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5fdf4; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings12add_favorite
// Demangled: <delta_settings::ModelPickerSettings>::add_favorite
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings12add_favorite(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: *mut (); // x22
  let mut v2: *mut (); // x21
  let mut v3: i64; // x25
  let mut v4: u64; // x23
  let mut v5: u64; // x24
  let mut v6: *mut (); // x0
  let mut v7: *mut i64; // x8
  let mut v8: i64; // q0 | x26
  let mut v9: i64; // d1 | x27
  let mut v10: *mut u64; // x28
  let mut v11: i64; // q1
  
  v8 = a0[1];
  v3 = a0[2];
  if v3 != 0 {
    v9 = v3 * 0x30;
    v1 = a1[1] as *mut ();
    v4 = a1[2];
    v2 = a1[4] as *mut ();
    v5 = a1[5];
    v10 = (v8 + 0x20) as *mut u64;
    loop {
      if (((v10[-2] == v4 && (v6 = v10[-3] as *mut (), memcmp(v6,v1,v4) == 0)) && (v10[1] == v5)) && (v6 = *v10 as *mut (), memcmp(v6,v2,v5) == 0)) {
        if *a1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a1,1);
        }
        if a1[3] == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1[3],1); // tail-call
        return;
      }
      v10 = &mut v10[6];
      v9 -= 0x30;
      if !(v9 != 0) {
        break;
      }
    }
  }
  if v3 == *a0 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE8grow_oneBO_(a0);
    v8 = a0[1];
  }
  v7 = (v8 + v3 * 0x30) as *mut i64;
  v8 = a1[1];
  v9 = a1[2];
  v11 = a1[3];
  *v7 = *a1;
  v7[1] = v8;
  v7[2] = v9;
  v7[3] = v11;
  v8 = a1[5];
  v7[4] = a1[4];
  v7[5] = v8;
  a0[2] = v3 + 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ff18; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings15remove_favorite
// Demangled: <delta_settings::ModelPickerSettings>::remove_favorite
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings15remove_favorite(mut a0: u64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x18 | x1
  
  v1 = a1;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE6retainNCNvMs7_BH_NtBH_19ModelPickerSettings19remove_custom_models0_0EBH_(a0,&mut v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a5ff3c; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings16add_custom_model
// Demangled: <delta_settings::ModelPickerSettings>::add_custom_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings16add_custom_model(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: *mut (); // x22
  let mut v2: *mut (); // x21
  let mut v3: i64; // x25
  let mut v4: u64; // x23
  let mut v5: u64; // x24
  let mut v6: *mut (); // x0
  let mut v7: *mut i64; // x8
  let mut v8: i64; // q0 | x26
  let mut v9: i64; // d1 | x27
  let mut v10: *mut u64; // x28
  let mut v11: i64; // q1
  
  v8 = *((a0 as i64 + 0x38) as *mut i64);
  v3 = *((a0 as i64 + 0x40) as *mut i64);
  if v3 != 0 {
    v9 = v3 * 0x30;
    v1 = a1[1] as *mut ();
    v4 = a1[2];
    v2 = a1[4] as *mut ();
    v5 = a1[5];
    v10 = (v8 + 0x20) as *mut u64;
    loop {
      if (((v10[-2] == v4 && (v6 = v10[-3] as *mut (), memcmp(v6,v1,v4) == 0)) && (v10[1] == v5)) && (v6 = *v10 as *mut (), memcmp(v6,v2,v5) == 0)) {
        if *a1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a1,1);
        }
        if a1[3] == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,a1[3],1); // tail-call
        return;
      }
      v10 = &mut v10[6];
      v9 -= 0x30;
      if !(v9 != 0) {
        break;
      }
    }
  }
  if v3 == *((a0 as i64 + 0x30) as *mut i64) {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE8grow_oneBO_((a0 as i64 + 0x30) as *mut i64);
    v8 = *((a0 as i64 + 0x38) as *mut i64);
  }
  v7 = (v8 + v3 * 0x30) as *mut i64;
  v8 = a1[1];
  v9 = a1[2];
  v11 = a1[3];
  *v7 = *a1;
  v7[1] = v8;
  v7[2] = v9;
  v7[3] = v11;
  v8 = a1[5];
  v7[4] = a1[4];
  v7[5] = v8;
  *((a0 as i64 + 0x40) as *mut i64) = v3 + 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60060; symbol: __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings19remove_custom_model
// Demangled: <delta_settings::ModelPickerSettings>::remove_custom_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_Cse8sEpx4w0MC_14delta_settingsNtB5_19ModelPickerSettings19remove_custom_model(mut a0: i64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x28 | x1
  
  v1 = a1;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE6retainNCNvMs7_BH_NtBH_19ModelPickerSettings19remove_custom_models0_0EBH_(a0 + 0x30,&mut v1);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE6retainNCNvMs7_BH_NtBH_19ModelPickerSettings19remove_custom_models0_0EBH_(a0,&mut v1);
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierE6retainNCNvMs7_BH_NtBH_19ModelPickerSettings19remove_custom_models0_0EBH_(a0 + 0x18,&mut v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a600ac; symbol: __RNvMsb_Cse8sEpx4w0MC_14delta_settingsNtB5_24ModelPreferencesSettings11is_expanded
// Demangled: <delta_settings::ModelPreferencesSettings>::is_expanded
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_Cse8sEpx4w0MC_14delta_settingsNtB5_24ModelPreferencesSettings11is_expanded(mut a0: *mut (), mut a1: *mut (), mut a2: u64) -> u64
{
  let mut v1: *mut (); // x0
  let mut v2: i64; // x21
  let mut v3: *mut u64; // x22
  
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return 0;
  }
  v2 = *((a0 as i64 + 0x10) as *mut i64) * 0x18;
  v3 = (*((a0 as i64 + 8) as *mut i64) + 0x10) as *mut u64;
  while  {
    (*v3 != a2 || (v1 = v3[-1] as *mut (), memcmp(v1,a1,a2) != 0))
  } {
    v3 = &mut v3[3];
    v2 -= 0x18;
    if v2 == 0 {
      return 0;
    }
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a6013c; symbol: __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override
// Demangled: <delta_settings::DiffColorScheme>::palette_override
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cse8sEpx4w0MC_14delta_settingsNtB5_15DiffColorScheme16palette_override(mut a0: *mut u32, mut a1: i32, mut a2: *mut (), mut a3: u64, mut a4: *mut ())
{
  let mut v1: *mut i64; // x21
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x80 | x8
  let mut v4: u64; // x0 | x13 | x26
  let mut v5: *mut (); // x1
  let mut v6: u8; // b8 | d8 | h8 | s8 | w8
  let mut v7: u32; // w9
  let mut v8: i64; // x23 | x9
  let mut v9: u64; // x10 | x27
  let mut v10: i64; // x11 | x21
  let mut v11: u64; // x12 | x24
  let mut v12: i64; // x14 | x28
  let mut v13: [u8; 16]; // q0
  let mut v14: u64; // d1
  let mut v15: u64; // q1
  let mut v16: u64; // d2 | d9 | q0
  let mut v17: u8; // h9
  let mut v18: u8; // s9
  let mut v19: u8; // s9
  let mut v20: u8; // d9
  let mut v21: u8; // d9
  let mut v22: u8; // d9
  let mut v23: u8; // d9
  let mut v24: i64; // stack - 0x78 | x9
  
  if a1 != 0 { // branch-flip
    v7 = 0;
    if *((a4 as i64 + 0x408) as *mut i64) != 0 {
      v8 = 0;
      v9 = *((a4 as i64 + 0x3f8) as *mut u64);
      v10 = *((a4 as i64 + 0x3f0) as *mut i64);
      v13 = ZEXT816(0x4b4b4b4b4b4b4b4b);
      v11 = v9 & 0x96d6934e0a865f8e;
      v16 = *((v10 + v11) as *mut u64);
      v4 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v13,1)),-(v16 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
// label_104a601b4:
      loop {
        if v4 == 0 {
          /* kuna: unstructured goto to label_104a601e8 */ panic!("kuna: unstructured goto to label_104a601e8");
        }
        v2 = (v4 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v4 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v12 = v10 + (v11 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x20;
        if *((v12 + -0x18) as *mut i64) == -0x69296cb1f579a072 && *((v12 + -0x20) as *mut i64) == -0x40a64ff8c024039 {
          v1 = *((v12 + -0x10) as *mut *mut i64);
          (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v1);
          if v24 != -0x69296cb1f579a072 || v3 != -0x40a64ff8c024039 {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          if v1[3] != 0 {
            v4 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECse8sEpx4w0MC_14delta_settings(&mut v1[4],a2,a3);
            v8 = 0;
            v10 = *v1;
            v11 = v1[1];
            v6 = (v4 >> 0x39) as u8;
            loop {
              v4 &= v11;
              v16 = *((v10 + v4) as *mut u64);
              v17 = ((v16 as u64) >> 8) as u8;
              v18 = ((v16 as u64) >> 0x10) as u8;
              v19 = ((v16 as u64) >> 0x18) as u8;
              v20 = ((v16 as u64) >> 0x20) as u8;
              v21 = ((v16 as u64) >> 0x28) as u8;
              v22 = ((v16 as u64) >> 0x30) as u8;
              v23 = ((v16 as u64) >> 0x38) as u8;
              v9 = CONCAT17(-(v23 == v6),CONCAT16(-(v22 == v6),CONCAT15(-(v21 == v6),CONCAT14(-(v20 == v6),CONCAT13(-(v19 == v6),CONCAT12(-(v18 == v6),CONCAT11(-(v17 == v6),-(v16 as u8 == v6)))))))) & 0x8080808080808080;
              while v9 != 0 {
                v2 = (v9 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v9 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v12 = v10 + (v4 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v11) * -0x98;
                if (a3 == *((v12 + -0x88) as *mut u64) && (v5 = *((v12 + -0x90) as *mut *mut ()), memcmp(a2,v5,a3) == 0)) {
                  v16 = *((v12 + -0x38) as *mut u64);
                  v14 = *((v12 + -0x30) as *mut u64);
                  v15 = *((v12 + -0x28) as *mut u64);
                  *(&mut a0[0x11] as *mut u64) = *((v12 + -0x40) as *mut u64);
                  *(&mut a0[0x13] as *mut u64) = v16;
                  *(&mut a0[0x15] as *mut u64) = v14;
                  *(&mut a0[0x17] as *mut u64) = v15;
                  v16 = *((v12 + -0x18) as *mut u64);
                  v14 = *((v12 + -0x10) as *mut u64);
                  v15 = *((v12 + -8) as *mut u64);
                  *(&mut a0[0x19] as *mut u64) = *((v12 + -0x20) as *mut u64);
                  *(&mut a0[0x1b] as *mut u64) = v16;
                  *(&mut a0[0x1d] as *mut u64) = v14;
                  *(&mut a0[0x1f] as *mut u64) = v15;
                  v16 = *((v12 + -0x78) as *mut u64);
                  v14 = *((v12 + -0x70) as *mut u64);
                  v15 = *((v12 + -0x68) as *mut u64);
                  *(&mut a0[1] as *mut u64) = *((v12 + -0x80) as *mut u64);
                  *(&mut a0[3] as *mut u64) = v16;
                  *(&mut a0[5] as *mut u64) = v14;
                  *(&mut a0[7] as *mut u64) = v15;
                  v16 = *((v12 + -0x58) as *mut u64);
                  v14 = *((v12 + -0x50) as *mut u64);
                  v15 = *((v12 + -0x48) as *mut u64);
                  *(&mut a0[9] as *mut u64) = *((v12 + -0x60) as *mut u64);
                  *(&mut a0[0xb] as *mut u64) = v16;
                  v7 = 1;
                  *(&mut a0[0xd] as *mut u64) = v14;
                  *(&mut a0[0xf] as *mut u64) = v15;
                  /* kuna: unstructured goto to label_104a60304 */ panic!("kuna: unstructured goto to label_104a60304");
                }
                v9 = v9 - 1 & v9;
              }
              if NEON_umaxv(CONCAT17(-(v23 == 0xff),CONCAT16(-(v22 == 0xff),CONCAT15(-(v21 == 0xff),CONCAT14(-(v20 == 0xff),CONCAT13(-(v19 == 0xff),CONCAT12(-(v18 == 0xff),CONCAT11(-(v17 == 0xff),-(v16 as u8 == 0xff)))))))),1) & 1 != 0 {
                break;
              }
              v8 += 8;
              v4 += v8;
            }
            /* kuna: unstructured goto to label_104a60300 */ panic!("kuna: unstructured goto to label_104a60300");
          }
          v7 = 0;
          break;
        }
        v4 = v4 - 1 & v4;
      }
    }
  }
  else {
// label_104a60300:
    v7 = 0;
  }
// label_104a60304:
  *a0 = v7;
  return;
// label_104a601e8:
  if NEON_umaxv(CONCAT17(-(((v16 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v16 as u64) >> 8) as u8 == 0xff),-(v16 as u8 == 0xff)))))))),1) & 1 == 0 {
    v8 += 8;
    v11 = v11 + v8 & v9;
    v16 = *((v10 + v11) as *mut u64);
    v4 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v13,1)),-(v16 as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_104a601b4 */ panic!("kuna: unstructured goto to label_104a601b4");
  }
  /* kuna: unstructured goto to label_104a60300 */ panic!("kuna: unstructured goto to label_104a60300");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60380; symbol: __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings13font_features
// Demangled: <delta_settings::PortableSettings>::font_features
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings13font_features(mut a0: *mut ())
{
  let mut v1: *mut u64; // x0
  
  if *((a0 as i64 + 0x1ca) as *mut u8) & 1 == 0 {
    __RNvMNtNtCsknDSj2gI8Pz_4gpui11text_system13font_featuresNtB2_12FontFeatures17disable_ligatures(); // tail-call
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
  if v1 != core::ptr::null_mut__ {
    *v1 = 1;
    v1[1] = 1;
    v1[2] = 0;
    v1[3] = 8;
    v1[4] = 0;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a603d8; symbol: __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings25preferred_worktree_branch
// Demangled: <delta_settings::PortableSettings>::preferred_worktree_branch
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings25preferred_worktree_branch(mut a0: *mut (), mut a1: u64, mut a2: u64) -> [u8; 16]
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x27 | x8
  let mut v3: u64; // stack - 0x98 | x2 | x22 | x8
  let mut v4: u64; // x8
  let mut v5: u16; // tmp
  let mut v6: *mut (); // stack - 0xa0 | x19
  let mut v7: *mut i64; // x23
  let mut v8: i64; // stack - 0x90 | x1
  let mut v9: i64; // stack - 0xa8 | x1
  let mut v10: i32; // w0
  let mut v11: [u8; 16]; // x19 | x1:x0 | x20
  let mut v12: i64; // x27 | x28 | x8
  let mut v13: i64; // x1 | x20
  let mut v14: i64; // x0 | x19 | x21
  let mut v15: *mut i64; // x23
  let mut v16: u64; // x24 | x25
  let mut v17: i64; // x26
  let mut v18: *mut (); // stack - 0xa0 | x19
  let mut v19: u64; // stack - 0x98 | x22
  let mut v20: u64; // stack - 0x88
  let mut v21: i64; // stack - 0x78 | x1
  let mut v22: u64; // stack - 0x70
  
  __RNvNtCs3D23YHuNlAj_7deltadb6remote20normalize_git_remote(&mut v8,a1,a2);
  __RNvMs2_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_19NormalizedGitRemote3key(&mut v9,&mut v8);
  v13 = *((a0 as i64 + 0x178) as *mut i64);
  if v13 != 0 {
    v6 = v18;
    v14 = *((a0 as i64 + 0x180) as *mut i64);
    loop {
      v5 = *((v13 + 0x21a) as *mut u16);
      v17 = v5 as u64 * 0x18;
      v16 = 0xffffffffffffffff;
      v12 = v13 + 8;
      v7 = (v13 + 0x108) as *mut i64;
      loop {
        v15 = v7;
        if v17 == 0 {
          v16 = v5 as u64;
          /* kuna: unstructured goto to label_104a6049c */ panic!("kuna: unstructured goto to label_104a6049c");
        }
        v2 = v12 + 0x18;
        v4 = *((v12 + 0x10) as *mut u64);
        v3 = v19;
        if v4 <= v19 {
          v3 = v4;
        }
        v10 = memcmp(v6,*((v12 + 8) as *mut *mut ()),v3);
        v12 = v19 - v4;
        if v10 != 0 {
          v12 = v10 as i64;
        }
        v1 = 0 < v12;
        if v12 <= -1 {
          v1 = 0xff;
        }
        v16 += 1;
        v17 -= 0x18;
        v12 = v2;
        v7 = &mut v15[3];
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        break;
      }
// label_104a6049c:
      if v14 == 0 {
        /* kuna: unstructured goto to label_104a604cc */ panic!("kuna: unstructured goto to label_104a604cc");
      }
      v13 = *((v13 + v16 * 8 + 0x220) as *mut i64);
      v14 -= 1;
    }
    if v15[1] != -1 {
      v14 = v15[2];
      v13 = v15[3];
      /* kuna: unstructured goto to label_104a604c4 */ panic!("kuna: unstructured goto to label_104a604c4");
    }
  }
// label_104a604cc:
  v14 = 0;
// label_104a604c4:
  if v9 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v9,1);
  }
  if v21 != -1 && v21 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v21,1);
  }
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v8,1);
  }
  v11._8_8_ = v13;
  v11._0_8_ = v14;
  return v11._0_16_;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a6053c; symbol: __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings28model_access_organization_id
// Demangled: <delta_settings::PortableSettings>::model_access_organization_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings28model_access_organization_id(mut a0: *mut (), mut a1: *mut (), mut a2: u64) -> u64 // early-return
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x24 | x27 | x8
  let mut v3: u64; // x19 | x2 | x8
  let mut v4: u64; // x8
  let mut v5: u16; // tmp
  let mut v6: i32; // w0
  let mut v7: i64; // x27 | x28 | x8
  let mut v8: i64; // x21
  let mut v9: i64; // x22
  let mut v10: u64; // x23 | x25
  let mut v11: i64; // x24
  let mut v12: i64; // x26
  
  v8 = *((a0 as i64 + 0x160) as *mut i64);
  if v8 == 0 {
    return 0;
  }
  v9 = *((a0 as i64 + 0x168) as *mut i64);
  loop {
    v5 = *((v8 + 0x21a) as *mut u16);
    v12 = v5 as u64 * 0x18;
    v10 = 0xffffffffffffffff;
    v7 = v8 + 8;
    v2 = v8 + 0x108;
    loop {
      v11 = v2;
      if v12 == 0 {
        v10 = v5 as u64;
        /* kuna: unstructured goto to label_104a605e0 */ panic!("kuna: unstructured goto to label_104a605e0");
      }
      v2 = v7 + 0x18;
      v4 = *((v7 + 0x10) as *mut u64);
      v3 = a2;
      if v4 <= a2 {
        v3 = v4;
      }
      v6 = memcmp(a1,*((v7 + 8) as *mut *mut ()),v3);
      v7 = a2 - v4;
      if v6 != 0 {
        v7 = v6 as i64;
      }
      v1 = 0 < v7;
      if v7 <= -1 {
        v1 = 0xff;
      }
      v10 += 1;
      v12 -= 0x18;
      v7 = v2;
      v2 = v11 + 0x18;
      if !(v1 == 0x1) {
        break;
      }
    }
    if v1 == b'\0' {
      return *((v11 + 0x10) as *mut u64);
    }
// label_104a605e0:
    if v9 == 0 {
      return 0;
    }
    v8 = *((v8 + v10 * 8 + 0x220) as *mut i64);
    v9 -= 1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a6061c; symbol: __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings29set_preferred_worktree_branch
// Demangled: <delta_settings::PortableSettings>::set_preferred_worktree_branch
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings29set_preferred_worktree_branch(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut i64) // return-dupe x2
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut (); // stack - 0x78 | stack - 0x80 | stack - 0xc0 | x8 | x9
  let mut v3: i64; // x19 | x8
  let mut v4: u64; // stack - 0xa0 | x2 | x21 | x24 | x8
  let mut v5: u64; // x8
  let mut v6: u16; // w26 | w27
  let mut v7: u64; // stack - 0x98 | stack - 0xb0 | stack - 0xb8 | x1 | x8 | x9
  let mut v8: u64; // stack - 0xb0 | stack - 0xb8 | x1 | x8
  let mut v9: i32; // w0
  let mut v10: *mut i64; // x0 | x19 | x25
  let mut v11: i64; // q0 | x1 | x21 | x22 | x23 | x24 | x8
  let mut v12: i64; // x19 | x23 | x28 | x8
  let mut v13: u64; // stack - 0x88 | x19 | x24 | x26 | x27
  let mut v14: *mut (); // stack - 0x78 | stack - 0x90 | stack - 0xa8 | x20 | x22 | x25
  let mut v15: *mut i64; // x25
  let mut v16: *mut (); // stack - 0x68 | stack - 0x80 | x26 | x27
  let mut v17: i64; // x22 | x23 | x24 | x28
  let mut v18: i64; // x27 | x28
  let mut v19: i64; // stack - 0xb8 | x8 | x9
  let mut v20: *mut (); // stack - 0xa8 | x20 | x22
  let mut v21: u64; // stack - 0xa0 | x21 | x24
  let mut v22: *mut (); // stack - 0x78 | stack - 0x90 | stack - 0xa8 | x20 | x22 | x25
  let mut v23: u64; // stack - 0x88 | stack - 0xa0 | x19 | x21 | x24
  let mut v24: *mut (); // stack - 0x78 | stack - 0x80 | stack - 0xc0 | x1 | x26 | x8 | x9
  let mut v25: *mut (); // stack - 0x78 | stack - 0x80 | stack - 0x90 | stack - 0xc0 | x25 | x8 | x9
  let mut v26: u64; // stack - 0x70
  let mut v27: *mut (); // stack - 0x68 | stack - 0x80 | x26 | x27
  
  __RNvNtCs3D23YHuNlAj_7deltadb6remote20normalize_git_remote(&mut v7,a1,a2);
  __RNvMs2_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_19NormalizedGitRemote3key(&mut v8,&mut v7);
  if v24 != 0xffffffffffffffff as *mut () && v24 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v24,1);
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v7,1);
  }
  v14 = v20;
  if *a3 == -1 {
    v11 = *((a0 as i64 + 0x178) as *mut i64);
    if v11 != 0 {
      v19 = *((a0 as i64 + 0x180) as *mut i64);
      v17 = v11;
      loop {
        v6 = *((v17 + 0x21a) as *mut u16);
        v18 = v6 as u64 * 0x18;
        v13 = 0xffffffffffffffff;
        v12 = v17 + 8;
        v10 = (v17 + 0xf8) as *mut i64;
        loop {
          v15 = v10;
          if v18 == 0 {
            v13 = v6 as u64;
            /* kuna: unstructured goto to label_104a607c8 */ panic!("kuna: unstructured goto to label_104a607c8");
          }
          v3 = v12 + 0x18;
          v5 = *((v12 + 0x10) as *mut u64);
          v4 = v21;
          if v5 <= v21 {
            v4 = v5;
          }
          v9 = memcmp(v14,*((v12 + 8) as *mut *mut ()),v4);
          v12 = v21 - v5;
          if v9 != 0 {
            v12 = v9 as i64;
          }
          v1 = 0 < v12;
          if v12 <= -1 {
            v1 = 0xff;
          }
          v10 = &mut v15[3];
          v13 += 1;
          v18 -= 0x18;
          v12 = v3;
          if !(v1 == 0x1) {
            break;
          }
        }
        if v1 == b'\0' {
          break;
        }
// label_104a607c8:
        if v19 == 0 {
          /* kuna: unstructured goto to label_104a60880 */ panic!("kuna: unstructured goto to label_104a60880");
        }
        v17 = *((v17 + v13 * 8 + 0x220) as *mut i64);
        v19 -= 1;
      }
      v11 = *v10;
      if (v11 != -1 && (v11 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[4],v11,1);
      }
      *v10 = -1;
      v11 = *((a0 as i64 + 0x178) as *mut i64);
// label_104a60880:
      if v11 != 0 {
        v17 = *((a0 as i64 + 0x180) as *mut i64);
        loop {
          v6 = *((v11 + 0x21a) as *mut u16);
          v10 = (v11 + 0xf8) as *mut i64;
          v18 = v6 as u64 * 0x18;
          v13 = 0xffffffffffffffff;
          v12 = v11 + 8;
          loop {
            if v18 == 0 {
              v13 = v6 as u64;
              /* kuna: unstructured goto to label_104a608fc */ panic!("kuna: unstructured goto to label_104a608fc");
            }
            v3 = v12 + 0x18;
            v5 = *((v12 + 0x10) as *mut u64);
            v4 = v21;
            if v5 <= v21 {
              v4 = v5;
            }
            v9 = memcmp(v14,*((v12 + 8) as *mut *mut ()),v4);
            v12 = v21 - v5;
            if v9 != 0 {
              v12 = v9 as i64;
            }
            v1 = 0 < v12;
            if v12 <= -1 {
              v1 = 0xff;
            }
            v10 = &mut v10[3];
            v13 += 1;
            v18 -= 0x18;
            v12 = v3;
            if !(v1 == 0x1) {
              break;
            }
          }
          if v1 == b'\0' {
            break;
          }
// label_104a608fc:
          if v17 == 0 {
            /* kuna: unstructured goto to label_104a60970 */ panic!("kuna: unstructured goto to label_104a60970");
          }
          v11 = *((v11 + v13 * 8 + 0x220) as *mut i64);
          v17 -= 1;
        }
        if ((*v10 == -1 && (__RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsE6removeB18_EB1v_(&mut v7,a0 as i64 + 0x178,&mut v8), v7 <= 0xfffffffffffffffd)) && (v7 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v7,1);
        }
      }
    }
// label_104a60970:
    if v8 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v8,1);
    return;
  }
  v24 = (a0 as i64 + 0x178) as *mut ();
  v14 = *((a0 as i64 + 0x178) as *mut *mut ());
  if v14 != core::ptr::null_mut__ {
    v2 = (a0 as i64 + 0x178) as *mut ();
    v13 = *((a0 as i64 + 0x180) as *mut u64);
    loop {
      v6 = *((v14 as i64 + 0x21a) as *mut u16);
      v17 = ((v6 as u64) as *mut ()) as i64 * 0x18;
      v16 = 0xffffffffffffffff as *mut ();
      v11 = v14 as i64 + 8;
      loop {
        if v17 == 0 {
          v16 = (v6 as u64) as *mut ();
          /* kuna: unstructured goto to label_104a60728 */ panic!("kuna: unstructured goto to label_104a60728");
        }
        v12 = v11 + 0x18;
        v5 = *((v11 + 0x10) as *mut u64);
        v4 = v21;
        if v5 <= v21 {
          v4 = v5;
        }
        v9 = memcmp(v20,*((v11 + 8) as *mut *mut ()),v4);
        v11 = v21 - v5;
        if v9 != 0 {
          v11 = v9 as i64;
        }
        v1 = 0 < v11;
        if v11 <= -1 {
          v1 = 0xff;
        }
        v16 = (v16 as i64 + 1) as *mut ();
        v17 -= 0x18;
        v11 = v12;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        v7 = 0xffffffffffffffff;
        v22 = v14;
        v23 = v13;
        v24 = v16;
        v25 = v2;
        if v8 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v8,1);
        }
        /* kuna: unstructured goto to label_104a60818 */ panic!("kuna: unstructured goto to label_104a60818");
      }
// label_104a60728:
      if v13 == 0 {
        /* kuna: unstructured goto to label_104a60950 */ panic!("kuna: unstructured goto to label_104a60950");
      }
      v14 = *((v14 as i64 + v16 as i64 * 8 + 0x220) as *mut *mut ());
      v13 -= 1;
    }
  }
  v7 = v8;
  v22 = v20;
  v23 = v21;
  v25 = core::ptr::null_mut__;
// label_104a60818:
  v10 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsE10or_defaultB1z_(&mut v7) as *mut i64;
  v11 = *v10;
  if v11 != -1 && v11 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[1],v11,1);
  }
  v11 = a3[1];
  *v10 = *a3;
  v10[1] = v11;
  v10[2] = a3[2];
  return;
// label_104a60950:
  v26 = 0;
  v7 = v8;
  v22 = v20;
  v23 = v21;
  v24 = v2;
  v25 = v14;
  v27 = v16;
  /* kuna: unstructured goto to label_104a60818 */ panic!("kuna: unstructured goto to label_104a60818");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a609a4; symbol: __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings32set_model_access_organization_id
// Demangled: <delta_settings::PortableSettings>::set_model_access_organization_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsk_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettings32set_model_access_organization_id(mut a0: i64)
{
  let mut v1: i64; // stack - 0x28 | x1
  let mut v2: u64; // stack - 0x20
  
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringB17_E6insertCse8sEpx4w0MC_14delta_settings(&mut v1,a0 + 0x160);
  if v1 == -1 || v1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a609ec; symbol: __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking
// Demangled: <delta_settings::CustomModelSettings>::supports_thinking
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(mut a0: *mut ()) -> bool
{
  let mut v1: *mut u64; // tmp
  let mut v2: i64; // x12
  let mut v3: i64; // x10
  let mut v4: i64; // x11 | x12
  
  v3 = *((a0 as i64 + 0x20) as *mut i64);
  v2 = *((a0 as i64 + 0x28) as *mut i64) * 0x18;
  loop {
    v4 = v2;
    if (v4 == 0 || (*((v3 + 0x10) as *mut i64) != 3)) {
      break;
    }
    v1 = (v3 + 8) as *mut u64;
    v3 += 0x18;
    v2 = v4 + -0x18;
    if !(*(*v1 as *mut i16) == 0x666f && *(&mut (*v1 as *mut i16)[1] as *mut u8) == b'f') {
      break;
    }
  }
  return v4 != 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60a40; symbol: __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings27supports_disabling_thinking
// Demangled: <delta_settings::CustomModelSettings>::supports_disabling_thinking
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings27supports_disabling_thinking(mut a0: *mut ()) -> u64 // return-dupe
{
  let mut v1: i64; // x8
  let mut v2: *mut i64; // x9
  
  if *((a0 as i64 + 0x28) as *mut i64) == 0 {
    return 0;
  }
  v1 = *((a0 as i64 + 0x28) as *mut i64) * 0x18;
  v2 = (*((a0 as i64 + 0x20) as *mut i64) + 0x10) as *mut i64;
  while  {
    (*v2 != 3 || (*(v2[-1] as *mut i16) != 0x666f || *(&mut (v2[-1] as *mut i16)[1] as *mut u8) != b'f'))
  } {
    v2 = &mut v2[3];
    v1 -= 0x18;
    if v1 == 0 {
      return 0;
    }
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60aa4; symbol: __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings11provider_id
// Demangled: <delta_settings::CustomProviderSettings>::provider_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings11provider_id(mut a0: *mut [u8; 16], mut a1: *mut ()) // return-dupe
{
  let mut v1: u64; // stack - 0x190 | x25
  let mut v2: u64; // stack - 0x188 | x26
  let mut v3: u64; // stack - 0x180 | x27
  let mut v4: u64; // stack - 0x120 | stack - 0x1b8 | x1 | x8
  let mut v5: [u8; 16]; // q1 | stack - 0x120 | stack - 0x1d0
  let mut v6: u64; // stack - 0x118 | stack - 0x1e8 | x21
  let mut v7: [u8; 16]; // q0 | stack - 0x110 | stack - 0x1e0
  let mut v8: [u8; 16]; // q1 | stack - 0x120 | stack - 0x190 | stack - 0x1b8 | stack - 0x1d0 | stack - 0x1e8 | x1 | x21 | x8
  let mut v9: u64; // q0 | stack - 0x168
  let mut v10: [u8; 16]; // q0 | ram 0x1086b4c30 | stack - 0x190 | x25 | x26
  let mut v11: u64; // q0 | ram 0x107dc8e18 | stack - 0x168 | stack - 0xf8
  let mut v12: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | x22 | x8
  let mut v13: u8; // stack - 0x1a1 | w8
  let mut v14: *mut u8; // stack - 0x1a0 | x21
  let mut v15: *mut u32; // stack - 0xa8 | x0 | x22
  let mut v16: *mut u64; // x1 | x22
  let mut v17: u64; // stack - 0x78 | stack - 0xc0 | x19 | x8
  let mut v18: u64; // stack - 0x110 | x20 | x22 | x23
  let mut v19: i64; // stack - 0x100 | x20
  let mut v20: i64; // stack - 0xa0 | x23
  let mut v21: *mut *const (); // stack - 0x198
  let mut v22: [u8; 16]; // q1 | ram 0x1086b4c40 | stack - 0x180 | x27
  let mut v23: u64; // d0 | stack - 0x100 | stack - 0x170 | x2 | x8
  let mut v24: u64; // d1 | stack - 0x160
  let mut v25: u64; // q1 | stack - 0x158
  let mut v26: u64; // d0 | stack - 0x150
  let mut v27: u64; // q0 | stack - 0x148
  let mut v28: u64; // d1 | stack - 0x140
  let mut v29: u64; // q1 | stack - 0x138
  let mut v30: u64; // d2 | stack - 0x130
  let mut v31: u8; // stack - 0x128 | stack - 0xb8 | w20
  let mut v32: [u8; 7]; // stack - 0x127
  let mut v33: [u8; 16]; // q0 | stack - 0x110 | stack - 0x180 | stack - 0x1e0 | x22 | x23
  let mut v34: u64; // d0 | stack - 0x100 | stack - 0x170 | x20 | x8
  let mut v35: u64; // d1 | stack - 0x160 | stack - 0xf0
  let mut v36: u64; // q1 | stack - 0x158 | stack - 0xe8
  let mut v37: u64; // d0 | stack - 0x150 | stack - 0xe0
  let mut v38: u64; // q0 | stack - 0x148 | stack - 0xd8
  let mut v39: u64; // d1 | stack - 0x140 | stack - 0xd0
  let mut v40: u64; // q1 | stack - 0x138 | stack - 0xc8
  let mut v41: u64; // d2 | stack - 0x130 | stack - 0x78 | stack - 0xc0 | x19
  let mut v42: u64; // q2 | stack - 0xb8
  let mut v43: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | x23 | x8
  let mut v44: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  let mut v45: u64; // stack - 0x80
  let mut v46: u64; // stack - 0x78 | stack - 0xc0 | x19
  
  __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(v8,*((a1 as i64 + 0x20) as *mut u64),*((a1 as i64 + 0x28) as *mut u64));
  v4 = v8._0_8_;
  v6 = v8._8_8_;
  if v8._0_8_ == -1 {
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *((*a0 as i64 + 8) as *mut u64) = v8._8_8_;
    return;
  }
  v31 = 0;
  v29 = 0;
  v30 = 0;
  v27 = 0;
  v28 = 0;
  v25 = 0;
  v26 = 0;
  v9 = 0;
  v24 = 0;
  v10._0_16_ = dat_1086b4c30;
  v22._0_16_ = dat_1086b4c40;
  v23 = 0;
  if 0x40 <= (v33._0_8_ as u64) { // branch-flip
    v18 = v33._0_8_ & 0x3f;
    v23 = (v33._0_8_ as u64) >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v10,v8._8_8_);
    memcpy(&mut v9,(v8._8_8_ + (v33._0_8_ & 0x7fffffffffffffc0)) as *mut (),v18);
  }
  else {
    memcpy(&mut v9,v8._8_8_ as *mut (),v33._0_8_);
    v18 = v33._0_8_;
  }
  v31 = v18 as u8;
  v34 = v23;
  v11 = v9;
  v35 = v24;
  v36 = v25;
  v37 = v26;
  v38 = v27;
  v39 = v28;
  v40 = v29;
  v41 = v30;
  v8._0_16_ = v10._0_16_;
  v33._0_16_ = v22._0_16_;
  v16 = &mut v11;
  v18 &= 0xff;
  v17 = v23 << 9 | v18 << 3;
  v17 = (v17 & 0xff00ff00ff00ff00) >> 8 | (v17 & 0xff00ff00ff00ff) << 8;
  v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
  v17 = v17 >> 0x20 | v17 << 0x20;
  *((v16 as i64 + v18) as *mut u8) = 0x80;
  v42 = CONCAT71(v32,v31);
  if (v31 != b'?' && (bzero((&mut v11 as i64 + v18 + 1) as *mut (),v18 ^ 0x3f), 8 <= v18 ^ 0x38)) {
    v41 = v17;
  }
  else {
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v16,1);
    v12._0_16_ = ZEXT816(0);
    v45 = 0;
    v16 = v12 as *mut u64;
    v43._0_16_ = v12._0_16_;
    v44._0_16_ = v12._0_16_;
    v46 = v17;
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v16,1);
  v7 = v33._0_16_;
  v5 = v8._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x47,1) as *mut u32;
  if v15 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x47); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v19 = 0;
  v33._0_16_ = NEON_rev32(v7,1);
  v8._0_16_ = NEON_rev32(v5,1);
  v12._8_8_ = v15 as u64;
  v12._0_8_ = 0x47;
  *v15 = 0x74737563;
  *((v15 as i64 + 3) as *mut u32) = 0x3a6d6f74;
  v20 = 7;
  v43._0_8_ = 7;
  v11 = dat_107dc8e18;
  loop {
    v13 = v8[v19];
    v19 += 1;
    v21 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
    v14 = &mut v13;
    v34 = v19;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v10,0x107dbc870,&mut v14);
    v1 = v10._0_8_;
    v2 = v10._8_8_;
    v3 = v22._0_8_;
    if (v22._0_8_ as u64) <= ((v12._0_8_ - v20) as u64) { // branch-flip
      if v22._0_8_ != 0 {
        /* kuna: unstructured goto to label_104a60cf0 */ panic!("kuna: unstructured goto to label_104a60cf0");
      }
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v12,v20,v22._0_8_,1,1);
      v15 = v12._8_8_ as *mut u32;
      v20 = v43._0_8_;
// label_104a60cf0:
      memcpy((v15 as i64 + v20) as *mut (),v2 as *mut (),v3);
    }
    v20 += v3;
    v43._0_8_ = v20;
    if v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
    if v19 == 0x20 {
      *a0 = v12._0_16_;
      *(a0[1] as *mut u64) = v43._0_8_;
      if v4 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v4,1);
      return;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60d90; symbol: __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings19normalized_base_url
// Demangled: <delta_settings::CustomProviderSettings>::normalized_base_url
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings19normalized_base_url(mut a0: *mut ())
{
  __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64)); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a60d9c; symbol: __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate
// Demangled: <delta_settings::CustomProviderSettings>::validate
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings8validate(mut a0: *mut *const ()) -> u64 // early-return
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut *const (); // x24 | x8
  let mut v3: i64; // x19 | x8
  let mut v4: u8; // w10
  let mut v5: u16; // w23 | w26 | w27
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: [u8; 16]; // tmp
  let mut v8: [u8; 16]; // tmp
  let mut v9: [u8; 16]; // tmp
  let mut v10: u64; // stack - 0xd0 | x20 | x24
  let mut v11: u64; // x8
  let mut v12: *mut *const (); // stack - 0x108 | stack - 0x1e0 | stack - 0x1f0 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x0 | x1 | x19 | x20 | x21 | x22 | x25 | x28 | x8 | x9
  let mut v13: [u64; 2]; // stack - 0x1d8
  let mut v14: *mut *const (); // stack - 0x1a8 | stack - 0xd0 | x23 | x9
  let mut v15: i64; // stack - 0x98 | x8
  let mut v16: *mut *const (); // stack - 0x108 | stack - 0xb0 | stack - 0xd0 | stack - 0xe0 | x27 | x28 | x8 | x9
  let mut v17: [u8; 16]; // q0 | stack - 0x90 | stack - 0x98 | stack - 0xd0 | stack - 0xd8 | stack - 0xe8 | x0 | x1 | x2 | x20 | x21 | x24 | x27 | x8
  let mut v18: u64; // stack - 0x118 | x9
  let mut v19: *mut *const (); // stack - 0xe0 | stack - 0xf0 | x20
  let mut v20: [u8; 24]; // stack - 0x178
  let mut v21: [u8; 24]; // stack - 0x1c0
  let mut v22: [u8; 24]; // stack - 0x190
  let mut v23: [u8; 24]; // stack - 0x160
  let mut v24: [u8; 24]; // stack - 0x148
  let mut v25: [u8; 24]; // stack - 0x130
  let mut v26: i32; // w0
  let mut v27: u64; // x0 | x1 | x19 | x23
  let mut v28: u64; // stack - 0xd0 | stack - 0xd8 | stack - 0xe8 | x0 | x1 | x20 | x21 | x8
  let mut v29: u64; // stack - 0xd0 | stack - 0xd8 | x0 | x20 | x21 | x8
  let mut v30: *mut u8; // x0
  let mut v31: u64; // stack - 0xd8 | x1 | x27
  let mut v32: *mut *const (); // stack - 0x108 | x22 | x24 | x27 | x8
  let mut v33: *mut *const (); // stack - 0x100 | stack - 0x1a8 | stack - 0x88 | stack - 0xc0 | stack - 0xc8 | stack - 0xe0 | stack - 0xf0 | x20 | x21 | x23 | x25 | x8 | x9
  let mut v34: i64; // x8
  let mut v35: *mut u8; // x9
  let mut v36: *mut u8; // x0 | x9
  let mut v37: i64; // stack - 0x1f8 | x1 | x19 | x24 | x8
  let mut v38: u64; // stack - 0xd0 | stack - 0xd8 | stack - 0xe8 | x1 | x2 | x21 | x8
  let mut v39: u64; // stack - 0xd0 | x21 | x8 | x9
  let mut v40: *mut *const (); // stack - 0x1e8 | x22 | x8
  let mut v41: i64; // x22
  let mut v42: *mut (); // x0 | x24 | x26
  let mut v43: *mut (); // stack - 0xb8 | stack - 0xd8 | x0 | x23 | x24 | x26 | x27
  let mut v44: *mut (); // x24 | x26
  let mut v45: *mut *const (); // stack - 0x108 | stack - 0x1a0 | stack - 0x1e0 | stack - 0xc0 | stack - 0xc8 | x25 | x27 | x8
  let mut v46: *mut *const (); // stack - 0x108 | stack - 0x1e0 | stack - 0xd0 | stack - 0xe0 | x21 | x22 | x28 | x9
  let mut v47: i64; // stack - 0x198 | stack - 0xa0 | stack - 0xf8 | x1 | x20 | x25 | x28 | x8
  let mut v48: *mut *const (); // stack - 0x100 | stack - 0x1a8 | stack - 0xc8 | stack - 0xd0 | stack - 0xe0 | x21 | x22 | x23 | x24 | x25 | x28 | x8
  let mut v49: u64; // stack - 0x1c8
  let mut v50: *mut *const (); // stack - 0x1a0 | x10 | x25
  let mut v51: i64; // stack - 0x198 | x8
  let mut v52: u64; // stack - 0x110 | x10
  let mut v53: *mut *const (); // stack - 0x100 | stack - 0xa8 | stack - 0xc8 | x10 | x28 | x9
  let mut v54: i64; // stack - 0xf8 | x20 | x8
  let mut v55: u64; // stack - 0xd8 | stack - 0xe8 | x21
  let mut v56: *mut *const (); // stack - 0x100 | stack - 0x108 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x88 | stack - 0xa8 | stack - 0xc8 | x0 | x10 | x21 | x23 | x25 | x27 | x8 | x9
  let mut v57: *mut *const (); // stack - 0x1e0 | stack - 0xc0 | stack - 0xe0 | x8 | x9
  let mut v58: *mut (); // stack - 0xb8 | stack - 0xd8 | x0 | x23 | x24 | x26 | x27
  let mut v59: *mut *const (); // stack - 0x108 | stack - 0x1a8 | stack - 0xb0 | stack - 0xd0 | x8 | x9
  let mut v60: *mut *const (); // stack - 0x100 | stack - 0x1a0 | stack - 0xa8 | stack - 0xc8 | x10 | x9
  let mut v61: i64; // stack - 0x198 | stack - 0xa0 | stack - 0xf8 | x20 | x8
  let mut v62: u64; // stack - 0x90
  let mut v63: *mut *const (); // stack - 0x88 | stack - 0xc8 | x8
  let mut v64: i64; // stack - 0x80 | x9
  
  v27 = *(&mut a0[8] as *mut u64);
  v31 = *(&mut a0[0x10] as *mut u64);
  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(v27,v31),8) == 0 {
    return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_custom_provider_name_must_not_be_empty_,0x26); // return-dupe, tail-call
  }
  __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(&mut v12,*(&mut a0[0x20] as *mut u64),*(&mut a0[0x28] as *mut u64));
  if v12 != core::ptr::null_mut__ {
    if v12 == 0xffffffffffffffff as *mut *const () {
      return v17._0_8_;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._0_8_,v12,1);
  }
  v13[0] = 0;
  v49 = 0;
  if *(&mut a0[0x40] as *mut i64) != 0 {
    v46 = *(&mut a0[0x38] as *mut *mut *const ());
    v40 = &mut v46[*(&mut a0[0x40] as *mut i64) * 0x30];
    v27 = 1;
    loop {
      __RNvMs_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB4_10HeaderName10from_bytes(&mut v12,*(&mut v46[8] as *mut u64),*(&mut v46[0x10] as *mut u64));
      v33 = v56;
      if v12 as u64 & 1 != 0 {
        v53 = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
        v16 = v46;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x1093ee58d,&mut v16);
        v27 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCsfEQ4U5E6tFz_4http6header4name17InvalidHeaderNameNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v15);
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v13); // return-dupe
        return v27;
      }
      v45 = v57;
      v31 = v17._0_8_;
      v10 = v17._8_8_;
      if v17._0_8_ != 0 { // branch-flip
        if (v56 as i64) < 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v42);
          /* kuna: unstructured goto to label_104a612d0 */ panic!("kuna: unstructured goto to label_104a612d0");
        }
        v44 = v17._8_8_ as *mut ();
        v48 = v56;
        if v56 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a60e78 */ panic!("kuna: unstructured goto to label_104a60e78");
        }
        v42 = 0x1 as *mut ();
        v43 = 0x1 as *mut ();
      }
      else {
        v47 = (v17._8_8_ & 0xff) * 8;
        v48 = *((v47 + 0x1086b4cb8) as *mut *mut *const ());
        v44 = *((v47 + 0x109875520) as *mut *mut ());
// label_104a60e78:
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v48,1) as *mut ();
        if v42 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,v48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        memcpy(v42,v44,v48 as u64);
        v43 = v42;
      }
      v17._8_8_ = v48 as u64;
      v17._0_8_ = v43 as u64;
      v12 = v48;
      if __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE6insertCse8sEpx4w0MC_14delta_settings(v13,&mut v12) & 1 != 0 {
        v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
        v12 = v46;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v21,0x1093edd64,&mut v12);
        v27 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(v21);
// label_104a61470:
        if v31 != 0 {
          (**((v31 + 0x20) as *mut *mut *const ()))(v45,v10,v33);
        }
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v13);
        return v27;
      }
      v47 = *(&mut v46[0x28] as *mut i64);
      if v47 != 0 {
        v37 = v47;
        v36 = *(&mut v46[0x20] as *mut *mut u8);
        loop {
          v35 = &mut v36[1];
          v4 = *v36;
          if 0x20 <= v4 { // branch-flip
            if v4 == 0x7f {
// label_104a6138c:
              v53 = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
              v16 = v46;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x1093ee5ab,&mut v16);
              v27 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCsfEQ4U5E6tFz_4http6header5value18InvalidHeaderValueNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut v15);
              /* kuna: unstructured goto to label_104a61470 */ panic!("kuna: unstructured goto to label_104a61470");
            }
          }
          else if v4 != 9 {
            /* kuna: unstructured goto to label_104a6138c */ panic!("kuna: unstructured goto to label_104a6138c");
          }
          v37 -= 1;
          v36 = v35;
          if !(v37 != 0) {
            break;
          }
        }
      }
      __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(&mut v12,*(&mut v46[0x20] as *mut *mut u8),v47);
      (**(&mut v12[0x20] as *mut *mut *const ()))(v56,v17._0_8_,v17._8_8_);
      if v31 != 0 {
        (**((v31 + 0x20) as *mut *mut *const ()))(v45,v10,v33);
      }
      v46 = &mut v46[0x30];
      if !(v46 != v40) {
        break;
      }
    }
  }
  v14 = core::ptr::null_mut__;
  v51 = 0;
  v47 = 0;
  if *(&mut a0[0x58] as *mut i64) != 0 {
    v46 = *(&mut a0[0x50] as *mut *mut *const ());
    v40 = &mut v46[*(&mut a0[0x58] as *mut i64) * 0x48];
// label_104a60f50:
    v6._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(*(&mut v46[8] as *mut u64),*(&mut v46[0x10] as *mut u64));
    v28 = SUB168(v6._0_16_,8);
    if v28 == 0 {
      v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
      v12 = a0;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v22,0x1093edd84,&mut v12);
      v30 = v22;
// label_104a61380:
      v27 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(v30);
// label_104a614c8:
      if v14 == core::ptr::null_mut__ {
        v61 = 0;
      }
      else {
        v9._8_8_ = 0;
        v9._0_8_ = v14 as u64;
        v17._0_16_ = v9._0_16_ << 0x40;
        v56 = v50;
        v58 = core::ptr::null_mut__;
        v59 = v14;
        v60 = v50;
        v61 = v51;
      }
      v12 = ((v14 != core::ptr::null_mut__) as u64) as *mut *const ();
      v57 = v12;
      loop {
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterReNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v15,&mut v12);
        if !(v15 != 0) {
          break;
        }
      }
      __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v13);
      return v27;
    }
    v33 = v14;
    if v14 != core::ptr::null_mut__ {
      v45 = v50;
      loop {
        v5 = *(&mut v33[0xba] as *mut u16);
        v47 = (((v5 as u64) as *mut ()) as i64) << 4;
        v44 = 0xffffffffffffffff as *mut ();
        v48 = v33;
        loop {
          v43 = (v5 as u64) as *mut ();
          if v47 == 0 {
            /* kuna: unstructured goto to label_104a60fe4 */ panic!("kuna: unstructured goto to label_104a60fe4");
          }
          v32 = &mut v48[0x10];
          v29 = *(&mut v48[8] as *mut u64);
          v38 = v28;
          if v29 <= v28 {
            v38 = v29;
          }
          v26 = memcmp(SUB168(v6._0_16_,0),*(v48 as *mut *mut ()),v38);
          v37 = v28 - v29;
          if v26 != 0 {
            v37 = v26 as i64;
          }
          v1 = 0 < v37;
          if v37 <= -1 {
            v1 = 0xff;
          }
          v44 = (v44 as i64 + 1) as *mut ();
          v47 -= 0x10;
          v48 = v32;
          if !(v1 == 0x1) {
            break;
          }
        }
        v43 = v44;
        if v1 != 0xff {
          v17._8_8_ = v46 as u64;
          v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
          v56 = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
          v12 = a0;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v20,0x1093eddae,&mut v12);
          v30 = v20;
          /* kuna: unstructured goto to label_104a61380 */ panic!("kuna: unstructured goto to label_104a61380");
        }
// label_104a60fe4:
        if v45 == core::ptr::null_mut__ {
          break;
        }
        v33 = *(&mut v33[(v43 as i64 + 0x18) * 8] as *mut *mut *const ());
        v45 = &mut v45[-1];
      }
    }
    v17._8_8_ = &mut v14 as u64;
    v17._0_8_ = v28;
    v57 = core::ptr::null_mut__;
    v12 = SUB168(v6._0_16_,0);
    v56 = v33;
    v58 = v43;
    __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryReNtNtB9_7set_val9SetValZSTE12insert_entryCse8sEpx4w0MC_14delta_settings(&mut v15,&mut v12);
    if *(&mut v46[0x30] as *mut u64) == 0 {
      v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
      v12 = v46;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v23,0x1093edddb,&mut v12);
      v30 = v23;
      /* kuna: unstructured goto to label_104a61380 */ panic!("kuna: unstructured goto to label_104a61380");
    }
    if *(&mut v46[0x38] as *mut u64) == 0 {
      v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
      v12 = v46;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v24,0x1093ede05,&mut v12);
      v30 = v24;
      /* kuna: unstructured goto to label_104a61380 */ panic!("kuna: unstructured goto to label_104a61380");
    }
    if *(&mut v46[0x30] as *mut u64) < *(&mut v46[0x38] as *mut u64) {
      v17._0_8_ = __RNvXsr_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
      v12 = v46;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x1093ede36,&mut v12);
      v30 = v25;
      /* kuna: unstructured goto to label_104a61380 */ panic!("kuna: unstructured goto to label_104a61380");
    }
    v18 = *(&mut v46[8] as *mut u64);
    v52 = *(&mut v46[0x10] as *mut u64);
    v47 = *(&mut v46[0x20] as *mut i64);
    v16 = core::ptr::null_mut__;
    v54 = 0;
    if *(&mut v46[0x28] as *mut i64) != 0 {
      v37 = v47 + *(&mut v46[0x28] as *mut i64) * 0x18;
// label_104a61058:
      v33 = *((v47 + 8) as *mut *mut *const ());
      v28 = *((v47 + 0x10) as *mut u64);
      v19 = v33;
      v55 = v28;
      if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(v33,v28),8) != 0 {
        /* kuna: unstructured goto to label_104a61070 */ panic!("kuna: unstructured goto to label_104a61070");
      }
      v12 = &mut v18 as *mut *const ();
      v17._0_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCse8sEpx4w0MC_14delta_settings as u64;
      v27 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edc45,&mut v12);
// label_104a614a0:
      if v16 != core::ptr::null_mut__ {
        v8._8_8_ = 0;
        v8._0_8_ = v16 as u64;
        v17._0_16_ = v8._0_16_ << 0x40;
        v58 = core::ptr::null_mut__;
        v61 = v54;
        v56 = v53;
        v59 = v16;
        v60 = v53;
      }
      else {
        v61 = 0;
      }
      v12 = ((v16 != core::ptr::null_mut__) as u64) as *mut *const ();
      v57 = v12;
      loop {
        __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterReNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v15,&mut v12);
        if !(v15 != 0) {
          break;
        }
      }
      /* kuna: unstructured goto to label_104a614c8 */ panic!("kuna: unstructured goto to label_104a614c8");
    }
    v47 = 0;
    v33 = core::ptr::null_mut__;
    /* kuna: unstructured goto to label_104a61180 */ panic!("kuna: unstructured goto to label_104a61180");
  }
// label_104a612d0:
  v12 = core::ptr::null_mut__;
// label_104a612d4:
  v57 = v12;
  v61 = v47;
  loop {
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterReNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v15,&mut v12);
    if !(v15 != 0) {
      break;
    }
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v13);
  return 0;
// label_104a61070:
  v45 = v16;
  if v16 != core::ptr::null_mut__ {
    v48 = v53;
    loop {
      v5 = *(&mut v45[0xba] as *mut u16);
      v41 = (((v5 as u64) as *mut ()) as i64) << 4;
      v44 = 0xffffffffffffffff as *mut ();
      v32 = v45;
      loop {
        v43 = (v5 as u64) as *mut ();
        if v41 == 0 {
          /* kuna: unstructured goto to label_104a610ec */ panic!("kuna: unstructured goto to label_104a610ec");
        }
        v2 = &mut v32[0x10];
        v29 = *(&mut v32[8] as *mut u64);
        v38 = v28;
        if v29 <= v28 {
          v38 = v29;
        }
        v26 = memcmp(v33,*(v32 as *mut *mut ()),v38);
        v3 = v28 - v29;
        if v26 != 0 {
          v3 = v26 as i64;
        }
        v1 = 0 < v3;
        if v3 <= -1 {
          v1 = 0xff;
        }
        v44 = (v44 as i64 + 1) as *mut ();
        v41 -= 0x10;
        v32 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      v43 = v44;
      if v1 != 0xff {
        v12 = &mut v18 as *mut *const ();
        v17._8_8_ = &mut v19 as u64;
        v17._0_8_ = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCse8sEpx4w0MC_14delta_settings as u64;
        v56 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCse8sEpx4w0MC_14delta_settings;
        v27 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x1093edc6d,&mut v12);
        /* kuna: unstructured goto to label_104a614a0 */ panic!("kuna: unstructured goto to label_104a614a0");
      }
// label_104a610ec:
      if v48 == core::ptr::null_mut__ {
        break;
      }
      v45 = *(&mut v45[(v43 as i64 + 0x18) * 8] as *mut *mut *const ());
      v48 = &mut v48[-1];
    }
  }
  v47 += 0x18;
  v17._8_8_ = &mut v16 as u64;
  v17._0_8_ = v28;
  v57 = core::ptr::null_mut__;
  v12 = v33;
  v56 = v45;
  v58 = v43;
  __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryReNtNtB9_7set_val9SetValZSTE12insert_entryCse8sEpx4w0MC_14delta_settings(&mut v15,&mut v12);
  if v47 == v37 {
    /* kuna: unstructured goto to label_104a61130 */ panic!("kuna: unstructured goto to label_104a61130");
  }
  /* kuna: unstructured goto to label_104a61058 */ panic!("kuna: unstructured goto to label_104a61058");
// label_104a61130:
  if v16 == core::ptr::null_mut__ {
    v47 = 0;
  }
  else {
    v6._8_8_ = 0;
    v6._0_8_ = v16 as u64;
    v17._0_16_ = v6._0_16_ << 0x40;
    v56 = v53;
    v58 = core::ptr::null_mut__;
    v59 = v16;
    v60 = v53;
    v47 = v54;
  }
  v33 = ((v16 != core::ptr::null_mut__) as u64) as *mut *const ();
// label_104a61180:
  v48 = 0x1 as *mut *const ();
  v27 = 0x120;
  v46 = &mut v46[0x48];
  v12 = v33;
  v57 = v33;
  v61 = v47;
  loop {
    if v47 == 0 {
      if v33 != core::ptr::null_mut__ {
        v33 = v56; // branch-flip
        v28 = v17._8_8_;
        if v17._0_8_ != 0 {
          v28 = v17._0_8_;
          v38 = v17._8_8_;
        }
        else {
          while v33 != core::ptr::null_mut__ {
            v33 = &mut v33[-1];
            v28 = *((v28 + 0xc0) as *mut u64);
          }
          v38 = 0;
        }
        v29 = v28;
        v11 = *((v28 + 0xb0) as *mut u64);
        v39 = v38;
        if *((v28 + 0xb0) as *mut u64) != 0 {
          loop {
            v28 = v11;
            v38 = v39 + 1;
            v27 = 0xc0;
            if v39 != 0 {
              v27 = 0x120;
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29,v27,8);
            v29 = v28;
            v11 = *((v28 + 0xb0) as *mut u64);
            v39 = v38;
            if !(*((v28 + 0xb0) as *mut u64) != 0) {
              break;
            }
          }
        }
        v27 = 0xc0;
        if v38 != 0 {
          v27 = 0x120;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v27,8);
      }
      break;
    }
    v47 -= 1;
    v61 = v47;
    if v33 == core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098760a8);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,v48);
    }
    v28 = v17._8_8_;
    if v17._0_8_ == 0 {
      while v56 != core::ptr::null_mut__ {
        v56 = &mut v56[-1];
        v28 = *((v28 + 0xc0) as *mut u64);
      }
      v12 = 0x1 as *mut *const ();
      v17._8_8_ = 0;
      v17._0_8_ = v28;
      v56 = core::ptr::null_mut__;
    }
    __RINvMsj_NtNtNtCshxvaOLs88l5_5alloc11collections5btree8navigateINtNtB8_4node6HandleINtB11_7NodeRefNtNtB11_6marker5DyingReNtNtB8_7set_val9SetValZSTNtB1z_4LeafENtB1z_4EdgeE17deallocating_nextNtNtBc_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v15,v17);
    if v15 == 0 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098760d8);
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(_custom_provider_name_must_not_be_empty_,0x26);
    }
    v17._8_8_ = v62;
    v17._0_8_ = v15;
    v56 = v63;
    v33 = 0x1 as *mut *const ();
    if !(v64 != 0) {
      break;
    }
  }
  if v46 == v40 {
    /* kuna: unstructured goto to label_104a6129c */ panic!("kuna: unstructured goto to label_104a6129c");
  }
  /* kuna: unstructured goto to label_104a60f50 */ panic!("kuna: unstructured goto to label_104a60f50");
// label_104a6129c:
  if v14 != core::ptr::null_mut__ { // branch-flip
    v7._8_8_ = 0;
    v7._0_8_ = v14 as u64;
    v17._0_16_ = v7._0_16_ << 0x40;
    v56 = v50;
    v58 = core::ptr::null_mut__;
    v59 = v14;
    v60 = v50;
    v12 = 0x1 as *mut *const ();
    v47 = v51;
  }
  else {
    v47 = 0;
    v12 = core::ptr::null_mut__;
  }
  /* kuna: unstructured goto to label_104a612d4 */ panic!("kuna: unstructured goto to label_104a612d4");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a615f8; symbol: __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key
// Demangled: <delta_settings::NativeSettings>::model_provider_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(mut a0: *mut (), mut a1: *mut (), mut a2: u64) -> *mut i64
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x27 | x8
  let mut v3: u64; // x19 | x2 | x8
  let mut v4: *mut i64; // x0 | x23
  let mut v5: u64; // x8
  let mut v6: i32; // w0
  let mut v7: i64; // x27 | x28 | x8
  let mut v8: i64; // x21
  let mut v9: i64; // x22
  let mut v10: *mut i64; // x23
  let mut v11: u64; // x24
  let mut v12: u64; // x24 | x25
  let mut v13: i64; // x26
  
  v8 = *((a0 as i64 + 0x60) as *mut i64);
  if v8 == 0 {
    return core::ptr::null_mut__;
  }
  v9 = *((a0 as i64 + 0x68) as *mut i64);
  loop {
    v12 = *((v8 + 0x21a) as *mut u16) as u64;
    v10 = (v8 + 0xf8) as *mut i64;
    v13 = v12 * 0x18;
    v11 = 0xffffffffffffffff;
    v7 = v8 + 8;
    loop {
      if v13 == 0 {
        /* kuna: unstructured goto to label_104a6169c */ panic!("kuna: unstructured goto to label_104a6169c");
      }
      v2 = v7 + 0x18;
      v5 = *((v7 + 0x10) as *mut u64);
      v3 = a2;
      if v5 <= a2 {
        v3 = v5;
      }
      v6 = memcmp(a1,*((v7 + 8) as *mut *mut ()),v3);
      v7 = a2 - v5;
      if v6 != 0 {
        v7 = v6 as i64;
      }
      v1 = 0 < v7;
      if v7 <= -1 {
        v1 = 0xff;
      }
      v10 = &mut v10[3];
      v11 += 1;
      v13 -= 0x18;
      v7 = v2;
      if !(v1 == 0x1) {
        break;
      }
    }
    v12 = v11;
    if v1 == b'\0' {
      v4 = core::ptr::null_mut__;
      if *v10 != -1 {
        v4 = v10;
      }
      return v4;
    }
// label_104a6169c:
    if v9 == 0 {
      return core::ptr::null_mut__;
    }
    v8 = *((v8 + v12 * 8 + 0x220) as *mut i64);
    v9 -= 1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a616e0; symbol: __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings13default_shell
// Demangled: <delta_settings::NativeSettings>::default_shell
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings13default_shell(mut a0: *mut ()) -> i64
{
  let mut v1: i64; // x0
  let mut v2: [u8; 16]; // x1:x0
  
  if *((a0 as i64 + 0x18) as *mut i64) == -1 {
    return 0;
  }
  v2 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64));
  v1 = 0;
  if SUB168(v2,8) != 0 && SUB168(v2,0) != 0 {
    v1 = SUB168(v2,0);
  }
  return v1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a61728; symbol: __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9node_path
// Demangled: <delta_settings::NativeSettings>::node_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9node_path(mut a0: *mut ()) -> i64
{
  let mut v1: i64; // x0
  let mut v2: [u8; 16]; // x1:x0
  
  if *((a0 as i64 + 0x30) as *mut i64) == -1 {
    return 0;
  }
  v2 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(*((a0 as i64 + 0x38) as *mut u64),*((a0 as i64 + 0x40) as *mut u64));
  v1 = 0;
  if SUB168(v2,8) != 0 && SUB168(v2,0) != 0 {
    v1 = SUB168(v2,0);
  }
  return v1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a61770; symbol: __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9proxy_url
// Demangled: <delta_settings::NativeSettings>::proxy_url
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9proxy_url(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: i64; // d0 | stack - 0x128 | x8
  let mut v2: u64; // stack - 0x98
  let mut v3: u64; // stack - 0x138 | x0 | x9
  let mut v4: u8; // stack - 0x120 | stack - 0xc9 | w8
  let mut v5: *mut u64; // stack - 0xc8 | x8
  let mut v6: [u64; 2]; // stack - 0xa8
  let mut v7: u8; // stack - 0x21
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: i64; // stack - 0x130 | x1
  let mut v10: u8; // stack - 0x120 | w8
  let mut v11: [u8; 7]; // stack - 0x11f
  let mut v12: i64; // d1 | stack - 0x118
  let mut v13: i64; // q1 | stack - 0x110
  let mut v14: i64; // d0 | stack - 0x108
  let mut v15: i64; // q0 | stack - 0x100
  let mut v16: i64; // d1 | stack - 0xf8
  let mut v17: i64; // q1 | stack - 0xf0
  let mut v18: i64; // d0 | stack - 0xe8
  let mut v19: i64; // q0 | stack - 0xe0
  let mut v20: i64; // stack - 0xd8 | x8
  let mut v21: *mut *const (); // stack - 0xc0
  let mut v22: *mut u8; // stack - 0xb8 | x8
  let mut v23: *mut *const (); // stack - 0xb0
  let mut v24: u64; // stack - 0x90
  let mut v25: u64; // d0 | ram 0x106fe70a0 | stack - 0x88
  let mut v26: u64; // q0 | ram 0x106fe70a8 | stack - 0x80
  let mut v27: *mut u8; // stack - 0x78
  let mut v28: u64; // d0 | ram 0x1073974e0 | stack - 0x70
  let mut v29: u64; // q0 | ram 0x1073974e8 | stack - 0x68
  let mut v30: u64; // stack - 0x60
  let mut v31: u64; // stack - 0x58
  let mut v32: u64; // d0 | ram 0x1086b32b0 | stack - 0x50
  let mut v33: u64; // stack - 0x48
  let mut v34: *mut *mut u64; // stack - 0x40 | x10
  let mut v35: *mut u64; // stack - 0x38 | x8
  let mut v36: u64; // stack - 0x30
  
  if *((a1 as i64 + 0x48) as *mut i64) != -1 {
    v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECse8sEpx4w0MC_14delta_settings(*((a1 as i64 + 0x50) as *mut u64),*((a1 as i64 + 0x58) as *mut u64));
    v9 = SUB168(v8,8);
    v3 = SUB168(v8,0);
    if v9 != 0 {
      v27 = core::ptr::null_mut__;
      v2 = 0;
      v25 = 0;
      __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v1,&mut v2,v3,v9);
      if v1 != -1 {
        a0[4] = v14;
        a0[5] = v15;
        a0[6] = v16;
        a0[7] = v17;
        a0[8] = v18;
        a0[9] = v19;
        a0[10] = v20;
        *a0 = v1;
        a0[1] = CONCAT71(v11,v10);
        a0[2] = v12;
        a0[3] = v13;
        return;
      }
      v4 = v10;
      if dat_109a3e0f8 != 0 {
        v5 = &mut v3;
        v21 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtReNtB6_5Debug3fmtCse8sEpx4w0MC_14delta_settings;
        v22 = &mut v4;
        v23 = __RNvXs9_NtCs3N5aYKVk5GD_3url6parserNtB5_10ParseErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v6[0] = 0;
        v30 = 0x1086b334a;
        v31 = 0xe;
        v34 = &mut v5;
        v33 = 0x1093ede70;
        v2 = 0;
        v24 = 0x1086b334a;
        v25 = dat_106fe70a0;
        v26 = dat_106fe70a8;
        v27 = _crates_delta_settings_src_delta_settings_rs_;
        v28 = dat_1073974e0;
        v29 = dat_1073974e8;
        v32 = dat_1086b32b0;
        v35 = v6;
        v36 = 0x109879320;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v7,&mut v2);
      }
    }
  }
  *a0 = -1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a6fde4; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore11save_update
// Demangled: <delta_settings::settings_document::SettingsStore>::save_update
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore11save_update(mut a0: *mut u32, mut a1: u64, mut a2: u64, mut a3: *mut u64) -> i64
{
  let mut v1: [u8; 16]; // q0 | stack - 0x158 | stack - 0x160
  let mut v2: i64; // stack - 0x160 | stack - 0xc8 | x8
  let mut v3: i64; // stack - 0xc8 | x8
  let mut v4: i64; // q0 | q1 | stack - 0x118 | stack - 0x80 | x8
  let mut v5: i64; // stack - 0xc0 | x0 | x19
  let mut v6: i64; // stack - 0x158 | stack - 0xc0 | x0
  let mut v7: [u8; 16]; // q1 | stack - 0x150 | stack - 0xb8
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x140 | stack - 0xa8
  let mut v9: u64; // d0 | d1 | stack - 0x130 | stack - 0x98
  let mut v10: u64; // q0 | q1 | stack - 0x128 | stack - 0x90
  let mut v11: u64; // d0 | d1 | stack - 0x120 | stack - 0x88
  let mut v12: u64; // d1 | stack - 0x110 | stack - 0x78
  let mut v13: u64; // q1 | stack - 0x108 | stack - 0x70
  let mut v14: u64; // d0 | stack - 0x100 | stack - 0x68
  let mut v15: u64; // q0 | stack - 0x60 | stack - 0xf8
  let mut v16: u64; // d0 | d1 | stack - 0x58 | stack - 0xf0
  let mut v17: u64; // q0 | q1 | stack - 0x50 | stack - 0xe8
  let mut v18: u64; // d0 | d1 | stack - 0x48 | stack - 0xe0
  let mut v19: u64; // q0 | q1 | stack - 0x40 | stack - 0xd8
  let mut v20: u64; // stack - 0x38 | stack - 0xd0 | x10 | x8
  let mut v21: i64; // stack - 0xc0 | x0
  let mut v22: [u8; 16]; // q1 | stack - 0xb8
  let mut v23: [u8; 16]; // q0 | stack - 0xa8
  let mut v24: u64; // d0 | stack - 0x98
  let mut v25: u64; // q0 | stack - 0x90
  let mut v26: u64; // d1 | stack - 0x88
  let mut v27: i64; // q1 | stack - 0x80
  let mut v28: u64; // d1 | stack - 0x78
  let mut v29: u64; // q1 | stack - 0x70
  let mut v30: u64; // d0 | stack - 0x68
  let mut v31: u64; // q0 | stack - 0x60
  let mut v32: u64; // d0 | stack - 0x58
  let mut v33: u64; // q0 | stack - 0x50
  let mut v34: u64; // d1 | stack - 0x48
  let mut v35: u64; // q1 | stack - 0x40
  let mut v36: u64; // stack - 0x38 | x10
  
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15edited_document(&mut v3,a0,a1,a2);
  v5 = v21;
  if v3 != -1 {
    v16 = v32;
    v17 = v33;
    v18 = v34;
    v19 = v35;
    v20 = v36;
    v9 = v24;
    v10 = v25;
    v11 = v26;
    v4 = v27;
    v12 = v28;
    v13 = v29;
    v14 = v30;
    v15 = v31;
    v7._0_16_ = v22._0_16_;
    v8._0_16_ = v23._0_16_;
    v2 = v3;
    v6 = v21;
    if (*(&mut a0[0x5c] as *mut i64) == 0 || (v5 = (**((*(&mut a0[0x5e] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut a0[0x5c] as *mut i64),&mut v2), v5 == 0)) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut a0[0x1c]);
      if *(&mut a0[0x2e] as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut a0[0x2e]);
      }
      *(&mut a0[0x34] as *mut u64) = v14;
      *(&mut a0[0x36] as *mut u64) = v15;
      *(&mut a0[0x38] as *mut u64) = v16;
      *(&mut a0[0x3a] as *mut u64) = v17;
      *(&mut a0[0x3c] as *mut u64) = v18;
      *(&mut a0[0x3e] as *mut u64) = v19;
      *(&mut a0[0x40] as *mut u64) = v20;
      *(&mut a0[0x24] as *mut u64) = v8._0_8_;
      *(&mut a0[0x26] as *mut u64) = v8._8_8_;
      *(&mut a0[0x28] as *mut u64) = v9;
      *(&mut a0[0x2a] as *mut u64) = v10;
      *(&mut a0[0x2c] as *mut u64) = v11;
      *(&mut a0[0x2e] as *mut i64) = v4;
      *(&mut a0[0x30] as *mut u64) = v12;
      *(&mut a0[0x32] as *mut u64) = v13;
      v1._8_8_ = v6;
      v1._0_8_ = v2;
      *(&mut a0[0x1c] as *mut [u8; 16]) = v1._0_16_;
      *(&mut a0[0x20] as *mut [u8; 16]) = v7._0_16_;
      if *a0 & 1 != 0 {
        __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderbE10do_send_nbCse8sEpx4w0MC_14delta_settings(&mut a0[2],1);
      }
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return 0;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v2);
    if v4 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v4);
    }
  }
  return v5;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a6ff2c; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore13cloud_failure
// Demangled: <delta_settings::settings_document::SettingsStore>::cloud_failure
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore13cloud_failure(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x98
  let mut v2: u64; // stack - 0xc8 | x1
  let mut v3: *mut u64; // stack - 0xb8 | x8
  let mut v4: [u64; 2]; // stack - 0xa8
  let mut v5: u8; // stack - 0x21
  let mut v6: u64; // stack - 0x98
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: u64; // stack - 0xc0 | x2
  let mut v9: *mut *const (); // stack - 0xb0
  let mut v10: *mut u8; // stack - 0x90
  let mut v11: u64; // d0 | ram 0x10776b570 | stack - 0x88 | x8
  let mut v12: u64; // q0 | ram 0x10776b578 | stack - 0x80
  let mut v13: *mut u8; // stack - 0x78
  let mut v14: u64; // d0 | ram 0x1086b4f50 | stack - 0x70
  let mut v15: u64; // q0 | ram 0x1086b4f58 | stack - 0x68
  let mut v16: *mut u8; // stack - 0x60
  let mut v17: u64; // stack - 0x58
  let mut v18: u64; // d0 | ram 0x1086b4f78 | stack - 0x50
  let mut v19: u64; // stack - 0x48
  let mut v20: *mut *mut u64; // stack - 0x40 | x10
  let mut v21: *mut u64; // stack - 0x38 | x8
  let mut v22: u64; // stack - 0x30
  
  v2 = a1;
  v8 = a2;
  if dat_109a3e0f8 != 0 {
    v3 = &mut v2;
    v9 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCse8sEpx4w0MC_14delta_settings;
    v4[0] = 0;
    v16 = _delta_settings::settings_documentdelta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_;
    v17 = 0x21;
    v20 = &mut v3;
    v19 = 0x109457e24;
    v6 = 0;
    v10 = _delta_settings::settings_documentdelta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_;
    v11 = dat_10776b570;
    v12 = dat_10776b578;
    v13 = _crates_delta_settings_src_settings_document_rs_;
    v14 = dat_1086b4f50;
    v15 = dat_1086b4f58;
    v18 = dat_1086b4f78;
    v21 = v4;
    v22 = 0x109879320;
    __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v5,&mut v6);
    a1 = v2;
    a2 = v8;
  }
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v6,a1,a2);
  if *((a0 as i64 + 0x140) as *mut u8) != 0xff && 0x18 < *((a0 as i64 + 0x140) as *mut u8) {
    v7 = **((a0 as i64 + 0x148) as *mut *mut i64);
    **((a0 as i64 + 0x148) as *mut *mut i64) = v7 + -1;
    LORelease();
    if v7 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(a0 as i64 + 0x148);
    }
  }
  v1._8_8_ = v10 as u64;
  v1._0_8_ = v6;
  *((a0 as i64 + 0x140) as *mut [u8; 16]) = v1._0_16_;
  *((a0 as i64 + 0x150) as *mut u64) = v11;
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15sync_load_error(a0,a3);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a70050; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore14set_load_error
// Demangled: <delta_settings::settings_document::SettingsStore>::set_load_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore14set_load_error(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: u64) // return-dupe x2
{
  let mut v1: u8; // w20
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: u8; // w8
  let mut v4: *mut i64; // x8
  let mut v5: [u8; 16]; // q0 | stack - 0x60
  let mut v6: u64; // stack - 0x50 | x8 | x9
  
  v3 = *((a0 as i64 + 0x128) as *mut u8);
  v1 = (*a1)[0];
  if v3 != 0xff { // branch-flip
    if v1 != 0xff { // branch-flip
      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 0x128) & 1 != 0 {
        if v1 <= 0x18 {
          return;
        }
        v4 = *(&mut (*a1)[8] as *mut *mut i64);
        v2 = *v4;
        *v4 = v2 + -1;
        LORelease();
        if v2 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut (*a1)[8]); // tail-call
        return;
      }
      v3 = (*((a0 as i64 + 0x128) as *mut [u8; 16]))[0];
      v5._0_16_ = *a1;
      v6 = *(a1[1] as *mut u64);
      if v3 == 0xff {
        /* kuna: unstructured goto to label_104a70100 */ panic!("kuna: unstructured goto to label_104a70100");
      }
    }
    else {
      v5._0_16_ = *a1;
      v6 = *(a1[1] as *mut u64);
    }
    if 0x19 <= v3 {
      v2 = **((a0 as i64 + 0x130) as *mut *mut i64);
      **((a0 as i64 + 0x130) as *mut *mut i64) = v2 + -1;
      LORelease();
      if v2 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(a0 as i64 + 0x130);
      }
    }
  }
  else {
    if v1 == 0xff {
      return;
    }
    v5._0_16_ = *a1;
    v6 = *(a1[1] as *mut u64);
  }
// label_104a70100:
  *((a0 as i64 + 0x128) as *mut [u8; 16]) = v5._0_16_;
  *((a0 as i64 + 0x138) as *mut u64) = v6;
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15sync_load_error(a0,a2); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a701a8; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15edited_document
// Demangled: <delta_settings::settings_document::SettingsStore>::edited_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15edited_document(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64, mut a3: u64)
{
  let mut v1: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x118 | stack - 0x1b0 | stack - 0x97 | stack - 0x98 | stack - 0xa0 | w8 | x8
  let mut v2: i64; // stack - 0x110 | x0
  let mut v3: [u8; 16]; // q1 | stack - 0x140 | stack - 0x78 | stack - 0x80
  let mut v4: [u8; 16]; // q0 | stack - 0x130 | stack - 0x68 | stack - 0x70
  let mut v5: [u8; 16]; // q0 | stack - 0x1f8
  let mut v6: i64; // d0 | stack - 0x110 | stack - 0x118 | stack - 0xa0 | stack - 0xf8 | x21 | x22 | x8
  let mut v7: i64; // d0 | stack - 0x118 | stack - 0xa0 | x8
  let mut v8: i64; // stack - 0xc8 | stack - 0xd0 | x20 | x21
  let mut v9: i64; // stack - 0x160 | stack - 0xa0 | x8
  let mut v10: *mut i64; // x0
  let mut v11: u64; // stack - 0x158 | x0
  let mut v12: i64; // x8 | x9
  let mut v13: i64; // stack - 0x118 | stack - 0xd0 | x20 | x21
  let mut v14: i64; // stack - 0x110 | stack - 0x118 | stack - 0xc8 | stack - 0xf8 | x21 | x22
  let mut v15: [u8; 16]; // q1 | stack - 0x1e8
  let mut v16: u64; // d0 | stack - 0x1d8
  let mut v17: u64; // q0 | stack - 0x1d0
  let mut v18: u64; // d1 | stack - 0x1c8
  let mut v19: u64; // q1 | stack - 0x1c0
  let mut v20: u64; // d0 | stack - 0x1b8
  let mut v21: i64; // d0 | d1 | q0 | q1 | stack - 0x108 | stack - 0x1a0 | stack - 0x90
  let mut v22: u64; // d0 | q0 | q1 | stack - 0x100 | stack - 0x198 | stack - 0x88
  let mut v23: [u8; 16]; // d0 | d1 | q0 | stack - 0x190 | stack - 0x78 | stack - 0x80 | stack - 0xf0 | stack - 0xf8
  let mut v24: [u8; 16]; // d0 | q1 | q2 | stack - 0x180 | stack - 0x68 | stack - 0x70 | stack - 0xe8 | x8
  let mut v25: u64; // q0 | stack - 0x170 | stack - 0x60 | x8
  let mut v26: u64; // stack - 0x168 | x8
  let mut v27: u64; // stack - 0x158 | x0
  let mut v28: i64; // d0 | stack - 0x150 | stack - 0x90
  let mut v29: u64; // q0 | stack - 0x148 | stack - 0x88
  let mut v30: u64; // stack - 0x120 | stack - 0x60 | x9
  let mut v31: i64; // q0 | stack - 0x108 | stack - 0x110 | stack - 0x98 | x0 | x22 | x8
  let mut v32: i64; // d0 | d1 | stack - 0x108 | stack - 0x90 | x8
  let mut v33: u64; // q0 | q1 | stack - 0x100 | stack - 0x88
  let mut v34: i64; // d0 | stack - 0x110 | stack - 0x118 | stack - 0x80 | stack - 0xf8 | x22
  let mut v35: i64; // q0 | stack - 0x108 | stack - 0x78 | stack - 0xf0 | x8
  let mut v36: u64; // stack - 0x70 | stack - 0xe8 | x8
  let mut v37: u64; // stack - 0x68 | stack - 0xe0
  let mut v38: u64; // stack - 0x60 | stack - 0xd8 | x9
  let mut v39: i64; // stack - 0xc0 | stack - 0xc8 | x21 | x8
  let mut v40: i64; // stack - 0xc0 | x8
  let mut v41: u64; // stack - 0xb8
  let mut v42: i64; // stack - 0xb0 | stack - 0xc8 | x21
  let mut v43: i64; // stack - 0xa8 | stack - 0xc0 | x8
  let mut v44: u8; // stack - 0x98 | w8
  let mut v45: [u8; 7]; // stack - 0x97
  let mut v46: i64; // d0 | d1 | q0 | stack - 0x108 | stack - 0x90
  let mut v47: u64; // q0 | q1 | stack - 0x100 | stack - 0x88
  let mut v48: i64; // d0 | stack - 0x80 | stack - 0xf8
  let mut v49: i64; // q0 | stack - 0x78 | stack - 0xf0
  let mut v50: u64; // stack - 0x70 | stack - 0xe8 | x8
  let mut v51: u64; // d0 | stack - 0x68
  let mut v52: u64; // q0 | stack - 0x60 | x8 | x9
  
  __RNvXs0_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB5_16SettingsDocumentNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,a1 as i64 + 0x70);
  if v1._0_8_ != -1 { // branch-flip
    __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v6,a2);
    v13 = v6;
    v14 = v31;
    if v6 != -1 {
      /* kuna: unstructured goto to label_104a7020c */ panic!("kuna: unstructured goto to label_104a7020c");
    }
// label_104a7048c:
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *((*a0 as i64 + 8) as *mut i64) = v31;
  }
  else {
    v12 = *((a1 as i64 + 0x70) as *mut u64) ^ 0x8000000000000000;
    if 0 <= (*((a1 as i64 + 0x70) as *mut u64) as i64) {
      v12 = 5;
    }
    if 3 <= v12 { // branch-flip
      if v12 != 3 { // branch-flip
        if v12 != 4 { // branch-flip
          v34 = SUB168(dat_109879d10,8);
          v33 = SUB168(dat_109879d10,0);
          v36 = SUB168(dat_109879d20,8);
          v35 = SUB168(dat_109879d20,0);
          v6 = 0;
          v31 = 8;
          v32 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v6,a1 as i64 + 0x70);
          v7 = v6;
          v45 = ((v31 as u64) >> 8) as [u8; 7];
          v44 = v31 as u8;
          v46 = v32;
          v47 = v33;
          v48 = v34;
          v49 = v35;
          v50 = v36;
          v51 = *((a1 as i64 + 0xa8) as *mut u64);
          v52 = *((a1 as i64 + 0xb0) as *mut u64);
        }
        else {
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v7 as u64 | 8,*((a1 as i64 + 0x80) as *mut u64),*((a1 as i64 + 0x88) as *mut u64));
          v7 = -0x7ffffffffffffffc;
        }
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7 as u64 | 8,a1 as i64 + 0x78);
        v7 = -0x7ffffffffffffffd;
      }
    }
    else if v12 != 0 { // branch-flip
      if v12 != 1 { // branch-flip
        v46 = *((a1 as i64 + 0x80) as *mut i64);
        v45 = ((*((a1 as i64 + 0x78) as *mut u64) as u64) >> 8) as [u8; 7];
        v44 = *((a1 as i64 + 0x78) as *mut u64) as u8;
        v7 = -0x7ffffffffffffffe;
      }
      else {
        v44 = *((a1 as i64 + 0x78) as *mut u8);
        v7 = -0x7fffffffffffffff;
      }
    }
    else {
      v7 = -0x8000000000000000;
    }
    v1[8] = v44;
    v1._0_8_ = v7;
    v1._9_7_ = v45;
    v21 = v46;
    v22 = v47;
    v23._8_8_ = v49;
    v23._0_8_ = v48;
    v24._8_8_ = v51;
    v24._0_8_ = v50;
    v25 = v52;
    __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v6,a2);
    v13 = v6;
    v14 = v31;
    if v6 == -1 {
      /* kuna: unstructured goto to label_104a7048c */ panic!("kuna: unstructured goto to label_104a7048c");
    }
// label_104a7020c:
    v35 = v32;
    v31 = v32;
    v32 = 0;
    v33 = 0;
    v6 = v14;
    v34 = v14;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v7,&mut v6);
    v11 = CONCAT71(v45,v44);
    if v7 != -1 { // branch-flip
      v3._8_8_ = v49;
      v3._0_8_ = v48;
      v28 = v46;
      v29 = v47;
      v4._8_8_ = v51;
      v4._0_8_ = v50;
      v30 = v52;
      v9 = v7;
      v27 = v11;
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
      }
      __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v8,a3);
      v14 = v39;
      v13 = v8;
      if v8 != -1 { // branch-flip
        v43 = v40;
        v8 = v39;
        v39 = v40;
        v40 = 0;
        v41 = 0;
        v42 = v14;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v7,&mut v8);
        v2 = CONCAT71(v45,v44);
        if v7 != -1 {
          v32 = v46;
          v33 = v47;
          v35 = v49;
          v34 = v48;
          v37 = v51;
          v36 = v50;
          v38 = v52;
          v6 = v7;
          v31 = v2;
          if v13 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
          }
          __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(v5,&mut v9,&mut v6);
          *(a0[6] as *mut u64) = v22;
          *(&mut a0[6][8] as *mut u64) = v23._0_8_;
          *(a0[7] as *mut u64) = v23._8_8_;
          *(&mut a0[7][8] as *mut u64) = v24._0_8_;
          *(a0[8] as *mut u64) = v24._8_8_;
          *(&mut a0[8][8] as *mut u64) = v25;
          *(a0[9] as *mut u64) = v26;
          *(a0[2] as *mut u64) = v16;
          *(&mut a0[2][8] as *mut u64) = v17;
          *(a0[3] as *mut u64) = v18;
          *(&mut a0[3][8] as *mut u64) = v19;
          *(a0[4] as *mut u64) = v20;
          *(&mut a0[4][8] as *mut u64) = v1._0_8_;
          *(a0[5] as *mut u64) = v1._8_8_;
          *(&mut a0[5][8] as *mut i64) = v21;
          *a0 = v5._0_16_;
          a0[1] = v15._0_16_;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v6);
          v10 = &mut v9;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v10); // return-dupe
          return;
        }
        v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v2);
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *((*a0 as i64 + 8) as *mut u64) = v11;
        if v13 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
        }
      }
      else {
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *((*a0 as i64 + 8) as *mut i64) = v39;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v9);
    }
    else {
      v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v11);
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      *((*a0 as i64 + 8) as *mut u64) = v11;
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
      }
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v5);
  v10 = v1 as *mut i64;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v10);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a70508; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15sync_load_error
// Demangled: <delta_settings::settings_document::SettingsStore>::sync_load_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15sync_load_error(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x90 | stack - 0xa8 | stack - 0xb0
  let mut v4: [u8; 16]; // q0 | stack - 0x58 | stack - 0x5c | stack - 0x60 | stack - 0xc0
  let mut v5: [u8; 16]; // q0 | stack - 0x58 | stack - 0x5c | stack - 0x60 | stack - 0x90 | stack - 0xc0
  let mut v6: i32; // stack - 0xf0 | w8 | w9
  let mut v7: i32; // stack - 0x70 | w8
  let mut v8: [u8; 16]; // q0 | stack - 0x70 | stack - 0x90 | w21 | x8
  let mut v9: i32; // stack - 0x70 | stack - 0xd0 | w8
  let mut v10: u64; // d0 | stack - 0xb0
  let mut v11: *mut u64; // x0
  let mut v12: i64; // stack - 0x88 | tmp_ldxn | x0 | x21 | x8
  let mut v13: u64; // x9
  let mut v14: i64; // tmp_ldxn | x10 | x8
  let mut v15: u64; // x11
  let mut v16: i64; // x13
  let mut v17: i64; // stack - 0x88 | tmp_ldxn | x0 | x20 | x8
  let mut v18: u8; // stack - 0x90 | w21
  let mut v19: u64; // d2
  let mut v20: i32; // stack - 0xec | w9
  let mut v21: i64; // stack - 0xe8 | x0
  let mut v22: i32; // stack - 0x6c | stack - 0xcc
  let mut v23: u32; // stack - 0x68 | stack - 0xc8
  let mut v24: u32; // stack - 0x64 | stack - 0xc4
  let mut v25: u32; // stack - 0x60 | stack - 0xc0
  let mut v26: [u8; 12]; // stack - 0xbc
  let mut v27: u64; // q0 | stack - 0xa8
  let mut v28: u64; // stack - 0x80 | stack - 0xa0 | x8
  let mut v29: [u8; 16]; // q1 | stack - 0x80 | stack - 0xa0 | x8
  let mut v30: i32; // stack - 0x6c | w8
  let mut v31: u32; // stack - 0x68
  let mut v32: u32; // stack - 0x64
  let mut v33: u32; // stack - 0x60
  let mut v34: u32; // stack - 0x5c
  let mut v35: u64; // stack - 0x58
  
  v17 = *a1;
  if *((v17 + 0x408) as *mut i64) == 0 {
// label_104a705e8:
    v6 = 0;
// label_104a705ec:
    v17 = a1[2];
    v5._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
    if (v17 == -1 || (v12 = *((v17 + 8) as *mut i64), *((v17 + 8) as *mut i64) = v12 + 1, 0 <= v12)) {
      v29._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
      v8._0_16_ = v5._0_16_;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v7,v8);
      if v7 != 0 {
        v23 = v31;
        v22 = v30;
        v24 = v32;
        v4._4_4_ = v34;
        v4._0_4_ = v33;
        v4._8_8_ = v35;
        v26._0_12_ = SUB1612(v4._0_16_,4);
        v25 = v33;
        v9 = v7;
        if v17 != -1 {
          v12 = *((v17 + 8) as *mut i64);
          *((v17 + 8) as *mut i64) = v12 + -1;
          LORelease();
          if v12 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
          }
        }
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v7,&mut v9);
        v12 = CONCAT44(v32,v31);
// label_104a70684:
        if v12 != -1 {
          v17 = *((v12 + 8) as *mut i64);
          *((v12 + 8) as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
          }
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v9);
        v17 = CONCAT44(v24,v23);
        if v17 != -1 {
          v12 = *((v17 + 8) as *mut i64);
          *((v17 + 8) as *mut i64) = v12 + -1;
          LORelease();
          if v12 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
          }
        }
        if (v6 != 0 && (v21 != -1)) {
          v17 = *((v21 + 8) as *mut i64);
          *((v21 + 8) as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
          }
        }
        return;
      }
// label_104a709d8:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextErrorcontextsourcestringConflictingPromptsEmptyFieldfieldTooLongmaximumInvalidNameInvalidProviderKeytableMissingProviderPrefixThinkingWithoutModelEmptyModelInvalidIdiderrorInvalidProfileMissingDescriptionTooManyProfilesSqliteSerializationDeserializationSchemaSchemaVersionMismatchfoundStorageClosedNodeNotFoundnode_typeAnyhowInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrormsgsqloffsetInvalidDatabaseIndexIntegervalid_up_toerror_lena_Display_implementation_returned_an_error_unexpectedlyextended_codeEmptyHostIdnaErrorInvalidPortInvalidIpv4AddressInvalidIpv6AddressInvalidDomainCharacterRelativeUrlWithoutBaseRelativeUrlWithCannotBeABaseBaseSetHostOnCannotBeABaseUrlUnauthorizedForbiddenInvalidRequestcurrentEncryptionUnavailableUnreadableUnavailabledescription___is_deprecated__use_Display_,0x34,0x1098789f0);
    }
    (*(SoftwareBreakpoint(1,0x104a709f4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v12 = 0;
  v13 = *((v17 + 0x3f8) as *mut u64);
  v14 = *((v17 + 0x3f0) as *mut i64);
  v5._0_16_ = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v15 = v13 & 0xdc302396a8f106eb;
  v19 = *((v14 + v15) as *mut u64);
  v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == SUB161(v5._0_16_,7)),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == SUB161(v5._0_16_,6)),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == SUB161(v5._0_16_,5)),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == SUB161(v5._0_16_,4)),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == SUB161(v5._0_16_,3)),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == SUB161(v5._0_16_,2)),CONCAT11(-(((v19 as u64) >> 8) as u8 == SUB161(v5._0_16_,1)),-(v19 as u8 == SUB161(v5._0_16_,0))))))))) & 0x8080808080808080;
  loop {
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v16 = v14 + (v15 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v13) * -0x20;
      if *((v16 + -0x18) as *mut i64) != -0x23cfdc69570ef915 || *((v16 + -0x20) as *mut i64) != 0xf31ebd8273f576b {
        v1 = v1 - 1 & v1;
        continue;
      }
      v12 = *((v16 + -0x10) as *mut i64);
      (**((*((v16 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v7,v12);
      if CONCAT44(v32,v31) == -0x23cfdc69570ef915 && CONCAT44(v30,v7) == 0xf31ebd8273f576b {
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v6,v12 + 0x18);
        if v6 != 0 {
          v12 = a1[2];
          v5._0_16_ = *(&mut a1[1] as *mut [u8; 16]);
          if (v12 != -1 && (v14 = *((v12 + 8) as *mut i64), *((v12 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
            (*(SoftwareBreakpoint(1,0x104a709f4) as *mut *const ()))();
            return;
          }
          v29._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
          v8._0_16_ = v5._0_16_;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v7,v8);
          if v7 == 0 {
            /* kuna: unstructured goto to label_104a709d8 */ panic!("kuna: unstructured goto to label_104a709d8");
          }
          v23 = v31;
          v22 = v30;
          v24 = v32;
          v5._4_4_ = v34;
          v5._0_4_ = v33;
          v5._8_8_ = v35;
          v26._0_12_ = SUB1612(v5._0_16_,4);
          v25 = v33;
          v9 = v7;
          if v12 != -1 {
            v14 = *((v12 + 8) as *mut i64);
            *((v12 + 8) as *mut i64) = v14 + -1;
            LORelease();
            if v14 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v7,&mut v9);
          v12 = CONCAT44(v32,v31);
          if (v20 != v30 || (v6 != v7)) {
            /* kuna: unstructured goto to label_104a70684 */ panic!("kuna: unstructured goto to label_104a70684");
          }
          if v12 != -1 {
            v14 = *((v12 + 8) as *mut i64);
            *((v12 + 8) as *mut i64) = v14 + -1;
            LORelease();
            if v14 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
            }
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v9);
          v12 = CONCAT44(v24,v23);
          if v12 != -1 {
            v14 = *((v12 + 8) as *mut i64);
            *((v12 + 8) as *mut i64) = v14 + -1;
            LORelease();
            if v14 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x50,8);
            }
          }
          if (v6 != 0 && (v21 != -1)) {
            v12 = *((v21 + 8) as *mut i64);
            *((v21 + 8) as *mut i64) = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
            }
          }
          if *((a0 as i64 + 0x128) as *mut u8) != 0xff { // branch-flip
            v11 = (a0 as i64 + 0x128) as *mut u64;
            if *((a0 as i64 + 0x128) as *mut u8) == 0x19 {
              /* kuna: unstructured goto to label_104a709c0 */ panic!("kuna: unstructured goto to label_104a709c0");
            }
// label_104a708e4:
            v10 = *v11;
            v27 = v11[1];
            v28 = v11[2];
          }
          else {
            if *((a0 as i64 + 0x140) as *mut u8) == 0xff {
              v8[0] = 0xff;
              v3._0_16_ = v8._0_16_;
              v18 = 0xff;
              /* kuna: unstructured goto to label_104a70908 */ panic!("kuna: unstructured goto to label_104a70908");
            }
            v11 = (a0 as i64 + 0x140) as *mut u64;
            if *((a0 as i64 + 0x140) as *mut u8) != 0x19 {
              /* kuna: unstructured goto to label_104a708e4 */ panic!("kuna: unstructured goto to label_104a708e4");
            }
// label_104a709c0:
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v10,v11);
          }
          v3._8_8_ = v27;
          v3._0_8_ = v10;
          v29._0_8_ = v28;
          v8[0] = v10 as u8;
          v18 = v8[0];
// label_104a70908:
          v8._0_16_ = v3._0_16_;
          v17 = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App6globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBN_(v17,0x109875420);
          if *((v17 + 0x278) as *mut u8) != 0xff { // branch-flip
            if (v18 != 0xff && (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v17 + 0x278,v8) & 1 != 0)) {
              if v18 <= 0x18 {
                return;
              }
              v17 = *(v8._8_8_ as *mut i64);
              *(v8._8_8_ as *mut i64) = v17 + -1;
              LORelease();
              if v17 != 1 {
                return;
              }
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v8 as u64 | 8);
              return;
            }
          }
          else if v18 == 0xff {
            return;
          }
          v32 = SUB164(v8._0_16_,0xc);
          v31 = SUB164(v8._0_16_,8);
          v30 = SUB164(v8._0_16_,4);
          v7 = SUB164(v8._0_16_,0);
          v34 = SUB164(v29._0_16_,4);
          v33 = SUB164(v29._0_16_,0);
          __RINvXs_CsknDSj2gI8Pz_4gpuiINtNtNtB5_3app7context7ContextNtNtCse8sEpx4w0MC_14delta_settings17settings_document13SettingsStoreENtB5_16BorrowAppContext13update_globalNtBW_8SettingsuNCNvMs_BU_BS_15sync_load_error0EBW_(a1,&mut v7,0x109875dc0);
          return;
        }
        /* kuna: unstructured goto to label_104a705ec */ panic!("kuna: unstructured goto to label_104a705ec");
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
      /* kuna: unstructured goto to label_104a709d8 */ panic!("kuna: unstructured goto to label_104a709d8");
    }
    if NEON_umaxv(CONCAT17(-(((v19 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v19 as u64) >> 8) as u8 == 0xff),-(v19 as u8 == 0xff)))))))),1) & 1 != 0 {
      /* kuna: unstructured goto to label_104a705e8 */ panic!("kuna: unstructured goto to label_104a705e8");
    }
    v12 += 8;
    v15 = v15 + v12 & v13;
    v19 = *((v14 + v15) as *mut u64);
    v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == SUB161(v5._0_16_,7)),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == SUB161(v5._0_16_,6)),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == SUB161(v5._0_16_,5)),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == SUB161(v5._0_16_,4)),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == SUB161(v5._0_16_,3)),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == SUB161(v5._0_16_,2)),CONCAT11(-(((v19 as u64) >> 8) as u8 == SUB161(v5._0_16_,1)),-(v19 as u8 == SUB161(v5._0_16_,0))))))))) & 0x8080808080808080;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a709f4; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16install_document
// Demangled: <delta_settings::settings_document::SettingsStore>::install_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16install_document(mut a0: *mut u16, mut a1: *mut i64, mut a2: *mut [u8; 16], mut a3: i64, mut a4: *mut u64, mut a5: *mut i64) // return-dupe x2
{
  let mut v1: u32; // stack - 0x110 | w20 | w26
  let mut v2: u32; // stack - 0x10c | stack - 0x68c | w27 | w28
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // q0 | stack - 0x110 | stack - 0x628 | stack - 0x62c | stack - 0x630 | stack - 0x638 | stack - 0x650
  let mut v5: [u8; 16]; // q0 | stack - 0x628 | stack - 0x62c | stack - 0x630 | stack - 0x650
  let mut v6: [u8; 16]; // q0 | stack - 0x628 | stack - 0x62c | stack - 0x630
  let mut v7: [u8; 16]; // q1 | stack - 0x100 | stack - 0xf8
  let mut v8: u64; // stack - 0x108 | x25
  let mut v9: i32; // stack - 0x640 | w8
  let mut v10: [u8; 16]; // q0 | stack - 0x110 | x25 | x28
  let mut v11: i32; // stack - 0x640 | stack - 0x660 | w8
  let mut v12: i32; // stack - 0x680 | w8 | w9
  let mut v13: i64; // stack - 0x3a8 | stack - 0x640 | x21
  let mut v14: u32; // stack - 0x630
  let mut v15: [u8; 648]; // stack - 0x398
  let mut v16: i64; // stack - 0x108 | tmp_ldxn | x0 | x22 | x25 | x8
  let mut v17: u64; // x9
  let mut v18: u64; // x12 | x8 | x9
  let mut v19: i64; // tmp_ldxn | x10 | x8
  let mut v20: u64; // x11
  let mut v21: i64; // x13
  let mut v22: i64; // stack - 0x108 | tmp_ldxn | x0 | x23 | x8
  let mut v23: *mut u64; // x25
  let mut v24: *mut i64; // stack - 0x698 | x27
  let mut v25: u64; // d2 | stack - 0x110 | x0 | x28
  let mut v26: i32; // stack - 0x67c | w9
  let mut v27: i64; // stack - 0x678 | x0
  let mut v28: i32; // stack - 0x63c | stack - 0x65c
  let mut v29: u32; // stack - 0x638 | stack - 0x658
  let mut v30: u32; // stack - 0x634 | stack - 0x654
  let mut v31: u32; // stack - 0x630 | stack - 0x650
  let mut v32: [u8; 12]; // stack - 0x64c
  let mut v33: i32; // stack - 0x63c | w8
  let mut v34: u32; // stack - 0x638
  let mut v35: u32; // stack - 0x634
  let mut v36: u32; // stack - 0x62c
  let mut v37: u64; // q1 | stack - 0x628 | stack - 0xf8
  let mut v38: u64; // d0 | stack - 0x620 | stack - 0xf0
  let mut v39: u64; // q0 | stack - 0x618 | stack - 0xe8
  let mut v40: u64; // d1 | stack - 0x610 | stack - 0xe0 | x8
  let mut v41: [u8; 16]; // q0 | q1 | stack - 0x608 | x9
  let mut v42: u64; // stack - 0x3a0 | stack - 0x638 | x26
  let mut v43: u64; // d1 | stack - 0x100 | stack - 0x630
  let mut v44: u64; // q1 | stack - 0xf8
  let mut v45: i64; // d0 | stack - 0xf0
  let mut v46: [u8; 16]; // d1 | q0 | q1 | ram 0x109879d20 | stack - 0xe8 | x8
  let mut v47: i64; // q1 | stack - 0xd8
  let mut v48: i64; // d0 | stack - 0xd0
  let mut v49: i64; // q0 | stack - 0xc8
  let mut v50: i64; // d1 | stack - 0xc0
  let mut v51: i64; // q1 | stack - 0xb8
  let mut v52: i64; // d0 | stack - 0xb0
  let mut v53: i64; // q0 | stack - 0xa8
  let mut v54: i64; // d1 | stack - 0xa0
  let mut v55: i64; // q1 | stack - 0x98
  let mut v56: i64; // d0 | stack - 0x90
  let mut v57: i64; // q0 | stack - 0x88
  let mut v58: i64; // stack - 0x80 | x8
  
  v22 = *a5;
  if *((v22 + 0x408) as *mut i64) != 0 {
    v16 = 0;
    v17 = *((v22 + 0x3f8) as *mut u64);
    v19 = *((v22 + 0x3f0) as *mut i64);
    v4._0_16_ = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v20 = v17 & 0xdc302396a8f106eb;
    v25 = *((v19 + v20) as *mut u64);
    v18 = CONCAT17(-(((v25 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v25 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v25 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v25 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v25 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v25 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v25 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v25 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
// label_104a70a84:
    if v18 != 0 {
      v3 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v21 = v19 + (v20 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v17) * -0x20;
      if *((v21 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v21 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
        v16 = *((v21 + -0x10) as *mut i64);
        (**((*((v21 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v9,v16);
        if CONCAT44(v35,v34) != -0x23cfdc69570ef915 || CONCAT44(v33,v9) != 0xf31ebd8273f576b { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
        }
        else {
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v12,v16 + 0x18);
          if v12 == 0 {
            /* kuna: unstructured goto to label_104a70af0 */ panic!("kuna: unstructured goto to label_104a70af0");
          }
          v1 = *(*(&mut a5[1] as *mut [u8; 16]) as *mut u32);
          v2 = *((a5 as i64 + 0xc) as *mut u32);
          v16 = a5[2];
          v4._0_16_ = *(&mut a5[1] as *mut [u8; 16]);
          if (v16 != -1 && (v19 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v19 + 1, v19 < 0)) {
            (*(SoftwareBreakpoint(1,0x104a71208) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          v44 = SUB168(*(&mut a5[3] as *mut [u8; 16]),8);
          v43 = SUB168(*(&mut a5[3] as *mut [u8; 16]),0);
          v10._0_16_ = v4._0_16_;
          __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v9,v10);
          if v9 == 0 {
            /* kuna: unstructured goto to label_104a711ec */ panic!("kuna: unstructured goto to label_104a711ec");
          }
          v29 = v34;
          v28 = v33;
          v30 = v35;
          v5._4_4_ = v36;
          v5._0_4_ = v14;
          v5._8_8_ = v37;
          v32._0_12_ = SUB1612(v5._0_16_,4);
          v31 = v14;
          v11 = v9;
          if v16 != -1 {
            v19 = *((v16 + 8) as *mut i64);
            *((v16 + 8) as *mut i64) = v19 + -1;
            LORelease();
            if v19 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
            }
          }
          __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v9,&mut v11);
          v16 = CONCAT44(v35,v34);
          if (v26 != v33 || (v12 != v9)) {
            /* kuna: unstructured goto to label_104a70b88 */ panic!("kuna: unstructured goto to label_104a70b88");
          }
          if v16 != -1 {
            v19 = *((v16 + 8) as *mut i64);
            *((v16 + 8) as *mut i64) = v19 + -1;
            LORelease();
            if v19 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
            }
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v11);
          v16 = CONCAT44(v30,v29);
          if v16 != -1 {
            v19 = *((v16 + 8) as *mut i64);
            *((v16 + 8) as *mut i64) = v19 + -1;
            LORelease();
            if v19 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
            }
          }
          if (v12 != 0 && (v27 != -1)) {
            v16 = *((v27 + 8) as *mut i64);
            *((v27 + 8) as *mut i64) = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,0x50,8);
            }
          }
          v24 = &mut a1[0x17];
          if (*(&mut a1[0x30] as *mut u8) != 1 || (*v24 == -1)) {
            if (*(&mut a1[0x30] as *mut u8) & 1 == 0 && (*v24 != -1)) {
              v18 = *(*a2 as *mut u64) ^ 0x8000000000000000;
              if 0 <= (*(*a2 as *mut u64) as i64) {
                v18 = 5;
              }
              if 3 <= (v18 as i64) { // branch-flip
                if v18 != 3 { // branch-flip
                  if v18 != 4 { // branch-flip
                    v45 = SUB168(dat_109879d10,8);
                    v44 = SUB168(dat_109879d10,0);
                    v46._0_16_ = dat_109879d20;
                    v10._0_16_ = ZEXT816(8) << 0x40;
                    v43 = 0;
                    __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(v10,a2);
                    v33 = SUB164(v10._0_16_,4);
                    v9 = SUB164(v10._0_16_,0);
                    v35 = SUB164(v10._0_16_,0xc);
                    v34 = SUB164(v10._0_16_,8);
                    v36 = ((v43 as u64) >> 0x20) as u32;
                    v14 = v43 as u32;
                    v37 = v44;
                    v38 = v45;
                    v39 = v46._0_8_;
                    v40 = v46._8_8_;
                    v41._0_16_ = *(&mut a2[3][8] as *mut [u8; 16]);
                  }
                  else {
                    __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v9 as u64 | 8,*(a2[1] as *mut u64),*(&mut a2[1][8] as *mut u64));
                    v33 = -0x80000000;
                    v9 = 4;
                  }
                }
                else {
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9 as u64 | 8,*a2 as i64 + 8);
                  v33 = -0x80000000;
                  v9 = 3;
                }
              }
              else if v18 != 0 { // branch-flip
                if v18 != 1 { // branch-flip
                  v4._0_16_ = *((*a2 as i64 + 8) as *mut [u8; 16]);
                  v36 = SUB164(v4._0_16_,0xc);
                  v14 = SUB164(v4._0_16_,8);
                  v35 = SUB164(v4._0_16_,4);
                  v34 = SUB164(v4._0_16_,0);
                  v33 = -0x80000000;
                  v9 = 2;
                }
                else {
                  v34 = CONCAT31(v34._1_3_,*((*a2 as i64 + 8) as *mut u8));
                  v33 = -0x80000000;
                  v9 = 1;
                }
              }
              else {
                v33 = -0x80000000;
                v9 = 0;
              }
              __RNvCse8sEpx4w0MC_14delta_settings22apply_settings_changes(a2,v24,&mut a1[0xe]);
              if (__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a2,&mut v9) != 0 || (*(&mut a2[4][8] as *mut i64) != -1)) {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v9);
              }
              else {
                *(&mut a2[6][8] as *mut u64) = v38;
                *(a2[7] as *mut u64) = v39;
                *(&mut a2[7][8] as *mut u64) = v40;
                *(a2[8] as *mut u64) = v41._0_8_;
                *(&mut a2[8][8] as *mut u64) = v41._8_8_;
                v6._4_4_ = v36;
                v6._0_4_ = v14;
                v6._8_8_ = v37;
                *(&mut a2[4][8] as *mut i64) = CONCAT44(v33,v9);
                *(a2[5] as *mut u64) = CONCAT44(v35,v34);
                *(&mut a2[5][8] as *mut [u8; 16]) = v6._0_16_;
              }
            }
            __RINvNtCsiplOEWqr4uH_10serde_json3ser6to_vecNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(v10,a2);
            v25 = v10._0_8_;
            v8 = v10._8_8_;
            if v10._0_8_ != -1 { // branch-flip
              __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(&mut v13,v10._8_8_,v43);
              if v13 != -1 { // branch-flip
                memcpy(&mut v14,v15,0x288);
                v33 = ((v13 as u64) >> 0x20) as i32;
                v9 = v13 as i32;
                v35 = ((v42 as u64) >> 0x20) as u32;
                v34 = v42 as u32;
                if v25 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v25,1);
                }
                if a3 != 0 { // branch-flip
                  v16 = (*(a4[4] as *mut *const ()))(a3,a2);
                }
                else {
                  if a1[0x2e] == 0 {
                    /* kuna: unstructured goto to label_104a71058 */ panic!("kuna: unstructured goto to label_104a71058");
                  }
                  v16 = (**((a1[0x2f] + 0x20) as *mut *mut *const ()))(a1[0x2e],a2);
                }
                if v16 == 0 {
// label_104a71058:
                  v52 = *(a2[6] as *mut i64);
                  v53 = *(&mut a2[6][8] as *mut i64);
                  v54 = *(a2[7] as *mut i64);
                  v55 = *(&mut a2[7][8] as *mut i64);
                  v56 = *(a2[8] as *mut i64);
                  v57 = *(&mut a2[8][8] as *mut i64);
                  v58 = *(a2[9] as *mut i64);
                  v45 = *(a2[2] as *mut i64);
                  v46._0_16_ = *(&mut a2[2][8] as *mut [u8; 16]);
                  v47 = *(&mut a2[3][8] as *mut i64);
                  v48 = *(a2[4] as *mut i64);
                  v49 = *(&mut a2[4][8] as *mut i64);
                  v50 = *(a2[5] as *mut i64);
                  v51 = *(&mut a2[5][8] as *mut i64);
                  v10._0_16_ = *a2;
                  v44 = SUB168(a2[1],8);
                  v43 = SUB168(a2[1],0);
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut a1[0xe]);
                  if a1[0x17] != -1 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v24);
                  }
                  a1[0x1a] = v52;
                  a1[0x1b] = v53;
                  a1[0x1c] = v54;
                  a1[0x1d] = v55;
                  a1[0x1e] = v56;
                  a1[0x1f] = v57;
                  a1[0x20] = v58;
                  a1[0x12] = v45;
                  a1[0x13] = v46._0_8_;
                  a1[0x14] = v46._8_8_;
                  a1[0x15] = v47;
                  a1[0x16] = v48;
                  a1[0x17] = v49;
                  a1[0x18] = v50;
                  a1[0x19] = v51;
                  v7._8_8_ = v44;
                  v7._0_8_ = v43;
                  *(&mut a1[0xe] as *mut [u8; 16]) = v10._0_16_;
                  *(&mut a1[0x10] as *mut [u8; 16]) = v7._0_16_;
                  *(&mut a1[0x30] as *mut u8) = 1;
                  if a3 != 0 {
                    v16 = a1[0x2e];
                    if v16 != 0 {
                      v23 = a1[0x2f] as *mut u64;
                      if *v23 as *mut *const () != core::ptr::null_mut__ {
                        (*(*v23 as *mut *const ()))(v16);
                      }
                      if v23[1] != 0 {
                        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v23[1],v23[2]);
                      }
                    }
                    a1[0x2e] = a3;
                    a1[0x2f] = a4 as i64;
                  }
                  if *a1 == 1 {
                    __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderbE10do_send_nbCse8sEpx4w0MC_14delta_settings(&mut a1[1],0);
                  }
                  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v22,v1,v2);
                  __RNvCse8sEpx4w0MC_14delta_settings16install_settings(&mut v9,v22);
                  *a0 = 0x100;
                  return;
                }
                *(&mut a0[4] as *mut i64) = v16;
                *(a0 as *mut u8) = 1;
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(&mut v9);
              }
              else {
                *(&mut a0[4] as *mut u64) = __RNCNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB6_13SettingsStore16install_document0B8_(v42);
                *(a0 as *mut u8) = 1;
                if v25 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v25,1);
                }
              }
            }
            else {
              v25 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCse8sEpx4w0MC_14delta_settings(v10._8_8_);
              *(&mut a0[4] as *mut u64) = v25;
              *(a0 as *mut u8) = 1;
            }
            /* kuna: unstructured goto to label_104a70c28 */ panic!("kuna: unstructured goto to label_104a70c28");
          }
        }
        *(&mut a0[4] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings(0x1086b543b,0x4c);
        *(a0 as *mut u8) = 1;
        /* kuna: unstructured goto to label_104a70c28 */ panic!("kuna: unstructured goto to label_104a70c28");
      }
      v18 = v18 - 1 & v18;
      /* kuna: unstructured goto to label_104a70a84 */ panic!("kuna: unstructured goto to label_104a70a84");
    }
    if NEON_umaxv(CONCAT17(-(((v25 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v25 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v25 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v25 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v25 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v25 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v25 as u64) >> 8) as u8 == 0xff),-(v25 as u8 == 0xff)))))))),1) & 1 == 0 {
      v16 += 8;
      v20 = v20 + v16 & v17;
      v25 = *((v19 + v20) as *mut u64);
      v18 = CONCAT17(-(((v25 as u64) >> 0x38) as u8 == SUB161(v4._0_16_,7)),CONCAT16(-(((v25 as u64) >> 0x30) as u8 == SUB161(v4._0_16_,6)),CONCAT15(-(((v25 as u64) >> 0x28) as u8 == SUB161(v4._0_16_,5)),CONCAT14(-(((v25 as u64) >> 0x20) as u8 == SUB161(v4._0_16_,4)),CONCAT13(-(((v25 as u64) >> 0x18) as u8 == SUB161(v4._0_16_,3)),CONCAT12(-(((v25 as u64) >> 0x10) as u8 == SUB161(v4._0_16_,2)),CONCAT11(-(((v25 as u64) >> 8) as u8 == SUB161(v4._0_16_,1)),-(v25 as u8 == SUB161(v4._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a70a84 */ panic!("kuna: unstructured goto to label_104a70a84");
    }
  }
  v12 = 0;
// label_104a70af0:
  v22 = a5[2];
  v4._0_16_ = *(&mut a5[1] as *mut [u8; 16]);
  if (v22 == -1 || (v16 = *((v22 + 8) as *mut i64), *((v22 + 8) as *mut i64) = v16 + 1, 0 <= v16)) {
    v44 = SUB168(*(&mut a5[3] as *mut [u8; 16]),8);
    v43 = SUB168(*(&mut a5[3] as *mut [u8; 16]),0);
    v10._0_16_ = v4._0_16_;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v9,v10);
    if v9 != 0 {
      v29 = v34;
      v28 = v33;
      v30 = v35;
      v4._4_4_ = v36;
      v4._0_4_ = v14;
      v4._8_8_ = v37;
      v32._0_12_ = SUB1612(v4._0_16_,4);
      v31 = v14;
      v11 = v9;
      if v22 != -1 {
        v16 = *((v22 + 8) as *mut i64);
        *((v22 + 8) as *mut i64) = v16 + -1;
        LORelease();
        if v16 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v9,&mut v11);
      v16 = CONCAT44(v35,v34);
// label_104a70b88:
      if v16 != -1 {
        v22 = *((v16 + 8) as *mut i64);
        *((v16 + 8) as *mut i64) = v22 + -1;
        LORelease();
        if v22 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
        }
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v11);
      v22 = CONCAT44(v30,v29);
      if v22 != -1 {
        v16 = *((v22 + 8) as *mut i64);
        *((v22 + 8) as *mut i64) = v16 + -1;
        LORelease();
        if v16 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
        }
      }
      if (v12 != 0 && (v27 != -1)) {
        v22 = *((v27 + 8) as *mut i64);
        *((v27 + 8) as *mut i64) = v22 + -1;
        LORelease();
        if v22 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,0x50,8);
        }
      }
      *a0 = 0;
// label_104a70c28:
      if a3 != 0 {
        if *a4 as *mut *const () != core::ptr::null_mut__ {
          (*(*a4 as *mut *const ()))(a3);
        }
        if a4[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3,a4[1],a4[2]);
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a2);
      if *(&mut a2[4][8] as *mut i64) == -1 {
        return;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut a2[4][8]);
      return;
    }
// label_104a711ec:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextErrorcontextsourcestringConflictingPromptsEmptyFieldfieldTooLongmaximumInvalidNameInvalidProviderKeytableMissingProviderPrefixThinkingWithoutModelEmptyModelInvalidIdiderrorInvalidProfileMissingDescriptionTooManyProfilesSqliteSerializationDeserializationSchemaSchemaVersionMismatchfoundStorageClosedNodeNotFoundnode_typeAnyhowInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrormsgsqloffsetInvalidDatabaseIndexIntegervalid_up_toerror_lena_Display_implementation_returned_an_error_unexpectedlyextended_codeEmptyHostIdnaErrorInvalidPortInvalidIpv4AddressInvalidIpv6AddressInvalidDomainCharacterRelativeUrlWithoutBaseRelativeUrlWithCannotBeABaseBaseSetHostOnCannotBeABaseUrlUnauthorizedForbiddenInvalidRequestcurrentEncryptionUnavailableUnreadableUnavailabledescription___is_deprecated__use_Display_,0x34,0x1098789f0);
  }
  (*(SoftwareBreakpoint(1,0x104a71208) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a71208; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16persist_document
// Demangled: <delta_settings::settings_document::SettingsStore>::persist_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16persist_document(mut a0: *mut (), mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x2d0 | stack - 0x2d8
  let mut v2: i64; // stack - 0x2d0 | x22
  let mut v3: [i64; 83]; // stack - 0x2d0 | stack - 0x570 | x8
  let mut v4: i64; // stack - 0x2d0 | stack - 0x2d8 | x0 | x21 | x22 | x8
  let mut v5: i64; // stack - 0x2d8 | tmp_ldxn | x21 | x8
  let mut v6: u64; // x21
  let mut v7: i64; // stack - 0x2d0 | x22 | x8
  let mut v8: u64; // stack - 0x2c8 | x8
  
  v3[0] = 0;
  if *((a0 as i64 + 0x170) as *mut i64) != 0 {
    v4 = (**((*((a0 as i64 + 0x178) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x170) as *mut i64),a0 as i64 + 0x70);
    if v4 != 0 {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v4,0x1086b5487,0x33);
      if (*((a0 as i64 + 0x128) as *mut u8) != 0xff && (0x19 <= *((a0 as i64 + 0x128) as *mut u8))) {
        v5 = **((a0 as i64 + 0x130) as *mut *mut i64);
        **((a0 as i64 + 0x130) as *mut *mut i64) = v5 + -1;
        LORelease();
        if v5 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(a0 as i64 + 0x130);
        }
      }
      v1._8_8_ = v7;
      v1._0_8_ = v4;
      *((a0 as i64 + 0x128) as *mut [u8; 16]) = v1._0_16_;
      *((a0 as i64 + 0x138) as *mut u64) = v8;
    }
  }
  __RINvNtCsiplOEWqr4uH_10serde_json3ser6to_vecNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v4,a0 as i64 + 0x70);
  v2 = v7;
  v5 = v4;
  if v4 != -1 {
    __RNvCse8sEpx4w0MC_14delta_settings15decode_settings(&mut v4,v7,v8);
    if v4 != -1 {
      memcpy(v3,&mut v4,0x298);
      if v5 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v5,1);
      }
      v6 = *a1;
      __RNvCse8sEpx4w0MC_14delta_settings16install_settings(v3,v6);
      __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore15sync_load_error(a0,a1);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v6,*(&mut a1[1] as *mut u32),*((a1 as i64 + 0xc) as *mut u32));
      return;
    }
    v3[0] = v7;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_installed_settings_document_is_validthe_cloud_document_is_presentcloud_settings_merge_was_invalid__using_the_cloud_documentCloud_settings_are_invalid_or_unsupported__the_current_settings_were_retained_Cloud_settings_contain_an_invalid_document__the_current_settings_were_retained_settings_serializeserialized_settings_are_JSON_,0x24,v3,0x109875d60,0x109875df0);
  }
  v4 = v2;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b5311,0x18,&mut v4,0x109875d80,0x109875dd8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a713a4; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16set_native_owner
// Demangled: <delta_settings::settings_document::SettingsStore>::set_native_owner
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16set_native_owner(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: i64; // q0 | x1
  
  v1 = *((a0 as i64 + 0x40) as *mut i64);
  if v1 != -1 && v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x48) as *mut u64),v1,1);
  }
  v1 = a1[1];
  *((a0 as i64 + 0x40) as *mut i64) = *a1;
  *((a0 as i64 + 0x48) as *mut i64) = v1;
  *((a0 as i64 + 0x50) as *mut i64) = a1[2];
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a713f0; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore18commit_cloud_write
// Demangled: <delta_settings::settings_document::SettingsStore>::commit_cloud_write
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore18commit_cloud_write(mut a0: *mut (), mut a1: *mut u64, mut a2: u64, mut a3: u64) // return-dupe
{
  let mut v1: [u8; 16]; // d1 | q1 | stack - 0x38 | stack - 0x40
  let mut v2: u64; // d0 | stack - 0x70
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: u64; // x22
  let mut v5: u64; // q0 | stack - 0x68
  let mut v6: u64; // d1 | stack - 0x60
  let mut v7: u64; // q1 | stack - 0x58
  let mut v8: [u8; 16]; // q0 | stack - 0x50
  let mut v9: u64; // d1 | stack - 0x40
  let mut v10: u64; // q1 | stack - 0x38
  
  *((a0 as i64 + 0x100) as *mut u64) = a2;
  if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 0x70) != 0 { // branch-flip
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a1);
    v4 = 0xffffffffffffffff;
    v3 = *((a0 as i64 + 0xb8) as *mut i64);
  }
  else {
    v4 = *a1;
    v2 = a1[1];
    v5 = a1[2];
    v6 = a1[3];
    v7 = a1[4];
    v8._0_16_ = *(&mut a1[5] as *mut [u8; 16]);
    v9 = a1[7];
    v10 = a1[8];
    v3 = *((a0 as i64 + 0xb8) as *mut i64);
  }
  if v3 != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(a0 as i64 + 0xb8);
  }
  *((a0 as i64 + 0xb8) as *mut u64) = v4;
  *((a0 as i64 + 0xc0) as *mut u64) = v2;
  *((a0 as i64 + 200) as *mut u64) = v5;
  *((a0 as i64 + 0xd0) as *mut u64) = v6;
  *((a0 as i64 + 0xd8) as *mut u64) = v7;
  v1._8_8_ = v10;
  v1._0_8_ = v9;
  *((a0 as i64 + 0xe0) as *mut [u8; 16]) = v8._0_16_;
  *((a0 as i64 + 0xf0) as *mut [u8; 16]) = v1._0_16_;
  if (*((a0 as i64 + 0x140) as *mut u8) != 0xff && (0x19 <= *((a0 as i64 + 0x140) as *mut u8))) {
    v3 = **((a0 as i64 + 0x148) as *mut *mut i64);
    **((a0 as i64 + 0x148) as *mut *mut i64) = v3 + -1;
    LORelease();
    if v3 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(a0 as i64 + 0x148);
    }
  }
  *((a0 as i64 + 0x140) as *mut u8) = 0xff;
  v2 = CONCAT71(v2._1_7_,0xff);
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore19complete_cloud_load(a0,&mut v2);
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore16persist_document(a0,a3);
  if a1[9] != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut a1[9]);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a71504; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore18finish_failed_load
// Demangled: <delta_settings::settings_document::SettingsStore>::finish_failed_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore18finish_failed_load(mut a0: *mut i64, mut a1: *mut [u8; 16], mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x70
  let mut v2: [u8; 16]; // q0 | stack - 0x50
  let mut v3: i64; // x8
  let mut v4: u64; // stack - 0x60 | x8
  let mut v5: u64; // stack - 0x40 | x8
  
  if (*a1)[0] != 0x19 { // branch-flip
    v2._0_16_ = *a1;
    v5 = *(a1[1] as *mut u64);
    __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore19complete_cloud_load(a0,v2);
    v3 = *a0;
  }
  else {
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v2,a1);
    __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore19complete_cloud_load(a0,v2);
    v3 = *a0;
  }
  if v3 == 1 {
    __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderbE10do_send_nbCse8sEpx4w0MC_14delta_settings(&mut a0[1],0);
  }
  v1._0_16_ = *a1;
  v4 = *(a1[1] as *mut u64);
  __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore14set_load_error(a0,v1,a2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a715c0; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore19complete_cloud_load
// Demangled: <delta_settings::settings_document::SettingsStore>::complete_cloud_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings17settings_documentNtB4_13SettingsStore19complete_cloud_load(mut a0: *mut (), mut a1: *mut u8)
{
  let mut v1: u8; // w8
  let mut v2: [u8; 16]; // q0 | stack - 0xb0 | stack - 0xd1 | stack - 0xe0
  let mut v3: [u8; 15]; // stack - 0xbf | stack - 0xe0
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x58 | stack - 0x60 | stack - 0x80
  let mut v5: [u8; 8]; // stack - 0x98 | w8
  let mut v6: [*mut i64; 2]; // stack - 0x90 | x8
  let mut v7: u64; // d0 | stack - 0x60
  let mut v8: u8; // stack - 0xc0 | w20
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: u64; // x0 | x23
  let mut v11: *mut u64; // stack - 0xc0 | x8
  let mut v12: *mut i64; // x8
  let mut v13: u8; // stack - 0xc0 | w20
  let mut v14: u8; // stack - 0xb0 | stack - 0xd1
  let mut v15: [u8; 7]; // stack - 0xaf | stack - 0xd0
  let mut v16: [u8; 7]; // stack - 0xbf
  let mut v17: *mut u64; // q0 | stack - 0xb8 | x11 | x9
  let mut v18: u8; // stack - 0xb0 | stack - 0xd1
  let mut v19: [u8; 7]; // stack - 0xaf | stack - 0xd0
  let mut v20: i64; // stack - 0xa8 | x10
  let mut v21: u64; // stack - 0xa0
  let mut v22: u64; // stack - 0x50 | stack - 0x70 | x8
  let mut v23: u64; // q0 | stack - 0x58
  let mut v24: u64; // stack - 0x50 | x8
  
  if *a1 != 0xff { // branch-flip
    if *a1 != 0x19 { // branch-flip
      v17 = *(&mut a1[8] as *mut *mut u64);
      v16 = ((*(a1 as *mut u64) as u64) >> 8) as [u8; 7];
      v8 = *(a1 as *mut u64) as u8;
      v19 = ((*(&mut a1[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
      v18 = *(&mut a1[0x10] as *mut u64) as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,a1);
    }
    v3._7_8_ = v17 as u64;
    v3._0_7_ = v16;
    v1 = *((a0 as i64 + 0x158) as *mut u8);
    v14 = v18;
    v15 = v19;
    v13 = v8;
  }
  else {
    v13 = 0xff;
    v1 = *((a0 as i64 + 0x158) as *mut u8);
  }
  if (v1 != 0xfe && (v1 != 0xff && 0x18 < v1)) {
    v9 = **((a0 as i64 + 0x160) as *mut *mut i64);
    **((a0 as i64 + 0x160) as *mut *mut i64) = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(a0 as i64 + 0x160);
    }
  }
  *((a0 as i64 + 0x158) as *mut u8) = v13;
  *((a0 as i64 + 0x168) as *mut u64) = CONCAT71(v15,v14);
  v2[0xf] = v14;
  v2._0_15_ = v3._0_15_;
  *((a0 as i64 + 0x159) as *mut [u8; 16]) = v2._0_16_;
  v11 = *((a0 as i64 + 0x30) as *mut *mut u64);
  v20 = *((a0 as i64 + 0x38) as *mut i64);
  *((a0 as i64 + 0x38) as *mut u64) = 0;
  v17 = &mut v11[v20];
  v21 = 0;
  v16 = ((v11 as u64) >> 8) as [u8; 7];
  v8 = SUB81(v11,0);
  v19 = (((a0 as i64 + 0x28) as u64) >> 8) as [u8; 7];
  v18 = (a0 as i64 + 0x28) as u8;
  if v20 != 0 {
    loop {
      v10 = *v11;
      v16 = ((&mut v11[1] as u64) >> 8) as [u8; 7];
      v8 = SUB81(&mut v11[1],0);
      if *a1 != 0xff { // branch-flip
        if *a1 != 0x19 { // branch-flip
          v7 = *(a1 as *mut u64);
          v23 = *(&mut a1[8] as *mut u64);
          v24 = *(&mut a1[0x10] as *mut u64);
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v7,a1);
        }
        v4._8_8_ = v23;
        v4._0_8_ = v7;
        v22 = v24;
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEE4sendCse8sEpx4w0MC_14delta_settings(v5,v10,v4);
      }
      else {
        v4[0] = 0xff;
        __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEE4sendCse8sEpx4w0MC_14delta_settings(v5,v10,v4);
      }
      if (v5[0] != 0xfe && (v5[0] != 0xff && 0x19 <= v5[0])) {
        v9 = *v6[0];
        *v6[0] = v9 + -1;
        LORelease();
        if v9 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v6);
        }
      }
      v11 = CONCAT71(v16,v8) as *mut u64;
      if !(v11 != v17) {
        break;
      }
    }
  }
  __RNvXs5_NtNtCshxvaOLs88l5_5alloc3vec5drainINtB5_5DrainINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEENtNtNtB1J_3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v8);
  if (*a1 != 0xff && (0x19 <= *a1)) {
    v12 = *(&mut a1[8] as *mut *mut i64);
    v9 = *v12;
    *v12 = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[8]);
    }
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a717e4; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13cloud_failure
// Demangled: delta_settings::settings_document::cloud_failure
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13cloud_failure(mut a0: *mut i32, mut a1: u64, mut a2: u64, mut a3: *mut ()) // return-dupe x6
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: u64; // stack - 0xb0 | x1
  let mut v4: i32; // stack - 0x70 | stack - 0xa0 | w8
  let mut v5: *mut *mut u8; // stack - 0x70 | w8 | w9 | x8
  let mut v6: *mut u8; // sp | stack - 0x80 | x8
  let mut v7: u8; // stack - 0x71 | w8
  let mut v8: bool; // tmpzr | zr
  let mut v9: bool; // tmpzr
  let mut v10: i64; // tmp_ldxn | x21 | x8
  let mut v11: u64; // x9
  let mut v12: i64; // x10
  let mut v13: u64; // x11
  let mut v14: i64; // x13
  let mut v15: [u8; 16]; // q0
  let mut v16: u64; // d2
  let mut v17: u64; // stack - 0xa8 | x2
  let mut v18: u32; // stack - 0x6c | stack - 0x9c | w9
  let mut v19: *mut i32; // stack - 0x68 | stack - 0x98 | x0 | x10 | x9
  let mut v20: *mut i32; // stack - 0x68 | x0 | x10 | x9
  let mut v21: *mut u8; // stack - 0x60 | x8
  
  if *((a3 as i64 + 0x408) as *mut i64) == 0 {
    return;
  }
  v10 = 0;
  v11 = *((a3 as i64 + 0x3f8) as *mut u64);
  v12 = *((a3 as i64 + 0x3f0) as *mut i64);
  v15 = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v13 = v11 & 0xdc302396a8f106eb;
  v16 = *((v12 + v13) as *mut u64);
  v1 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v15,1)),-(v16 as u8 == SUB161(v15,0))))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v16 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v16 as u64) >> 8) as u8 == 0xff),-(v16 as u8 == 0xff)))))))),1) & 1 == 0 {
        v10 += 8;
        v13 = v13 + v10 & v11;
        v16 = *((v12 + v13) as *mut u64);
        v1 = CONCAT17(-(((v16 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v16 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v16 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v16 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v16 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v16 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v16 as u64) >> 8) as u8 == SUB161(v15,1)),-(v16 as u8 == SUB161(v15,0))))))))) & 0x8080808080808080;
        continue;
      }
      return;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v14 = v12 + (v13 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v11) * -0x20;
    if *((v14 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v14 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
      v10 = *((v14 + -0x10) as *mut i64);
      v3 = a1;
      v17 = a2;
      (**((*((v14 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v10);
      if v19 != 0xdc302396a8f106eb as *mut i32 || CONCAT44(v18,v4) != 0xf31ebd8273f576b { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
      }
      else {
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v5,v10 + 0x18);
        if v5 as i32 == 0 {
          return;
        }
        v8 = v5._4_4_ != a0[1];
        v9 = v5 as i32 != *a0;
        if v20 != 0xffffffffffffffff as *mut i32 {
          v10 = *(&mut v20[2] as *mut i64);
          *(&mut v20[2] as *mut i64) = v10 + -1;
          LORelease();
          if v10 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
          }
        }
        if v8 || v9 {
          return;
        }
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v5,a0);
        if v5 as i32 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v5);
          v5 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v5) as *mut *mut u8;
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
          return;
        }
        v4 = v5 as i32;
        v18 = v5._4_4_;
        v19 = v20;
        v7 = 0;
        v5 = &mut v6;
        v20 = &mut v4;
        v21 = &mut v7;
        v6 = &mut v3;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut v4,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v5,0x109875a70);
        if v7 & 1 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
          if v19 == 0xffffffffffffffff as *mut i32 {
            return;
          }
          v10 = *(&mut v19[2] as *mut i64);
          *(&mut v19[2] as *mut i64) = v10 + -1;
          LORelease();
          if v10 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,0x50,8);
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a71a60; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings
// Demangled: delta_settings::settings_document::weak_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(mut a0: *mut u32, mut a1: *mut ())
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x13
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x20 | x9
  let mut v5: u64; // x10
  let mut v6: i64; // x11
  let mut v7: u64; // x12
  let mut v8: i64; // x14
  let mut v9: u64; // d2
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v4 = 0;
    v5 = *((a1 as i64 + 0x3f8) as *mut u64);
    v6 = *((a1 as i64 + 0x3f0) as *mut i64);
    v7 = v5 & 0xdc302396a8f106eb;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'n'),-(v9 as u8 == b'n'))))))));
    loop {
      v2 &= 0x8080808080808080;
      while v2 != 0 {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
        if *((v8 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v8 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
          v4 = *((v8 + -0x10) as *mut i64);
          (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
          if v10 == -0x23cfdc69570ef915 && v3 == 0xf31ebd8273f576b {
            __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(a0,v4 + 0x18);
            return;
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2 = v2 - 1 & v2;
      }
      if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v4 += 8;
      v7 = v7 + v4 & v5;
      v9 = *((v6 + v7) as *mut u64);
      v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'n'),-(v9 as u8 == b'n'))))))));
    }
  }
  *a0 = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a71b98; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document14begin_settings
// Demangled: delta_settings::settings_document::begin_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document14begin_settings(mut a0: u64, mut a1: *mut (), mut a2: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // x1 | x10
  let mut v3: *mut u8; // x0 | x8 | x9
  let mut v4: u64; // tmp
  let mut v5: [u8; 16]; // q1 | stack - 0x240 | stack - 0x2b0 | x8
  let mut v6: *mut *mut i64; // stack - 0x238 | stack - 0xb0 | x23 | x8
  let mut v7: i64; // stack - 0x240 | x22 | x8
  let mut v8: *mut i64; // stack - 0x2c8
  let mut v9: *mut *mut i64; // d1 | stack - 0x70 | x8
  let mut v10: [u8; 32]; // stack - 0x260 | w8
  let mut v11: u32; // stack - 0xb0
  let mut v12: *mut i64; // stack - 0x230 | stack - 0xa8 | x25 | x8
  let mut v13: bool; // tmpzr | zr
  let mut v14: *mut i64; // tmp_ldxn | x8
  let mut v15: *mut [u8; 16]; // x0
  let mut v16: i64; // stack - 0x240 | tmp_ldxn | x22 | x8
  let mut v17: u64; // x9
  let mut v18: i64; // x10
  let mut v19: u64; // x11
  let mut v20: i64; // x13
  let mut v21: [u8; 16]; // d0 | q0
  let mut v22: [u8; 16]; // d2 | q2
  let mut v23: u64; // stack - 0x2c0
  let mut v24: u64; // stack - 0x2b8 | x8
  let mut v25: *mut i64; // d0 | stack - 0x230 | stack - 0x2a0
  let mut v26: u64; // q0 | stack - 0x298
  let mut v27: *mut i64; // d0 | stack - 0x220 | stack - 0x290
  let mut v28: u64; // q0 | stack - 0x218 | stack - 0x288
  let mut v29: u64; // d1 | stack - 0x210 | stack - 0x280
  let mut v30: u64; // q1 | stack - 0x208 | stack - 0x278
  let mut v31: u64; // stack - 0x200 | stack - 0x270 | x8 | x9
  let mut v32: *mut *mut i64; // stack - 0x238 | stack - 0xb0 | x0 | x23 | x8 | x9
  let mut v33: *mut i64; // stack - 0x230 | stack - 0x2c8 | x8
  let mut v34: *mut [u8; 16]; // stack - 0x228 | x0
  let mut v35: *mut i64; // d0 | stack - 0x220 | stack - 0xa8
  let mut v36: [u8; 16]; // d1 | q0 | q1 | stack - 0x218 | stack - 0x98
  let mut v37: [u8; 16]; // q0 | q1 | ram 0x106fe71c0 | stack - 0x208 | x8
  let mut v38: u64; // stack - 0x1e8
  let mut v39: [u8; 16]; // q1 | stack - 0x1d0 | stack - 0x2b0
  let mut v40: *mut i64; // d0 | stack - 0x1c0 | stack - 0x2a0
  let mut v41: u64; // q0 | stack - 0x1b8 | stack - 0x298
  let mut v42: *mut i64; // d0 | stack - 0x1b0 | stack - 0x290
  let mut v43: u64; // q0 | stack - 0x1a8 | stack - 0x288
  let mut v44: u64; // d1 | stack - 0x1a0 | stack - 0x280
  let mut v45: u64; // q1 | stack - 0x198 | stack - 0x278
  let mut v46: u64; // stack - 0x190 | stack - 0x270 | x9
  let mut v47: u64; // stack - 0x188
  let mut v48: u64; // stack - 0x140
  let mut v49: u8; // stack - 0x138
  let mut v50: u8; // stack - 0x128
  let mut v51: u8; // stack - 0x118
  let mut v52: u8; // stack - 0x100
  let mut v53: u8; // stack - 0xe8
  let mut v54: u64; // stack - 0xd0
  let mut v55: u16; // stack - 0xc0
  let mut v56: u32; // stack - 0xac
  let mut v57: *mut u8; // stack - 0xa0 | x0 | x8
  let mut v58: u64; // d0 | stack - 0x98
  let mut v59: *mut *mut i64; // d1 | stack - 0x238 | stack - 0x70 | stack - 0x90 | stack - 0xb0 | x23 | x8
  let mut v60: *mut i64; // q1 | stack - 0x230 | stack - 0x68 | stack - 0x88 | x8
  let mut v61: [u8; 16]; // q2 | stack - 0x60 | stack - 0x80
  let mut v62: *mut i64; // q1 | stack - 0x68
  let mut v63: [u8; 16]; // q2 | stack - 0x60
  
  v8 = core::ptr::null_mut__;
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v16 = 0;
    v17 = *((a2 as i64 + 0x3f8) as *mut u64);
    v18 = *((a2 as i64 + 0x3f0) as *mut i64);
    v21._0_16_ = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v19 = v17 & 0xdc302396a8f106eb;
    v22._0_8_ = *((v18 + v19) as *mut u64);
    v22._8_8_ = 0;
    v1 = CONCAT17(-((v22._0_8_ >> 0x38) as u8 == SUB161(v21._0_16_,7)),CONCAT16(-((v22._0_8_ >> 0x30) as u8 == SUB161(v21._0_16_,6)),CONCAT15(-((v22._0_8_ >> 0x28) as u8 == SUB161(v21._0_16_,5)),CONCAT14(-((v22._0_8_ >> 0x20) as u8 == SUB161(v21._0_16_,4)),CONCAT13(-((v22._0_8_ >> 0x18) as u8 == SUB161(v21._0_16_,3)),CONCAT12(-((v22._0_8_ >> 0x10) as u8 == SUB161(v21._0_16_,2)),CONCAT11(-((v22._0_8_ >> 8) as u8 == SUB161(v21._0_16_,1)),-(v22._0_8_ as u8 == SUB161(v21._0_16_,0))))))))) & 0x8080808080808080;
    loop {
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(SUB161(v22._0_16_,7) == 0xff),CONCAT16(-(SUB161(v22._0_16_,6) == 0xff),CONCAT15(-(SUB161(v22._0_16_,5) == 0xff),CONCAT14(-(SUB161(v22._0_16_,4) == 0xff),CONCAT13(-(SUB161(v22._0_16_,3) == 0xff),CONCAT12(-(SUB161(v22._0_16_,2) == 0xff),CONCAT11(-(SUB161(v22._0_16_,1) == 0xff),-(SUB161(v22._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
          v16 += 8;
          v19 = v19 + v16 & v17;
          v22._0_8_ = *((v18 + v19) as *mut u64);
          v22._8_8_ = 0;
          v1 = CONCAT17(-((v22._0_8_ >> 0x38) as u8 == SUB161(v21._0_16_,7)),CONCAT16(-((v22._0_8_ >> 0x30) as u8 == SUB161(v21._0_16_,6)),CONCAT15(-((v22._0_8_ >> 0x28) as u8 == SUB161(v21._0_16_,5)),CONCAT14(-((v22._0_8_ >> 0x20) as u8 == SUB161(v21._0_16_,4)),CONCAT13(-((v22._0_8_ >> 0x18) as u8 == SUB161(v21._0_16_,3)),CONCAT12(-((v22._0_8_ >> 0x10) as u8 == SUB161(v21._0_16_,2)),CONCAT11(-((v22._0_8_ >> 8) as u8 == SUB161(v21._0_16_,1)),-(v22._0_8_ as u8 == SUB161(v21._0_16_,0))))))))) & 0x8080808080808080;
          continue;
        }
        break;
      }
      v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v20 = v18 + (v19 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v17) * -0x20;
      if *((v20 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v20 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
        v16 = *((v20 + -0x10) as *mut i64);
        (**((*((v20 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v7,v16);
        if v32 != 0xdc302396a8f106eb as *mut *mut i64 || v7 != 0xf31ebd8273f576b {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968); // return-dupe
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,v16 + 0x18);
        v9 = &mut v8;
        v10[0] = 0;
        v56 = ((&mut v9 as u64) >> 0x20) as u32;
        v11 = SUB84(&mut v9,0);
        v57 = v10;
        v12 = &mut v7;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v7,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v11,0x109875a98);
        if v10[0] & 1 == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
        if v32 != 0xffffffffffffffff as *mut *mut i64 {
          v14 = v32[1];
          v32[1] = (v14 as i64 + -1) as *mut i64;
          LORelease();
          if v14 == 0x1 as *mut i64 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
          }
        }
        break;
      }
      v1 = v1 - 1 & v1;
    }
  }
  __RNvCse8sEpx4w0MC_14delta_settings15encode_settings(&mut v7,a1);
  v16 = v7;
  v11 = SUB84(v32,0);
  v56 = ((v32 as u64) >> 0x20) as u32;
  if v7 != -1 { // branch-flip
    v6 = v32;
    v12 = v33;
    v57 = core::ptr::null_mut__;
    v58 = 0;
    v59 = v32;
    v60 = v33;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v7,&mut v11);
    if v7 != -1 {
      v27 = v35;
      v28 = v36._0_8_;
      v29 = v36._8_8_;
      v30 = v37._0_8_;
      v31 = v37._8_8_;
      v5._8_8_ = v32 as u64;
      v5._0_8_ = v7;
      v25 = v33;
      v26 = v34 as u64;
      if v16 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v16,1);
      }
      v34 = v23 as *mut [u8; 16];
      v33 = v8;
      v35 = v24 as *mut i64;
      *((a2 as i64 + 0x568) as *mut i64) = *((a2 as i64 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCse8sEpx4w0MC_14delta_settings17settings_document13SettingsStoreEB1a_(v10,a2 as i64 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,v10);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v12,v10);
      v56 = ((a2 as u64) >> 0x20) as u32;
      v11 = SUB84(a2,0);
      v42 = v27;
      v43 = v28;
      v44 = v29;
      v45 = v30;
      v39._0_16_ = v5._0_16_;
      v40 = v25;
      v41 = v26;
      v46 = v31;
      v47 = 0xffffffffffffffff;
      v48 = 0;
      v54 = 0;
      v55 = 0;
      v49 = 0xff;
      v51 = 0xff;
      v50 = 0xff;
      v52 = 0xff;
      v53 = 0xfe;
      v7 = 0;
      v37._0_16_ = dat_106fe71c0;
      v36._0_16_ = ZEXT816(8) << 0x40;
      v38 = 0xffffffffffffffff;
      if v57 != 0xffffffffffffffff as *mut u8 {
        v16 = *(&mut v57[8] as *mut i64);
        *(&mut v57[8] as *mut i64) = v16 + -1;
        LORelease();
        if v16 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,0x50,8);
        }
      }
      if *((a2 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
        v58 = *((*((a2 as i64 + 0x140) as *mut i64) + *((a2 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v58 = 0;
      }
      v59 = v9;
      v60 = v62;
      v61._0_16_ = v63._0_16_;
      v57 = SUB168(dat_1086b4f60,8);
      v12 = SUB168(dat_1086b4f60,0);
      v11 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a2,&mut v11);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCse8sEpx4w0MC_14delta_settings17settings_document13SettingsStoreEB19_(&mut v11,a2 as i64 + 0x28,v10,&mut v7);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a2);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(a0,&mut v11);
      v34 = CONCAT44(v56,v11) as u64;
      v36._8_8_ = v58;
      v36._0_8_ = v57 as u64;
      v35 = v12;
      v7 = -1;
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings15SettingsRuntimeEBS_(a2,&mut v7);
      v13 = *((a1 as i64 + 200) as *mut i64) != -1;
      v2 = 0xd;
      if v13 {
        v2 = *((a1 as i64 + 0xd8) as *mut u64);
      }
      v3 = _IBM_Plex_Sanssettings_persistence_is_unavailable_;
      if v13 {
        v3 = *((a1 as i64 + 0xd0) as *mut *mut u8);
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7,v3,v2);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut [u8; 16];
      if v15 != core::ptr::null_mut__ {
        v21._8_8_ = 1;
        v21._0_8_ = 1;
        *v15 = v21._0_16_;
        *(v15[1] as *mut u64) = 0;
        *(&mut v15[1][8] as *mut u64) = 8;
        *(v15[2] as *mut u64) = 0;
        v34 = v15;
        v35 = core::ptr::null_mut__;
        v36._0_5_ = 0x43c80000;
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings16AppliedProseFontEBS_(a2,&mut v7);
        __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtCse8sEpx4w0MC_14delta_settings8SettingsEBS_(a2,a1);
        return;
      }
      /* kuna: unstructured goto to label_104a71ffc */ panic!("kuna: unstructured goto to label_104a71ffc");
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_settings_serializeserialized_settings_are_JSON_,0x12,&mut v11,0x109875d60,0x109875e50);
  }
  v56 = ((v32 as u64) >> 0x20) as u32;
  v11 = SUB84(v32,0);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_serialized_settings_are_JSON_,0x1c,&mut v11,0x109875d80,0x109875e68);
// label_104a71ffc:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a72020; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document17set_settings_load
// Demangled: delta_settings::settings_document::set_settings_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document17set_settings_load(mut a0: *mut [u8; 16], mut a1: *mut ()) // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: *mut u8; // stack - 0x48 | x20
  let mut v4: i64; // stack - 0x90 | x8
  let mut v5: [u8; 23]; // q0 | stack - 0x70 | w8 | x0 | x19 | x8
  let mut v6: u8; // stack - 0x59 | w8
  let mut v7: *mut u8; // stack - 0x58 | x8
  let mut v8: *mut u8; // x0
  let mut v9: u32; // w8
  let mut v10: u32; // w8
  let mut v11: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v12: u64; // x9
  let mut v13: i64; // x10
  let mut v14: u64; // x11
  let mut v15: i64; // x13
  let mut v16: [u8; 16]; // q0
  let mut v17: u64; // d2 | stack - 0x68 | x19 | x2
  let mut v18: i64; // stack - 0x88 | x0 | x9
  let mut v19: *mut u8; // sp | stack - 0x50 | x0 | x19
  let mut v20: *mut u8; // stack - 0x48 | x20 | x8
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v11 = 0;
    v12 = *((a1 as i64 + 0x3f8) as *mut u64);
    v13 = *((a1 as i64 + 0x3f0) as *mut i64);
    v16 = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v14 = v12 & 0xdc302396a8f106eb;
    v17 = *((v13 + v14) as *mut u64);
    v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
// label_104a72090:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v15 = v13 + (v14 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v12) * -0x20;
      if *((v15 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v15 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
        v11 = *((v15 + -0x10) as *mut i64);
        (**((*((v15 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v11);
        if v18 != -0x23cfdc69570ef915 || v4 != 0xf31ebd8273f576b { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
        }
        else {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v11 + 0x18);
          v5._0_16_ = *a0;
          v6 = 0;
          v7 = v5;
          v20 = &mut v6;
          v19 = &mut v4;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v4,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v7,0x109875ac0);
          if v6 & 1 != 0 {
            v9 = v5[0] as u32;
            if v5[0] == 0xff {
              /* kuna: unstructured goto to label_104a72248 */ panic!("kuna: unstructured goto to label_104a72248");
            }
            if 1 < v5[0] {
              /* kuna: unstructured goto to label_104a721f4 */ panic!("kuna: unstructured goto to label_104a721f4");
            }
            if v5[0] == 0 {
              /* kuna: unstructured goto to label_104a72248 */ panic!("kuna: unstructured goto to label_104a72248");
            }
            v17 = v5._8_8_;
            __RNvNtCsjoeLmEi3xZd_10async_task4task12set_canceled(v5._8_8_);
            __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detacheduECsknDSj2gI8Pz_4gpui(&mut v7,v17);
            if (v7 == core::ptr::null_mut__ || (v3 = v20, v8 = v19 as *mut u8, v19 == core::ptr::null_mut__)) {
              /* kuna: unstructured goto to label_104a72248 */ panic!("kuna: unstructured goto to label_104a72248");
            }
            if *(v20 as *mut *mut *const ()) != core::ptr::null_mut__ {
              (**(v20 as *mut *mut *const ()))(v19);
            }
            v11 = *(&mut v3[8] as *mut i64);
            if v11 == 0 {
              /* kuna: unstructured goto to label_104a72248 */ panic!("kuna: unstructured goto to label_104a72248");
            }
            v17 = *(&mut v3[0x10] as *mut u64);
            /* kuna: unstructured goto to label_104a72214 */ panic!("kuna: unstructured goto to label_104a72214");
          }
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a72090 */ panic!("kuna: unstructured goto to label_104a72090");
    }
    if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
      v11 += 8;
      v14 = v14 + v11 & v12;
      v17 = *((v13 + v14) as *mut u64);
      v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a72090 */ panic!("kuna: unstructured goto to label_104a72090");
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x1086b5603,0x15,0x109875e80);
  v9 = v10;
// label_104a721f4:
  if v9 != 2 { // branch-flip
    __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(v5 as u64 | 8);
    v11 = *(v5._8_8_ as *mut i64);
    *(v5._8_8_ as *mut i64) = v11 + -1;
    LORelease();
    if v11 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(v5 as u64 | 8);
    }
  }
  else {
    v8 = v5._8_8_ as *mut u8;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECse8sEpx4w0MC_14delta_settings(v5._8_8_);
    v11 = 0x18;
    v17 = 8;
// label_104a72214:
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v11,v17);
  }
// label_104a72248:
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
  if v18 == -1 {
    return;
  }
  v11 = *((v18 + 8) as *mut i64);
  *((v18 + 8) as *mut i64) = v11 + -1;
  LORelease();
  if v11 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a722b0; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document18initialize_storage
// Demangled: delta_settings::settings_document::initialize_storage
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document18initialize_storage(mut a0: u64, mut a1: *mut u64, mut a2: *mut (), mut a3: *mut u8) // return-dupe x2
{
  let mut v1: i64; // x0 | x20
  let mut v2: u64; // x12
  let mut v3: u32; // stack - 0x224 | stack - 0x6a0 | w10 | w19
  let mut v4: u8; // stack - 0x207 | stack - 0x6c4 | w10 | w23
  let mut v5: u8; // stack - 0x216 | stack - 0x6c8 | w10 | w27
  let mut v6: u8; // stack - 0x214 | stack - 0x6c0 | w13 | w28
  let mut v7: u8; // stack - 0x213 | w25
  let mut v8: u8; // stack - 0x212 | w21
  let mut v9: u8; // stack - 0x211 | w27
  let mut v10: u8; // stack - 0x210 | stack - 0x6f8 | w11 | w28
  let mut v11: u8; // stack - 0x218 | stack - 0x6f4 | w26 | w9
  let mut v12: u8; // stack - 0x217 | stack - 0x6dc | w11 | w9
  let mut v13: u8; // stack - 0x209 | stack - 0x6e0 | w10 | w9
  let mut v14: u8; // stack - 0x20f | stack - 0x6e4 | w11 | w9
  let mut v15: u8; // stack - 0x208 | stack - 0x6e8 | w10 | w8
  let mut v16: u8; // stack - 0x288 | w26
  let mut v17: u8; // stack - 0x16b | w20
  let mut v18: u8; // stack - 0x16a | w21
  let mut v19: u64; // tmp
  let mut v20: u64; // stack - 0x300 | stack - 0x6b0 | x10 | x8
  let mut v21: [u8; 16]; // d0 | q0 | q1 | stack - 0x188 | stack - 0x677 | stack - 0x678 | stack - 0x67f | stack - 0x680
  let mut v22: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x308 | stack - 0x310 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678
  let mut v23: [u8; 16]; // d0 | q0 | stack - 0x120 | stack - 0x2f0 | stack - 0x2f8 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678
  let mut v24: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678
  let mut v25: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0x3c0 | stack - 0x3c8 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678
  let mut v26: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x278 | stack - 0x280 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x260 | stack - 0x268 | stack - 0x66f | stack - 0x670 | stack - 0x677 | stack - 0x678 | stack - 0xe0
  let mut v28: [u8; 16]; // q0 | stack - 0x3d8 | stack - 0x3e0
  let mut v29: [u8; 16]; // q0 | stack - 0x3d8 | stack - 0x3e0
  let mut v30: [u8; 16]; // q1 | stack - 0x1e8 | stack - 0x490
  let mut v31: [u8; 16]; // stack - 0xf8
  let mut v32: [u8; 16]; // stack - 0xd8
  let mut v33: [u8; 16]; // stack - 0xa8
  let mut v34: [u8; 16]; // stack - 0xaf
  let mut v35: u64; // stack - 0x2a0 | stack - 0x3e0 | x28
  let mut v36: u64; // stack - 0x2d0 | stack - 0x3e0 | stack - 0x6f0 | x11 | x8
  let mut v37: u64; // stack - 0x3e0 | stack - 0x6f0 | x8
  let mut v38: u64; // d0 | stack - 0x168 | stack - 0x3e0
  let mut v39: u8; // stack - 0x680 | w19
  let mut v40: u64; // q0 | stack - 0x398 | stack - 0x668
  let mut v41: u64; // d1 | stack - 0x380 | stack - 0x650
  let mut v42: u64; // d0 | stack - 0x168 | stack - 0x3e0 | stack - 0x6f0 | x28 | x8
  let mut v43: u64; // q0 | stack - 0x1e8 | stack - 0x330 | x23
  let mut v44: u64; // d0 | stack - 0x2b8 | stack - 0xa0 | x8
  let mut v45: [u64; 2]; // stack - 0x248
  let mut v46: *mut u8; // d0 | d1 | stack - 0x1f0 | stack - 0x200 | stack - 0x348 | x19 | x21 | x27
  let mut v47: [u8; 8]; // d1 | q0 | q1 | stack - 0x2c8 | stack - 0x407 | stack - 0x678 | stack - 0x67f | stack - 0xb0 | w8
  let mut v48: i64; // stack - 0x360 | x0 | x10 | x23
  let mut v49: *mut u64; // stack - 0x1f8 | x0 | x19 | x25
  let mut v50: i64; // stack - 0x6b0 | stack - 0x6b8 | tmp_ldxn | x23 | x24 | x8
  let mut v51: u64; // x9
  let mut v52: u64; // x11
  let mut v53: u8; // stack - 0x20a | stack - 0x408 | stack - 0x680 | stack - 0x69c | w19 | w25 | w8
  let mut v54: *mut u8; // stack - 0x358 | stack - 0x368 | stack - 0x690 | x10 | x19 | x27 | x8
  let mut v55: *mut u8; // stack - 0x1f0 | stack - 0x200 | x19 | x27
  let mut v56: u8; // stack - 0x16c | stack - 0x350 | stack - 0x6dc | w19 | w20 | w25
  let mut v57: *mut u64; // stack - 0x3e8 | stack - 0x6d0 | x0 | x1 | x20 | x8
  let mut v58: u8; // stack - 0x215 | stack - 0x6bc | w12 | w25
  let mut v59: i64; // x0 | x13 | x20 | x25
  let mut v60: *mut u8; // x25
  let mut v61: u64; // d9 | stack - 0x1e8 | stack - 0x250 | stack - 0x6a8 | x23 | x26 | x8
  let mut v62: i64; // x26
  let mut v63: u64; // stack - 0x1b8 | stack - 0x318 | stack - 0x6a8 | x11 | x26 | x8
  let mut v64: *mut u8; // stack - 0x1f0 | stack - 0x200 | stack - 0x358 | stack - 0x368 | stack - 0x690 | stack - 0x698 | x10 | x19 | x24 | x27 | x3 | x8
  let mut v65: u32; // s0 | stack - 0x170 | stack - 0x690
  let mut v66: u64; // d2 | d8 | stack - 0x1d0 | stack - 0x220 | stack - 0x3f0 | x19 | x24
  let mut v67: u64; // stack - 0x2e8 | stack - 0x6b8 | x10 | x8
  let mut v68: [u8; 7]; // stack - 0x67f
  let mut v69: u8; // stack - 0x678
  let mut v70: [u8; 7]; // stack - 0x677
  let mut v71: u8; // stack - 0x670
  let mut v72: [u8; 7]; // stack - 0x66f
  let mut v73: u64; // d0 | stack - 0x390 | stack - 0x660
  let mut v74: u64; // q0 | stack - 0x388 | stack - 0x658
  let mut v75: u64; // q1 | stack - 0x378 | stack - 0x648
  let mut v76: u64; // stack - 0x370 | stack - 0x640 | x10
  let mut v77: *mut u8; // d0 | stack - 0x200 | stack - 0x4a0
  let mut v78: *mut u64; // q0 | stack - 0x1f8 | stack - 0x498
  let mut v79: u64; // d0 | stack - 0x1e0 | stack - 0x480
  let mut v80: u64; // q0 | stack - 0x1d8 | stack - 0x478
  let mut v81: u64; // d1 | stack - 0x1d0 | stack - 0x470
  let mut v82: u64; // q1 | stack - 0x1c8 | stack - 0x468
  let mut v83: u64; // d0 | stack - 0x1c0 | stack - 0x460
  let mut v84: u64; // q0 | stack - 0x1b8 | stack - 0x458
  let mut v85: u64; // d1 | stack - 0x1b0 | stack - 0x450
  let mut v86: u64; // q1 | stack - 0x1a8 | stack - 0x448
  let mut v87: u64; // d0 | stack - 0x1a0 | stack - 0x440
  let mut v88: u64; // q0 | stack - 0x198 | stack - 0x438
  let mut v89: u64; // d1 | stack - 0x190 | stack - 0x430
  let mut v90: u64; // q1 | stack - 0x188 | stack - 0x428
  let mut v91: u64; // d0 | stack - 0x180 | stack - 0x420
  let mut v92: u64; // q0 | stack - 0x178 | stack - 0x418
  let mut v93: u64; // stack - 0x410 | x8
  let mut v94: u8; // stack - 0x408 | stack - 0x680 | w19
  let mut v95: [u8; 15]; // stack - 0x407
  let mut v96: u8; // stack - 0x3f8
  let mut v97: [u8; 7]; // stack - 0x3f7
  let mut v98: u64; // stack - 0x3f0 | stack - 0x6d8 | x0 | x19 | x21 | x9
  let mut v99: *mut u64; // stack - 0x3e8 | stack - 0x6d0 | x0 | x1 | x20 | x8
  let mut v100: i64; // q0 | stack - 0x160 | stack - 0x3d8 | x0
  let mut v101: u64; // stack - 0x158 | stack - 0x3d0 | x10 | x8
  let mut v102: u64; // d0 | stack - 0x150 | stack - 0x3c8
  let mut v103: u64; // q0 | stack - 0x148 | stack - 0x3c0
  let mut v104: u64; // stack - 0x140 | stack - 0x3b8 | x11
  let mut v105: u64; // q0 | stack - 0x398 | stack - 0x668
  let mut v106: u64; // d0 | stack - 0x390 | stack - 0x660
  let mut v107: u64; // q0 | stack - 0x388 | stack - 0x658
  let mut v108: u64; // d1 | stack - 0x380 | stack - 0x650
  let mut v109: u64; // q1 | stack - 0x378 | stack - 0x648
  let mut v110: u64; // stack - 0x370 | stack - 0x640 | x10
  let mut v111: *mut u8; // stack - 0x358 | stack - 0x368 | stack - 0x690 | x10 | x19 | x27 | x8
  let mut v112: i64; // stack - 0x360 | x0 | x23
  let mut v113: *mut u8; // stack - 0x358 | stack - 0x368 | stack - 0x690 | x10 | x19 | x27 | x8
  let mut v114: u8; // stack - 0x350 | stack - 0x6dc | w20
  let mut v115: *mut u8; // d1 | stack - 0x1f0 | stack - 0x200 | stack - 0x348 | x19 | x27
  let mut v116: *mut u64; // q1 | stack - 0x1f8 | stack - 0x340 | x0 | x25
  let mut v117: *mut u8; // d0 | stack - 0x1f0 | stack - 0x200 | stack - 0x338 | x19 | x27
  let mut v118: u64; // q0 | stack - 0x1e8 | stack - 0x330
  let mut v119: u64; // d0 | stack - 0x1e0 | stack - 0x328
  let mut v120: u64; // q0 | stack - 0x1d8 | stack - 0x320
  let mut v121: u64; // stack - 0x318 | stack - 0x6a8 | x11 | x8
  let mut v122: u64; // d0 | stack - 0x130 | stack - 0x310
  let mut v123: u64; // q0 | stack - 0x128 | stack - 0x308
  let mut v124: u64; // stack - 0x300 | stack - 0x6b0 | x10 | x8
  let mut v125: u64; // d0 | stack - 0x120 | stack - 0x2f8
  let mut v126: u64; // q0 | stack - 0x118 | stack - 0x2f0
  let mut v127: u64; // stack - 0x2e8 | stack - 0x6b8 | x10 | x8
  let mut v128: u64; // d0 | stack - 0x110 | stack - 0x2e0
  let mut v129: u64; // q0 | stack - 0x108 | stack - 0x2d8
  let mut v130: u64; // stack - 0x2d0 | stack - 0x3e0 | stack - 0x6f0 | x11 | x8
  let mut v131: [u8; 16]; // q0 | q1 | stack - 0x2c8 | stack - 0xb0
  let mut v132: u64; // d0 | stack - 0x2b8 | stack - 0xa0
  let mut v133: u64; // q0 | stack - 0x2b0 | stack - 0x98
  let mut v134: u64; // stack - 0x2a8 | stack - 0x90 | x10
  let mut v135: u64; // stack - 0x2a0 | stack - 0x3e0 | x28
  let mut v136: u64; // d0 | stack - 0x298 | stack - 0xc0
  let mut v137: u64; // q0 | stack - 0x290 | stack - 0xb8
  let mut v138: u8; // stack - 0x288 | w26
  let mut v139: u64; // d0 | stack - 0x100 | stack - 0x280
  let mut v140: u64; // q0 | stack - 0x278 | stack - 0xf8
  let mut v141: u64; // stack - 0x270 | stack - 0xf0 | x10
  let mut v142: u64; // d0 | stack - 0x268 | stack - 0xe0
  let mut v143: u64; // q0 | stack - 0x260 | stack - 0xd8
  let mut v144: u64; // stack - 0x258 | stack - 0xd0 | x11
  let mut v145: u64; // d9 | stack - 0x250
  let mut v146: u64; // stack - 0x238
  let mut v147: u64; // stack - 0x230 | x9
  let mut v148: u32; // stack - 0x228 | w11
  let mut v149: u32; // stack - 0x224 | stack - 0x6a0 | w10 | w19
  let mut v150: u64; // d8 | stack - 0x220
  let mut v151: u8; // stack - 0x218 | stack - 0x6f4 | w26 | w9
  let mut v152: u8; // stack - 0x217 | stack - 0x6dc | w11 | w9
  let mut v153: u8; // stack - 0x216 | stack - 0x6c8 | w10 | w27
  let mut v154: u8; // stack - 0x215 | stack - 0x6bc | w12 | w25
  let mut v155: u8; // stack - 0x214 | stack - 0x6c0 | w13 | w28
  let mut v156: u8; // stack - 0x213 | w25
  let mut v157: u8; // stack - 0x212 | w21
  let mut v158: u8; // stack - 0x211 | w27
  let mut v159: u8; // stack - 0x210 | stack - 0x6f8 | w11 | w28
  let mut v160: u8; // stack - 0x20f | stack - 0x6e4 | w11 | w9
  let mut v161: u32; // stack - 0x20e | w8
  let mut v162: u8; // stack - 0x20a | stack - 0x69c | w25 | w8
  let mut v163: u8; // stack - 0x209 | stack - 0x6e0 | w10 | w9
  let mut v164: u8; // stack - 0x208 | stack - 0x6e8 | w10 | w8
  let mut v165: u8; // stack - 0x207 | stack - 0x6c4 | w10 | w23
  let mut v166: *mut u64; // q0 | q1 | stack - 0x1f8 | stack - 0x340 | x0 | x19 | x25
  let mut v167: *mut u8; // d0 | stack - 0x1f0 | stack - 0x200 | stack - 0x338 | x19 | x27 | x8
  let mut v168: u64; // d0 | stack - 0x150 | stack - 0x1e0 | stack - 0x328
  let mut v169: u64; // q0 | stack - 0x148 | stack - 0x1d8 | stack - 0x320
  let mut v170: u64; // d1 | stack - 0x1d0 | x24
  let mut v171: u64; // d0 | q1 | stack - 0x100 | stack - 0x1c8
  let mut v172: u64; // d0 | q0 | stack - 0x1c0 | stack - 0xf8
  let mut v173: u64; // q0 | stack - 0x1b8 | x26
  let mut v174: u64; // d0 | d1 | stack - 0x1b0 | stack - 0xe0
  let mut v175: u64; // q0 | q1 | stack - 0x1a8 | stack - 0xd8
  let mut v176: u64; // d0 | d1 | stack - 0x1a0 | stack - 0xb0
  let mut v177: u64; // q0 | q1 | stack - 0x198 | stack - 0xa8
  let mut v178: u64; // d1 | stack - 0x190 | stack - 0xa0 | x8
  let mut v179: u64; // q0 | stack - 0x178 | x9
  let mut v180: u32; // s0 | stack - 0x170 | stack - 0x690
  let mut v181: u8; // stack - 0x16c | w19
  let mut v182: u8; // stack - 0x16b | w20
  let mut v183: u8; // stack - 0x16a | w21
  let mut v184: u8; // stack - 0x169
  let mut v185: i64; // q0 | stack - 0x160 | stack - 0x3d8
  let mut v186: u64; // stack - 0x158 | stack - 0x3d0 | x10
  let mut v187: u64; // stack - 0x140 | stack - 0x3b8 | x11
  let mut v188: u64; // stack - 0x270 | stack - 0xf0 | x10
  let mut v189: u64; // stack - 0x258 | stack - 0xd0 | x11
  let mut v190: [u8; 16]; // d0 | q0 | stack - 0x290 | stack - 0x298 | stack - 0x3d0 | stack - 0x3d8 | stack - 0xc0
  let mut v191: u64; // q1 | stack - 0x3d0 | stack - 0x670 | stack - 0x677 | stack - 0xa8
  let mut v192: u64; // q0 | stack - 0x2b0 | stack - 0x98
  let mut v193: u64; // stack - 0x2a8 | stack - 0x90 | x10
  
  v53 = *((a2 as i64 + 0x1d6) as *mut u8);
  v4 = *((a2 as i64 + 0x1d9) as *mut u8);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v38,a2);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,a2 as i64 + 0x18);
  v3 = *((a2 as i64 + 0x1bc) as *mut u32);
  v66 = *((a2 as i64 + 0x1c0) as *mut u64);
  if *((a2 as i64 + 200) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,(a2 as i64 + 200) as *mut i64);
    v61 = CONCAT71(v68,v39);
    v22._1_7_ = v70;
    v22[0] = v69;
    v22[8] = v71;
    v22._9_7_ = v72;
    v50 = *((a2 as i64 + 0xe0) as *mut i64);
    v63 = v61;
  }
  else {
    v50 = *((a2 as i64 + 0xe0) as *mut i64);
    v61 = 0xffffffffffffffff;
    v63 = 0xffffffffffffffff;
  }
  if v50 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a2 as i64 + 0xe0);
    v20 = CONCAT71(v68,v39);
    v23._1_7_ = v70;
    v23[0] = v69;
    v23[8] = v71;
    v23._9_7_ = v72;
    v50 = *((a2 as i64 + 0xf8) as *mut i64);
  }
  else {
    v50 = *((a2 as i64 + 0xf8) as *mut i64);
    v20 = 0xffffffffffffffff;
    v63 = v61;
  }
  if v50 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a2 as i64 + 0xf8);
    v67 = CONCAT71(v68,v39);
    v24._1_7_ = v70;
    v24[0] = v69;
    v24[8] = v71;
    v24._9_7_ = v72;
  }
  else {
    v67 = 0xffffffffffffffff;
  }
  v5 = *((a2 as i64 + 0x1ca) as *mut u8);
  v64 = (v5 as u64) as *mut u8;
  v58 = *((a2 as i64 + 0x1cb) as *mut u8);
  v6 = *((a2 as i64 + 0x1cc) as *mut u8);
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v39,a2 as i64 + 0x30);
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v40,a2 as i64 + 0x48);
  __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings15ModelIdentifierENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v41,a2 as i64 + 0x60);
  v54 = *((a2 as i64 + 0x88) as *mut *mut u8);
  v50 = v54 as i64 * 0x18;
  v57 = a1;
  if v54 <= (0x555555555555555 as *mut u8) {
    /* kuna: unstructured goto to label_104a72428 */ panic!("kuna: unstructured goto to label_104a72428");
  }
  v56 = 0;
  loop {
    v58 = v56;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v58,v50);
    v57 = a1;
// label_104a72428:
    if v50 == 0 {
      /* kuna: unstructured goto to label_104a724f8 */ panic!("kuna: unstructured goto to label_104a724f8");
    }
    a1 = *((a2 as i64 + 0x80) as *mut *mut u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,8);
    v56 = 8;
    if !(v48 == 0) {
      break;
    }
  }
  if v54 != core::ptr::null_mut__ {
    v59 = 0;
    v64 = v54;
    loop {
      if v50 - v59 == 0 {
        break;
      }
      v64 = &mut v64[-1];
      v49 = &mut a1[3];
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,a1);
      v28._8_8_ = v100;
      v28._0_8_ = v42;
      *((v48 + v59) as *mut [u8; 16]) = v28._0_16_;
      *(((v48 + v59) as *mut [u8; 16])[1] as *mut u64) = v101;
      v59 += 0x18;
      a1 = v49;
      if !(v64 != core::ptr::null_mut__) {
        break;
      }
    }
  }
  v56 = *((a2 as i64 + 0x90) as *mut u8);
  if *((a2 as i64 + 0xc0) as *mut i64) == 0 {
    /* kuna: unstructured goto to label_104a72510 */ panic!("kuna: unstructured goto to label_104a72510");
  }
// label_104a724bc:
  v60 = 0x555555555555555 as *mut u8;
  if *((a2 as i64 + 0xb0) as *mut i64) == 0 {
    /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
  }
  __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringIBW_B28_NtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleSettingsENtNtBe_5alloc6GlobalEB2D_(&mut v43,*((a2 as i64 + 0xb0) as *mut i64),*((a2 as i64 + 0xb8) as *mut u64));
  v55 = *((a2 as i64 + 0xa8) as *mut *mut u8);
  v50 = v55 as i64 * 0x18;
  if v55 <= (0x555555555555555 as *mut u8) {
    /* kuna: unstructured goto to label_104a7252c */ panic!("kuna: unstructured goto to label_104a7252c");
  }
  loop {
    v61 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v61,v50);
// label_104a724f8:
      v48 = 8;
      v56 = *((a2 as i64 + 0x90) as *mut u8);
      if *((a2 as i64 + 0xc0) as *mut i64) != 0 {
        /* kuna: unstructured goto to label_104a724bc */ panic!("kuna: unstructured goto to label_104a724bc");
      }
// label_104a72510:
      v43 = 0;
      v169 = 0;
      v55 = *((a2 as i64 + 0xa8) as *mut *mut u8);
      v50 = v55 as i64 * 0x18;
      if (0x555555555555555 as *mut u8) < v55 {
        break;
      }
// label_104a7252c:
      if v50 == 0 {
        v166 = 0x8 as *mut u64;
        v7 = *((a2 as i64 + 0x1cd) as *mut u8);
        v50 = *((a2 as i64 + 0x170) as *mut i64);
        v49 = v166;
        /* kuna: unstructured goto to label_104a725e8 */ panic!("kuna: unstructured goto to label_104a725e8");
      }
      v59 = *((a2 as i64 + 0xa0) as *mut i64);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v61 = 8;
      v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v50,8) as *mut u64;
      if v49 != core::ptr::null_mut__ {
        if v55 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_104a7259c */ panic!("kuna: unstructured goto to label_104a7259c");
        }
        v62 = 0;
        v64 = v55;
        /* kuna: unstructured goto to label_104a72564 */ panic!("kuna: unstructured goto to label_104a72564");
      }
    }
  }
  loop {
    v64 = &mut v64[-1];
    v1 = v59 + 0x18;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,v59);
    v29._8_8_ = v100;
    v29._0_8_ = v42;
    *((v49 as i64 + v62) as *mut [u8; 16]) = v29._0_16_;
    *(((v49 as i64 + v62) as *mut [u8; 16])[1] as *mut u64) = v101;
    v62 += 0x18;
    v59 = v1;
    if v64 == core::ptr::null_mut__ {
      break;
    }
// label_104a72564:
    if v50 == v62 {
      break;
    }
  }
// label_104a7259c:
  v166 = v49;
  v7 = *((a2 as i64 + 0x1cd) as *mut u8);
  v50 = *((a2 as i64 + 0x170) as *mut i64);
  v49 = v166;
// label_104a725e8:
  v60 = (v7 as u64) as *mut u8; // branch-flip
  v46 = v55;
  v167 = v55;
  if v50 != 0 {
    if *((a2 as i64 + 0x160) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v26,*((a2 as i64 + 0x160) as *mut i64),*((a2 as i64 + 0x168) as *mut u64));
  }
  else {
    v31._8_8_ = 0;
    v31._0_8_ = v26._8_8_;
    v26._0_16_ = v31._0_16_ << 0x40;
    v188 = 0;
    v166 = v49;
  }
  v8 = *((a2 as i64 + 0x1ce) as *mut u8);
  v9 = *((a2 as i64 + 0x1cf) as *mut u8);
  v10 = *((a2 as i64 + 0x1d0) as *mut u8);
  v11 = *((a2 as i64 + 0x1c8) as *mut u8);
  v12 = *((a2 as i64 + 0x1c9) as *mut u8);
  v13 = *((a2 as i64 + 0x1d7) as *mut u8);
  v64 = (v9 as u64) as *mut u8; // branch-flip
  if *((a2 as i64 + 0x188) as *mut i64) != 0 {
    if *((a2 as i64 + 0x178) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalEB2v_(v27,*((a2 as i64 + 0x178) as *mut i64),*((a2 as i64 + 0x180) as *mut u64));
  }
  else {
    v32._8_8_ = 0;
    v32._0_8_ = v27._8_8_;
    v27._0_16_ = v32._0_16_ << 0x40;
    v189 = 0;
  }
  v14 = *((a2 as i64 + 0x1d1) as *mut u8);
  v15 = *((a2 as i64 + 0x1d8) as *mut u8);
  v61 = *((a2 as i64 + 400) as *mut u64);
  if *((a2 as i64 + 0x110) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,a2 as i64 + 0x110);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v44,a2 as i64 + 0x128);
    v191 = v101;
    v47._0_8_ = v100 as [u8; 8];
    v50 = *((a2 as i64 + 0x140) as *mut i64);
    v37 = v42;
    v36 = v42;
  }
  else {
    v50 = *((a2 as i64 + 0x140) as *mut i64);
    v37 = 0xffffffffffffffff;
    v36 = 0xffffffffffffffff;
  }
  if v50 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,a2 as i64 + 0x140);
    v190._8_8_ = v101;
    v190._0_8_ = v100;
    v16 = *((a2 as i64 + 0x158) as *mut u8);
    v50 = *((a2 as i64 + 0x1a8) as *mut i64);
    v35 = v42;
  }
  else {
    v16 = *((a2 as i64 + 0x158) as *mut u8);
    v50 = *((a2 as i64 + 0x1a8) as *mut i64);
    v35 = 0xffffffffffffffff;
    v36 = v37;
  }
  if v50 != 0 { // branch-flip
    if *((a2 as i64 + 0x198) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsNtNtBe_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(v45,*((a2 as i64 + 0x198) as *mut i64),*((a2 as i64 + 0x1a0) as *mut u64));
  }
  else {
    v45[0] = 0;
    v146 = 0;
  }
  v42 = v38;
  v100 = v185;
  v102 = v25._0_8_;
  v103 = v25._8_8_;
  v101 = v186;
  v104 = v187;
  v122 = v22._0_8_;
  v123 = v22._8_8_;
  v125 = v23._0_8_;
  v126 = v23._8_8_;
  v127 = v67;
  v128 = v24._0_8_;
  v129 = v24._8_8_;
  v106 = v73;
  v107 = v74;
  v108 = v41;
  v109 = v75;
  v105 = v40;
  v110 = v76;
  v119 = v168;
  v120 = v169;
  v117 = v167;
  v118 = v43;
  v115 = v46;
  v116 = v166;
  v139 = v26._0_8_;
  v140 = v26._8_8_;
  v148 = *((a2 as i64 + 0x1b8) as *mut u32);
  v147 = *((a2 as i64 + 0x1b0) as *mut u64);
  v142 = v27._0_8_;
  v143 = v27._8_8_;
  v141 = v188;
  v144 = v189;
  v131._0_16_ = v47._0_16_;
  v132 = v44;
  v133 = v192;
  v134 = v193;
  v136 = v190._0_8_;
  v137 = v190._8_8_;
  v161 = *((a2 as i64 + 0x1d2) as *mut u32);
  v65 = *((a2 as i64 + 0x270) as *mut u32);
  v56 = *((a2 as i64 + 0x274) as *mut u8);
  v17 = *((a2 as i64 + 0x275) as *mut u8);
  v18 = *((a2 as i64 + 0x276) as *mut u8);
  v111 = v54;
  v112 = v48;
  v113 = v54;
  v114 = v56;
  v121 = v63;
  v124 = v20;
  v130 = v36;
  v135 = v35;
  v138 = v16;
  v145 = v61;
  v149 = v3;
  v150 = v66;
  v151 = v11;
  v152 = v12;
  v153 = v5;
  v154 = v58;
  v155 = v6;
  v156 = v7;
  v157 = v8;
  v158 = v9;
  v159 = v10;
  v160 = v14;
  v162 = v53;
  v163 = v13;
  v164 = v15;
  v165 = v4;
  if *((a2 as i64 + 0x1f8) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a2 as i64 + 0x1f8);
    v61 = CONCAT71(v68,v39);
    v25._1_7_ = v70;
    v25[0] = v69;
    v25[8] = v71;
    v25._9_7_ = v72;
    v50 = *((a2 as i64 + 0x210) as *mut i64);
  }
  else {
    v61 = 0xffffffffffffffff;
    v50 = *((a2 as i64 + 0x210) as *mut i64);
  }
  if v50 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a2 as i64 + 0x210);
    v66 = CONCAT71(v68,v39);
    v26._1_7_ = v70;
    v26[0] = v69;
    v26[8] = v71;
    v26._9_7_ = v72;
    v50 = *((a2 as i64 + 0x228) as *mut i64);
  }
  else {
    v66 = 0xffffffffffffffff;
    v50 = *((a2 as i64 + 0x228) as *mut i64);
  }
  if v50 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v39,a2 as i64 + 0x228);
    v63 = CONCAT71(v68,v39);
    v27._1_7_ = v70;
    v27[0] = v69;
    v27[8] = v71;
    v27._9_7_ = v72;
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v46,a2 as i64 + 0x1e0);
    v50 = *((a2 as i64 + 0x250) as *mut i64);
  }
  else {
    v63 = 0xffffffffffffffff;
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCse8sEpx4w0MC_14delta_settings22CustomProviderSettingsENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneBH_(&mut v46,a2 as i64 + 0x1e0);
    v50 = *((a2 as i64 + 0x250) as *mut i64);
  }
  v64 = a3; // branch-flip
  if v50 != 0 {
    if *((a2 as i64 + 0x240) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringNtCse8sEpx4w0MC_14delta_settings18RepositorySettingsNtNtBe_5alloc6GlobalEB2v_(v47,*((a2 as i64 + 0x240) as *mut i64),*((a2 as i64 + 0x248) as *mut u64));
    v50 = *((a2 as i64 + 0x268) as *mut i64);
  }
  else {
    v33._8_8_ = 0;
    v33._0_8_ = v191;
    v47._0_16_ = v33._0_16_ << 0x40;
    v44 = 0;
    v50 = *((a2 as i64 + 0x268) as *mut i64);
  }
  if v50 != 0 { // branch-flip
    if *((a2 as i64 + 600) as *mut i64) == 0 {
      /* kuna: unstructured goto to label_104a72cf4 */ panic!("kuna: unstructured goto to label_104a72cf4");
    }
    __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v39,*((a2 as i64 + 600) as *mut i64),*((a2 as i64 + 0x260) as *mut u64));
  }
  else {
    v68 = 0;
    v39 = 0;
    v72 = 0;
    v71 = 0;
  }
  v60 = v47;
  v168 = v25._0_8_;
  v169 = v25._8_8_;
  v171 = v26._0_8_;
  v172 = v26._8_8_;
  v174 = v27._0_8_;
  v175 = v27._8_8_;
  v176 = v47._0_8_;
  v177 = v191;
  v21._1_7_ = v68;
  v21[0] = v39;
  v21[8] = v69;
  v21._9_7_ = v70;
  v179 = CONCAT71(v72,v71);
  v178 = v44;
  v43 = v61;
  v170 = v66;
  v173 = v63;
  v180 = v65;
  v181 = v56;
  v182 = v17;
  v183 = v18;
  if *((a2 as i64 + 0x278) as *mut u8) != 0xff {
    if *((a2 as i64 + 0x278) as *mut u8) == 0x19 {
      /* kuna: unstructured goto to label_104a72d18 */ panic!("kuna: unstructured goto to label_104a72d18");
    }
    v68 = ((*((a2 as i64 + 0x278) as *mut u64) as u64) >> 8) as [u8; 7];
    v39 = *((a2 as i64 + 0x278) as *mut u64) as u8;
    v70 = ((*((a2 as i64 + 0x280) as *mut u64) as u64) >> 8) as [u8; 7];
    v69 = *((a2 as i64 + 0x280) as *mut u64) as u8;
    v72 = ((*((a2 as i64 + 0x288) as *mut u64) as u64) >> 8) as [u8; 7];
    v71 = *((a2 as i64 + 0x288) as *mut u64) as u8;
    /* kuna: unstructured goto to label_104a72a34 */ panic!("kuna: unstructured goto to label_104a72a34");
  }
  v53 = 0xff;
  loop {
    memcpy(&mut v39,&mut v42,0x1e0);
    v87 = v176;
    v88 = v177;
    v89 = v178;
    v90 = v21._0_8_;
    v91 = v21._8_8_;
    v92 = v179;
    v93 = CONCAT17(v184,CONCAT16(v183,CONCAT15(v182,CONCAT14(v181,v180))));
    v79 = v168;
    v80 = v169;
    v81 = v170;
    v82 = v171;
    v83 = v172;
    v84 = v173;
    v85 = v174;
    v86 = v175;
    v30._8_8_ = v43;
    v30._0_8_ = v167 as u64;
    v77 = v46;
    v78 = v166;
    v95._0_15_ = SUB1615(v47._0_16_,0);
    v97 = ((*(&mut v60[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
    v96 = *(&mut v60[0xf] as *mut u64) as u8;
    v94 = v53;
    __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document14begin_settings(&mut v42,&mut v39,v64);
    if v100 != -1 {
      v50 = *((v100 + 8) as *mut i64);
      *((v100 + 8) as *mut i64) = v50 + -1;
      LORelease();
      if v50 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,0x50,8);
      }
    }
    if *(&mut v64[0x408] as *mut i64) != 0 {
      v50 = 0;
      v51 = *(&mut v64[0x3f8] as *mut u64);
      v48 = *(&mut v64[0x3f0] as *mut i64);
      v28._0_16_ = ZEXT816(0x6e6e6e6e6e6e6e6e);
      v52 = v51 & 0xdc302396a8f106eb;
      v66 = *((v48 + v52) as *mut u64);
      v2 = CONCAT17(-(((v66 as u64) >> 0x38) as u8 == SUB161(v28._0_16_,7)),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == SUB161(v28._0_16_,6)),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == SUB161(v28._0_16_,5)),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == SUB161(v28._0_16_,4)),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == SUB161(v28._0_16_,3)),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == SUB161(v28._0_16_,2)),CONCAT11(-(((v66 as u64) >> 8) as u8 == SUB161(v28._0_16_,1)),-(v66 as u8 == SUB161(v28._0_16_,0))))))))) & 0x8080808080808080;
// label_104a72b44:
      if v2 != 0 {
        v19 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
        v59 = v48 + (v52 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v51) * -0x20;
        if *((v59 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v59 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
          v50 = *((v59 + -0x10) as *mut i64);
          (**((*((v59 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v39,v50);
          if CONCAT71(v70,v69) != -0x23cfdc69570ef915 || CONCAT71(v68,v39) != 0xf31ebd8273f576b {
            /* kuna: unstructured goto to label_104a72d00 */ panic!("kuna: unstructured goto to label_104a72d00");
          }
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v42,v50 + 0x18);
          memcpy(&mut v39,a2,0x290);
          v34[0xf] = 0;
          v34._0_15_ = v47._1_15_;
          v47._0_16_ = v34._0_16_ << 8;
          v167 = v47;
          v98 = a0;
          v99 = v57;
          v46 = &mut v39;
          v166 = &mut v42;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v64,&mut v42,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v46,0x109875ae8);
          a3 = v64;
          if v47[0] & 1 != 0 {
            v57 = v99;
            v66 = v98;
            if CONCAT71(v68,v39) != -1 {
              if *v99 as *mut *const () != core::ptr::null_mut__ {
                (*(*v99 as *mut *const ()))(v98);
              }
              if v57[1] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v57[1],v57[2]);
              }
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(&mut v39);
            }
            __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v42);
            if v100 == -1 {
              return;
            }
            v50 = *((v100 + 8) as *mut i64);
            *((v100 + 8) as *mut i64) = v50 + -1;
            LORelease();
            if v50 != 1 {
              return;
            }
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v100,0x50,8);
            return;
          }
          /* kuna: unstructured goto to label_104a72d0c */ panic!("kuna: unstructured goto to label_104a72d0c");
        }
        v2 = v2 - 1 & v2;
        /* kuna: unstructured goto to label_104a72b44 */ panic!("kuna: unstructured goto to label_104a72b44");
      }
      if NEON_umaxv(CONCAT17(-(((v66 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v66 as u64) >> 8) as u8 == 0xff),-(v66 as u8 == 0xff)))))))),1) & 1 == 0 {
        v50 += 8;
        v52 = v52 + v50 & v51;
        v66 = *((v48 + v52) as *mut u64);
        v2 = CONCAT17(-(((v66 as u64) >> 0x38) as u8 == SUB161(v28._0_16_,7)),CONCAT16(-(((v66 as u64) >> 0x30) as u8 == SUB161(v28._0_16_,6)),CONCAT15(-(((v66 as u64) >> 0x28) as u8 == SUB161(v28._0_16_,5)),CONCAT14(-(((v66 as u64) >> 0x20) as u8 == SUB161(v28._0_16_,4)),CONCAT13(-(((v66 as u64) >> 0x18) as u8 == SUB161(v28._0_16_,3)),CONCAT12(-(((v66 as u64) >> 0x10) as u8 == SUB161(v28._0_16_,2)),CONCAT11(-(((v66 as u64) >> 8) as u8 == SUB161(v28._0_16_,1)),-(v66 as u8 == SUB161(v28._0_16_,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a72b44 */ panic!("kuna: unstructured goto to label_104a72b44");
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x1086b5603,0x15,0x109875e98);
// label_104a72cf4:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109876158);
// label_104a72d00:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
    a3 = v64;
// label_104a72d0c:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
// label_104a72d18:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v39,a2 as i64 + 0x278);
// label_104a72a34:
    v47[7] = v69;
    v47._0_7_ = v68;
    v191._7_1_ = v71;
    v191._0_7_ = v70;
    *(&mut v60[0xf] as *mut u64) = CONCAT71(v72,v71);
    v64 = a3;
    v53 = v39;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a72d28; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document19retain_session_edit
// Demangled: delta_settings::settings_document::retain_session_edit
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document19retain_session_edit(mut a0: u64, mut a1: u64, mut a2: *mut ()) // return-dupe x4
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0xa0 | x8
  let mut v4: u64; // stack - 0x80 | x0 | x21
  let mut v5: u8; // stack - 0x69 | w8
  let mut v6: *mut u64; // stack - 0x68 | x8
  let mut v7: i64; // tmp_ldxn | x22 | x8
  let mut v8: u64; // x9
  let mut v9: i64; // x10
  let mut v10: u64; // x11
  let mut v11: i64; // x13
  let mut v12: u64; // d2
  let mut v13: i64; // stack - 0x98 | x0 | x9
  let mut v14: u64; // stack - 0x78 | x1 | x20
  let mut v15: *mut u8; // sp | stack - 0x60
  let mut v16: *mut u8; // stack - 0x58 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) == 0 {
    return;
  }
  v7 = 0;
  v8 = *((a2 as i64 + 0x3f8) as *mut u64);
  v9 = *((a2 as i64 + 0x3f0) as *mut i64);
  v10 = v8 & 0xdc302396a8f106eb;
  v12 = *((v9 + v10) as *mut u64);
  v1 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n')))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v12 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v12 as u64) >> 8) as u8 == 0xff),-(v12 as u8 == 0xff)))))))),1) & 1 == 0 {
        v7 += 8;
        v10 = v10 + v7 & v8;
        v12 = *((v9 + v10) as *mut u64);
        v1 = CONCAT17(-(((v12 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v12 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v12 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v12 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v12 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v12 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v12 as u64) >> 8) as u8 == b'n'),-(v12 as u8 == b'n')))))))) & 0x8080808080808080;
        continue;
      }
      return;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v11 = v9 + (v10 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v8) * -0x20;
    if *((v11 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v11 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
      v7 = *((v11 + -0x10) as *mut i64);
      (**((*((v11 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v7);
      if v13 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
      }
      else {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v7 + 0x18);
        v5 = 0;
        v6 = &mut v4;
        v16 = &mut v5;
        v4 = a0;
        v14 = a1;
        v15 = &mut v3;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v6,0x109875b10);
        if v5 & 1 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
          if v13 == -1 {
            return;
          }
          v7 = *((v13 + 8) as *mut i64);
          *((v13 + 8) as *mut i64) = v7 + -1;
          LORelease();
          if v7 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a72eec; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document19wait_settings_ready
// Demangled: delta_settings::settings_document::wait_settings_ready
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document19wait_settings_ready(mut a0: *mut i64, mut a1: u64, mut a2: u64)
{
  let mut v1: u8; // tmp_ldwn | w8
  let mut v2: u64; // x0
  let mut v3: *mut [u8; 16]; // stack - 0x70 | x21
  let mut v4: *mut *mut [u8; 16]; // stack - 0x60 | w8 | w9 | x8
  let mut v5: *mut [u8; 16]; // stack - 0x70 | x0 | x20 | x21 | x8
  let mut v6: i32; // stack - 0x60 | stack - 0x90 | w8
  let mut v7: u8; // stack - 0x61 | w8
  let mut v8: *mut [u8; 16]; // stack - 0x98 | x0 | x20 | x8
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: *mut [u8; 16]; // x0 | x20
  let mut v11: u64; // x0 | x21
  let mut v12: u8; // wzr
  let mut v13: [u8; 16]; // d0 | q0
  let mut v14: u32; // stack - 0x5c | stack - 0x8c | w9
  let mut v15: *mut i32; // stack - 0x58 | stack - 0x88 | x0 | x10
  let mut v16: *mut i32; // stack - 0x58 | x10 | x9
  let mut v17: *mut u8; // stack - 0x50 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut [u8; 16];
  if v10 != core::ptr::null_mut__ { // branch-flip
    v13._8_8_ = 1;
    v13._0_8_ = 1;
    *v10 = v13._0_16_;
    v10[1][0] = 0xfe;
    v10[2][8] = 0;
    *(v10[3] as *mut u64) = 0;
    v10[4][0] = 0;
    *(&mut v10[4][8] as *mut u64) = 0;
    v10[5][8] = 0;
    v10[6][0] = 0;
    v9 = *(*v10 as *mut i64);
    *(*v10 as *mut i64) = v9 + 1;
    if v9 < 0 {
      (*(SoftwareBreakpoint(1,0x104a73170) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v8 = v10;
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v4,a1);
    if v4 as i32 == 0 {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
      v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v4);
      v10[6][0] = 1;
      LOAcquire();
      v1 = v10[4][0];
      v10[4][0] = 1;
      LORelease();
      if v1 == b'\0' {
        v9 = *(v10[3] as *mut i64);
        v2 = *(&mut v10[3][8] as *mut u64);
        *(v10[3] as *mut u64) = 0;
        v10[4][0] = v12;
        if v9 != 0 {
          (**((v9 + 8) as *mut *mut *const ()))(v2);
        }
      }
      LOAcquire();
      v1 = v10[5][8];
      v10[5][8] = 0x1;
      LORelease();
      if v1 == b'\0' {
        v9 = *(&mut v10[4][8] as *mut i64);
        v2 = *(v10[5] as *mut u64);
        *(&mut v10[4][8] as *mut u64) = 0;
        if v9 != 0 {
          (**((v9 + 0x18) as *mut *mut *const ()))(v2);
        }
        v10[5][8] = v12;
      }
      v9 = *(*v8 as *mut i64);
      *(*v8 as *mut i64) = v9 + -1;
      LORelease();
      if v9 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEE9drop_slowCse8sEpx4w0MC_14delta_settings(&mut v8);
      }
      v4 = v11 as *mut *mut [u8; 16];
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
// label_104a73068:
      *a0 = v10 as i64;
      *(&mut a0[2] as *mut u8) = 0;
      return;
    }
    v6 = v4 as i32;
    v14 = v4._4_4_;
    v15 = v16;
    v5 = v10;
    v7 = 0;
    v4 = &mut v5;
    v16 = &mut v6;
    v17 = &mut v7;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v6,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v4,0x109875b38);
    if v7 & 1 != 0 {
      v3 = v5;
      if v5 != core::ptr::null_mut__ {
        v5[6][0] = 1;
        LOAcquire();
        v1 = v5[4][0];
        v5[4][0] = 1;
        LORelease();
        if v1 == b'\0' {
          v9 = *(v5[3] as *mut i64);
          v11 = *(&mut v5[3][8] as *mut u64);
          *(v5[3] as *mut u64) = 0;
          v5[4][0] = v12;
          if v9 != 0 {
            (**((v9 + 8) as *mut *mut *const ()))(v11);
          }
        }
        LOAcquire();
        v1 = v3[5][8];
        v3[5][8] = 0x1;
        LORelease();
        if v1 != b'\0' { // branch-flip
          v9 = *(*v5 as *mut i64);
          *(*v5 as *mut i64) = v9 + -1;
          LORelease();
        }
        else {
          v9 = *(&mut v3[4][8] as *mut i64);
          v11 = *(v3[5] as *mut u64);
          *(&mut v3[4][8] as *mut u64) = 0;
          if v9 != 0 {
            (**((v9 + 0x18) as *mut *mut *const ()))(v11);
          }
          v3[5][8] = v12;
          v9 = *(*v5 as *mut i64);
          *(*v5 as *mut i64) = v9 + -1;
          LORelease();
        }
        if v9 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringEEE9drop_slowCse8sEpx4w0MC_14delta_settings(&mut v5);
        }
      }
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
      if v15 != 0xffffffffffffffff as *mut i32 {
        v9 = *(&mut v15[2] as *mut i64);
        *(&mut v15[2] as *mut i64) = v9 + -1;
        LORelease();
        if v9 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
        }
      }
      /* kuna: unstructured goto to label_104a73068 */ panic!("kuna: unstructured goto to label_104a73068");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x68);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
  (*(SoftwareBreakpoint(1,0x104a73170) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a73170; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document20start_cloud_settings
// Demangled: delta_settings::settings_document::start_cloud_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document20start_cloud_settings(mut a0: *mut i32, mut a1: *mut u64, mut a2: u8, mut a3: *mut ()) // return-dupe x4
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i32; // stack - 0x98 | w27
  let mut v4: i32; // stack - 0x94 | w28
  let mut v5: i32; // stack - 0x180 | stack - 0x98 | w27
  let mut v6: i32; // stack - 0x98 | stack - 0xe0 | w8
  let mut v7: *mut u8; // stack - 0x98 | w27 | w28 | w8 | w9 | x0 | x19 | x8
  let mut v8: u64; // d0 | stack - 0x148
  let mut v9: [u8; 16]; // q0 | stack - 0x160
  let mut v10: [u8; 16]; // q0 | stack - 0x160 | stack - 0xc0 | w8
  let mut v11: u8; // stack - 0x99 | w8
  let mut v12: bool; // tmpzr | zr
  let mut v13: bool; // tmpzr
  let mut v14: *mut u64; // x0 | x26
  let mut v15: *mut i64; // x0 | x8
  let mut v16: *mut u8; // x0 | x19
  let mut v17: i64; // stack - 0x178 | tmp_ldxn | x20 | x8
  let mut v18: u64; // x9
  let mut v19: i64; // tmp_ldxn | x10 | x8 | x9
  let mut v20: u64; // x11
  let mut v21: i64; // x13
  let mut v22: u64; // d1
  let mut v23: u64; // q1
  let mut v24: u64; // d2 | q0
  let mut v25: [u8; 16]; // q0 | x1:x0
  let mut v26: i32; // stack - 0x17c | stack - 0x94 | w28
  let mut v27: i64; // stack - 0x178 | x20
  let mut v28: [u8; 16]; // q0 | stack - 0x170
  let mut v29: u64; // stack - 0x150 | x0 | x24 | x8
  let mut v30: u64; // q0 | stack - 0x140
  let mut v31: u64; // d1 | stack - 0x138
  let mut v32: u64; // q1 | stack - 0x130
  let mut v33: [u8; 16]; // q1 | stack - 0x128
  let mut v34: [u8; 16]; // q0 | stack - 0x118
  let mut v35: u64; // d0 | stack - 0x108
  let mut v36: u64; // q0 | stack - 0x100
  let mut v37: u64; // d1 | stack - 0xf8
  let mut v38: u64; // q1 | stack - 0xf0
  let mut v39: u64; // stack - 0xe8 | x9
  let mut v40: u32; // stack - 0x94 | stack - 0xdc | w9
  let mut v41: *mut i32; // stack - 0x90 | stack - 0xd8 | x0 | x10 | x9
  let mut v42: *mut u8; // d0 | stack - 0x88 | stack - 0xd0
  let mut v43: u64; // q0 | stack - 0x80 | stack - 0xc8
  let mut v44: u64; // stack - 0x150 | stack - 0xb0 | x8
  let mut v45: *mut i32; // stack - 0x90 | x0 | x10 | x9
  let mut v46: *mut u8; // d0 | stack - 0x88 | x8
  let mut v47: u64; // q0 | stack - 0x80
  
  if *((a3 as i64 + 0x408) as *mut i64) != 0 {
    v17 = 0;
    v18 = *((a3 as i64 + 0x3f8) as *mut u64);
    v19 = *((a3 as i64 + 0x3f0) as *mut i64);
    v25 = ZEXT816(0x6e6e6e6e6e6e6e6e);
    v20 = v18 & 0xdc302396a8f106eb;
    v24 = *((v19 + v20) as *mut u64);
    v1 = CONCAT17(-(((v24 as u64) >> 0x38) as u8 == SUB161(v25,7)),CONCAT16(-(((v24 as u64) >> 0x30) as u8 == SUB161(v25,6)),CONCAT15(-(((v24 as u64) >> 0x28) as u8 == SUB161(v25,5)),CONCAT14(-(((v24 as u64) >> 0x20) as u8 == SUB161(v25,4)),CONCAT13(-(((v24 as u64) >> 0x18) as u8 == SUB161(v25,3)),CONCAT12(-(((v24 as u64) >> 0x10) as u8 == SUB161(v25,2)),CONCAT11(-(((v24 as u64) >> 8) as u8 == SUB161(v25,1)),-(v24 as u8 == SUB161(v25,0))))))))) & 0x8080808080808080;
// label_104a731f0:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v24 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v24 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v24 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v24 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v24 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v24 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v24 as u64) >> 8) as u8 == 0xff),-(v24 as u8 == 0xff)))))))),1) & 1 == 0 {
        v17 += 8;
        v20 = v20 + v17 & v18;
        v24 = *((v19 + v20) as *mut u64);
        v1 = CONCAT17(-(((v24 as u64) >> 0x38) as u8 == SUB161(v25,7)),CONCAT16(-(((v24 as u64) >> 0x30) as u8 == SUB161(v25,6)),CONCAT15(-(((v24 as u64) >> 0x28) as u8 == SUB161(v25,5)),CONCAT14(-(((v24 as u64) >> 0x20) as u8 == SUB161(v25,4)),CONCAT13(-(((v24 as u64) >> 0x18) as u8 == SUB161(v25,3)),CONCAT12(-(((v24 as u64) >> 0x10) as u8 == SUB161(v25,2)),CONCAT11(-(((v24 as u64) >> 8) as u8 == SUB161(v25,1)),-(v24 as u8 == SUB161(v25,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_104a731f0 */ panic!("kuna: unstructured goto to label_104a731f0");
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCselsIFnXOfRf_12delta_remote13user_settings18UserSettingsClientECse8sEpx4w0MC_14delta_settings(a1); // return-dupe
      return;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v21 = v19 + (v20 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v18) * -0x20;
    if *((v21 + -0x18) as *mut i64) != -0x23cfdc69570ef915 || *((v21 + -0x20) as *mut i64) != 0xf31ebd8273f576b {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_104a731f0 */ panic!("kuna: unstructured goto to label_104a731f0");
    }
    v17 = *((v21 + -0x10) as *mut i64);
    (**((*((v21 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v6,v17);
    if v41 != 0xdc302396a8f106eb as *mut i32 || CONCAT44(v40,v6) != 0xf31ebd8273f576b { // branch-flip
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
// label_104a735a4:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x920);
    }
    else {
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v7,v17 + 0x18);
      v3 = v7 as i32;
      if v7 as i32 == 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCselsIFnXOfRf_12delta_remote13user_settings18UserSettingsClientECse8sEpx4w0MC_14delta_settings(a1);
        return;
      }
      v4 = v7._4_4_;
      v12 = v7._4_4_ != a0[1];
      v13 = v7 as i32 != *a0;
      if v45 != 0xffffffffffffffff as *mut i32 {
        v17 = *(&mut v45[2] as *mut i64);
        *(&mut v45[2] as *mut i64) = v17 + -1;
        LORelease();
        if v17 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,0x50,8);
        }
      }
      if v12 || v13 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCselsIFnXOfRf_12delta_remote13user_settings18UserSettingsClientECse8sEpx4w0MC_14delta_settings(a1);
        return;
      }
      v25 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedbECse8sEpx4w0MC_14delta_settings();
      v17 = *(&mut a0[2] as *mut i64);
      if v17 != -1 { // branch-flip
        v15 = (v17 + 8) as *mut i64;
        v19 = *v15;
        *v15 = v19 + 1;
        if v19 < 0 {
          (*(SoftwareBreakpoint(1,0x104a73320) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v28._0_16_ = *(&mut a0[4] as *mut [u8; 16]);
        v5 = v3;
        v26 = v4;
        v19 = *v15;
        *v15 = v19 + 1;
        v27 = v17;
        if v19 <= -1 {
          (*(SoftwareBreakpoint(1,0x104a73320) as *mut *const ()))();
          return;
        }
      }
      else {
        v28._0_16_ = *(&mut a0[4] as *mut [u8; 16]);
        v27 = -1;
      }
      v26 = v4;
      v5 = v3;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v8,a3,0x109875eb0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x920,8) as *mut u64;
      if v14 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104a735a4 */ panic!("kuna: unstructured goto to label_104a735a4");
      }
      v24 = a1[0x15];
      v22 = a1[0x16];
      v23 = a1[0x17];
      v14[0x14] = a1[0x14];
      v14[0x15] = v24;
      v14[0x16] = v22;
      v14[0x17] = v23;
      v24 = a1[0x19];
      v14[0x18] = a1[0x18];
      v14[0x19] = v24;
      v14[0x1a] = a1[0x1a];
      v24 = a1[0xd];
      v22 = a1[0xe];
      v23 = a1[0xf];
      v14[0xc] = a1[0xc];
      v14[0xd] = v24;
      v14[0xe] = v22;
      v14[0xf] = v23;
      v24 = a1[0x11];
      v22 = a1[0x12];
      v23 = a1[0x13];
      v14[0x10] = a1[0x10];
      v14[0x11] = v24;
      v14[0x12] = v22;
      v14[0x13] = v23;
      v24 = a1[5];
      v22 = a1[6];
      v23 = a1[7];
      v14[4] = a1[4];
      v14[5] = v24;
      v14[6] = v22;
      v14[7] = v23;
      v24 = a1[9];
      v22 = a1[10];
      v23 = a1[0xb];
      v14[8] = a1[8];
      v14[9] = v24;
      v14[10] = v22;
      v14[0xb] = v23;
      v24 = a1[1];
      v22 = a1[2];
      v23 = a1[3];
      *v14 = *a1;
      v14[1] = v24;
      v14[2] = v22;
      v14[3] = v23;
      *(&mut v14[0x1b] as *mut i32) = v3;
      *((v14 as i64 + 0xdc) as *mut i32) = v4;
      v14[0x1c] = v17;
      v24 = *(&mut a0[6] as *mut u64);
      v14[0x1d] = *(&mut a0[4] as *mut u64);
      v14[0x1e] = v24;
      v14[0x1f] = SUB168(v25,8);
      *(&mut v14[0x20] as *mut u8) = a2;
      v14[0x29] = v35;
      v14[0x2a] = v36;
      v14[0x2b] = v37;
      v14[0x2c] = v38;
      v14[0x2d] = v39;
      v14[0x21] = v8;
      v14[0x22] = v30;
      v14[0x23] = v31;
      v14[0x24] = v32;
      *(&mut v14[0x25] as *mut [u8; 16]) = v33._0_16_;
      *(&mut v14[0x27] as *mut [u8; 16]) = v34._0_16_;
      *(&mut v14[0x123] as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v15 != core::ptr::null_mut__ {
        *v15 = v14 as i64;
        v15[1] = 0x109875820;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECse8sEpx4w0MC_14delta_settings(v9,a3 as i64 + 0x298,v15,0x109875840,0x109875eb0);
        v29 = SUB168(v25,0);
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v7,&mut v5);
        if v7 as i32 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v7);
          v16 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v7) as *mut u8;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCse8sEpx4w0MC_14delta_settings17settings_document20start_cloud_settingss_0EBH_(v9);
          v7 = v16;
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
          if v17 == -1 {
            return;
          }
// label_104a7352c:
          v19 = *((v17 + 8) as *mut i64);
          *((v17 + 8) as *mut i64) = v19 + -1;
          LORelease();
          if v19 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
          return;
        }
        v42 = v46;
        v43 = v47;
        v6 = v7 as i32;
        v40 = v7._4_4_;
        v41 = v45;
        v10._0_16_ = v9._0_16_;
        v44 = v29;
        v11 = 0;
        v7 = v10;
        v45 = &mut v6;
        v46 = &mut v11;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut v6,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v7,0x109875b60);
        if v11 & 1 != 0 {
          if v10[0] != 0xff {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCNvNtCse8sEpx4w0MC_14delta_settings17settings_document20start_cloud_settingss_0EBH_(v10);
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
          if v41 != 0xffffffffffffffff as *mut i32 {
            v19 = *(&mut v41[2] as *mut i64);
            *(&mut v41[2] as *mut i64) = v19 + -1;
            LORelease();
            if v19 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,0x50,8);
            }
          }
          if v17 == -1 {
            return;
          }
          /* kuna: unstructured goto to label_104a7352c */ panic!("kuna: unstructured goto to label_104a7352c");
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCselsIFnXOfRf_12delta_remote13user_settings18UserSettingsClientECse8sEpx4w0MC_14delta_settings(a1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a735c8; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document21accept_cloud_snapshot
// Demangled: delta_settings::settings_document::accept_cloud_snapshot
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document21accept_cloud_snapshot(mut a0: *mut i32, mut a1: u64, mut a2: *mut ()) -> u8
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i32; // stack - 0x70 | stack - 0xa0 | w8
  let mut v4: *mut u64; // stack - 0x70 | w8 | w9 | x8
  let mut v5: u64; // stack - 0x80 | x1 | x20
  let mut v6: u8; // stack - 0x71 | w19
  let mut v7: *mut u8; // sp | stack - 0x68 | x0 | x10
  let mut v8: bool; // tmpzr | zr
  let mut v9: bool; // tmpzr
  let mut v10: i64; // tmp_ldxn | x22 | x8
  let mut v11: u64; // x9
  let mut v12: i64; // x10
  let mut v13: u64; // x11
  let mut v14: i64; // x13
  let mut v15: u8; // stack - 0x71 | w19
  let mut v16: [u8; 16]; // q0
  let mut v17: u64; // d2
  let mut v18: u32; // stack - 0x6c | stack - 0x9c | w9
  let mut v19: *mut u8; // stack - 0x98 | x0 | x9
  let mut v20: *mut u8; // stack - 0x60 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) == 0 {
// label_104a73810:
    v15 = 0;
    return v15 & 1; // return-dupe
  }
  v10 = 0;
  v11 = *((a2 as i64 + 0x3f8) as *mut u64);
  v12 = *((a2 as i64 + 0x3f0) as *mut i64);
  v16 = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v13 = v11 & 0xdc302396a8f106eb;
  v17 = *((v12 + v13) as *mut u64);
  v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
// label_104a7363c:
  if v1 == 0 {
    if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
      v10 += 8;
      v13 = v13 + v10 & v11;
      v17 = *((v12 + v13) as *mut u64);
      v1 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v16,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v16,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v16,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v16,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v16,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v16,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v16,1)),-(v17 as u8 == SUB161(v16,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a7363c */ panic!("kuna: unstructured goto to label_104a7363c");
    }
    /* kuna: unstructured goto to label_104a73810 */ panic!("kuna: unstructured goto to label_104a73810");
  }
  v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
  v14 = v12 + (v13 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v11) * -0x20;
  if *((v14 + -0x18) as *mut i64) != -0x23cfdc69570ef915 || *((v14 + -0x20) as *mut i64) != 0xf31ebd8273f576b {
    v1 = v1 - 1 & v1;
    /* kuna: unstructured goto to label_104a7363c */ panic!("kuna: unstructured goto to label_104a7363c");
  }
  v10 = *((v14 + -0x10) as *mut i64);
  (**((*((v14 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v10);
  if v19 != 0xdc302396a8f106eb as *mut u8 || CONCAT44(v18,v3) != 0xf31ebd8273f576b { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  }
  else {
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v4,v10 + 0x18);
    if v4 as i32 == 0 {
      /* kuna: unstructured goto to label_104a73810 */ panic!("kuna: unstructured goto to label_104a73810");
    }
    v8 = v4._4_4_ != a0[1];
    v9 = v4 as i32 != *a0;
    if v7 != 0xffffffffffffffff as *mut i32 {
      v10 = *((v7 as i64 + 8) as *mut i64);
      *((v7 as i64 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x50,8);
      }
    }
    if v8 || v9 {
      /* kuna: unstructured goto to label_104a73810 */ panic!("kuna: unstructured goto to label_104a73810");
    }
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v4,a0);
    if v4 as i32 == 0 {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
      v7 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v4) as *mut i32;
      v4 = CONCAT71(v4._1_7_,1) as u64;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
      /* kuna: unstructured goto to label_104a73810 */ panic!("kuna: unstructured goto to label_104a73810");
    }
    v3 = v4 as i32;
    v18 = v4._4_4_;
    v19 = v7 as *mut u8;
    v6 = 2;
    v4 = &mut v5;
    v20 = &mut v6;
    v5 = a1;
    v7 = &mut v3;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v4,0x109875958);
    v15 = v6;
    if v6 != 2 {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
      if v19 != 0xffffffffffffffff as *mut u8 {
        v10 = *(&mut v19[8] as *mut i64);
        *(&mut v19[8] as *mut i64) = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,0x50,8);
        }
      }
      return v15 & 1;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a73848; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22attach_native_document
// Demangled: delta_settings::settings_document::attach_native_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22attach_native_document(mut a0: *mut u16, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: *mut [u8; 16], mut a6: *mut [u8; 16], mut a7: u64, mut a8: u64, mut a9: i64) // return-dupe x5
{
  let mut v1: *mut u64; // x9
  let mut v2: [u8; 16]; // q1 | stack - 0x120 | stack - 0x248 | stack - 0x250
  let mut v3: [u8; 16]; // q0 | stack - 0x110 | stack - 0x238 | stack - 0x240
  let mut v4: u8; // stack - 0x98 | w24
  let mut v5: u64; // d1 | stack - 0x1c8
  let mut v6: *mut *mut *mut *mut u64; // stack - 0x140 | stack - 0x160 | stack - 0x270 | w8 | x19 | x8
  let mut v7: *mut *mut *mut *mut u64; // stack - 0x140 | stack - 0x160 | x8
  let mut v8: u8; // stack - 0x98 | w24 | w8
  let mut v9: [u8; 7]; // stack - 0x88 | stack - 0x97
  let mut v10: i64; // q0 | stack - 0x228 | stack - 0xf8 | x8
  let mut v11: *mut i64; // stack - 0x158 | stack - 0x290 | stack - 0x88 | x0 | x20 | x8
  let mut v12: [u8; 16]; // d0 | q0 | q1 | stack - 0x270 | x0
  let mut v13: *mut i64; // stack - 0x138 | stack - 0x158 | stack - 0x290 | stack - 0x88 | x0 | x10 | x20 | x8
  let mut v14: [u8; 16]; // d1 | q0 | stack - 0x228 | x8
  let mut v15: u8; // stack - 0x278 | stack - 0x81 | stack - 0x90
  let mut v16: i64; // tmp_ldxn | x8 | x9
  let mut v17: i64; // stack + 0x0 | tmp_ldxn | x22 | x8
  let mut v18: *mut u64; // stack - 0xa8 | x0 | x26
  let mut v19: *mut i64; // stack - 0x158 | stack - 0x290 | stack - 0x88 | x0 | x20
  let mut v20: *mut i64; // stack - 0xb0 | x0 | x19 | x26
  let mut v21: u64; // stack - 0x150 | stack - 0x278 | stack - 0x288 | stack - 0x80 | x0 | x1 | x21 | x23
  let mut v22: [u8; 16]; // q1 | x1:x0
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: u64; // stack - 0x150 | stack - 0x288 | stack - 0x80 | x1 | x23
  let mut v25: u8; // stack - 0x280 | stack - 0x98 | w24
  let mut v26: u8; // stack - 0x27f | w8
  let mut v27: [u8; 6]; // stack - 0x27e
  let mut v28: [u8; 7]; // stack - 0x277 | stack - 0x80 | stack - 0x8f
  let mut v29: [u8; 16]; // q0 | q3 | stack - 0x130 | stack - 0x260
  let mut v30: u64; // d0 | stack - 0x250
  let mut v31: u64; // q0 | stack - 0x248
  let mut v32: u64; // d1 | stack - 0x240
  let mut v33: u64; // q1 | stack - 0x238
  let mut v34: u64; // d0 | stack - 0x230 | x8
  let mut v35: u64; // d0 | q1 | stack - 0x218
  let mut v36: u64; // d1 | q0 | stack - 0x210
  let mut v37: u64; // d0 | q1 | stack - 0x208
  let mut v38: u64; // d0 | q0 | stack - 0x200
  let mut v39: u64; // d0 | q0 | stack - 0x1f8
  let mut v40: u64; // d0 | q0 | stack - 0x1f0
  let mut v41: u64; // q0 | stack - 0x1e8 | x8
  let mut v42: *mut i64; // d1 | stack - 0x1e0 | x0 | x26
  let mut v43: *mut u64; // q1 | stack - 0x1d8
  let mut v44: *mut [u8; 16]; // stack - 0x1d0 | x8 | x9
  let mut v45: u64; // q1 | stack - 0x1c0
  let mut v46: [u8; 16]; // q2 | stack - 0x1b8
  let mut v47: [u8; 16]; // q1 | stack - 0x1a8
  let mut v48: [u8; 16]; // q0 | stack - 0x198
  let mut v49: u64; // d1 | stack - 0x188
  let mut v50: u64; // q1 | stack - 0x180
  let mut v51: u64; // d2 | stack - 0x178
  let mut v52: u64; // q2 | stack - 0x170
  let mut v53: u64; // stack - 0x168 | x8
  let mut v54: [u8; 16]; // q2 | stack - 0x130 | stack - 0x150 | stack - 0x288 | stack - 0x80 | x1 | x23
  let mut v55: *mut i64; // stack - 0x138 | stack - 0x268 | x10 | x8
  let mut v56: [u8; 16]; // q0 | q2 | q3 | stack - 0x130 | stack - 0x260
  let mut v57: u64; // d0 | stack - 0x100 | stack - 0x230
  let mut v58: u64; // d1 | stack - 0x220 | stack - 0xf0
  let mut v59: u64; // q1 | stack - 0x218 | stack - 0xe8
  let mut v60: u64; // d1 | stack - 0x210 | stack - 0xe0
  let mut v61: u64; // q1 | stack - 0x208 | stack - 0xd8
  let mut v62: u64; // d0 | stack - 0x200 | stack - 0xd0
  let mut v63: u64; // q0 | stack - 0x1f8 | stack - 0xc8
  let mut v64: u64; // d0 | stack - 0x1f0 | stack - 0xc0
  let mut v65: u64; // q0 | stack - 0x1e8 | stack - 0xb8
  let mut v66: *mut i64; // d1 | stack - 0x1e0 | stack - 0xb0 | x19
  let mut v67: *mut u64; // q1 | stack - 0x1d8 | stack - 0xa8 | x26
  let mut v68: *mut [u8; 16]; // stack - 0x1d0 | stack - 0xa0 | x8
  let mut v69: [u8; 7]; // stack - 0x97
  let mut v70: u8; // stack - 0x90
  let mut v71: [u8; 7]; // stack - 0x8f
  let mut v72: u8; // stack - 0x81 | stack - 0x90
  let mut v73: [u8; 7]; // stack - 0x80 | stack - 0x8f
  let mut v74: u8; // stack - 0x79
  let mut v75: *mut u8; // stack - 0x78 | x8
  
  v23 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedNtNtCse8sEpx4w0MC_14delta_settings17settings_document16SettingsDocumentEBS_();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x608,8) as *mut u64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = a2;
    v18[1] = a3;
    v18[2] = a4;
    v18[3] = a7;
    v18[4] = a8;
    v18[5] = SUB168(v23,8);
    v22 = a5[1];
    *(&mut v18[6] as *mut [u8; 16]) = *a5;
    *(&mut v18[8] as *mut [u8; 16]) = v22;
    *(&mut v18[0x1d] as *mut u8) = 0;
    v22 = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEE3newCse8sEpx4w0MC_14delta_settings(v18,0x109875ec8);
    v17 = a9;
    v21 = SUB168(v22,8);
    v19 = SUB168(v22,0);
    v11 = v19;
    v24 = v21;
    if (v19 != core::ptr::null_mut__ && (v16 = *v19, *v19 = v16 + 1, v16 < 0)) {
      (*(SoftwareBreakpoint(1,0x104a73e44) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v5,a9,0x109875ee8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb0,8) as *mut u64;
    if v18 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a73e1c */ panic!("kuna: unstructured goto to label_104a73e1c");
    }
    v18[8] = v49;
    v18[9] = v50;
    v18[10] = v51;
    v18[0xb] = v52;
    *v18 = v5;
    v18[1] = v45;
    *(&mut v18[2] as *mut [u8; 16]) = v46._0_16_;
    *(&mut v18[4] as *mut [u8; 16]) = v47._0_16_;
    *(&mut v18[6] as *mut [u8; 16]) = v48._0_16_;
    v18[0xc] = v53;
    v18[0xd] = v19 as u64;
    v18[0xe] = 0xffffffffffffffff;
    *(&mut v18[0x15] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v20 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a73e28 */ panic!("kuna: unstructured goto to label_104a73e28");
    }
    *v20 = v18 as i64;
    v20[1] = 0x109875860;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECse8sEpx4w0MC_14delta_settings(&mut v6,v17 + 0x298,v20,0x109875840,0x109875ee8);
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCse8sEpx4w0MC_14delta_settings(&mut v6);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut i64;
    if v20 != core::ptr::null_mut__ {
      *v20 = SUB168(v23,0);
      v44 = &mut a6[9];
      v43 = 0x109875f00 as *mut u64;
      v30 = *(a6[2] as *mut u64);
      v31 = *(&mut a6[2][8] as *mut u64);
      v32 = *(a6[3] as *mut u64);
      v33 = *(&mut a6[3][8] as *mut u64);
      v34 = *(a6[4] as *mut u64);
      v12._0_16_ = *a6;
      v29._0_16_ = a6[1];
      v35 = *(&mut a6[5][8] as *mut u64);
      v36 = *(a6[6] as *mut u64);
      v37 = *(&mut a6[6][8] as *mut u64);
      v38 = *(a6[7] as *mut u64);
      v39 = *(&mut a6[7][8] as *mut u64);
      v40 = *(a6[8] as *mut u64);
      v41 = *(&mut a6[8][8] as *mut u64);
      v42 = v20;
      v14._0_16_ = *(&mut a6[4][8] as *mut [u8; 16]);
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v6,a1);
      if v6 as i32 == 0 {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v6);
        v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v6);
        v28 = ((v21 as u64) >> 8) as [u8; 7];
        v15 = v21 as u8;
        v25 = 2;
        v17 = *v20;
        if v17 != 0 {
          LOAcquire();
          v16 = *((v17 + 0x28) as *mut i64);
          *((v17 + 0x28) as *mut i64) = v16 + -1;
          LORelease();
          if v16 == 1 {
            v1 = (v17 + 0x20) as *mut u64;
            if (*v1 as i64) <= -1 {
              LOAcquire();
              *v1 = *v1 & 0x7fffffffffffffff;
              LORelease();
            }
            __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v17 + 0x30);
          }
          v17 = *(*v20 as *mut i64);
          *(*v20 as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCse8sEpx4w0MC_14delta_settings17settings_document16SettingsDocumentEE9drop_slowB1F_(v20);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,8,8);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v12);
        if v14._0_8_ != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v14);
        }
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v15);
// label_104a73d54:
        *a0 = 0;
        __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEENtNtNtB1g_3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v11);
        if v11 == core::ptr::null_mut__ {
          return;
        }
// label_104a73d6c:
        v17 = *v11;
        *v11 = v17 + -1;
        LORelease();
        if v17 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtB7_5boxed3BoxDNtNtNtB1N_6future6future6Futurep6OutputuEL_EEEE9drop_slowCse8sEpx4w0MC_14delta_settings(&mut v11);
        return;
      }
      v7 = v6;
      v13 = v55;
      v64 = v40;
      v65 = v41;
      v66 = v42;
      v67 = v43;
      v68 = v44;
      v57 = v34;
      v10 = v14._0_8_;
      v58 = v14._8_8_;
      v59 = v35;
      v60 = v36;
      v61 = v37;
      v62 = v38;
      v63 = v39;
      v54._0_16_ = v56._0_16_;
      v6 = v12._0_8_ as *mut *mut *mut *mut u64;
      v55 = v12._8_8_ as *mut i64;
      v2._8_8_ = v31;
      v2._0_8_ = v30;
      v3._8_8_ = v33;
      v3._0_8_ = v32;
      v56._0_16_ = v29._0_16_;
      v8 = 2;
      v72 = ((&mut v6 as u64) >> 0x38) as u8;
      v9 = SUB87(&mut v6,0);
      v74 = ((&mut v7 as u64) >> 0x38) as u8;
      v73 = SUB87(&mut v7,0);
      v75 = &mut v8;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v17,&mut v7,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v9,0x1098758e0);
      v4 = v8;
      if v8 != 2 {
        v18 = v67;
        v20 = v66;
        v9 = v69;
        v73 = v71;
        v72 = v70;
        if v6 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
          if *v67 as *mut *const () != core::ptr::null_mut__ {
            (*(*v67 as *mut *const ()))(v66);
          }
          if v18[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v18[1],v18[2]);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v6);
          if v10 != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v10);
          }
        }
        v25 = v4;
        v27 = ((v9 as [u8; 7]) >> 8) as [u8; 6];
        v26 = v9 as u8;
        v28 = v73;
        v15 = v72;
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
        if v13 != 0xffffffffffffffff as *mut i64 {
          v16 = v13[1];
          v13[1] = v16 + -1;
          LORelease();
          if v16 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
          }
        }
        if v4 & 1 != 0 {
          *(&mut a0[4] as *mut u64) = CONCAT71(v28,v15);
          *(a0 as *mut u8) = 1;
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEENtNtNtB1g_3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v11);
          if v11 == core::ptr::null_mut__ {
            return;
          }
          /* kuna: unstructured goto to label_104a73d6c */ panic!("kuna: unstructured goto to label_104a73d6c");
        }
        if v26 & 1 == 0 {
          /* kuna: unstructured goto to label_104a73d54 */ panic!("kuna: unstructured goto to label_104a73d54");
        }
        v72 = SUB161(v22,7);
        v9 = SUB167(v22,0);
        v74 = SUB161(v22,0xf);
        v73 = SUB167(v22,8);
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v6,a1);
        if v6 as i32 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v6);
          v21 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v6);
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEENtNtNtB1g_3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v9);
          if v19 != core::ptr::null_mut__ {
            v17 = *v19;
            *v19 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtB7_5boxed3BoxDNtNtNtB1N_6future6future6Futurep6OutputuEL_EEEE9drop_slowCse8sEpx4w0MC_14delta_settings(&mut v9);
            }
          }
          *(&mut a0[4] as *mut u64) = v21;
          *(a0 as *mut u8) = 1;
          return;
        }
        v29._0_16_ = v56._0_16_;
        v12._8_8_ = v55 as u64;
        v12._0_8_ = v6 as u64;
        v6 = &mut v7 as *mut *mut *mut *mut u64;
        v54._0_8_ = v21;
        v7 = 0x1 as *mut *mut *mut *mut u64;
        v8 = 0;
        v55 = v12 as *mut i64;
        v56._0_8_ = &mut v8 as u64;
        v13 = v19;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v17,v12,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v6,0x109875b88);
        if v8 & 1 != 0 {
          if (v7 != core::ptr::null_mut__ && (__RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuEL_EEENtNtNtB1g_3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v13), v13 != core::ptr::null_mut__)) {
            v17 = *v13;
            *v13 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtB7_5boxed3BoxDNtNtNtB1N_6future6future6Futurep6OutputuEL_EEEE9drop_slowCse8sEpx4w0MC_14delta_settings(&mut v13);
            }
          }
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v12);
          if v12._8_8_ != -1 {
            v17 = *((v12._8_8_ + 8) as *mut i64);
            *((v12._8_8_ + 8) as *mut i64) = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,0x50,8);
            }
          }
          *a0 = 0x100;
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8);
      /* kuna: unstructured goto to label_104a73e10 */ panic!("kuna: unstructured goto to label_104a73e10");
    }
  }
  else {
// label_104a73e10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x608);
// label_104a73e1c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xb0);
// label_104a73e28:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
  (*(SoftwareBreakpoint(1,0x104a73e44) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a73e44; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22connect_cloud_settings
// Demangled: delta_settings::settings_document::connect_cloud_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22connect_cloud_settings(mut a0: u64, mut a1: u64, mut a2: u64)
{
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document20start_cloud_settings(a0,a1,1,a2); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a73e50; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22merge_pending_settings
// Demangled: delta_settings::settings_document::merge_pending_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22merge_pending_settings(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut u64, mut a3: *mut u64) // return-dupe
{
  let mut v1: u64; // stack - 0x2a8 | x8 | x9
  let mut v2: u64; // x26
  let mut v3: [u8; 16]; // d0 | q0 | stack - 0x118 | stack - 0x120 | stack - 0xb0 | stack - 0xb8 | stack - 0xd8 | x10 | x8 | x9
  let mut v4: i64; // d0 | d1 | stack - 0x120 | stack - 0xc0 | x8
  let mut v5: i64; // stack - 0x260 | x0 | x8
  let mut v6: i64; // stack - 0x298
  let mut v7: u64; // stack - 0x1e0 | stack - 0x200 | x11
  let mut v8: [i64; 2]; // stack - 0x1b8 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0xd8
  let mut v10: [u8; 16]; // q0 | q1 | stack - 0x218 | x8
  let mut v11: i64; // d0 | d1 | stack - 0x120 | stack - 0x250 | stack - 0xc0
  let mut v12: [u8; 16]; // stack - 0x170
  let mut v13: *mut i64; // x0 | x23
  let mut v14: *mut (); // x0
  let mut v15: u64; // x0
  let mut v16: *mut (); // x1
  let mut v17: u64; // x1
  let mut v18: u64; // x1
  let mut v19: u64; // x1
  let mut v20: i64; // x3
  let mut v21: u8; // stack - 0xb8 | w8
  let mut v22: u64; // x2 | x25 | x8
  let mut v23: u64; // stack - 0x2a0 | stack - 0xb0 | x1 | x11 | x23 | x8 | x9
  let mut v24: u64; // x1 | x2 | x23
  let mut v25: i64; // x23 | x28 | x8
  let mut v26: i64; // x23
  let mut v27: i64; // x27
  let mut v28: [u8; 16]; // x1:x0
  let mut v29: *mut i64; // stack - 0x2b0 | x8
  let mut v30: u64; // stack - 0x290
  let mut v31: u64; // stack - 0x288
  let mut v32: u64; // d0 | ram 0x109875880 | stack - 0x280
  let mut v33: u64; // q0 | ram 0x109875888 | stack - 0x278
  let mut v34: u64; // d1 | ram 0x109875890 | stack - 0x270
  let mut v35: u64; // q1 | ram 0x109875898 | stack - 0x268
  let mut v36: i64; // stack - 0x258 | x1
  let mut v37: u64; // d0 | q0 | q1 | stack - 0x118 | stack - 0x248 | stack - 0xb8
  let mut v38: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x240 | stack - 0xa8 | stack - 0xb0
  let mut v39: i64; // d0 | stack - 0x230 | stack - 0xa0
  let mut v40: i64; // q0 | stack - 0x228 | stack - 0x98
  let mut v41: i64; // d1 | stack - 0x220 | stack - 0x90 | x8
  let mut v42: u64; // stack - 0x1f8
  let mut v43: i64; // stack - 0x120 | stack - 0x1f0 | x9
  let mut v44: u64; // stack - 0x118 | stack - 0x1e8 | x10
  let mut v45: u64; // stack - 0x1e0 | stack - 0x200 | x11
  let mut v46: u64; // stack - 0x1d8
  let mut v47: i64; // stack - 0x120 | stack - 0x1d0 | x9
  let mut v48: u64; // stack - 0x118 | stack - 0x1c8 | x10
  let mut v49: i64; // stack - 0x110 | stack - 0x1c0 | x8
  let mut v50: [u8; 16]; // q0 | stack - 0x1a8
  let mut v51: u64; // d0 | stack - 0x198
  let mut v52: u64; // q0 | stack - 0x190
  let mut v53: u64; // d1 | stack - 0x188
  let mut v54: u64; // q1 | stack - 0x180
  let mut v55: u64; // stack - 0x178 | x8
  let mut v56: [u8; 16]; // q0 | stack - 0x160 | stack - 0x1a8
  let mut v57: u64; // d0 | stack - 0x150 | stack - 0x198
  let mut v58: u64; // q0 | stack - 0x148 | stack - 0x190
  let mut v59: u64; // d1 | stack - 0x140 | stack - 0x188
  let mut v60: u64; // q1 | stack - 0x138 | stack - 0x180
  let mut v61: u64; // stack - 0x130 | stack - 0x178 | x8
  let mut v62: u64; // d1 | stack - 0x110 | stack - 0xa8 | stack - 0xc8 | x8
  let mut v63: i64; // q1 | stack - 0x108 | stack - 0xa0
  let mut v64: i64; // d0 | stack - 0x100
  let mut v65: u64; // q0 | stack - 0x98 | stack - 0xf8
  let mut v66: u64; // stack - 0x90 | stack - 0xf0 | x8
  let mut v67: u64; // stack - 0xc8 | x8
  let mut v68: u64; // d0 | q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0xb8 | x8 | x9
  let mut v69: u64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x118 | stack - 0x2a0 | stack - 0xb0 | x11 | x8 | x9
  let mut v70: i64; // q0 | q1 | stack - 0x108 | stack - 0xa8 | x10
  let mut v71: i64; // d0 | stack - 0x100 | stack - 0xa0
  let mut v72: [u8; 16]; // d1 | q0 | q1 | ram 0x109879d20 | stack - 0x100 | stack - 0x90 | stack - 0x98 | stack - 0xf0 | stack - 0xf8 | x8
  let mut v73: u64; // d0 | q1 | stack - 0x88
  let mut v74: u64; // q0 | stack - 0x80 | x8
  
  if a1 != core::ptr::null_mut__ { // branch-flip
    if a2 != core::ptr::null_mut__ { // branch-flip
      if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,a2) & 1 != 0 {
        /* kuna: unstructured goto to label_104a73ee4 */ panic!("kuna: unstructured goto to label_104a73ee4");
      }
      if a3 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104a73f00 */ panic!("kuna: unstructured goto to label_104a73f00");
      }
// label_104a73eac:
      if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a3,a2) & 1 == 0 {
        v23 = *a2;
        if (0 <= (v23 as i64) && (0 <= (*a3 as i64))) {
          if a1 != core::ptr::null_mut__ { // branch-flip
            if *a1 < 0 {
              /* kuna: unstructured goto to label_104a73f18 */ panic!("kuna: unstructured goto to label_104a73f18");
            }
            v29 = &mut a1[7];
          }
          else {
            v29 = &mut v5;
            a1 = &mut v6;
          }
          v13 = (*dat_1099fcff8)() as *mut i64;
          if *(&mut v13[2] as *mut u8) != 0x1 { // branch-flip
            v28 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v36 = SUB168(v28,8);
            v5 = SUB168(v28,0);
            v13[1] = v36;
            *(&mut v13[2] as *mut u8) = 1;
          }
          else {
            v5 = *v13;
            v36 = v13[1];
          }
          v72._0_16_ = dat_109879d20;
          v32 = dat_109875880;
          v33 = dat_109875888;
          v34 = dat_109875890;
          v35 = dat_109875898;
          v71 = SUB168(dat_109879d10,8);
          v70 = SUB168(dat_109879d10,0);
          *v13 = v5 + 1;
          v6 = 0;
          v30 = 8;
          v31 = 0;
          v4 = 0;
          v68 = 8;
          v69 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v4,a3);
          v38._8_8_ = v70;
          v38._0_8_ = v69;
          v11 = v4;
          v37 = v68;
          v39 = v71;
          v40 = v72._0_8_;
          v41 = v72._8_8_;
          v10._0_16_ = *(&mut a3[7] as *mut [u8; 16]);
          v4 = a1[1];
          v68 = v4 + a1[2] * 0x68;
          v23 = a2[1];
          v22 = a2[2];
          v70 = v23 + v22 * 0x68;
          v69 = v23;
          __RINvXsd_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3setINtB6_8BTreeSetRNtNtBc_6string6StringEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorB18_E9from_iterINtNtNtB1C_8adapters5chain5ChainNtNtCsiplOEWqr4uH_10serde_json3map4KeysB3g_EECse8sEpx4w0MC_14delta_settings(v3,&mut v4);
          v49 = v62;
          if v3._0_8_ == 0 {
            v49 = 0;
          }
          v7 = (v3._0_8_ != 0) as u64;
          v42 = 0;
          v43 = v3._0_8_;
          v44 = v3._8_8_;
          v46 = 0;
          v47 = v3._0_8_;
          v48 = v3._8_8_;
          v45 = v7;
          __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterRNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v4,&mut v7);
          if v4 != 0 {
            v1 = a3[1];
            v2 = a3[2];
            loop {
              v27 = *((v4 + v69 * 8 + 8) as *mut i64);
              v24 = a1[2];
              if v24 != 0 { // branch-flip
                if v24 != 1 {
                  v28 = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a1,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(v29,v27),v27);
                  v17 = SUB168(v28,8);
                  if SUB168(v28,0) & 1 == 0 {
                    /* kuna: unstructured goto to label_104a742dc */ panic!("kuna: unstructured goto to label_104a742dc");
                  }
                  if v17 < v24 {
                    v25 = a1[1] + v17 * 0x68;
                    /* kuna: unstructured goto to label_104a742d4 */ panic!("kuna: unstructured goto to label_104a742d4");
                  }
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v17,v24,0x109879708);
                  v24 = v18;
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v22,0x109879708); // return-dupe
                  v24 = v19;
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v2,0x109879708); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v25 = a1[1];
                v24 = *((v27 + 0x10) as *mut u64);
                if (v24 != *((v25 + 0x10) as *mut u64) || (v16 = *((v25 + 8) as *mut *mut ()), v14 = *((v27 + 8) as *mut *mut ()), memcmp(v14,v16,v24) != 0)) {
                  /* kuna: unstructured goto to label_104a742dc */ panic!("kuna: unstructured goto to label_104a742dc");
                }
// label_104a742d4:
                v25 += 0x18;
                if v22 != 0 {
                  /* kuna: unstructured goto to label_104a742e4 */ panic!("kuna: unstructured goto to label_104a742e4");
                }
// label_104a74360:
                v26 = 0;
                if v25 != 0 {
                  /* kuna: unstructured goto to label_104a74368 */ panic!("kuna: unstructured goto to label_104a74368");
                }
// label_104a74358:
                if v26 != 0 {
                  /* kuna: unstructured goto to label_104a7437c */ panic!("kuna: unstructured goto to label_104a7437c");
                }
              }
              else {
// label_104a742dc:
                v25 = 0;
                if v22 == 0 {
                  /* kuna: unstructured goto to label_104a74360 */ panic!("kuna: unstructured goto to label_104a74360");
                }
// label_104a742e4:
                if v22 != 1 {
                  v28 = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a2,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a2[7],v27),v27);
                  v24 = SUB168(v28,8);
                  if SUB168(v28,0) & 1 != 0 {
                    if v22 <= v24 {
                      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v22,0x109879708);
                      v24 = v19;
                      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v2,0x109879708);
                    }
                    /* kuna: unstructured goto to label_104a74348 */ panic!("kuna: unstructured goto to label_104a74348");
                  }
                  /* kuna: unstructured goto to label_104a74360 */ panic!("kuna: unstructured goto to label_104a74360");
                }
                v24 = *((v27 + 0x10) as *mut u64);
                if (v24 != *((v23 + 0x10) as *mut u64) || (v16 = *((v23 + 8) as *mut *mut ()), v14 = *((v27 + 8) as *mut *mut ()), memcmp(v14,v16,v24) != 0)) {
                  /* kuna: unstructured goto to label_104a74360 */ panic!("kuna: unstructured goto to label_104a74360");
                }
                v24 = 0;
// label_104a74348:
                v26 = v23 + v24 * 0x68 + 0x18;
                if v25 == 0 {
                  /* kuna: unstructured goto to label_104a74358 */ panic!("kuna: unstructured goto to label_104a74358");
                }
// label_104a74368:
                if (v26 == 0 || (__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v25,v26) & 1 == 0)) {
// label_104a7437c:
                  if v2 != 0 { // branch-flip
                    if v2 != 1 { // branch-flip
                      v28 = __RINvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB5_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE12get_index_ofBL_ECse8sEpx4w0MC_14delta_settings(a3,__RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(&mut a3[7] as *mut [u8; 16],v27),v27);
                      v24 = SUB168(v28,8);
                      if SUB168(v28,0) & 1 == 0 {
                        /* kuna: unstructured goto to label_104a743f0 */ panic!("kuna: unstructured goto to label_104a743f0");
                      }
                      if v2 <= v24 {
                        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v24,v2,0x109879708);
                      }
                    }
                    else {
                      v24 = *((v27 + 0x10) as *mut u64);
                      if (v24 != *((v1 + 0x10) as *mut u64) || (v16 = *((v1 + 8) as *mut *mut ()), v14 = *((v27 + 8) as *mut *mut ()), memcmp(v14,v16,v24) != 0)) {
                        /* kuna: unstructured goto to label_104a743f0 */ panic!("kuna: unstructured goto to label_104a743f0");
                      }
                      v24 = 0;
                    }
                    v20 = v1 + v24 * 0x68 + 0x18;
                  }
                  else {
// label_104a743f0:
                    v20 = 0;
                  }
                  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document22merge_pending_settings(v8,v25,v26,v20);
                  if v8[0] != -1 { // branch-flip
                    v57 = v51;
                    v58 = v52;
                    v59 = v53;
                    v60 = v54;
                    v61 = v55;
                    v56._0_16_ = v50._0_16_;
                    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,v27);
                    v15 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECse8sEpx4w0MC_14delta_settings(v10,v9);
                    v3._0_16_ = v9._0_16_;
                    v62 = v67;
                    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCse8sEpx4w0MC_14delta_settings(&mut v4,&mut v11,v15,v3,v12);
                    v62 = v70;
                    v63 = v71;
                    v3._8_8_ = v69;
                    v3._0_8_ = v68;
                    v65 = SUB168(v72._0_16_,8);
                    v64 = SUB168(v72._0_16_,0);
                    if v68 != -1 {
                      v13 = v3 as *mut i64;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v13); // crossjump-dupe
                    }
                  }
                  else {
                    __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11swap_removeBO_ECse8sEpx4w0MC_14delta_settings(&mut v4,&mut v11,v27);
                    if v4 != -1 {
                      v13 = &mut v4;
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v13);
                    }
                  }
                }
              }
              __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterRNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v4,&mut v7);
              if !(v4 != 0) {
                break;
              }
            }
          }
          loop {
            __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterRNtNtBb_6string6StringNtNtB7_7set_val9SetValZSTE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v4,&mut v7);
            if !(v4 != 0) {
              break;
            }
          }
          a0[4] = v39;
          a0[5] = v40;
          a0[6] = v41;
          a0[7] = v10._0_8_;
          a0[8] = v10._8_8_;
          /* kuna: unstructured goto to label_104a74064 */ panic!("kuna: unstructured goto to label_104a74064");
        }
        if a1 != core::ptr::null_mut__ {
// label_104a73f18:
          if __RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a3,a1) & 1 != 0 {
            /* kuna: unstructured goto to label_104a73f28 */ panic!("kuna: unstructured goto to label_104a73f28");
          }
        }
      }
    }
    else if (a3 == core::ptr::null_mut__ || (__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a3,a1) & 1 != 0)) {
      /* kuna: unstructured goto to label_104a73f00 */ panic!("kuna: unstructured goto to label_104a73f00");
    }
// label_104a73f54:
    v23 = *a3 ^ 0x8000000000000000;
    if 0 <= (*a3 as i64) {
      v23 = 5;
    }
    if 3 <= (v23 as i64) { // branch-flip
      if v23 != 3 { // branch-flip
        if v23 != 4 { // branch-flip
          v64 = SUB168(dat_109879d10,8);
          v63 = SUB168(dat_109879d10,0);
          v66 = SUB168(dat_109879d20,8);
          v65 = SUB168(dat_109879d20,0);
          v3._0_8_ = 0;
          v3._8_8_ = 8;
          v62 = 0;
          __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(v3,a3);
          v4 = v3._0_8_;
          v68 = v3._8_8_;
          v69 = v62;
          v70 = v63;
          v71 = v64;
          v72._8_8_ = v66;
          v72._0_8_ = v65;
          v73 = a3[7];
          v74 = a3[8];
        }
        else {
          v23 = a3[2];
          v22 = a3[3];
// label_104a73fa8:
          __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v4 as u64 | 8,v23,v22);
          v4 = -0x7ffffffffffffffc;
        }
      }
      else {
// label_104a73fdc:
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4 as u64 | 8,&mut a3[1]);
        v4 = -0x7ffffffffffffffd;
      }
    }
    else if v23 != 0 { // branch-flip
      if v23 != 1 { // branch-flip
        v68 = a3[1];
        v69 = a3[2];
// label_104a73ff0:
        v4 = -0x7ffffffffffffffe;
      }
      else {
        v21 = *(&mut a3[1] as *mut u8);
// label_104a73f80:
        v68 = CONCAT71(v68._1_7_,v21);
        v4 = -0x7fffffffffffffff;
      }
    }
    else {
// label_104a73fc4:
      v4 = -0x8000000000000000;
    }
  }
  else {
    if a2 == core::ptr::null_mut__ {
// label_104a73ee4:
      if a3 == core::ptr::null_mut__ {
// label_104a73f00:
        *a0 = -1;
        return;
      }
      /* kuna: unstructured goto to label_104a73f54 */ panic!("kuna: unstructured goto to label_104a73f54");
    }
    if a3 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_104a73eac */ panic!("kuna: unstructured goto to label_104a73eac");
    }
    v23 = *a2;
// label_104a73f28:
    v22 = v23 ^ 0x8000000000000000;
    if 0 <= (v23 as i64) {
      v22 = 5;
    }
    if 2 >= (v22 as i64) {
      if v22 != 0 {
        if v22 == 1 {
          v21 = *(&mut a2[1] as *mut u8);
          /* kuna: unstructured goto to label_104a73f80 */ panic!("kuna: unstructured goto to label_104a73f80");
        }
        v68 = a2[1];
        v69 = a2[2];
        /* kuna: unstructured goto to label_104a73ff0 */ panic!("kuna: unstructured goto to label_104a73ff0");
      }
      /* kuna: unstructured goto to label_104a73fc4 */ panic!("kuna: unstructured goto to label_104a73fc4");
    }
    a3 = a2;
    if v22 == 3 {
      /* kuna: unstructured goto to label_104a73fdc */ panic!("kuna: unstructured goto to label_104a73fdc");
    }
    if v22 == 4 {
      v23 = a2[2];
      v22 = a2[3];
      /* kuna: unstructured goto to label_104a73fa8 */ panic!("kuna: unstructured goto to label_104a73fa8");
    }
    v64 = SUB168(dat_109879d10,8);
    v63 = SUB168(dat_109879d10,0);
    v66 = SUB168(dat_109879d20,8);
    v65 = SUB168(dat_109879d20,0);
    v3._0_8_ = 0;
    v3._8_8_ = 8;
    v62 = 0;
    __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(v3,a2);
    v4 = v3._0_8_;
    v68 = v3._8_8_;
    v69 = v62;
    v70 = v63;
    v71 = v64;
    v72._8_8_ = v66;
    v72._0_8_ = v65;
    v73 = a2[7];
    v74 = a2[8];
  }
  a0[4] = v71;
  a0[5] = v72._0_8_;
  a0[6] = v72._8_8_;
  a0[7] = v73;
  a0[8] = v74;
  v38._0_8_ = v69;
  v38._8_8_ = v70;
  v11 = v4;
  v37 = v68;
// label_104a74064:
  *a0 = v11;
  a0[1] = v37;
  a0[2] = v38._0_8_;
  a0[3] = v38._8_8_;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a74568; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document25current_settings_document
// Demangled: delta_settings::settings_document::current_settings_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document25current_settings_document(mut a0: *mut i64, mut a1: *mut ()) // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: i64; // d0 | d1 | stack - 0x160 | stack - 0xd0
  let mut v3: i64; // d0 | stack - 0xd0 | x8
  let mut v4: u64; // d0 | stack - 0x88 | stack - 0xd0 | x8
  let mut v5: i64; // x0 | x1 | x20 | x21 | x8
  let mut v6: u64; // x9
  let mut v7: u64; // x12 | x8 | x9
  let mut v8: i64; // x10 | x21
  let mut v9: u64; // x11 | x8
  let mut v10: i64; // x13
  let mut v11: u64; // d2
  let mut v12: [u8; 16]; // q0 | x1:x0
  let mut v13: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x150 | stack - 0x158 | stack - 0xc0 | stack - 0xc8 | w8
  let mut v14: i64; // q0 | q1 | stack - 0x148 | stack - 0xb8
  let mut v15: i64; // d0 | stack - 0x140 | stack - 0xb0
  let mut v16: i64; // q0 | stack - 0x138 | stack - 0xa8
  let mut v17: i64; // d1 | stack - 0x130 | stack - 0xa0 | x8
  let mut v18: [u8; 16]; // q0 | q1 | stack - 0x128 | x9
  let mut v19: i64; // d0 | q0 | stack - 0x110 | stack - 0x158 | stack - 0x80 | stack - 0xc8 | x9
  let mut v20: i64; // d1 | q0 | stack - 0x108 | stack - 0x150 | stack - 0x78 | stack - 0xc0
  let mut v21: i64; // d1 | stack - 0x100 | stack - 0xb8
  let mut v22: i64; // q1 | stack - 0xb0 | stack - 0xf8
  let mut v23: i64; // d0 | stack - 0xa8 | stack - 0xf0
  let mut v24: i64; // q0 | stack - 0xa0 | stack - 0xe8
  let mut v25: i64; // d0 | d1 | stack - 0x98 | stack - 0xe0
  let mut v26: i64; // q0 | q1 | stack - 0x90 | stack - 0xd8
  let mut v27: i64; // d0 | q0 | stack - 0x158 | stack - 0x80 | stack - 0xc8 | x9
  let mut v28: i64; // d1 | q0 | stack - 0x150 | stack - 0x78 | stack - 0xc0
  let mut v29: [u8; 16]; // d0 | d1 | q0 | q1 | ram 0x109879d10 | stack - 0x70 | stack - 0xb8
  let mut v30: [u8; 16]; // d0 | q0 | q1 | ram 0x109879d20 | stack - 0x60 | stack - 0xa8 | x8
  let mut v31: i64; // d0 | d1 | stack - 0x98
  let mut v32: i64; // q0 | q1 | stack - 0x90
  let mut v33: i64; // q0 | stack - 0x80
  let mut v34: i64; // d1 | stack - 0x78
  let mut v35: [u8; 16]; // q0 | ram 0x109879d10 | stack - 0x70
  let mut v36: [u8; 16]; // q1 | ram 0x109879d20 | stack - 0x60
  
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
// label_104a74708:
    *a0 = -1;
    return;
  }
  v5 = 0;
  v6 = *((a1 as i64 + 0x3f8) as *mut u64);
  v8 = *((a1 as i64 + 0x3f0) as *mut i64);
  v12 = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v9 = v6 & 0xdc302396a8f106eb;
  v11 = *((v8 + v9) as *mut u64);
  v7 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v12,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v12,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v12,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v12,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v12,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v12,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v12,1)),-(v11 as u8 == SUB161(v12,0))))))))) & 0x8080808080808080;
// label_104a745e0:
  if v7 == 0 {
    if NEON_umaxv(CONCAT17(-(((v11 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v11 as u64) >> 8) as u8 == 0xff),-(v11 as u8 == 0xff)))))))),1) & 1 == 0 {
      v5 += 8;
      v9 = v9 + v5 & v6;
      v11 = *((v8 + v9) as *mut u64);
      v7 = CONCAT17(-(((v11 as u64) >> 0x38) as u8 == SUB161(v12,7)),CONCAT16(-(((v11 as u64) >> 0x30) as u8 == SUB161(v12,6)),CONCAT15(-(((v11 as u64) >> 0x28) as u8 == SUB161(v12,5)),CONCAT14(-(((v11 as u64) >> 0x20) as u8 == SUB161(v12,4)),CONCAT13(-(((v11 as u64) >> 0x18) as u8 == SUB161(v12,3)),CONCAT12(-(((v11 as u64) >> 0x10) as u8 == SUB161(v12,2)),CONCAT11(-(((v11 as u64) >> 8) as u8 == SUB161(v12,1)),-(v11 as u8 == SUB161(v12,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a745e0 */ panic!("kuna: unstructured goto to label_104a745e0");
    }
    /* kuna: unstructured goto to label_104a74708 */ panic!("kuna: unstructured goto to label_104a74708");
  }
  v1 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
  v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
  v10 = v8 + (v9 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v6) * -0x20;
  if *((v10 + -0x18) as *mut i64) != -0x23cfdc69570ef915 || *((v10 + -0x20) as *mut i64) != 0xf31ebd8273f576b {
    v7 = v7 - 1 & v7;
    /* kuna: unstructured goto to label_104a745e0 */ panic!("kuna: unstructured goto to label_104a745e0");
  }
  v5 = *((v10 + -0x10) as *mut i64);
  (**((*((v10 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v5);
  if v27 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  }
  else {
    v12 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,*((v5 + 0x18) as *mut u32),*((v5 + 0x1c) as *mut u32));
    v5 = SUB168(v12,0);
    if (v5 != 0 && ((**((SUB168(v12,8) + 0x18) as *mut *mut *const ()))(&mut v3), v27 == 0x58b2fc950ab133fc && v3 == 0x284f92bea5815cbe)) {
      if *((v5 + 0x180) as *mut u8) & 1 != 0 {
        v9 = *((v5 + 0x70) as *mut u64);
        v8 = *((v5 + 0x100) as *mut i64);
        v7 = v9 ^ 0x8000000000000000;
        if 0 <= (v9 as i64) {
          v7 = 5;
        }
        if 3 <= (v7 as i64) { // branch-flip
          if v7 != 3 { // branch-flip
            if v7 != 4 { // branch-flip
              v29._0_16_ = dat_109879d10;
              v30._0_16_ = dat_109879d20;
              v3 = 0;
              v27 = 8;
              v28 = 0;
              __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v3,(v5 + 0x70) as *mut u64);
              v2 = v3;
              v13._8_8_ = v28;
              v13._0_8_ = v27;
              v14 = v29._0_8_;
              v15 = v29._8_8_;
              v16 = v30._0_8_;
              v17 = v30._8_8_;
              v18._0_16_ = *((v5 + 0xa8) as *mut [u8; 16]);
            }
            else {
              __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v2 as u64 | 8,*((v5 + 0x80) as *mut u64),*((v5 + 0x88) as *mut u64));
              v2 = -0x7ffffffffffffffc;
            }
          }
          else {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2 as u64 | 8,v5 + 0x78);
            v2 = -0x7ffffffffffffffd;
          }
        }
        else if v7 != 0 { // branch-flip
          if v7 != 1 { // branch-flip
            v13._0_16_ = *((v5 + 0x78) as *mut [u8; 16]);
            v2 = -0x7ffffffffffffffe;
          }
          else {
            v13[0] = *((v5 + 0x78) as *mut u8);
            v2 = -0x7fffffffffffffff;
          }
        }
        else {
          v2 = -0x8000000000000000;
        }
        v4 = *((v5 + 0xb8) as *mut u64);
        if v4 != 0xffffffffffffffff {
          v7 = v4 ^ 0x8000000000000000;
          if 0 <= (v4 as i64) {
            v7 = 5;
          }
          if 3 <= (v7 as i64) { // branch-flip
            if v7 != 3 { // branch-flip
              if v7 != 4 { // branch-flip
                v35._0_16_ = dat_109879d10;
                v36._0_16_ = dat_109879d20;
                v4 = 0;
                v33 = 8;
                v34 = 0;
                __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCse8sEpx4w0MC_14delta_settings(&mut v4,(v5 + 0xb8) as *mut u64);
                v27 = v33;
                v28 = v34;
                v29._0_16_ = v35._0_16_;
                v30._0_16_ = v36._0_16_;
                v31 = *((v5 + 0xf0) as *mut i64);
                v32 = *((v5 + 0xf8) as *mut i64);
              }
              else {
                __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECse8sEpx4w0MC_14delta_settings(&mut v3 as u64 | 8,*((v5 + 200) as *mut u64),*((v5 + 0xd0) as *mut u64));
                v4 = 0x8000000000000004;
              }
            }
            else {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3 as u64 | 8,v5 + 0xc0);
              v4 = 0x8000000000000003;
            }
          }
          else if v7 != 0 { // branch-flip
            if v7 != 1 { // branch-flip
              v4 = 0x8000000000000002;
              v27 = *((v5 + 0xc0) as *mut i64);
              v28 = *((v5 + 200) as *mut i64);
            }
            else {
              v27 = CONCAT71(v27._1_7_,*((v5 + 0xc0) as *mut u8));
              v4 = 0x8000000000000001;
            }
          }
          else {
            v4 = 0x8000000000000000;
          }
          v19 = v27;
          v20 = v28;
          v21 = v29._0_8_;
          v22 = v29._8_8_;
          v23 = v30._0_8_;
          v24 = v30._8_8_;
          v25 = v31;
          v26 = v32;
        }
        a0[4] = v15;
        a0[5] = v16;
        a0[6] = v17;
        a0[7] = v18._0_8_;
        *a0 = v2;
        a0[1] = v13._0_8_;
        a0[2] = v13._8_8_;
        a0[3] = v14;
        a0[8] = v18._8_8_;
        a0[9] = v4;
        a0[10] = v19;
        a0[0xb] = v20;
        a0[0xc] = v21;
        a0[0xd] = v22;
        a0[0xe] = v23;
        a0[0xf] = v24;
        a0[0x10] = v25;
        a0[0x11] = v26;
        a0[0x12] = v8;
        return;
      }
      /* kuna: unstructured goto to label_104a74708 */ panic!("kuna: unstructured goto to label_104a74708");
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,s_109875808); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a74954; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document25install_settings_document
// Demangled: delta_settings::settings_document::install_settings_document
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document25install_settings_document(mut a0: *mut u64, mut a1: u64, mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x100 | stack - 0x90 | stack - 0xf8
  let mut v2: [u8; 16]; // q0 | stack - 0x80 | stack - 0xf0
  let mut v3: u8; // stack - 0x68 | stack - 0xc0 | w20
  let mut v4: u64; // stack - 0x138 | x2
  let mut v5: [u8; 16]; // d0 | q0 | q3 | stack - 0x130 | stack - 0x50 | stack - 0x51 | stack - 0x58 | stack - 0x5f | stack - 0x60 | stack - 0x67 | stack - 0x68 | stack - 0xb8 | stack - 0xc0 | w20 | w8 | w9 | x0 | x10 | x8
  let mut v6: i32; // stack - 0xc0 | stack - 0xe0 | w8
  let mut v7: u8; // stack - 0x68 | stack - 0xc0 | w20
  let mut v8: [u8; 7]; // stack - 0x58 | stack - 0x67
  let mut v9: [u8; 16]; // q1 | q3 | stack - 0x130
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: u64; // stack - 0xb8 | x0
  let mut v12: [u8; 16]; // q0 | q2 | stack - 0x120
  let mut v13: u64; // d0 | stack - 0x110
  let mut v14: u64; // q0 | stack - 0x108
  let mut v15: u64; // d1 | stack - 0x100
  let mut v16: u64; // q1 | stack - 0xf8
  let mut v17: u64; // stack - 0xf0 | x9
  let mut v18: *mut u64; // stack - 0xe8 | x8
  let mut v19: u32; // stack - 0xbc | stack - 0xdc | w9
  let mut v20: i64; // stack - 0xb8 | stack - 0xd8 | x0 | x10
  let mut v21: [u8; 16]; // q4 | stack - 0xb0 | stack - 0xd0
  let mut v22: [u8; 16]; // q2 | q4 | stack - 0x120 | stack - 0xb0
  let mut v23: u64; // d0 | stack - 0x110 | stack - 0xa0
  let mut v24: u64; // q0 | stack - 0x108 | stack - 0x98
  let mut v25: [u8; 7]; // stack - 0x67
  let mut v26: u8; // stack - 0x60
  let mut v27: [u8; 7]; // stack - 0x5f
  let mut v28: u8; // stack - 0x51 | stack - 0x60
  let mut v29: [u8; 7]; // stack - 0x50 | stack - 0x5f
  let mut v30: u8; // stack - 0x49
  let mut v31: *mut u8; // stack - 0x48 | x8
  
  v18 = &mut v4;
  v13 = *(a2[2] as *mut u64);
  v14 = *(&mut a2[2][8] as *mut u64);
  v15 = *(a2[3] as *mut u64);
  v16 = *(&mut a2[3][8] as *mut u64);
  v17 = *(a2[4] as *mut u64);
  v9._0_16_ = *a2;
  v12._0_16_ = a2[1];
  v4 = a3;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v5);
  if v5._0_4_ == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v5);
    v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,v5);
    v5._8_8_ = v11;
    v5[0] = 2;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v9);
    *(a0 as *mut u16) = 0;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5[8]);
    return;
  }
  v21._0_16_ = v22._0_16_;
  v1._8_8_ = v16;
  v1._0_8_ = v15;
  v22._0_16_ = v12._0_16_;
  v23 = v13;
  v24 = v14;
  v2._8_8_ = v18 as u64;
  v2._0_8_ = v17;
  v6 = v5._0_4_;
  v19 = v5._4_4_;
  v20 = v5._8_8_;
  v5._0_16_ = v9._0_16_;
  v7 = 0x2;
  v28 = ((v5 as u64) >> 0x38) as u8;
  v8 = SUB87(v5,0);
  v30 = ((&mut v6 as u64) >> 0x38) as u8;
  v29 = SUB87(&mut v6,0);
  v31 = &mut v7;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a4,&mut v6,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v8,0x109875908);
  v3 = v7;
  if v7 != 0x2 {
    v8 = v25;
    v29 = v27;
    v28 = v26;
    if v5._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(v5);
    }
    v5._9_7_ = v29;
    v5[8] = v28;
    v5._1_7_ = v8;
    v5[0] = v3;
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
    if v20 != -1 {
      v10 = *((v20 + 8) as *mut i64);
      *((v20 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,0x50,8);
      }
    }
    *a0 = v5._0_8_;
    a0[1] = v5._8_8_;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a74b14; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document26cloud_settings_unavailable
// Demangled: delta_settings::settings_document::cloud_settings_unavailable
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document26cloud_settings_unavailable(mut a0: *mut i32, mut a1: *mut ()) // return-dupe x6
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i32; // stack - 0x70 | stack - 0xa0 | w8
  let mut v4: *mut u8; // stack - 0x70 | w8 | w9 | x8
  let mut v5: u8; // stack - 0x72
  let mut v6: u8; // stack - 0x71 | w8
  let mut v7: bool; // tmpzr | zr
  let mut v8: bool; // tmpzr
  let mut v9: i64; // tmp_ldxn | x21 | x8
  let mut v10: u64; // x9
  let mut v11: i64; // x10
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: [u8; 16]; // q0
  let mut v15: u64; // d2
  let mut v16: u32; // stack - 0x6c | stack - 0x9c | w9
  let mut v17: *mut u8; // stack - 0x98 | x0 | x9
  let mut v18: *mut u8; // sp | stack - 0x68 | x0 | x10
  let mut v19: *mut u8; // stack - 0x60 | x8
  
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
    return;
  }
  v9 = 0;
  v10 = *((a1 as i64 + 0x3f8) as *mut u64);
  v11 = *((a1 as i64 + 0x3f0) as *mut i64);
  v14 = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v12 = v10 & 0xdc302396a8f106eb;
  v15 = *((v11 + v12) as *mut u64);
  v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 == 0 {
        v9 += 8;
        v12 = v12 + v9 & v10;
        v15 = *((v11 + v12) as *mut u64);
        v1 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v15 as u64) >> 8) as u8 == SUB161(v14,1)),-(v15 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
        continue;
      }
      return;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v13 = v11 + (v12 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v10) * -0x20;
    if *((v13 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v13 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
      v9 = *((v13 + -0x10) as *mut i64);
      (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v9);
      if v17 != 0xdc302396a8f106eb as *mut u8 || CONCAT44(v16,v3) != 0xf31ebd8273f576b { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
      }
      else {
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v4,v9 + 0x18);
        if v4 as i32 == 0 {
          return;
        }
        v7 = v4._4_4_ != a0[1];
        v8 = v4 as i32 != *a0;
        if v18 != 0xffffffffffffffff as *mut i32 {
          v9 = *((v18 as i64 + 8) as *mut i64);
          *((v18 as i64 + 8) as *mut i64) = v9 + -1;
          LORelease();
          if v9 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
          }
        }
        if v7 || v8 {
          return;
        }
        __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v4,a0);
        if v4 as i32 == 0 {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
          v4 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v4) as *mut u8;
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
          return;
        }
        v3 = v4 as i32;
        v16 = v4._4_4_;
        v17 = v18 as *mut u8;
        v5 = 1;
        v6 = 0;
        v4 = &mut v5;
        v19 = &mut v6;
        v18 = &mut v3;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v3,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v4,0x109875bb0);
        if v6 & 1 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
          if v17 == 0xffffffffffffffff as *mut u8 {
            return;
          }
          v9 = *(&mut v17[8] as *mut i64);
          *(&mut v17[8] as *mut i64) = v9 + -1;
          LORelease();
          if v9 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a74d8c; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document26recover_missing_native_key
// Demangled: delta_settings::settings_document::recover_missing_native_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document26recover_missing_native_key(mut a0: u64, mut a1: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x50 | w8 | w9 | x8
  let mut v2: u8; // stack - 0x52
  let mut v3: i32; // stack - 0x50 | stack - 0x78 | w8
  let mut v4: u8; // stack - 0x51 | w8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u32; // stack - 0x4c | stack - 0x74 | w9
  let mut v7: i64; // stack - 0x70 | x0
  let mut v8: *mut i32; // stack - 0x48 | x10 | x9
  let mut v9: *mut u8; // stack - 0x40 | x8
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v1);
  if v1 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v1);
    v1 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECse8sEpx4w0MC_14delta_settings(_entity_releasedinternal_error__entered_unreachable_code_,0xf,&mut v1) as *mut u8;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
    return;
  }
  v3 = v1 as i32;
  v6 = v1._4_4_;
  v7 = v8 as i64;
  v2 = 1;
  v4 = 0;
  v1 = &mut v2;
  v8 = &mut v3;
  v9 = &mut v4;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v3,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,&mut v1,0x109875bd8);
  if v4 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1098758c8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  if v7 == -1 {
    return;
  }
  v5 = *((v7 + 8) as *mut i64);
  *((v7 + 8) as *mut i64) = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104a74ea0; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document30finish_previous_settings_flush
// Demangled: delta_settings::settings_document::finish_previous_settings_flush
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document30finish_previous_settings_flush(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x50 | x8
  let mut v4: i64; // x0 | x20 | x21 | x8
  let mut v5: *mut i64; // x8
  let mut v6: u64; // x9
  let mut v7: i64; // tmp_ldxn | x10 | x8
  let mut v8: u64; // x11
  let mut v9: i64; // x13
  let mut v10: u64; // d2 | x8
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: i64; // stack - 0x48 | x9
  
  v10 = 0;
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
// label_104a75018:
    *a0 = v10;
    a0[1] = v6;
    a0[2] = 0xffffffffffffffff;
    *(&mut a0[5] as *mut u8) = 0;
    return;
  }
  v4 = 0;
  v6 = *((a1 as i64 + 0x3f8) as *mut u64);
  v7 = *((a1 as i64 + 0x3f0) as *mut i64);
  v8 = v6 & 0xdc302396a8f106eb;
  v10 = *((v7 + v8) as *mut u64);
  v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'n'),-(v10 as u8 == b'n')))))))) & 0x8080808080808080;
// label_104a74f10:
  if v1 == 0 {
    if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
      v4 += 8;
      v8 = v8 + v4 & v6;
      v10 = *((v7 + v8) as *mut u64);
      v1 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == b'n'),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == b'n'),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == b'n'),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == b'n'),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == b'n'),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == b'n'),CONCAT11(-(((v10 as u64) >> 8) as u8 == b'n'),-(v10 as u8 == b'n')))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_104a74f10 */ panic!("kuna: unstructured goto to label_104a74f10");
    }
    /* kuna: unstructured goto to label_104a75014 */ panic!("kuna: unstructured goto to label_104a75014");
  }
  v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
  v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
  v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
  if *((v9 + -0x18) as *mut i64) != -0x23cfdc69570ef915 || *((v9 + -0x20) as *mut i64) != 0xf31ebd8273f576b {
    v1 = v1 - 1 & v1;
    /* kuna: unstructured goto to label_104a74f10 */ panic!("kuna: unstructured goto to label_104a74f10");
  }
  v4 = *((v9 + -0x10) as *mut i64);
  (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v4);
  if v12 != -0x23cfdc69570ef915 || v3 != 0xf31ebd8273f576b { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
  }
  else {
    v11 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,*((v4 + 0x18) as *mut u32),*((v4 + 0x1c) as *mut u32));
    v4 = SUB168(v11,0);
    if v4 != 0 {
      (**((SUB168(v11,8) + 0x18) as *mut *mut *const ()))(&mut v3);
      v6 = 0x284f92bea5815cbe;
      if v12 == 0x58b2fc950ab133fc && v3 == 0x284f92bea5815cbe {
        if *((v4 + 0x10) as *mut i64) == 1 {
          v5 = *((v4 + 0x18) as *mut *mut i64);
          if v5 != core::ptr::null_mut__ { // branch-flip
            v7 = *v5;
            *v5 = v7 + 1;
            if v7 < 0 {
              (*(SoftwareBreakpoint(1,0x104a75080) as *mut *const ()))(); // jump-as-call, return-dupe
              return;
            }
            v6 = *((v4 + 0x18) as *mut u64);
          }
          else {
            v6 = 0;
          }
          v10 = 1;
          /* kuna: unstructured goto to label_104a75018 */ panic!("kuna: unstructured goto to label_104a75018");
        }
// label_104a75014:
        v10 = 0;
        /* kuna: unstructured goto to label_104a75018 */ panic!("kuna: unstructured goto to label_104a75018");
      }
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_settings::settings_document::SettingsStoreentity_releasedinternal_error__entered_unreachable_code_,0x30,s_109875808);
  (*(SoftwareBreakpoint(1,0x104a75080) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104ab8e88; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration12apply_import
// Demangled: delta_settings::agent_profile_migration::apply_import
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration12apply_import(mut a0: *mut (), mut a1: *mut i64) -> u64 // early-return
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut *mut u64; // x26 | x27 | x8
  let mut v3: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x360 | x21 | x26 | x8
  let mut v4: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x350 | x2 | x21 | x8
  let mut v5: i64; // x28 | x8
  let mut v6: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | x2 | x23 | x8
  let mut v7: i64; // stack - 0x340 | stack - 0x6c0 | x8
  let mut v8: *mut *mut *mut *mut *mut u64; // x8
  let mut v9: *mut u64; // x2 | x8
  let mut v10: *mut *mut *mut *mut *mut *mut u64; // x8
  let mut v11: u8; // w9
  let mut v12: u16; // w19 | w23 | w24 | w25 | w26 | w28
  let mut v13: [u8; 16]; // q0
  let mut v14: [u8; 16]; // stack - 0x328
  let mut v15: [u8; 16]; // stack - 0x328
  let mut v16: *mut *mut *mut u64; // stack - 0x320
  let mut v17: *mut *mut *mut u64; // stack - 0x338 | x24 | x26
  let mut v18: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | x19 | x25 | x28
  let mut v19: [u8; 176]; // stack - 0x680
  let mut v20: u64; // stack - 0x3f0 | x9
  let mut v21: *mut *mut *mut *mut *mut u64; // d0 | stack - 0x330 | stack - 0x340 | stack - 0x350 | x11 | x21 | x8 | x9
  let mut v22: *mut *mut u64; // stack - 0x690 | stack - 0xc0 | x10 | x19 | x22 | x9
  let mut v23: *mut *mut *mut *mut u64; // d0 | stack - 0x3b8 | stack - 0x3d8 | x1 | x11 | x8 | x9
  let mut v24: i64; // stack - 0x88 | x25
  let mut v25: *mut i64; // stack - 0x3e8 | stack - 0xa8 | x20 | x8
  let mut v26: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | stack - 0x3a0 | stack - 0x3c0 | x1 | x10
  let mut v27: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e8 | x25 | x26
  let mut v28: [u8; 16]; // q0 | stack - 0x390 | stack - 0x3d0 | stack - 0x568
  let mut v29: i32; // w0
  let mut v30: i64; // stack - 0x698 | stack - 0x80 | x0 | x1 | x19 | x21 | x27 | x8
  let mut v31: *mut *mut u64; // stack - 0x690 | stack - 0xc0 | x0 | x10 | x19 | x21 | x9
  let mut v32: u64; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x0 | x19 | x8
  let mut v33: *mut *mut *mut *mut u64; // stack - 0x350 | stack - 0x6a0 | x1 | x8 | x9
  let mut v34: *mut *mut u64; // x26 | x27 | x8
  let mut v35: *mut *mut *mut *mut *mut *mut *mut u64; // x21 | x26 | x8
  let mut v36: i64; // stack - 0x328 | stack - 0x6b0 | x11 | x8
  let mut v37: i64; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  let mut v38: *mut *mut u64; // stack - 0x330 | stack - 0x348 | stack - 0xc0 | x19 | x22
  let mut v39: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | x19 | x28
  let mut v40: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v41: *mut i64; // stack - 0xa0 | x20 | x8
  let mut v42: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x350 | stack - 0xb8 | x20 | x21
  let mut v43: *mut u8; // x22 | x8 | x9
  let mut v44: *mut *mut *mut u64; // stack - 0x348 | stack - 0x388 | stack - 0x6a8 | x10 | x22 | x8
  let mut v45: *mut i64; // stack - 0x6d0 | stack - 0x90 | x23
  let mut v46: i64; // x0 | x23
  let mut v47: *mut *mut *mut u64; // stack - 0x320 | stack - 0x338 | stack - 0x390 | stack - 0x570 | stack - 0x6d8 | x10 | x20 | x23 | x24 | x9
  let mut v48: *mut *mut *mut *mut *mut *mut u64; // stack - 0x338 | stack - 0x380 | stack - 0x3c0 | stack - 0x6c8 | x1 | x23 | x24
  let mut v49: *mut *mut *mut u64; // stack - 0x338 | x24
  let mut v50: *mut *mut *mut *mut *mut *mut u64; // stack - 0x380 | stack - 0x4e0 | x24 | x27
  let mut v51: i64; // stack - 0x540 | stack - 0x88 | x0 | x1 | x19 | x20 | x24 | x25 | x27
  let mut v52: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x330 | stack - 0x370 | stack - 0x388 | stack - 0x3b8 | stack - 0x4e8 | stack - 0x690 | x0 | x19 | x25 | x26 | x8
  let mut v53: u64; // stack - 0x530 | stack - 0x700 | x8 | x9
  let mut v54: i64; // stack - 0x540 | stack - 0x6f8 | x1 | x9
  let mut v55: u64; // stack - 0x538 | stack - 0x6f0 | x0 | x8
  let mut v56: *mut *mut *mut *mut *mut u64; // stack - 0x340 | stack - 0x688 | stack - 0xb8 | x8 | x9
  let mut v57: *mut *mut *mut u64; // stack - 0x340 | stack - 0x5d0 | x8
  let mut v58: *mut *mut *mut u64; // stack - 0x338 | stack - 0x5c8 | x9
  let mut v59: *mut *mut *mut u64; // stack - 0x5c0 | x10
  let mut v60: *mut *mut *mut u64; // stack - 0x570 | stack - 0x6d8 | x10 | x9
  let mut v61: [u8; 16]; // q0 | stack - 0x568
  let mut v62: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x558
  let mut v63: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x550
  let mut v64: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x548 | x9
  let mut v65: i64; // stack - 0x540 | x1
  let mut v66: u64; // stack - 0x538 | x0
  let mut v67: u64; // stack - 0x530 | x9
  let mut v68: *mut *mut *mut *mut *mut *mut u64; // stack - 0x4e0 | x24 | x27
  let mut v69: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v70: i64; // stack - 0x3e0 | x10
  let mut v71: u64; // q0 | stack - 0x3d0
  let mut v72: *mut *mut u64; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x9
  let mut v73: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x378 | stack - 0x3b8 | x0
  let mut v74: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x370 | stack - 0x3b0 | x8
  let mut v75: *mut *mut u64; // stack - 0x3a8 | stack - 0x3c8 | stack - 0x690 | stack - 0xc0 | x10 | x8 | x9
  let mut v76: *mut *mut *mut *mut *mut u64; // stack - 0x3a0 | stack - 0x698 | stack - 0xb8 | x11 | x8
  let mut v77: i64; // stack - 0x398 | stack - 0x6a0 | stack - 0xb0 | x8
  let mut v78: *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x380 | stack - 0x4e0 | stack - 0x558 | x23 | x24 | x27
  let mut v79: *mut *mut *mut *mut *mut *mut *mut u64; // q1 | stack - 0x378 | stack - 0x550 | x19 | x28
  let mut v80: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x370 | stack - 0x378 | stack - 0x388 | stack - 0x4e8 | stack - 0x548 | stack - 0x688 | x25 | x26 | x8 | x9
  let mut v81: u64; // stack - 0x368
  let mut v82: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x360 | stack - 0x378 | x19 | x25 | x28
  let mut v83: *mut *mut *mut u64; // q0 | stack - 0x348
  let mut v84: [u8; 16]; // q1 | stack - 0x338 | stack - 0x340 | stack - 0x350 | stack - 0x5c8 | stack - 0x688 | stack - 0xb8 | x20 | x21 | x23 | x24 | x8 | x9
  let mut v85: [u8; 16]; // q0 | stack - 0x328 | stack - 0x330 | stack - 0x6b0 | x11 | x8
  let mut v86: *mut *mut *mut u64; // d0 | stack - 0x320 | stack - 0x338 | x23 | x24 | x26
  let mut v87: *mut *mut *mut u64; // q0 | stack - 0x318 | stack - 0x338 | stack - 0x5c8 | x9
  let mut v88: *mut *mut *mut u64; // d0 | stack - 0x310 | stack - 0x5c0 | x10
  let mut v89: *mut *mut *mut u64; // q0 | stack - 0x308
  let mut v90: *mut *mut *mut u64; // d0 | stack - 0x300
  let mut v91: *mut *mut *mut u64; // q0 | stack - 0x2f8
  let mut v92: *mut *mut *mut u64; // d0 | stack - 0x2f0
  let mut v93: *mut *mut *mut u64; // q0 | stack - 0x2e8
  let mut v94: *mut *mut *mut u64; // d0 | stack - 0x2e0
  let mut v95: *mut *mut *mut u64; // q0 | stack - 0x2d8
  let mut v96: *mut *mut *mut u64; // d0 | stack - 0x2d0
  let mut v97: *mut *mut *mut u64; // q0 | stack - 0x2c8
  let mut v98: *mut *mut *mut u64; // d0 | stack - 0x2c0
  let mut v99: *mut *mut *mut u64; // q0 | stack - 0x2b8
  let mut v100: *mut *mut *mut u64; // d0 | stack - 0x2b0
  let mut v101: *mut *mut *mut u64; // q0 | stack - 0x2a8
  let mut v102: *mut *mut *mut *mut *mut u64; // stack - 0x698 | stack - 0xb8 | x11 | x20 | x8
  let mut v103: u64; // stack - 0x6a0 | stack - 0xb0 | x8
  let mut v104: *mut i64; // stack - 0x3e8 | stack - 0xa0 | x20 | x8
  let mut v105: u64; // stack - 0x3f0 | stack - 0x98 | x8 | x9
  let mut v106: *mut i64; // stack - 0x6d0 | stack - 0x90 | x23
  let mut v107: i64; // stack - 0x698 | stack - 0x80 | x0 | x21 | x8
  let mut v108: i64; // stack - 0x6b8 | stack - 0x78 | x12 | x8
  
  v53 = 0;
  __RNvXs51_Cse8sEpx4w0MC_14delta_settingsNtB6_8SettingsNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a0);
  v88 = v59;
  v84._0_8_ = v57 as *mut *mut *mut *mut *mut u64;
  v57 = core::ptr::null_mut__;
  v59 = core::ptr::null_mut__;
  if v84._0_8_ == core::ptr::null_mut__ {
    v88 = core::ptr::null_mut__;
  }
  v21 = CONCAT71(0,v84._0_8_ != core::ptr::null_mut__) as *mut *mut *mut *mut u64;
  v83 = core::ptr::null_mut__;
  v84._8_8_ = v58;
  v85._8_8_ = 0;
  v85._0_8_ = v21 as u64;
  v86 = v84._0_8_ as *mut *mut *mut u64;
  v87 = v58;
  v89 = 0x2 as *mut *mut *mut u64;
  v101 = 0x2 as *mut *mut *mut u64;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtNtNtB6_11collections5btree3map8IntoIterNtNtB6_6string6StringINtB3q_8BTreeMapB45_NtB13_23LegacyModelRoleSettingsEEINtNtB2w_10filter_map9FilterMapIB3o_B45_B4K_ENCNCNvMsb_B13_NtB13_24ModelPreferencesSettings26take_legacy_role_overrides00ENCB64_0EE9from_iterB13_(&mut v20,&mut v21);
  v51 = v65;
  v47 = v60;
  v65 = 0xffffffffffffffff;
  v60 = 0xffffffffffffffff as *mut *mut *mut u64;
  if v47 != 0xffffffffffffffff as *mut *mut *mut u64 { // branch-flip
    v53 = v67;
    v54 = v51;
    v55 = v66;
    v80 = v64;
    v28._0_16_ = v61._0_16_;
    v78 = v62;
    v79 = v63;
  }
  else if ((v51 - 1) as u64) <= 0xfffffffffffffffd {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v51,1);
  }
  v22 = core::ptr::null_mut__;
  v45 = &mut v69[v70 * 10];
  v103 = 0;
  v25 = v69;
  v104 = v69;
  v105 = v20;
  v106 = v45;
  if v70 != 0 {
    v40 = v69;
// label_104ab8fc0:
    v41 = &mut v40[10];
    v51 = *v40;
    v104 = v41;
    if v51 != -1 {
      v30 = v69[1];
      v33 = v69[3] as *mut *mut *mut *mut u64;
      v48 = v69[6] as *mut *mut *mut *mut *mut *mut u64;
      v52 = v69[7] as *mut *mut *mut *mut *mut *mut *mut u64;
      if v33 == 0xffffffffffffffff as *mut *mut *mut *mut u64 {
// label_104ab9208:
        if v51 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v51,1);
        }
        if ((v48 as i64 - 1) as u64) <= 0xfffffffffffffffd {
          /* kuna: unstructured goto to label_104ab8fac */ panic!("kuna: unstructured goto to label_104ab8fac");
        }
        /* kuna: unstructured goto to label_104ab8fb4 */ panic!("kuna: unstructured goto to label_104ab8fb4");
      }
      v37 = v69[2];
      v36 = v69[8];
      v11 = *(&mut v69[9] as *mut u8);
      v44 = v69[4] as *mut *mut *mut u64;
      v7 = v69[5];
      if 2 <= v11 { // branch-flip
        v43 = _workerscouta_mapa_sequenceFromUtf8Errorbyteserrora_Display_implementation_returned_an_error_unexpectedlyError_;
        if v11 != 2 {
          v43 = _reviewerthinkingProfilesagent_mdpersonalcheckoutskill_mdrequestsAdvancedTimelineStartingmoonshotDivergedNoAccessNotInSetNodeDown__;
        }
        v42 = 0x6 as *mut *mut *mut *mut *mut u64;
        if v11 != 2 {
          v42 = 0x8 as *mut *mut *mut *mut *mut u64;
        }
      }
      else {
        if v11 != 0 {
          if v33 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v33,1);
          }
          /* kuna: unstructured goto to label_104ab9208 */ panic!("kuna: unstructured goto to label_104ab9208");
        }
        v43 = _scouta_mapa_sequenceFromUtf8Errorbyteserrora_Display_implementation_returned_an_error_unexpectedlyError_;
        v42 = 0x5 as *mut *mut *mut *mut *mut u64;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v42,1) as *mut *mut u64;
      if v31 != core::ptr::null_mut__ {
        memcpy(v31,v43,v42 as u64);
        v84._0_8_ = v42;
        if v22 != core::ptr::null_mut__ {
          v56 = v102;
          v38 = v22;
          loop {
            v12 = *((v38 as i64 + 0x8a2) as *mut u16);
            v46 = ((v12 as u64) as *mut *mut *mut u64) as i64 * 0x18;
            v49 = 0xffffffffffffffff as *mut *mut *mut u64;
            v34 = &mut v38[0xf3];
            loop {
              v17 = (v12 as u64) as *mut *mut *mut u64;
              v16 = v86;
              if v46 == 0 {
                /* kuna: unstructured goto to label_104ab9104 */ panic!("kuna: unstructured goto to label_104ab9104");
              }
              v2 = &mut v34[3];
              v8 = v34[2] as *mut *mut *mut *mut *mut u64;
              v4 = v42;
              if v8 <= v42 {
                v4 = v8;
              }
              v29 = memcmp(v31,v34[1],v4 as u64);
              v5 = v42 as i64 - v8 as i64;
              if v29 != 0 {
                v5 = v29 as i64;
              }
              v1 = 0 < v5;
              if v5 <= -1 {
                v1 = 0xff;
              }
              v49 = (v49 as i64 + 1) as *mut *mut *mut u64;
              v46 -= 0x18;
              v34 = v2;
              if !(v1 == 0x1) {
                break;
              }
            }
            v17 = v49;
            v16 = v86;
            if v1 == b'\0' {
              v84._0_8_ = v56;
              v85._0_8_ = &mut v22 as u64;
              v21 = 0xffffffffffffffff as *mut *mut *mut *mut *mut u64;
              v83 = v38 as *mut *const ();
              v84._8_8_ = v49;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v42,1);
              /* kuna: unstructured goto to label_104ab914c */ panic!("kuna: unstructured goto to label_104ab914c");
            }
// label_104ab9104:
            v86 = v17;
            if v56 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_104ab9230 */ panic!("kuna: unstructured goto to label_104ab9230");
            }
            v38 = v38[v86 as i64 + 0x115] as *mut *mut u64;
            v56 = (v56 as i64 - 1) as *mut *mut *mut *mut *mut u64;
            v86 = v16;
          }
        }
        v83 = v31 as *mut *const ();
        v84._8_8_ = &mut v22;
        v14._8_8_ = 0;
        v14._0_8_ = v85._8_8_;
        v85._0_16_ = v14._0_16_ << 0x40;
        v21 = v42;
        /* kuna: unstructured goto to label_104ab916c */ panic!("kuna: unstructured goto to label_104ab916c");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v42);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    /* kuna: unstructured goto to label_104ab9254 */ panic!("kuna: unstructured goto to label_104ab9254");
  }
// label_104ab9254:
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCse8sEpx4w0MC_14delta_settings23LegacyModelRoleOverrideENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v25);
  if v47 == 0xffffffffffffffff as *mut *mut *mut u64 {
    /* kuna: unstructured goto to label_104ab944c */ panic!("kuna: unstructured goto to label_104ab944c");
  }
  v72 = SUB168(v28._0_16_,8);
  v71 = SUB168(v28._0_16_,0);
  v73 = v79;
  v26 = v78;
  v23 = v47 as *mut *mut *mut *mut u64;
  v74 = v80;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut *mut u64;
  if v31 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  }
  *((v31 as i64 + 4) as *mut u16) = 0x7265;
  *(v31 as *mut u32) = 0x6b726f77;
  if v22 != core::ptr::null_mut__ {
    v38 = v22;
    v42 = v102;
    loop {
      v12 = *((v38 as i64 + 0x8a2) as *mut u16);
      v51 = ((v12 as u64) as *mut *mut *mut u64) as i64 * 0x18;
      v47 = 0xffffffffffffffff as *mut *mut *mut u64;
      v34 = &mut v38[0xf3];
      loop {
        if v51 == 0 {
          v47 = (v12 as u64) as *mut *mut *mut u64;
          /* kuna: unstructured goto to label_104ab932c */ panic!("kuna: unstructured goto to label_104ab932c");
        }
        v2 = &mut v34[3];
        v9 = v34[2];
        v30 = 6 - v9 as i64;
        if (0x7 as *mut u64) <= v9 || v30 == 0 {
          v9 = 0x6 as *mut u64;
        }
        v29 = memcmp(v31,v34[1],v9 as u64);
        if v29 != 0 {
          v30 = v29 as i64;
        }
        v1 = 0 < v30;
        if v30 <= -1 {
          v1 = 0xff;
        }
        v47 = (v47 as i64 + 1) as *mut *mut *mut u64;
        v51 -= 0x18;
        v34 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        v85._0_8_ = &mut v22 as u64;
        v21 = 0xffffffffffffffff as *mut *mut *mut *mut *mut u64;
        v83 = v38 as *mut *const ();
        v84._0_8_ = v42;
        v84._8_8_ = v47;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,6,1);
        /* kuna: unstructured goto to label_104ab9390 */ panic!("kuna: unstructured goto to label_104ab9390");
      }
// label_104ab932c:
      if v42 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_104ab98d4 */ panic!("kuna: unstructured goto to label_104ab98d4");
      }
      v38 = v38[v47 as i64 + 0x115] as *mut *mut u64;
      v42 = (v42 as i64 - 1) as *mut *mut *mut *mut *mut u64;
    }
  }
  v21 = 0x6 as *mut *mut *mut *mut *mut u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v84._0_8_ = 0x6 as *mut *mut *mut *mut *mut u64;
  v15._8_8_ = 0;
  v15._0_8_ = v85._8_8_;
  v85._0_16_ = v15._0_16_ << 0x40;
// label_104ab9390:
  v51 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&mut v21);
  v21 = &mut v23;
  v83 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v84._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut *mut *mut u64;
  v84._0_8_ = &mut v26 as *mut *mut *mut *mut *mut u64;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v25,0x1093626f7,&mut v21);
  v30 = *(*((v51 + 0x60) as *mut [u8; 16]) as *mut i64);
  if 1 <= v30 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v51 + 0x68) as *mut u64),v30,1);
  }
  v13._8_8_ = v104 as u64;
  v13._0_8_ = v25 as u64;
  *((v51 + 0x60) as *mut [u8; 16]) = v13._0_16_;
  *((v51 + 0x70) as *mut u64) = v105;
  if 1 <= *((v51 + 0x78) as *mut i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v51 + 0x80) as *mut u64),*((v51 + 0x78) as *mut i64),1);
  }
  *((v51 + 0x78) as *mut i64) = v54;
  *((v51 + 0x80) as *mut u64) = v55;
  *((v51 + 0x88) as *mut u64) = v53;
  if v23 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
  }
  if v26 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v26,1);
  }
// label_104ab944c:
  v32 = v103;
  v31 = v22;
  v72 = *a1 as i64;
  v26 = a1[1] as *mut *mut *mut *mut *mut u64;
  v77 = a1[2];
  if v72 == core::ptr::null_mut__ {
    v77 = 0;
  }
  v23 = ((v72 != core::ptr::null_mut__) as u64) as *mut *mut *mut u64;
  v71 = 0;
  v74 = core::ptr::null_mut__;
  v73 = v23 as *mut *mut *mut *mut *mut *mut *mut u64;
  v75 = v72;
  v76 = v26 as *mut *mut *mut *mut *mut u64;
// label_104ab94cc:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v21,&mut v23);
  if v21 != core::ptr::null_mut__ {
    v47 = v21[v84._0_8_ as i64 * 3 + 0xf3] as *mut *mut *mut u64;
    if v47 != 0xffffffffffffffff as *mut *mut *mut u64 {
      v44 = v21[v84._0_8_ as i64 * 3 + 0xf4] as *mut *mut *mut u64;
      v48 = v21[v84._0_8_ as i64 * 3 + 0xf5] as *mut *mut *mut *mut *mut *mut u64;
      v33 = &mut v21[v84._0_8_ as i64 * 0x16] as *mut *mut *mut *mut u64;
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = *v33 as *mut *mut *mut *mut u64;
      v83 = v33[1] as *mut *mut *mut u64;
      v84._0_16_ = *(&mut v33[2] as *mut [u8; 16]);
      v85._0_16_ = *(&mut v33[4] as *mut [u8; 16]);
      if v27 != core::ptr::null_mut__ {
        v50 = v68;
        v52 = v27;
        loop {
          v12 = *((v52 as i64 + 0x8a2) as *mut u16);
          v51 = ((v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64) as i64 * 0x18;
          v39 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
          v35 = &mut v52[0xf3];
          loop {
            v18 = (v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v3 = v82;
            if v51 == 0 {
              /* kuna: unstructured goto to label_104ab95dc */ panic!("kuna: unstructured goto to label_104ab95dc");
            }
            v3 = &mut v35[3];
            v10 = v35[2];
            v6 = v48;
            if v10 <= v48 {
              v6 = v10;
            }
            v29 = memcmp(v44,v35[1],v6 as u64);
            v30 = v48 as i64 - v10 as i64;
            if v29 != 0 {
              v30 = v29 as i64;
            }
            v1 = 0 < v30;
            if v30 <= -1 {
              v1 = 0xff;
            }
            v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
            v51 -= 0x18;
            v35 = v3;
            if !(v1 == 0x1) {
              break;
            }
          }
          v18 = v39;
          v3 = v82;
          if v1 == b'\0' {
            v28._8_8_ = v52 as u64;
            v28._0_8_ = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
            if v47 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            }
            /* kuna: unstructured goto to label_104ab94c0 */ panic!("kuna: unstructured goto to label_104ab94c0");
          }
// label_104ab95dc:
          v82 = v18;
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ab9624 */ panic!("kuna: unstructured goto to label_104ab9624");
          }
          v52 = v52[v82 as i64 + 0x115] as *mut *mut *mut *mut *mut *mut *mut u64;
          v50 = (v50 as i64 + -1) as *mut *mut *mut *mut *mut *mut u64;
          v82 = v3;
        }
      }
      v28._8_8_ = v44 as u64;
      v28._0_8_ = v47 as u64;
      v80 = core::ptr::null_mut__;
      v78 = v48;
      v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_104ab94c0 */ panic!("kuna: unstructured goto to label_104ab94c0");
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v23);
  if v31 == core::ptr::null_mut__ {
    v32 = 0;
  }
  v23 = ((v31 != core::ptr::null_mut__) as u64) as *mut *mut *mut *mut u64;
  v71 = 0;
  v72 = v31;
  v26 = v102 as *mut *mut *mut *mut *mut *mut u64;
  v74 = core::ptr::null_mut__;
  v75 = v31;
  v76 = v102;
  v73 = v23 as *mut *mut *mut *mut *mut *mut *mut u64;
  v77 = v32;
// label_104ab96b0:
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10dying_nextCse8sEpx4w0MC_14delta_settings(&mut v21,&mut v23);
  if v21 != core::ptr::null_mut__ {
    v47 = v21[v84._0_8_ as i64 * 3 + 0xf3] as *mut *mut *mut u64;
    if v47 != 0xffffffffffffffff as *mut *mut *mut u64 {
      v44 = v21[v84._0_8_ as i64 * 3 + 0xf4] as *mut *mut *mut u64;
      v48 = v21[v84._0_8_ as i64 * 3 + 0xf5] as *mut *mut *mut *mut *mut *mut u64;
      v33 = &mut v21[v84._0_8_ as i64 * 0x16] as *mut *mut *mut *mut u64;
      v94 = v33[0xe];
      v95 = v33[0xf];
      v96 = v33[0x10];
      v97 = v33[0x11];
      v98 = v33[0x12];
      v99 = v33[0x13];
      v100 = v33[0x14];
      v101 = v33[0x15];
      v86 = v33[6];
      v87 = v33[7];
      v88 = v33[8];
      v89 = v33[9];
      v90 = v33[10];
      v91 = v33[0xb];
      v92 = v33[0xc];
      v93 = v33[0xd];
      v21 = *v33 as *mut *mut *mut *mut u64;
      v83 = v33[1] as *mut *mut *mut u64;
      v84._0_16_ = *(&mut v33[2] as *mut [u8; 16]);
      v85._0_16_ = *(&mut v33[4] as *mut [u8; 16]);
      if v27 != core::ptr::null_mut__ {
        v52 = v27;
        v50 = v68;
        loop {
          v12 = *((v52 as i64 + 0x8a2) as *mut u16);
          v51 = ((v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64) as i64 * 0x18;
          v39 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
          v35 = &mut v52[0xf3];
          loop {
            v18 = (v12 as u64) as *mut *mut *mut *mut *mut *mut *mut u64;
            v3 = v82;
            if v51 == 0 {
              /* kuna: unstructured goto to label_104ab97c0 */ panic!("kuna: unstructured goto to label_104ab97c0");
            }
            v3 = &mut v35[3];
            v10 = v35[2];
            v6 = v48;
            if v10 <= v48 {
              v6 = v10;
            }
            v29 = memcmp(v44,v35[1],v6 as u64);
            v30 = v48 as i64 - v10 as i64;
            if v29 != 0 {
              v30 = v29 as i64;
            }
            v1 = 0 < v30;
            if v30 <= -1 {
              v1 = 0xff;
            }
            v39 = (v39 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut u64;
            v51 -= 0x18;
            v35 = v3;
            if !(v1 == 0x1) {
              break;
            }
          }
          v18 = v39;
          v3 = v82;
          if v1 == b'\0' {
            v28._8_8_ = v52 as u64;
            v28._0_8_ = 0xffffffffffffffff;
            v78 = v50;
            v79 = v39;
            v80 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
            if v47 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44,v47,1);
            }
            /* kuna: unstructured goto to label_104ab96a4 */ panic!("kuna: unstructured goto to label_104ab96a4");
          }
// label_104ab97c0:
          v82 = v18;
          if v50 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104ab9808 */ panic!("kuna: unstructured goto to label_104ab9808");
          }
          v52 = v52[v82 as i64 + 0x115] as *mut *mut *mut *mut *mut *mut *mut u64;
          v50 = (v50 as i64 + -1) as *mut *mut *mut *mut *mut *mut u64;
          v82 = v3;
        }
      }
      v28._8_8_ = v44 as u64;
      v28._0_8_ = v47 as u64;
      v80 = core::ptr::null_mut__;
      v78 = v48;
      v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_104ab96a4 */ panic!("kuna: unstructured goto to label_104ab96a4");
    }
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCse8sEpx4w0MC_14delta_settings(&mut v23);
  __RNvCshTRkAf01xzq_14agent_profiles25validate_profile_settings(&mut v23,&mut v27);
  if v23 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    v84._8_8_ = v26 as *mut *mut *mut u64;
    v84._0_8_ = v72 as *mut *mut *mut *mut *mut u64;
    v21 = v23 as *mut *mut *mut *mut *mut u64;
    v83 = v71 as *mut *const ();
    v85._8_8_ = v74 as u64;
    v85._0_8_ = v73 as u64;
    v86 = v75 as *mut *mut *mut u64;
    v32 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCshTRkAf01xzq_14agent_profiles20ProfileSettingsErrorE4fromCse8sEpx4w0MC_14delta_settings(&mut v21);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(v19);
    return v32;
  }
  memcpy(&mut v21,v19,0x290);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCse8sEpx4w0MC_14delta_settings8SettingsEBD_(a0);
  memcpy(a0,&mut v21,0x290);
  return 0;
// label_104ab9230:
  v85._8_8_ = 0;
  v85._0_8_ = v38 as u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v21 = v42;
// label_104ab914c:
// label_104ab916c:
  v46 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE10or_defaultCse8sEpx4w0MC_14delta_settings(&mut v21);
  v84._8_8_ = v48 as *mut *mut *mut u64;
  v84._0_8_ = v7 as *mut *mut *mut *mut *mut u64;
  v85._8_8_ = v36;
  v85._0_8_ = v52 as u64;
  v21 = v33 as *mut *mut *mut *mut *mut u64;
  v83 = v44 as *mut *const ();
  v24 = v51;
  v107 = v30;
  v108 = v37;
  __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtBb_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file20ProfileModelSettingsE6insertCse8sEpx4w0MC_14delta_settings(&mut v23,v46 + 0x90,&mut v24,&mut v21);
  if v23 != 0xffffffffffffffff as *mut *mut *mut *mut u64 {
    if v23 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v23,1);
    }
    if 1 <= (v26 as i64) {
      v52 = v73;
      v48 = v26;
// label_104ab8fac:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v48,1);
    }
  }
// label_104ab8fb4:
  v69 = v41;
  v40 = v41;
  if v41 == v45 {
    /* kuna: unstructured goto to label_104ab9254 */ panic!("kuna: unstructured goto to label_104ab9254");
  }
  /* kuna: unstructured goto to label_104ab8fc0 */ panic!("kuna: unstructured goto to label_104ab8fc0");
// label_104ab98d4:
  v85._8_8_ = 0;
  v85._0_8_ = v38 as u64;
  v21 = 0x6 as *mut *mut *mut *mut *mut u64;
  v83 = v31 as *mut *const ();
  v84._8_8_ = &mut v22;
  v84._0_8_ = 0x6 as *mut *mut *mut *mut *mut u64;
  v86 = v47;
  /* kuna: unstructured goto to label_104ab9390 */ panic!("kuna: unstructured goto to label_104ab9390");
// label_104ab9624:
  v81 = 0;
  v28._8_8_ = v44 as u64;
  v28._0_8_ = v47 as u64;
  v78 = v48;
  v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
  v80 = v52;
// label_104ab94c0:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&mut v21);
  /* kuna: unstructured goto to label_104ab94cc */ panic!("kuna: unstructured goto to label_104ab94cc");
// label_104ab9808:
  v81 = 0;
  v28._8_8_ = v44 as u64;
  v28._0_8_ = v47 as u64;
  v78 = v48;
  v79 = &mut v27 as *mut *mut *mut *mut *mut *mut *mut u64;
  v80 = v52;
// label_104ab96a4:
  __RNvMs2_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringNtNtCshTRkAf01xzq_14agent_profiles12profile_file15ProfileSettingsE9or_insertCse8sEpx4w0MC_14delta_settings(v28,&mut v21);
  /* kuna: unstructured goto to label_104ab96b0 */ panic!("kuna: unstructured goto to label_104ab96b0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104ab9914; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration28import_legacy_agent_profiles
// Demangled: delta_settings::agent_profile_migration::import_legacy_agent_profiles
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings23agent_profile_migration28import_legacy_agent_profiles(mut a0: *mut u16, mut a1: *mut u64, mut a2: *mut ()) // return-dupe
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x150 | stack - 0x168 | stack - 0x170
  let mut v4: i64; // stack - 0x170 | x8
  let mut v5: u64; // d0 | stack - 0xb8
  let mut v6: *mut [u8; 16]; // x0 | x21
  let mut v7: *mut i64; // x0
  let mut v8: i64; // tmp_ldxn | x0 | x22 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: u64; // d2 | x0 | x22
  let mut v14: [u8; 16]; // q0 | x1:x0
  let mut v15: i64; // stack - 0x168 | x9
  let mut v16: u64; // stack - 0x160 | x8
  let mut v17: u64; // d0 | stack - 0x140 | stack - 0x160 | x8
  let mut v18: u64; // d0 | q0 | stack - 0x138
  let mut v19: u64; // d0 | q0 | stack - 0x130
  let mut v20: u64; // d1 | q0 | stack - 0x128
  let mut v21: u64; // d1 | q1 | stack - 0x120
  let mut v22: u64; // d0 | q1 | stack - 0x118
  let mut v23: u64; // d1 | q0 | stack - 0x110
  let mut v24: [u8; 16]; // d0 | q1 | stack - 0x108
  let mut v25: u64; // d0 | q0 | stack - 0xf8
  let mut v26: u64; // d0 | q0 | stack - 0xf0
  let mut v27: u64; // d1 | q0 | stack - 0xe8
  let mut v28: u64; // d1 | q1 | stack - 0xe0
  let mut v29: u64; // d0 | q1 | stack - 0xd8
  let mut v30: u64; // d0 | q0 | stack - 0xd0
  let mut v31: u64; // q0 | stack - 0xc8 | x8
  let mut v32: u64; // q0 | stack - 0xb0
  let mut v33: u64; // d0 | stack - 0xa8
  let mut v34: u64; // q0 | stack - 0xa0
  let mut v35: [u8; 16]; // q0 | stack - 0x98
  let mut v36: u64; // d0 | stack - 0x88
  let mut v37: u64; // q0 | stack - 0x80
  let mut v38: u64; // d0 | stack - 0x78
  let mut v39: u64; // q0 | stack - 0x70
  let mut v40: u64; // d0 | stack - 0x68
  let mut v41: u64; // q0 | stack - 0x60
  let mut v42: u64; // stack - 0x58 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) == 0 {
// label_104ab9bd4:
    *a0 = 0x100;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb7storage20TransactionalStorageECse8sEpx4w0MC_14delta_settings(a1);
    return;
  }
  v8 = 0;
  v9 = *((a2 as i64 + 0x3f8) as *mut u64);
  v10 = *((a2 as i64 + 0x3f0) as *mut i64);
  v14 = ZEXT816(0x6e6e6e6e6e6e6e6e);
  v11 = v9 & 0xdc302396a8f106eb;
  v13 = *((v10 + v11) as *mut u64);
  v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v13 as u64) >> 8) as u8 == SUB161(v14,1)),-(v13 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0xff),-(v13 as u8 == 0xff)))))))),1) & 1 == 0 {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v13 = *((v10 + v11) as *mut u64);
        v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == SUB161(v14,7)),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == SUB161(v14,6)),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == SUB161(v14,5)),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == SUB161(v14,4)),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == SUB161(v14,3)),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == SUB161(v14,2)),CONCAT11(-(((v13 as u64) >> 8) as u8 == SUB161(v14,1)),-(v13 as u8 == SUB161(v14,0))))))))) & 0x8080808080808080;
        continue;
      }
      /* kuna: unstructured goto to label_104ab9bd4 */ panic!("kuna: unstructured goto to label_104ab9bd4");
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v12 + -0x18) as *mut i64) == -0x23cfdc69570ef915 && *((v12 + -0x20) as *mut i64) == 0xf31ebd8273f576b {
      v8 = *((v12 + -0x10) as *mut i64);
      (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v8);
      if v15 != -0x23cfdc69570ef915 || v4 != 0xf31ebd8273f576b { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109878968);
// label_104ab9c0c:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x5c0);
// label_104ab9c18:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
      else {
        v14 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,*((v8 + 0x18) as *mut u32),*((v8 + 0x1c) as *mut u32));
        v8 = SUB168(v14,0);
        if (v8 != 0 && ((**((SUB168(v14,8) + 0x18) as *mut *mut *const ()))(&mut v4), v15 == 0x58b2fc950ab133fc && v4 == 0x284f92bea5815cbe)) {
          if *((v8 + 0x58) as *mut i64) != -1 {
            v14 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath6parent(*((v8 + 0x60) as *mut u64),*((v8 + 0x68) as *mut u64));
            if SUB168(v14,0) != 0 {
              __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,SUB168(v14,0),SUB168(v14,8),_profilesDateTimeD_,8);
              v8 = **((a2 as i64 + 0x278) as *mut *mut i64);
              **((a2 as i64 + 0x278) as *mut *mut i64) = v8 + 1;
              if v8 < 0 {
                (*(SoftwareBreakpoint(1,0x104ab9c4c) as *mut *const ()))(); // jump-as-call, return-dupe
                return;
              }
              v13 = __RNvMNtCsljYkpZbVMBP_8delta_fs7real_fsNtB2_6RealFs3new(*((a2 as i64 + 0x278) as *mut u64),*((a2 as i64 + 0x280) as *mut u64));
              v25 = a1[8];
              v26 = a1[9];
              v27 = a1[10];
              v28 = a1[0xb];
              v29 = a1[0xc];
              v30 = a1[0xd];
              v18 = *a1;
              v19 = a1[1];
              v20 = a1[2];
              v21 = a1[3];
              v22 = a1[4];
              v23 = a1[5];
              v24._0_16_ = *(&mut a1[6] as *mut [u8; 16]);
              v31 = a1[0xe];
              v3._8_8_ = v15;
              v3._0_8_ = v4;
              v17 = v16;
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v5,a2,0x109879668);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x5c0,8) as *mut [u8; 16];
              if v6 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_104ab9c0c */ panic!("kuna: unstructured goto to label_104ab9c0c");
              }
              *(v6[6] as *mut u64) = v26;
              *(&mut v6[6][8] as *mut u64) = v27;
              *(v6[7] as *mut u64) = v28;
              *(&mut v6[7][8] as *mut u64) = v29;
              *(v6[8] as *mut u64) = v30;
              *(&mut v6[8][8] as *mut u64) = v31;
              *(v6[2] as *mut u64) = v19;
              *(&mut v6[2][8] as *mut u64) = v20;
              *(v6[3] as *mut u64) = v21;
              *(&mut v6[3][8] as *mut u64) = v22;
              *(v6[4] as *mut u64) = v23;
              *(&mut v6[4][8] as *mut u64) = v24._0_8_;
              *(v6[5] as *mut u64) = v24._8_8_;
              *(&mut v6[5][8] as *mut u64) = v25;
              *v6 = v3._0_16_;
              *(v6[1] as *mut u64) = v17;
              *(&mut v6[1][8] as *mut u64) = v18;
              *(v6[9] as *mut u64) = v13;
              *(&mut v6[0xc][8] as *mut u64) = v36;
              *(v6[0xd] as *mut u64) = v37;
              *(&mut v6[0xd][8] as *mut u64) = v38;
              *(v6[0xe] as *mut u64) = v39;
              *(&mut v6[0xe][8] as *mut u64) = v40;
              *(v6[0xf] as *mut u64) = v41;
              *(&mut v6[0xf][8] as *mut u64) = v42;
              *(&mut v6[9][8] as *mut u64) = v5;
              *(v6[10] as *mut u64) = v32;
              *(&mut v6[10][8] as *mut u64) = v33;
              *(v6[0xb] as *mut u64) = v34;
              *(&mut v6[0xb][8] as *mut [u8; 16]) = v35._0_16_;
              v6[0x5b][8] = 0;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
              if v7 != core::ptr::null_mut__ {
                *v7 = v6 as i64;
                v7[1] = 0x1098792e0;
                __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECse8sEpx4w0MC_14delta_settings(a0,a2 as i64 + 0x298,v7,0x109879300,0x109879668);
                return;
              }
              /* kuna: unstructured goto to label_104ab9c18 */ panic!("kuna: unstructured goto to label_104ab9c18");
            }
          }
          /* kuna: unstructured goto to label_104ab9bd4 */ panic!("kuna: unstructured goto to label_104ab9bd4");
        }
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_settings::settings_document::SettingsStoreVec_is_sized_conservativelyInvalid_UTF8OkErr_,0x30,s_1098792c8);
      (*(SoftwareBreakpoint(1,0x104ab9c4c) as *mut *const ()))();
      return;
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abc118; symbol: __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache12decrypt_file
// Demangled: <delta_settings::encrypted_cache::SettingsCache>::decrypt_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache12decrypt_file(mut a0: *mut u64, mut a1: i64, mut a2: *mut i64, mut a3: u64)
{
  let mut v1: *mut u8; // x23
  let mut v2: *mut u8; // stack - 0x8d8 | x21 | x24 | x25
  let mut v3: i64; // x21
  let mut v4: u32; // stack - 0xb0 | stack - 0xb8 | w21
  let mut v5: u64; // q1 | x1
  let mut v6: u64; // tmp
  let mut v7: u64; // tmp
  let mut v8: [u8; 5]; // tmp
  let mut v9: [u8; 5]; // tmp
  let mut v10: [u8; 5]; // tmp
  let mut v11: *mut u8; // stack - 0x8f0 | x21
  let mut v12: *mut i64; // x0 | x23
  let mut v13: [u8; 16]; // stack - 0xe8
  let mut v14: *mut u64; // stack - 0x8e8 | x20
  let mut v15: u64; // stack - 0x100 | x1 | x24
  let mut v16: u64; // stack - 0xf8 | x0 | x25
  let mut v17: u64; // stack - 0xf0 | x23
  let mut v18: *mut u64; // d0 | stack - 0x4f0 | stack - 0x8e8 | x20 | x8
  let mut v19: *mut u64; // d0 | stack - 0x4f0 | stack - 0x8e8 | x23 | x8
  let mut v20: *mut *mut u64; // b0 | d0 | d1 | d2 | h0 | q1 | q2 | s0 | s1 | stack - 0xc0 | tmpd1 | tmps1 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x100 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x0 | x1 | x24 | x25 | x28 | x8
  let mut v22: [u8; 32]; // stack - 0x528
  let mut v23: i64; // stack - 0x100 | stack - 0x508 | x1 | x24
  let mut v24: u8; // stack - 0x120 | w8
  let mut v25: *mut u64; // d0 | stack - 0x130 | stack - 0x4f0
  let mut v26: u64; // d0 | d1 | q0 | q1 | s0 | stack - 0xb8 | stack - 0xf0 | tmpd1 | tmps1 | x23 | x8 | x9
  let mut v27: [u8; 16]; // stack - 0x110
  let mut v28: u8; // stack - 0x4a8
  let mut v29: [u8; 17]; // stack - 0x71
  let mut v30: u32; // w0 | w27
  let mut v31: u32; // w0
  let mut v32: u32; // w0 | w27
  let mut v33: u32; // w0
  let mut v34: u32; // w0 | w27
  let mut v35: u32; // w0
  let mut v36: u32; // w0
  let mut v37: u32; // w0 | w27
  let mut v38: u32; // w0
  let mut v39: u32; // w0
  let mut v40: u32; // w0
  let mut v41: u32; // w0 | w27
  let mut v42: u32; // w0
  let mut v43: u32; // w0
  let mut v44: u32; // w0
  let mut v45: u32; // w0
  let mut v46: *mut u8; // stack - 0x4e8 | stack - 0x8f8 | stack - 0xf8 | x0 | x21 | x24
  let mut v47: i64; // x1 | x20 | x23
  let mut v48: u64; // x8
  let mut v49: u64; // q3 | stack - 0xb8 | x1 | x16 | x8 | x9
  let mut v50: u64; // d2 | tmpd1 | x10
  let mut v51: *mut u8; // stack - 0x900 | x25 | x26 | x8
  let mut v52: *mut u8; // stack - 0x100 | stack - 0x900 | stack - 0xf0 | x25 | x26 | x28 | x8
  let mut v53: u64; // d0 | tmpd1
  let mut v54: u8; // stack - 0x4e8 | stack - 0x8e0 | w9
  let mut v55: [u8; 7]; // stack - 0x4e7 | stack - 0x8df
  let mut v56: *mut u8; // d1 | stack - 0x4e0 | stack - 0x8d8 | x25
  let mut v57: u8; // stack - 0x4d8 | stack - 0x8d0
  let mut v58: u64; // d0 | stack - 0x4d7 | stack - 0x8cf
  let mut v59: u64; // q0 | stack - 0x4cf | stack - 0x8c7
  let mut v60: u64; // d0 | stack - 0x4c7 | stack - 0x8bf
  let mut v61: u64; // q0 | stack - 0x4bf | stack - 0x8b7
  let mut v62: u64; // d0 | stack - 0x4b7 | stack - 0x8af
  let mut v63: u64; // q0 | stack - 0x4af | stack - 0x8a7
  let mut v64: u64; // d0 | stack - 0x4a7 | stack - 0x89f
  let mut v65: u64; // q0 | stack - 0x49f | stack - 0x897
  let mut v66: u64; // d0 | stack - 0x497 | stack - 0x88f
  let mut v67: u64; // q0 | stack - 0x48f | stack - 0x887
  let mut v68: u64; // d0 | stack - 0x487 | stack - 0x87f
  let mut v69: u64; // q0 | stack - 0x47f | stack - 0x877
  let mut v70: u64; // d0 | stack - 0x477 | stack - 0x86f
  let mut v71: [u8; 7]; // stack - 0x46f | stack - 0x867
  let mut v72: u8; // stack - 0x468 | stack - 0x860
  let mut v73: [u8; 7]; // stack - 0x467 | stack - 0x85f
  let mut v74: u64; // q0 | stack - 0x460 | stack - 0x858 | x8
  let mut v75: *mut *mut u64; // stack - 0x500 | x0 | x24 | x26 | x28
  let mut v76: u64; // stack - 0x4f8 | x27
  let mut v77: u8; // stack - 0x4e8 | stack - 0x8e0 | w9
  let mut v78: [u8; 7]; // stack - 0x4e7 | stack - 0x8df
  let mut v79: *mut u8; // d1 | stack - 0x4e0 | stack - 0x4e8 | stack - 0x8d8 | stack - 0x8f8 | stack - 0xf8 | x0 | x21 | x24 | x8
  let mut v80: u8; // stack - 0x4d8 | stack - 0x8d0
  let mut v81: [u8; 7]; // stack - 0x4d7
  let mut v82: u8; // stack - 0x4d0
  let mut v83: [u8; 7]; // stack - 0x4cf
  let mut v84: u8; // stack - 0x4c8
  let mut v85: [u8; 7]; // stack - 0x4c7
  let mut v86: u8; // stack - 0x4c0
  let mut v87: [u8; 7]; // stack - 0x4bf
  let mut v88: u8; // stack - 0x4b8
  let mut v89: [u8; 7]; // stack - 0x4b7
  let mut v90: u8; // stack - 0x4b0
  let mut v91: [u8; 7]; // stack - 0x4af
  let mut v92: [u8; 7]; // stack - 0x4a7
  let mut v93: u8; // stack - 0x4a0
  let mut v94: [u8; 7]; // stack - 0x49f
  let mut v95: u8; // stack - 0x498
  let mut v96: [u8; 7]; // stack - 0x497
  let mut v97: u8; // stack - 0x490
  let mut v98: [u8; 7]; // stack - 0x48f
  let mut v99: u8; // stack - 0x488
  let mut v100: [u8; 7]; // stack - 0x487
  let mut v101: u8; // stack - 0x480
  let mut v102: [u8; 7]; // stack - 0x47f
  let mut v103: u8; // stack - 0x478
  let mut v104: [u8; 7]; // stack - 0x477
  let mut v105: u8; // stack - 0x470
  let mut v106: [u8; 7]; // stack - 0x46f | stack - 0x867
  let mut v107: u8; // stack - 0x468 | stack - 0x860
  let mut v108: [u8; 7]; // stack - 0x467 | stack - 0x85f
  let mut v109: u64; // q0 | stack - 0x460 | stack - 0x858 | x8
  let mut v110: u64; // q0 | stack - 0x128
  let mut v111: u8; // stack - 0x11f | w8
  let mut v112: u8; // stack - 0x11e | w8
  let mut v113: u8; // stack - 0x11d | w8
  let mut v114: u8; // stack - 0x11c | w8
  let mut v115: u8; // stack - 0x11b | w8
  let mut v116: u8; // stack - 0x11a | w8
  let mut v117: u8; // stack - 0x119 | w8
  let mut v118: u8; // stack - 0x118 | w8
  let mut v119: u8; // stack - 0x117 | w8
  let mut v120: u8; // stack - 0x116 | w8
  let mut v121: u8; // stack - 0x115 | w8
  let mut v122: u8; // stack - 0x114 | w8
  let mut v123: u8; // stack - 0x113 | w8
  let mut v124: u8; // stack - 0x112 | w8
  let mut v125: u8; // stack - 0x111 | w8
  let mut v126: [u8; 16]; // q0 | stack - 0x100 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x23
  let mut v127: [u8; 16]; // q0 | stack - 0x100 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0
  let mut v128: [u8; 16]; // q0 | stack - 0x100 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0
  let mut v129: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | stack - 0xb8 | w21 | w8
  let mut v130: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  let mut v131: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  
  v47 = a2[0x16];
  v3 = a2[0x17];
  __RINvNvNtNtCsfbAOClE9wf8_6base646engine6Engine6decode5innerNtNtB6_15general_purpose14GeneralPurposeECse8sEpx4w0MC_14delta_settings(&mut v18,0x1086b72a9,v3,a2[0x18]);
  if v47 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v47,1);
  }
  v2 = v56;
  v14 = v18;
  if v18 == 0xffffffffffffffff as *mut u64 {
    *(&mut a0[1] as *mut u8) = 4;
    *a0 = 0xffffffffffffffff;
    /* kuna: unstructured goto to label_104abc664 */ panic!("kuna: unstructured goto to label_104abc664");
  }
  v11 = CONCAT71(v55,v54) as *mut u8;
  if 0x1d <= v56 { // branch-flip
    if *v11 != 0x1 { // branch-flip
      *(&mut a0[1] as *mut u8) = 5;
      *a0 = 0xffffffffffffffff;
      v18 = v19;
      v54 = v77;
      v55 = v78;
      v56 = v79;
      v57 = v80;
      v71 = v106;
      v72 = v107;
      v73 = v108;
      v74 = v109;
    }
    else {
      __RNvNtNtCs3SXkDqVsawY_3aes4soft8fixslice19aes256_key_schedule(&mut v19,a3);
      v21._0_16_ = ZEXT816(0);
      v126._0_16_ = v21._0_16_;
      v127._0_16_ = v21._0_16_;
      v128._0_16_ = v21._0_16_;
      __RNvNtNtCs3SXkDqVsawY_3aes4soft8fixslice14aes256_encrypt(&mut v20,&mut v19,v21);
      v50 = (CONCAT14(v20._1_1_,CONCAT12(v20._1_1_,(v20 as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff) as u64;
      v48 = (v50 & 0xffffffff) >> 7;
      v9 = CONCAT14(v26._5_1_,CONCAT12(v26._5_1_,v26._4_1_ as u16) as u32);
      v8 = CONCAT14(v26._7_1_,v26._6_1_ as u32);
      v49 = v26._7_1_ as u64;
      v5 = v26._5_1_ as u64;
      v53 = (CONCAT14(v26._1_1_,CONCAT12(v26._1_1_,(v26 as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff) as u64;
      v10 = CONCAT14(v26._3_1_,v26._2_1_ as u32);
      v6 = v26._3_1_ as u64;
      v7 = v26._1_1_ as u64;
      v50 <<= 0x38;
      v26 = ((v53 & 0xff) >> 7 | (v50 | (v20._1_1_ as u64) << 0x30 | (CONCAT14(v20._3_1_,v20._2_1_ as u32) as u64) << 0x28 | (v20._3_1_ as u64) << 0x20 | ((CONCAT14(v20._5_1_,CONCAT12(v20._5_1_,v20._4_1_ as u16) as u32) as [u8; 6] & 0xffff0000ffff) as u64 & 0xffffffff) << 0x18 | (v20._5_1_ as u64) << 0x10 | (CONCAT14(v20._7_1_,v20._6_1_ as u32) as u64 & 0xffffffff) << 8 | v20._7_1_ as u64) << 1) ^ (v50 & 0x8000000000000000 | v48 << 0x3e | v48 << 0x39);
      v20 = (v48 ^ (v53 << 0x38 | v7 << 0x30 | (v10 as u64) << 0x28 | v6 << 0x20 | ((v9 as [u8; 6] & 0xffff0000ffff) as u64 & 0xffffffff) << 0x18 | v5 << 0x10 | (v8 as u64 & 0xffffffff) << 8 | v49) << 1) as *mut *mut u64;
      __RNvMNtNtCsd87sKdIttKO_7polyval7backend4softNtB2_7Polyval19new_with_init_block(v22,&mut v20,0,0);
      memcpy(&mut v18,&mut v19,0x3c0);
      v52 = &mut v2[-0xd];
      v79 = (a1 + 0x18) as *mut u8;
      v19 = 0x1086b73ec as *mut u64;
      v78 = 0x106d37c;
      v77 = 0xb4;
      v81 = 0x104abe3;
      v80 = 0xec;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v23,0x1093eea5a,&mut v19);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(&mut v2[-0xd],1) as *mut u8;
      if v46 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v52);
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b727e,0x2b,v29,0x109879cf0,0x109879d30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v21._8_8_ = v46 as u64;
      v21._0_8_ = v52 as u64;
      v13._8_8_ = 0;
      v13._0_8_ = v126._8_8_;
      v126._0_16_ = v13._0_16_ << 0x40;
      memcpy(v46,&mut v11[0xd],&mut v2[-0xd] as u64);
      v126._0_8_ = v52 as u64;
      if (0x100000002e <= v2 || (0x1000000001 <= v76)) {
// label_104abc730:
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21._8_8_,v52,1);
// label_104abc740:
        *(&mut a0[1] as *mut u8) = 6;
        *a0 = 0xffffffffffffffff;
        v18 = v19;
        v54 = v77;
        v55 = v78;
        v56 = v79;
        v57 = v80;
        v71 = v106;
        v72 = v107;
        v73 = v108;
        v74 = v109;
        if v23 == 0 {
          /* kuna: unstructured goto to label_104abc764 */ panic!("kuna: unstructured goto to label_104abc764");
        }
      }
      else {
        v52 = &mut v2[-0x1d];
        v1 = &mut v46[&mut v2[-0x1d] as i64];
        v49 = *(&mut v11[1] as *mut u64);
        v20 = *(&mut v11[1] as *mut *mut *mut u64);
        v4 = *(&mut v11[9] as *mut u32);
        v129._0_16_ = ZEXT816(0);
        v26 = CONCAT44(0x1000000,v4);
        v130._0_16_ = v129._0_16_;
        v131._0_16_ = v129._0_16_;
        __RNvNtNtCs3SXkDqVsawY_3aes4soft8fixslice14aes256_encrypt(&mut v19,&mut v18,&mut v20);
        v110 = CONCAT71(v78,v77);
        v25 = v19;
        v20 = &mut v18;
        v129._4_8_ = 0x100000001;
        v129._0_4_ = v4;
        v26 = v49;
        __RNvMs4_Cs8W5l2mbgDOq_7aes_gcmINtB5_6AesGcmNtNtCs3SXkDqVsawY_3aes4soft6Aes256INtNtCsizdJzsJVB6n_7typenum4uint4UIntIB1d_IB1d_IB1d_NtB1f_5UTermNtNtB1h_3bit2B1EB2e_ENtB2g_2B0EB2z_EE11compute_tagCse8sEpx4w0MC_14delta_settings(&mut v24,&mut v18,&mut v25,v75,v76,v46,&mut v2[-0x1d]);
        v30 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v24 == *v1);
        v31 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v111 == v1[1]);
        v32 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v112 == v1[2]);
        v33 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v113 == v1[3]);
        v34 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v114 == v1[4]);
        v35 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v115 == v1[5]);
        v36 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v116 == v1[6]);
        v37 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v117 == v1[7]);
        v38 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v118 == v1[8]);
        v39 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v119 == v1[9]);
        v40 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v120 == v1[10]);
        v41 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v121 == v1[0xb]);
        v42 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v122 == v1[0xc]);
        v43 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v123 == v1[0xd]);
        v44 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v124 == v1[0xe]);
        v45 = __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v125 == v1[0xf]);
        if __RINvCs7N2aJUD6mQY_6subtle9black_boxhECs1XZSw5WmdJ5_6rustls(v30 & v31 & v32 & v33 & v34 & v35 & v36 & v37 & v38 & v39 & v40 & v41 & v42 & v43 & v44 & v45 & 1) & 0xff == 0 {
          v52 = v21._0_8_ as *mut u8;
          if v21._0_8_ as *mut u8 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_104abc730 */ panic!("kuna: unstructured goto to label_104abc730");
          }
          /* kuna: unstructured goto to label_104abc740 */ panic!("kuna: unstructured goto to label_104abc740");
        }
        v51 = (&mut v2[-0xd] as u64 & 0xf) as *mut u8;
        if (v51 != core::ptr::null_mut__ && ((((!v129._8_4_ as u32) as u64) as *mut u8) <= v51)) {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x1086b727e,0x2b,v29,0x109879cf0,0x109879d30);
        }
        if 0x2e <= v2 { // branch-flip
          v2 = &mut v46[v52 as u64 & 0x1ffffffff0];
          v78 = ((v46 as u64) >> 8) as [u8; 7];
          v77 = SUB81(v46,0);
          v79 = v46;
          v81 = ((v52 as u64) >> 0xc) as [u8; 7];
          v80 = ((v52 as u64) >> 4) as u8;
          v19 = &mut v26;
          __RINvXNtCsdPXeLqAA1ym_6cipher5blockRNtNtCs3SXkDqVsawY_3aes4soft6Aes256NtB3_15BlockEncryptMut24encrypt_with_backend_mutINtNtCsfvcv1LV7Gpv_3ctr7backend7ClosureNtNtNtB1W_7flavors5ctr327Ctr32BEINtNtCsizdJzsJVB6n_7typenum4uint4UIntIB31_IB31_IB31_IB31_NtB33_5UTermNtNtB35_3bit2B1ENtB49_2B0EB4n_EB4n_EB4n_EINtNtB5_11stream_core14ApplyBlocksCtxB30_EEECse8sEpx4w0MC_14delta_settings(&mut v20,&mut v19);
          v46 = v2;
        }
        else {
          v51 = v52;
        }
        if v51 != core::ptr::null_mut__ {
          v49 = 0;
          if v51 <= (0xf as *mut u8) {
            v49 = 0x10 - v51 as i64;
          }
          bzero(&mut v27[v51 as i64],v49);
          memcpy(v27,v46,v51 as u64);
          v78 = ((v27 as u64) >> 8) as [u8; 7];
          v77 = SUB81(v27,0);
          v81 = 0;
          v80 = 1;
          v19 = &mut v26;
          v79 = v27;
          __RINvXNtCsdPXeLqAA1ym_6cipher5blockRNtNtCs3SXkDqVsawY_3aes4soft6Aes256NtB3_15BlockEncryptMut24encrypt_with_backend_mutINtNtCsfvcv1LV7Gpv_3ctr7backend7ClosureNtNtNtB1W_7flavors5ctr327Ctr32BEINtNtCsizdJzsJVB6n_7typenum4uint4UIntIB31_IB31_IB31_IB31_NtB33_5UTermNtNtB35_3bit2B1ENtB49_2B0EB4n_EB4n_EB4n_EINtNtB5_11stream_core14ApplyBlocksCtxB30_EEECse8sEpx4w0MC_14delta_settings(&mut v20,&mut v19);
          memcpy(v46,v27,v51 as u64);
        }
        __RNvXs3_CsQfYA1epMbN_4aeadINtNtCshxvaOLs88l5_5alloc3vec3VechENtB5_6Buffer8truncate(v21,v52);
        v15 = v21._0_8_;
        if v21._0_8_ == -1 {
          /* kuna: unstructured goto to label_104abc740 */ panic!("kuna: unstructured goto to label_104abc740");
        }
        v16 = v21._8_8_;
        v17 = v126._0_8_;
        if v23 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v23,1);
        }
        v20 = v16 as *mut *mut u64;
        v26 = v17;
        v129._0_16_ = ZEXT816(0);
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCse8sEpx4w0MC_14delta_settings15encrypted_cache22CachedSettingsDocumentEB19_(&mut v18,&mut v20);
        if v18 != 0xffffffffffffffff as *mut u64 { // branch-flip
          v97 = ((v66 as u64) >> 0x38) as u8;
          v96 = v66 as [u8; 7];
          v99 = ((v67 as u64) >> 0x38) as u8;
          v98 = v67 as [u8; 7];
          v101 = ((v68 as u64) >> 0x38) as u8;
          v100 = v68 as [u8; 7];
          v103 = ((v69 as u64) >> 0x38) as u8;
          v102 = v69 as [u8; 7];
          v105 = ((v70 as u64) >> 0x38) as u8;
          v104 = v70 as [u8; 7];
          v106 = v71;
          v108 = v73;
          v107 = v72;
          v109 = v74;
          v82 = ((v58 as u64) >> 0x38) as u8;
          v81 = v58 as [u8; 7];
          v84 = ((v59 as u64) >> 0x38) as u8;
          v83 = v59 as [u8; 7];
          v86 = ((v60 as u64) >> 0x38) as u8;
          v85 = v60 as [u8; 7];
          v88 = ((v61 as u64) >> 0x38) as u8;
          v87 = v61 as [u8; 7];
          v90 = ((v62 as u64) >> 0x38) as u8;
          v89 = v62 as [u8; 7];
          v28 = ((v63 as u64) >> 0x38) as u8;
          v91 = v63 as [u8; 7];
          v93 = ((v64 as u64) >> 0x38) as u8;
          v92 = v64 as [u8; 7];
          v95 = ((v65 as u64) >> 0x38) as u8;
          v94 = v65 as [u8; 7];
          v80 = v57;
          v79 = v56;
          v78 = v55;
          v19 = v18;
          v77 = v54;
          v47 = CONCAT71(v92,v28);
          if (0 <= (v18 as i64) && (-1 <= v47)) {
            a0[0xc] = CONCAT71(v98,v97);
            a0[0xd] = CONCAT71(v100,v99);
            a0[0xe] = CONCAT71(v102,v101);
            a0[0xf] = CONCAT71(v104,v103);
            a0[0x10] = CONCAT71(v71,v105);
            a0[0x11] = CONCAT71(v73,v72);
            a0[0x12] = v74;
            a0[4] = CONCAT71(v83,v82);
            a0[5] = CONCAT71(v85,v84);
            a0[6] = CONCAT71(v87,v86);
            a0[7] = CONCAT71(v89,v88);
            a0[8] = CONCAT71(v91,v90);
            a0[9] = CONCAT71(v92,v28);
            a0[10] = CONCAT71(v94,v93);
            a0[0xb] = CONCAT71(v96,v95);
            *a0 = v18 as u64;
            a0[1] = CONCAT71(v55,v54);
            a0[2] = v56 as u64;
            a0[3] = CONCAT71(v81,v57);
          }
          else {
            *(&mut a0[1] as *mut u8) = 4;
            *a0 = 0xffffffffffffffff;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v19);
            v18 = v19;
            v54 = v77;
            v55 = v78;
            v56 = v79;
            v57 = v80;
            v71 = v106;
            v72 = v107;
            v73 = v108;
            v74 = v109;
            if v47 != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECse8sEpx4w0MC_14delta_settings(&mut v28);
              v18 = v19;
              v54 = v77;
              v55 = v78;
              v56 = v79;
              v57 = v80;
              v71 = v106;
              v72 = v107;
              v73 = v108;
              v74 = v109;
            }
          }
        }
        else {
          v12 = CONCAT71(v55,v54) as *mut i64;
          if *v12 != 1 { // branch-flip
            if (*v12 == 0 && (v12[2] != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
            }
          }
          else {
            v49 = v12[1] & 3;
            if (2 <= v49 - 2 && (v49 != 0)) {
              v26 = v12[1] - 1;
              v20 = CONCAT71(v20._1_7_,3) as *mut *mut u64;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v26);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x28,8);
          *(&mut a0[1] as *mut u8) = 4;
          *a0 = 0xffffffffffffffff;
          v18 = v19;
          v54 = v77;
          v55 = v78;
          v56 = v79;
          v57 = v80;
          v71 = v106;
          v72 = v107;
          v73 = v108;
          v74 = v109;
        }
        if v15 == 0 {
          /* kuna: unstructured goto to label_104abc764 */ panic!("kuna: unstructured goto to label_104abc764");
        }
        v75 = v16 as *mut *mut u64;
        v23 = v15;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v23,1);
      v18 = v19;
      v54 = v77;
      v55 = v78;
      v56 = v79;
      v57 = v80;
      v71 = v106;
      v72 = v107;
      v73 = v108;
      v74 = v109;
    }
  }
  else {
    *(&mut a0[1] as *mut u8) = 4;
    *a0 = 0xffffffffffffffff;
    v18 = v19;
    v54 = v77;
    v55 = v78;
    v56 = v79;
    v57 = v80;
    v71 = v106;
    v72 = v107;
    v73 = v108;
    v74 = v109;
  }
// label_104abc764:
  v109 = v74;
  v108 = v73;
  v107 = v72;
  v106 = v71;
  v80 = v57;
  v79 = v56;
  v78 = v55;
  v77 = v54;
  v19 = v18;
  if v14 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v14,1);
  }
// label_104abc664:
  if *a2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],*a2,1);
  }
  if a2[3] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[4],a2[3],1);
  }
  v47 = a2[6];
  if (v47 != -1 && (v47 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[7],v47,1);
  }
  v47 = a2[9];
  if (v47 != -1 && (v47 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[10],v47,1);
  }
  v47 = a2[0xc];
  if (v47 != -1 && (v47 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[0xd],v47,1);
  }
  v47 = a2[0xf];
  if (v47 != -1 && (v47 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[0x10],v47,1);
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abc9f0; symbol: __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache15associated_data
// Demangled: <delta_settings::encrypted_cache::SettingsCache>::associated_data
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache15associated_data(mut a0: i64)
{
  let mut v1: u64; // stack - 0x30
  let mut v2: *mut *const (); // stack - 0x28
  let mut v3: i64; // stack - 0x20 | x9
  let mut v4: *mut *const (); // stack - 0x18
  
  v3 = a0 + 0x18;
  v1 = 0x1086b73ec;
  v2 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
  v4 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x1093eea5a,&mut v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abca3c; symbol: __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache17load_startup_file
// Demangled: <delta_settings::encrypted_cache::SettingsCache>::load_startup_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache17load_startup_file(mut a0: *mut i64, mut a1: u64, mut a2: *mut i64, mut a3: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x120 | x21
  let mut v2: *mut i64; // x0 | x22
  let mut v3: [u8; 16]; // q0 | stack - 0x1a7 | stack - 0x1af | stack - 0xe7
  let mut v4: u8; // stack - 0x1e0 | w23
  let mut v5: i64; // stack - 0x1e8 | x22 | x8
  let mut v6: i64; // stack - 0x120 | stack - 0x1e8 | x21 | x8
  let mut v7: u8; // stack - 0x118 | stack - 0x1e0 | w9
  let mut v8: u64; // stack - 0x118 | stack - 0x1e8 | x22 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x20 | x8
  let mut v11: u8; // stack - 0x1e0 | w23 | w9
  let mut v12: [u8; 7]; // stack - 0x1df
  let mut v13: u8; // stack - 0x1d8
  let mut v14: u64; // q0 | q2 | stack - 0x10f | stack - 0x118 | stack - 0x1d7
  let mut v15: u64; // d0 | d1 | stack - 0x107 | stack - 0x110 | stack - 0x1cf
  let mut v16: u64; // q0 | q1 | stack - 0x108 | stack - 0x1c7 | stack - 0xff
  let mut v17: u64; // d0 | d2 | stack - 0x100 | stack - 0x1bf | stack - 0xf7
  let mut v18: u64; // q0 | q2 | stack - 0x1b7 | stack - 0xef | stack - 0xf8
  let mut v19: u64; // d3 | stack - 0x1af | stack - 0xf0
  let mut v20: u64; // q3 | stack - 0x1a7 | stack - 0xe8
  let mut v21: u64; // d0 | d1 | d2 | stack - 0x19f | stack - 0xd7 | stack - 0xe0
  let mut v22: u64; // q0 | q1 | q2 | stack - 0x197 | stack - 0xcf | stack - 0xd8
  let mut v23: u64; // d0 | stack - 0x18f | stack - 0xc7 | stack - 0xd0
  let mut v24: u64; // q0 | stack - 0x187 | stack - 0xbf | stack - 0xc8
  let mut v25: u64; // d0 | d1 | stack - 0x17f | stack - 0xb7 | stack - 0xc0
  let mut v26: u64; // q0 | q1 | stack - 0x177 | stack - 0xaf | stack - 0xb8
  let mut v27: u64; // d0 | d2 | stack - 0x16f | stack - 0xa7 | stack - 0xb0
  let mut v28: [u8; 7]; // stack - 0x167
  let mut v29: u8; // stack - 0x160 | stack - 0xa1
  let mut v30: [u8; 7]; // stack - 0x15f
  let mut v31: u8; // stack - 0x158
  let mut v32: [u8; 7]; // stack - 0x157
  let mut v33: u64; // d0 | stack - 0x14f
  let mut v34: u64; // q0 | stack - 0x147
  let mut v35: u64; // d0 | stack - 0x13f
  let mut v36: [u8; 7]; // stack - 0x137
  let mut v37: u8; // stack - 0x130
  let mut v38: [u8; 7]; // stack - 0x12f
  let mut v39: u64; // q0 | stack - 0x128
  let mut v40: [u8; 7]; // stack - 0x117 | stack - 0x1df
  let mut v41: u8; // stack - 0x110 | stack - 0x1d8
  let mut v42: [u8; 7]; // stack - 0x10f
  let mut v43: u8; // stack - 0x108
  let mut v44: [u8; 7]; // stack - 0x107
  let mut v45: u8; // stack - 0x100
  let mut v46: [u8; 7]; // stack - 0xff
  let mut v47: u8; // stack - 0xf8
  let mut v48: [u8; 7]; // stack - 0xf7
  let mut v49: u8; // stack - 0xf0
  let mut v50: [u8; 7]; // stack - 0xef
  let mut v51: u8; // stack - 0xe8
  let mut v52: [u8; 7]; // stack - 0xe7
  let mut v53: u64; // stack - 0xe0
  let mut v54: u8; // stack - 0xd8
  let mut v55: [u8; 7]; // stack - 0xd7
  let mut v56: u8; // stack - 0xd0
  let mut v57: [u8; 7]; // stack - 0xcf
  let mut v58: u8; // stack - 0xc8
  let mut v59: [u8; 7]; // stack - 0xc7
  let mut v60: u8; // stack - 0xc0
  let mut v61: [u8; 7]; // stack - 0xbf
  let mut v62: u8; // stack - 0xb8
  let mut v63: [u8; 7]; // stack - 0xb7
  let mut v64: u8; // stack - 0xb0
  let mut v65: [u8; 7]; // stack - 0xaf
  let mut v66: u8; // stack - 0xa8
  let mut v67: [u8; 6]; // stack - 0xa7
  let mut v68: u8; // stack - 0xa1
  let mut v69: u8; // stack - 0xa0
  let mut v70: [u8; 6]; // stack - 0x9f
  let mut v71: u16; // stack - 0x99
  let mut v72: [u8; 6]; // stack - 0x97
  let mut v73: u16; // stack - 0x91
  let mut v74: u64; // d0 | stack - 0x14f | stack - 0x87
  let mut v75: u64; // q0 | stack - 0x147 | stack - 0x7f
  let mut v76: u64; // d0 | stack - 0x13f | stack - 0x77
  let mut v77: [u8; 7]; // stack - 0x137 | stack - 0x6f
  let mut v78: u8; // stack - 0x130 | stack - 0x68
  let mut v79: [u8; 7]; // stack - 0x12f | stack - 0x67
  let mut v80: u64; // q0 | stack - 0x128 | stack - 0x60
  
  v10 = *a2;
  if v10 != -1 { // branch-flip
    v1 = a2[1];
    v40 = ((a2[2] as u64) >> 8) as [u8; 7];
    v7 = a2[2] as u8;
    v42 = 0;
    v41 = 0;
    v44 = 0;
    v43 = 0;
    v6 = v1;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCse8sEpx4w0MC_14delta_settings15encrypted_cache14StoredSettingsEB19_(&mut v5,&mut v6);
    if v5 != -1 { // branch-flip
      v73 = (CONCAT17(v31,v30) >> 0x30) as u16;
      v72 = v30 as [u8; 6];
      v74 = v33;
      v75 = v34;
      v76 = v35;
      v77 = v36;
      v79 = v38;
      v78 = v37;
      v80 = v39;
      v56 = ((v21 as u64) >> 0x38) as u8;
      v55 = v21 as [u8; 7];
      v58 = ((v22 as u64) >> 0x38) as u8;
      v57 = v22 as [u8; 7];
      v60 = ((v23 as u64) >> 0x38) as u8;
      v59 = v23 as [u8; 7];
      v62 = ((v24 as u64) >> 0x38) as u8;
      v61 = v24 as [u8; 7];
      v64 = ((v25 as u64) >> 0x38) as u8;
      v63 = v25 as [u8; 7];
      v66 = ((v26 as u64) >> 0x38) as u8;
      v65 = v26 as [u8; 7];
      v69 = ((v27 as u64) >> 0x38) as u8;
      v68 = ((v27 as u64) >> 0x30) as u8;
      v67 = v27 as [u8; 6];
      v71 = (CONCAT17(v29,v28) >> 0x30) as u16;
      v70 = v28 as [u8; 6];
      v41 = v13;
      v40 = v12;
      v43 = ((v14 as u64) >> 0x38) as u8;
      v42 = v14 as [u8; 7];
      v45 = ((v15 as u64) >> 0x38) as u8;
      v44 = v15 as [u8; 7];
      v47 = ((v16 as u64) >> 0x38) as u8;
      v46 = v16 as [u8; 7];
      v49 = ((v17 as u64) >> 0x38) as u8;
      v48 = v17 as [u8; 7];
      v51 = ((v18 as u64) >> 0x38) as u8;
      v50 = v18 as [u8; 7];
      v3._8_8_ = v20;
      v3._0_8_ = v19;
      v54 = ((v20 as u64) >> 0x38) as u8;
      v53 = SUB168(v3._0_16_,7);
      v52 = v19 as [u8; 7];
      v6 = v5;
      v7 = v11;
      __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache12decrypt_file(&mut v5,a1,&mut v6,a3);
      v8 = v5;
      v4 = v11;
    }
    else {
      v2 = CONCAT71(v12,v11) as *mut i64;
      if *v2 != 1 { // branch-flip
        if (*v2 == 0 && (v2[2] != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2[1],v2[2],1);
        }
      }
      else {
        v9 = v2[1] & 3;
        if 2 <= v9 - 2 && v9 != 0 {
          v8 = v2[1] - 1;
          v40 = (v8 >> 8) as [u8; 7];
          v7 = v8 as u8;
          v6 = CONCAT71(v6._1_7_,3);
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v7);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,0x28,8);
      v8 = -1;
      v4 = 4;
    }
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v10,1);
    }
    v70 = ((v30 as [u8; 7]) >> 8) as [u8; 6];
    v69 = v30 as u8;
    v72 = ((v32 as [u8; 7]) >> 8) as [u8; 6];
    v71 = CONCAT71(v32,v31) as u16;
    if v8 != -1 {
      *((a0 as i64 + 0x59) as *mut u64) = v23;
      *((a0 as i64 + 0x61) as *mut u64) = v24;
      *((a0 as i64 + 0x69) as *mut u64) = v25;
      *((a0 as i64 + 0x71) as *mut u64) = v26;
      *((a0 as i64 + 0x79) as *mut u64) = v27;
      *((a0 as i64 + 0x81) as *mut u64) = CONCAT17(v29,v28);
      a0[0x11] = CONCAT62(v70,CONCAT11(v69,v29));
      a0[0x12] = CONCAT62(v72,v71);
      *((a0 as i64 + 0x19) as *mut u64) = v15;
      *((a0 as i64 + 0x21) as *mut u64) = v16;
      *((a0 as i64 + 0x29) as *mut u64) = v17;
      *((a0 as i64 + 0x31) as *mut u64) = v18;
      *((a0 as i64 + 0x39) as *mut u64) = v19;
      *((a0 as i64 + 0x41) as *mut u64) = v20;
      *((a0 as i64 + 0x49) as *mut u64) = v21;
      *((a0 as i64 + 0x51) as *mut u64) = v22;
      *((a0 as i64 + 9) as *mut u64) = CONCAT17(v13,v12);
      *((a0 as i64 + 0x11) as *mut u64) = v14;
      *a0 = v8;
      *(&mut a0[1] as *mut u8) = v4;
      return;
    }
    *(&mut a0[1] as *mut u8) = v4;
    v10 = -2;
  }
  else {
    v10 = -1;
  }
  *a0 = v10;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abcc78; symbol: __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache17read_startup_file
// Demangled: <delta_settings::encrypted_cache::SettingsCache>::read_startup_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache17read_startup_file(mut a0: *mut u64, mut a1: *mut ()) // return-dupe x2
{
  let mut v1: *mut i64; // x0 | x21
  let mut v2: u64; // stack - 0x68 | x0 | x20
  let mut v3: u64; // stack - 0x138 | x1 | x8
  let mut v4: u64; // stack - 0x68 | stack - 0x70 | x0 | x1 | x20 | x22
  let mut v5: i64; // stack - 0x48 | x8
  let mut v6: u64; // stack - 0x60 | stack - 0x68 | x0 | x20 | x23 | x8
  let mut v7: u32; // w0 | w8
  let mut v8: u8; // w10 | w11 | w9
  let mut v9: u64; // stack - 0x68 | stack - 0x80 | x0 | x20 | x21 | x9
  let mut v10: u8; // w10 | w11 | w12 | w20 | w9
  let mut v11: u64; // stack - 0x60 | x0 | x22 | x23
  let mut v12: u64; // stack - 0x138 | stack - 0x70 | stack - 0x88 | x1 | x22 | x23
  let mut v13: u8; // stack - 0x130 | w10
  let mut v14: [u8; 7]; // stack - 0x12f
  let mut v15: u8; // stack - 0x128
  let mut v16: [u8; 7]; // stack - 0x127
  let mut v17: u8; // stack - 0x120
  let mut v18: u64; // d0 | stack - 0x11f
  let mut v19: u64; // q0 | stack - 0x117
  let mut v20: [u8; 16]; // q0 | stack - 0x10f
  let mut v21: u64; // d0 | stack - 0xff
  let mut v22: u64; // q0 | stack - 0xf7
  let mut v23: u64; // d0 | stack - 0xef
  let mut v24: u64; // q0 | stack - 0xe7
  let mut v25: u64; // d0 | stack - 0xdf
  let mut v26: u64; // q0 | stack - 0xd7
  let mut v27: u64; // d0 | stack - 0xcf
  let mut v28: u64; // q0 | stack - 0xc7
  let mut v29: u64; // d0 | stack - 0xbf
  let mut v30: u64; // q0 | stack - 0xb7
  let mut v31: u64; // d0 | stack - 0xaf
  let mut v32: u64; // q0 | stack - 0xa7
  let mut v33: u64; // d0 | stack - 0x9f
  let mut v34: [u8; 7]; // stack - 0x97
  let mut v35: u8; // stack - 0x90
  let mut v36: [u8; 7]; // stack - 0x8f
  let mut v37: u64; // stack - 0x88 | x1
  let mut v38: u64; // stack - 0x80 | x0
  let mut v39: u64; // stack - 0x60 | x23
  let mut v40: u64; // stack - 0x58
  let mut v41: u8; // stack - 0x50
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v3,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64),_settings_json_,0xd);
  v9 = CONCAT71(v14,v13);
  __RNvNvNtCs82bWklYMk3w_3std2fs4read5inner(&mut v4,v9,CONCAT71(v16,v15));
  v2 = v6;
  v12 = v4;
  if v4 != 0xffffffffffffffff {
    v11 = v39;
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
    }
    v4 = v6;
    v6 = v39;
    v39 = 0;
    v40 = 0;
    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtNtCse8sEpx4w0MC_14delta_settings15encrypted_cache14StoredSettingsEB19_(&mut v3,&mut v4);
    if v3 != 0xffffffffffffffff { // branch-flip
      *((a0 as i64 + 0x79) as *mut u64) = v29;
      *((a0 as i64 + 0x81) as *mut u64) = v30;
      *((a0 as i64 + 0x89) as *mut u64) = v31;
      *((a0 as i64 + 0x91) as *mut u64) = v32;
      *((a0 as i64 + 0x99) as *mut u64) = v33;
      *((a0 as i64 + 0xa1) as *mut u64) = CONCAT17(v35,v34);
      *((a0 as i64 + 0x39) as *mut u64) = v21;
      *((a0 as i64 + 0x41) as *mut u64) = v22;
      *((a0 as i64 + 0x49) as *mut u64) = v23;
      *((a0 as i64 + 0x51) as *mut u64) = v24;
      *((a0 as i64 + 0x59) as *mut u64) = v25;
      *((a0 as i64 + 0x61) as *mut u64) = v26;
      *((a0 as i64 + 0x69) as *mut u64) = v27;
      *((a0 as i64 + 0x71) as *mut u64) = v28;
      *((a0 as i64 + 9) as *mut u64) = CONCAT17(v15,v14);
      *((a0 as i64 + 0x11) as *mut u64) = CONCAT17(v17,v16);
      *((a0 as i64 + 0x19) as *mut u64) = v18;
      *((a0 as i64 + 0x21) as *mut u64) = v19;
      *((a0 as i64 + 0x29) as *mut [u8; 16]) = v20._0_16_;
      *a0 = v3;
      *(&mut a0[1] as *mut u8) = v13;
      a0[0x15] = CONCAT71(v36,v35);
      a0[0x16] = v12;
      a0[0x17] = v2;
      a0[0x18] = v11;
      v9 = v38;
      v12 = v37;
      if v37 == 0 {
        return;
      }
    }
    else {
      v1 = CONCAT71(v14,v13) as *mut i64;
      if *v1 != 1 { // branch-flip
        if (*v1 == 0 && (v1[2] != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[1],v1[2],1);
        }
      }
      else {
        v9 = v1[1] & 3;
        if 2 <= v9 - 2 && v9 != 0 {
          v6 = v1[1] - 1;
          v4 = CONCAT71(v4._1_7_,3);
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,0x28,8);
      *(&mut a0[1] as *mut u8) = 4;
      *a0 = 0xfffffffffffffffe;
      if v12 == 0 {
        return;
      }
      v9 = v2;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12,1); // return-dupe
    return;
  }
  v12 = v6 & 3;
  if 2 <= v12 { // branch-flip
    if v12 != 2 { // branch-flip
      v11 = v6 >> 0x20;
    }
    else {
      v11 = v6 >> 0x20;
      v11 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v11);
    }
    if v11 & 0xff == 0 {
      /* kuna: unstructured goto to label_104abcd98 */ panic!("kuna: unstructured goto to label_104abcd98");
    }
// label_104abce48:
    if 2 <= v12 { // branch-flip
      if v12 != 3 { // branch-flip
        v7 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v2 >> 0x20);
// label_104abcf3c:
        v7 &= 0xff;
        v8 = 7;
        if v7 != 0x24 {
          v8 = 3;
        }
      }
      else {
        v7 = (v2 >> 0x20) as u32 & 0xff;
        v8 = 7;
        if v7 != 0x24 {
          v8 = 3;
        }
      }
      v10 = 4;
      if v7 != 0x15 {
        v10 = v8;
      }
    }
    else {
      if v12 == 0 {
        v7 = *((v2 + 0x10) as *mut u8) as u32;
        /* kuna: unstructured goto to label_104abcf3c */ panic!("kuna: unstructured goto to label_104abcf3c");
      }
      v5 = v2 - 1;
      v8 = 7;
      if *((v2 + 0x1f) as *mut u8) != b'$' {
        v8 = 3;
      }
      v10 = 4;
      if *((v2 + 0x1f) as *mut u8) != 0x15 {
        v10 = v8;
      }
      v41 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v5);
    }
    *(&mut a0[1] as *mut u8) = v10;
    *a0 = 0xfffffffffffffffe;
  }
  else {
    if v12 != 0 {
      if *((v6 + 0x1f) as *mut u8) == b'\0' {
        /* kuna: unstructured goto to label_104abcd98 */ panic!("kuna: unstructured goto to label_104abcd98");
      }
      /* kuna: unstructured goto to label_104abce48 */ panic!("kuna: unstructured goto to label_104abce48");
    }
    if *((v6 + 0x10) as *mut u8) != b'\0' {
      /* kuna: unstructured goto to label_104abce48 */ panic!("kuna: unstructured goto to label_104abce48");
    }
// label_104abcd98:
    *a0 = 0xffffffffffffffff;
    if 2 <= v12 - 2 && v12 != 0 {
      v5 = v2 - 1;
      v41 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v5);
    }
  }
  if v3 == 0 {
    return;
  }
  v12 = v3;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abcfac; symbol: __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache3new
// Demangled: <delta_settings::encrypted_cache::SettingsCache>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB5_13SettingsCache3new(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: *mut i16, mut a4: u64) // return-dupe x5
{
  let mut v1: u64; // x0
  let mut v2: *mut u64; // stack - 0x110 | x1 | x8
  let mut v3: *mut u64; // stack - 0x110 | stack - 0xb8 | x1 | x8
  let mut v4: *mut u64; // stack - 0x110 | stack - 0x168 | x1 | x8
  let mut v5: [u8; 16]; // q0 | stack - 0x88
  let mut v6: u64; // d0 | q1 | stack - 0x70 | stack - 0xf8
  let mut v7: u8; // stack - 0x51
  let mut v8: *mut i64; // x0 | x22
  let mut v9: *mut u64; // stack - 0x168 | x1
  let mut v10: *mut i16; // x9
  let mut v11: *mut i16; // x2 | x21 | x22 | x9
  let mut v12: u64; // x10 | x21 | x23 | x3
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: u8; // stack - 0x108 | stack - 0x160 | w9
  let mut v15: [u8; 7]; // stack - 0x107 | stack - 0x15f
  let mut v16: u64; // stack - 0x158 | x1
  let mut v17: u8; // stack - 0x150 | stack - 0xf8
  let mut v18: u64; // q0 | stack - 0x137 | stack - 0xdf
  let mut v19: u64; // d0 | stack - 0x12f | stack - 0xd7
  let mut v20: [u8; 7]; // stack - 0x127 | stack - 0xcf
  let mut v21: u8; // stack - 0x120 | stack - 0xc8
  let mut v22: [u8; 7]; // stack - 0x11f | stack - 0xc7
  let mut v23: u64; // q0 | stack - 0x118 | stack - 0xc0
  let mut v24: u8; // stack - 0x108 | w9
  let mut v25: [u8; 7]; // stack - 0x107
  let mut v26: u8; // stack - 0x100
  let mut v27: [u8; 7]; // stack - 0xff
  let mut v28: u8; // stack - 0xf8
  let mut v29: [u8; 7]; // stack - 0xf7
  let mut v30: u8; // stack - 0xf0
  let mut v31: [u8; 7]; // stack - 0xef
  let mut v32: u8; // stack - 0xe8
  let mut v33: [u8; 7]; // stack - 0xe7
  let mut v34: u64; // q0 | stack - 0xdf
  let mut v35: u64; // d0 | stack - 0xd7
  let mut v36: [u8; 7]; // stack - 0xcf
  let mut v37: u8; // stack - 0xc8
  let mut v38: [u8; 7]; // stack - 0xc7
  let mut v39: u64; // q0 | stack - 0xc0
  let mut v40: u8; // stack - 0x108 | stack - 0xb0 | w9
  let mut v41: [u8; 7]; // stack - 0x107 | stack - 0xaf
  let mut v42: u8; // stack - 0x100 | stack - 0xa8
  let mut v43: [u8; 7]; // stack - 0xa7 | stack - 0xff
  let mut v44: u8; // stack - 0xa0 | stack - 0xf8
  let mut v45: u64; // stack - 0x98
  let mut v46: u8; // stack - 0x90 | stack - 0xe8
  let mut v47: [u8; 7]; // stack - 0x8f | stack - 0xe7
  let mut v48: u64; // d1 | stack - 0x100 | stack - 0x78 | x8
  let mut v49: u64; // d2 | q0 | stack - 0x68 | stack - 0xf0
  let mut v50: u64; // q2 | stack - 0x60 | stack - 0xe8 | x8
  
  if a4 != 2 { // branch-flip
    if a4 != 1 { // branch-flip
      if a4 == 0 {
// label_104abd1ac:
        *((*a0 as i64 + 8) as *mut u8) = 0;
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        return;
      }
      if 0x10 <= a4 {
        if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0,a3,a4) != 1 {
          /* kuna: unstructured goto to label_104abd074 */ panic!("kuna: unstructured goto to label_104abd074");
        }
        /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
      }
    }
    else if *(a3 as *mut u8) == b'.' {
      /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
    }
    v11 = a3;
    v12 = a4;
    loop {
      v10 = (v11 as i64 + 1) as *mut i16;
      if *(v11 as *mut u8) == b'\0' {
        /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
      }
      v12 -= 1;
      v11 = v10;
      if !(v12 != 0) {
        break;
      }
    }
  }
  else if ((*a3 == 0x2e2e || (*(a3 as *mut u8) == b'\0')) || (*((a3 as i64 + 1) as *mut u8) == b'\0')) {
    /* kuna: unstructured goto to label_104abd1ac */ panic!("kuna: unstructured goto to label_104abd1ac");
  }
// label_104abd074:
  v45 = 0;
  v3 = core::ptr::null_mut__;
  v43 = 0;
  v42 = 0;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v2,&mut v3,_https___delta_dev_settings__,0x1b);
  if v2 == 0xffffffffffffffff as *mut u64 {
    *((*a0 as i64 + 8) as *mut u8) = 0;
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    return;
  }
  v18 = v34;
  v19 = v35;
  v20 = v36;
  v22 = v38;
  v21 = v37;
  v23 = v39;
  v17 = v28;
  v16 = CONCAT71(v27,v26);
  v15 = v25;
  v4 = v2;
  v14 = v24;
  __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url17path_segments_mut(&mut v2,&mut v4);
  if v2 != 0xffffffffffffffff as *mut u64 { // branch-flip
    v42 = v26;
    v41 = v25;
    v44 = v28;
    v43 = v27;
    v45 = CONCAT71(v31,v30);
    v47 = v33;
    v46 = v32;
    v3 = v2;
    v40 = v24;
    __RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut4push(__RNvMs_NtCs3N5aYKVk5GD_3url13path_segmentsNtB4_15PathSegmentsMut12pop_if_empty(&mut v3),a3,a4);
    __RNvXNtCs3N5aYKVk5GD_3url13path_segmentsNtB2_15PathSegmentsMutNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v41,v40),v3,1);
    }
    v13 = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4path(&mut v4);
    v8 = SUB168(v13,0);
    if (10 <= SUB168(v13,8) && (*v8 == 0x676e69747465732f && *(&mut v8[1] as *mut i16) == 0x2f73)) {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(&mut v2,a1,a2);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v5,CONCAT71(v25,v24),CONCAT71(v27,v26),v8 as i64 + 10,SUB168(v13,8) - 10);
      if v2 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v25,v24),v2,1);
      }
      v1 = CONCAT71(v15,v14);
      v6 = 0;
      v49 = 1;
      v50 = 0;
      v43 = 0x600000;
      v42 = 0x20;
      v3 = &mut v6;
      v41 = 0x109879d;
      v40 = 0x78;
      if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v1,v16,&mut v3) != 0 {
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_,0x37,&mut v7,0x109879cd0,0x109879da8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v29 = ((v6 as u64) >> 8) as [u8; 7];
      v28 = v6 as u8;
      v31 = ((v49 as u64) >> 8) as [u8; 7];
      v30 = v49 as u8;
      v33 = ((v50 as u64) >> 8) as [u8; 7];
      v32 = v50 as u8;
      v27 = ((v48 as u64) >> 8) as [u8; 7];
      v26 = v48 as u8;
      *a0 = v5._0_16_;
      *(a0[1] as *mut u64) = v48;
      *(&mut a0[1][8] as *mut u64) = v6;
      *(a0[2] as *mut u64) = v49;
      *(&mut a0[2][8] as *mut u64) = v50;
      v9 = v4;
      if v4 == core::ptr::null_mut__ {
        return;
      }
    }
    else {
      *((*a0 as i64 + 8) as *mut u8) = 0;
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      v9 = v4;
      if v4 == core::ptr::null_mut__ {
        return;
      }
    }
  }
  else {
    *((*a0 as i64 + 8) as *mut u8) = 0;
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    v9 = v4;
    if v4 == core::ptr::null_mut__ {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v15,v14),v9,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abd560; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB4_12BootSettings13from_settings
// Demangled: <delta_settings::encrypted_cache::BootSettings>::from_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB4_12BootSettings13from_settings(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u32; // w23
  let mut v2: u8; // w21
  let mut v3: u8; // w22
  let mut v4: u64; // d0 | stack - 0x110
  let mut v5: u64; // d0 | stack - 0xf8
  let mut v6: i64; // stack - 0x98 | x25 | x26 | x27 | x8
  let mut v7: i64; // stack - 0x98 | x8
  let mut v8: i64; // stack - 0x98 | x25
  let mut v9: i64; // stack - 0x98 | x26
  let mut v10: i64; // stack - 0x98 | x27
  let mut v11: u8; // w28
  let mut v12: u64; // d8
  let mut v13: u64; // q0 | stack - 0x108
  let mut v14: u64; // stack - 0x100 | x9
  let mut v15: u64; // q0 | stack - 0xf0
  let mut v16: u64; // stack - 0xe8 | x9
  let mut v17: [u8; 16]; // d1 | q0 | q1 | stack - 0x88 | stack - 0x90 | stack - 0xe0
  let mut v18: [u8; 16]; // d0 | q0 | stack - 0x88 | stack - 0x90 | stack - 0xd0
  let mut v19: [u8; 16]; // d1 | q0 | q1 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  let mut v20: u64; // d0 | stack - 0x90 | stack - 0xb0
  let mut v21: u64; // q0 | stack - 0x88 | stack - 0xa8
  let mut v22: u64; // d0 | stack - 0x90
  let mut v23: u64; // q0 | stack - 0x88
  
  v2 = *((a1 as i64 + 0x1d6) as *mut u8);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,a1);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,a1 as i64 + 0x18);
  v3 = *((a1 as i64 + 0x1d9) as *mut u8);
  v12 = *((a1 as i64 + 0x1bc) as *mut u64);
  v1 = *((a1 as i64 + 0x1c4) as *mut u32);
  if *((a1 as i64 + 200) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,(a1 as i64 + 200) as *mut i64);
    v17._8_8_ = v23;
    v17._0_8_ = v22;
    v8 = v6;
    if *((a1 as i64 + 0xe0) as *mut i64) != -1 {
      /* kuna: unstructured goto to label_104abd5ec */ panic!("kuna: unstructured goto to label_104abd5ec");
    }
// label_104abd6ec:
    v9 = -1;
    if *((a1 as i64 + 0xf8) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_104abd700 */ panic!("kuna: unstructured goto to label_104abd700");
    }
// label_104abd610:
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1 as i64 + 0xf8);
    v19._8_8_ = v23;
    v19._0_8_ = v22;
    v11 = *((a1 as i64 + 0x1ca) as *mut u8);
    v7 = *((a1 as i64 + 0x228) as *mut i64);
    v10 = v6;
    if *((a1 as i64 + 0x228) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_104abd64c */ panic!("kuna: unstructured goto to label_104abd64c");
    }
  }
  else {
    v8 = -1;
    if *((a1 as i64 + 0xe0) as *mut i64) == -1 {
      /* kuna: unstructured goto to label_104abd6ec */ panic!("kuna: unstructured goto to label_104abd6ec");
    }
// label_104abd5ec:
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1 as i64 + 0xe0);
    v18._8_8_ = v23;
    v18._0_8_ = v22;
    v9 = v6;
    if *((a1 as i64 + 0xf8) as *mut i64) != -1 {
      /* kuna: unstructured goto to label_104abd610 */ panic!("kuna: unstructured goto to label_104abd610");
    }
// label_104abd700:
    v10 = -1;
    v11 = *((a1 as i64 + 0x1ca) as *mut u8);
    if *((a1 as i64 + 0x228) as *mut i64) == -1 {
      v7 = -1;
      /* kuna: unstructured goto to label_104abd64c */ panic!("kuna: unstructured goto to label_104abd64c");
    }
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1 as i64 + 0x228);
  v20 = v22;
  v21 = v23;
  v7 = v6;
// label_104abd64c:
  *((a0 as i64 + 0xa9) as *mut u8) = v2;
  *a0 = v4;
  a0[1] = v13;
  a0[2] = v14;
  a0[3] = v5;
  a0[4] = v15;
  *((a0 as i64 + 0xaa) as *mut u8) = v3;
  *((a0 as i64 + 0x9c) as *mut u64) = v12;
  *((a0 as i64 + 0xa4) as *mut u32) = v1;
  a0[5] = v16;
  a0[6] = v8;
  a0[7] = v17._0_8_;
  a0[8] = v17._8_8_;
  a0[9] = v9;
  a0[10] = v18._0_8_;
  a0[0xb] = v18._8_8_;
  a0[0xc] = v10;
  a0[0xd] = v19._0_8_;
  a0[0xe] = v19._8_8_;
  *(&mut a0[0x15] as *mut u8) = v11;
  *(&mut a0[0x13] as *mut u32) = *((a1 as i64 + 0x1b8) as *mut u32);
  a0[0x12] = *((a1 as i64 + 0x1b0) as *mut u64);
  a0[0xf] = v7;
  a0[0x10] = v20;
  a0[0x11] = v21;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abd718; symbol: __RNvMs_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB4_12BootSettings13into_settings
// Demangled: <delta_settings::encrypted_cache::BootSettings>::into_settings
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCse8sEpx4w0MC_14delta_settings15encrypted_cacheNtB4_12BootSettings13into_settings(mut a0: *mut (), mut a1: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // q0 | stack - 0x2d0 | x1
  let mut v2: u64; // stack - 0x2c0 | x8
  let mut v3: i64; // d0 | stack - 0x2b8 | x1
  let mut v4: u64; // q0 | stack - 0x2b0
  let mut v5: u64; // stack - 0x2a8 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x208 | x1
  let mut v7: u64; // stack - 0x1f8 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x1f0 | x1
  let mut v9: u64; // stack - 0x1e0 | x8
  let mut v10: i64; // d0 | stack - 0x1d8 | x1
  let mut v11: u64; // q0 | stack - 0x1d0
  let mut v12: u64; // stack - 0x1c8 | x8
  let mut v13: u64; // stack - 0x120 | x8
  let mut v14: u32; // stack - 0x118 | w8
  let mut v15: u64; // d0 | stack - 0x114
  let mut v16: u32; // stack - 0x10c | w8
  let mut v17: u8; // stack - 0x106 | w8
  let mut v18: u8; // stack - 0xfa | w8
  let mut v19: u8; // stack - 0xf7 | w8
  let mut v20: u64; // stack - 0xf0
  let mut v21: u64; // stack - 0xe8
  let mut v22: u64; // d0 | ram 0x106fe71c0 | stack - 0xe0
  let mut v23: u64; // q0 | ram 0x106fe71c8 | stack - 0xd8
  let mut v24: u64; // stack - 0xc0
  let mut v25: u64; // d0 | stack - 0xa8
  let mut v26: u64; // q0 | stack - 0xa0
  let mut v27: u64; // stack - 0x98 | x9
  let mut v28: u64; // stack - 0x90
  let mut v29: u64; // stack - 0x80
  let mut v30: u64; // stack - 0x78
  let mut v31: u64; // stack - 0x68
  let mut v32: u32; // s0 | stack - 0x60
  let mut v33: u16; // stack - 0x5c
  let mut v34: u8; // stack - 0x5a
  let mut v35: u8; // stack - 0x58
  
  __RNvXsj_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettingsNtNtCs8Mbv00yxnRz_4core7default7Default7default(v1);
  v20 = 0;
  v21 = 8;
  v22 = dat_106fe71c0;
  v23 = dat_106fe71c8;
  v24 = 0xffffffffffffffff;
  v25 = 0xffffffffffffffff;
  v28 = 0;
  v31 = 0;
  v29 = 0;
  v30 = 0;
  v32 = dat_107397d18 as u32;
  v33 = 0x101;
  v34 = 0;
  v35 = 0xff;
  v18 = a1[10][9];
  if v1._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1._8_8_,v1._0_8_,1);
  }
  v1._0_16_ = *a1;
  v2 = *(a1[1] as *mut u64);
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
  }
  v3 = *(&mut a1[1][8] as *mut i64);
  v4 = *(a1[2] as *mut u64);
  v5 = *(&mut a1[2][8] as *mut u64);
  v19 = a1[10][10];
  v15 = *(&mut a1[9][0xc] as *mut u64);
  v16 = *(&mut a1[10][4] as *mut u32);
  if (v6._0_8_ != -1 && (v6._0_8_ != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._8_8_,v6._0_8_,1);
  }
  v6._0_16_ = a1[3];
  v7 = *(a1[4] as *mut u64);
  if (v8._0_8_ != -1 && (v8._0_8_ != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8._8_8_,v8._0_8_,1);
  }
  v8._0_16_ = *(&mut a1[4][8] as *mut [u8; 16]);
  v9 = *(&mut a1[5][8] as *mut u64);
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10,1);
  }
  v10 = *(a1[6] as *mut i64);
  v11 = *(&mut a1[6][8] as *mut u64);
  v12 = *(a1[7] as *mut u64);
  v17 = a1[10][8];
  v27 = *(&mut a1[8][8] as *mut u64);
  v13 = *(a1[9] as *mut u64);
  v14 = *(&mut a1[9][8] as *mut u32);
  v25 = *(&mut a1[7][8] as *mut u64);
  v26 = *(a1[8] as *mut u64);
  memcpy(a0,v1,0x290);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x104abd8dc; symbol: __RNvNtCse8sEpx4w0MC_14delta_settings15encrypted_cache16filesystem_error
// Demangled: delta_settings::encrypted_cache::filesystem_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCse8sEpx4w0MC_14delta_settings15encrypted_cache16filesystem_error(mut a0: u64) -> u32 // return-dupe x2
{
  let mut v1: u32; // w10 | w11 | w12 | w19
  let mut v2: i64; // stack - 0x28 | x8
  let mut v3: u32; // w0 | w8
  let mut v4: u64; // x8
  let mut v5: u32; // w10 | w11 | w9
  
  v4 = a0 & 3;
  if 2 <= v4 { // branch-flip
    if v4 != 2 {
      v3 = (a0 >> 0x20) as u32 & 0xff;
      v5 = 7;
      if v3 != 0x24 {
        v5 = 3;
      }
      if v3 == 0x15 {
        return 4;
      }
      return v5;
    }
    v3 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(a0 >> 0x20);
  }
  else {
    if v4 != 0 {
      v2 = a0 - 1;
      v5 = 7;
      if *((a0 + 0x1f) as *mut u8) != b'$' {
        v5 = 3;
      }
      v1 = 4;
      if *((a0 + 0x1f) as *mut u8) != 0x15 {
        v1 = v5;
      }
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v2);
      return v1;
    }
    v3 = *((a0 + 0x10) as *mut u8) as u32;
  }
  v5 = 7;
  if v3 & 0xff != 0x24 {
    v5 = 3;
  }
  if v3 & 0xff == 0x15 {
    return 4;
  }
  return v5;
}

