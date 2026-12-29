// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d078d0; symbol: __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list
// Demangled: delta_model_providers::empty_model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list()
{
  let mut v1: [u8; 16]; // q1 | ram 0x109669470 | stack - 0x30 | stack - 0x80
  let mut v2: *mut i64; // x0 | x20
  let mut v3: *mut u64; // x0
  let mut v4: i64; // x0 | x19
  let mut v5: i64; // x1 | x20
  let mut v6: [u8; 16]; // q0 | ram 0x109669460 | stack - 0x40 | stack - 0x70 | x1:x0
  let mut v7: u64; // d0 | stack - 0x80
  let mut v8: u64; // q0 | stack - 0x78 | x8
  let mut v9: u64; // d1 | stack - 0x70
  let mut v10: u64; // q1 | stack - 0x68
  let mut v11: u64; // d0 | stack - 0x57
  let mut v12: u64; // q0 | stack - 0x4f
  let mut v13: [u8; 7]; // stack - 0x47
  let mut v14: u8; // stack - 0x40
  let mut v15: u64; // q1 | stack - 0x3f
  let mut v16: [u8; 7]; // stack - 0x37
  let mut v17: u8; // stack - 0x30
  
  v2 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v2[2] as *mut u8) != 0x1 { // branch-flip
    v6 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v5 = SUB168(v6,8);
    v4 = SUB168(v6,0);
    v2[1] = v5;
    *(&mut v2[2] as *mut u8) = 1;
  }
  else {
    v4 = *v2;
    v5 = v2[1];
  }
  *v2 = v4 + 1;
  v1 = dat_109669470;
  v6 = dat_109669460;
  v16 = SUB167(dat_109669460,9);
  v15 = SUB168(dat_109669460,1);
  v14 = SUB161(dat_109669460,0);
  v17 = SUB161(dat_109669470,0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
  if v3 != core::ptr::null_mut__ {
    *v3 = 1;
    v3[1] = 1;
    v3[2] = 0;
    v3[3] = 8;
    v3[4] = 0;
    v7 = SUB168(v1,0);
    v8 = SUB168(v1,8);
    v9 = SUB168(v6,0);
    v10 = SUB168(v6,8);
    v3[5] = v9;
    v3[6] = v10;
    v3[7] = v7;
    v3[8] = v8;
    v3[9] = v4;
    v3[10] = v5;
    v3[0xb] = 0xffffffffffffffff;
    v3[0xe] = 0xffffffffffffffff;
    v3[0x11] = 0xffffffffffffffff;
    v3[0x14] = 0xffffffffffffffff;
    *(&mut v3[0x17] as *mut u8) = 0xff;
    *(&mut v3[0x1a] as *mut u8) = 0xff;
    *(&mut v3[0x1d] as *mut u8) = 0xff;
    *(&mut v3[0x20] as *mut u8) = 0xff;
    *((v3 as i64 + 0x101) as *mut u64) = v11;
    *((v3 as i64 + 0x109) as *mut u64) = v12;
    *((v3 as i64 + 0x111) as *mut u64) = CONCAT17(v14,v13);
    *((v3 as i64 + 0x119) as *mut u64) = v15;
    *((v3 as i64 + 0x121) as *mut u64) = CONCAT17(v17,v16);
    *((v3 as i64 + 0x129) as *mut i64) = SUB168(v1,1);
    v3[0x26] = v8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d15090; symbol: __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_
// Demangled: delta_model_providers::model_catalog::pick_preferred_model::<indexmap::map::iter::Keys<language_model_core::LanguageModelId, language_model::LanguageModel>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(mut a0: *mut u8, mut a1: *mut u8, mut a2: *mut u64, mut a3: i64) -> *mut u8
{
  let mut v1: *mut u64; // x2 | x26
  let mut v2: *mut (); // x21
  let mut v3: u64; // x22
  let mut v4: u8; // w8
  let mut v5: *mut u8; // x0 | x1
  let mut v6: u64; // x1 | x23 | x8
  let mut v7: *mut u64; // x2 | x26
  let mut v8: *mut u8; // x2
  let mut v9: i64; // x8
  let mut v10: i64; // x28 | x8 | x9
  let mut v11: *mut u8; // x20 | x25 | x28
  let mut v12: u64; // x23 | x8
  let mut v13: *mut u8; // x1 | x27 | x8
  
  if a0 == a1 {
    return core::ptr::null_mut__;
  }
  v7 = a2;
// label_102d150d0:
  if v7 == &mut a2[a3 * 2] {
    return 0 as *mut u8;
  }
  v1 = &mut v7[2];
  v2 = *v7 as *mut ();
  v3 = v7[1];
  v11 = &mut a0[0x138];
  loop {
    v4 = *v11;
    v10 = v4 as u64 - 0x17;
    if v4 <= 0x17 {
      v10 = 0;
    }
    if v10 != 0 { // branch-flip
      if v10 != 1 { // branch-flip
        v12 = *(&mut v11[0x10] as *mut u64);
        v13 = (*(&mut v11[8] as *mut i64) + 0x10) as *mut u8;
      }
      else {
        v13 = *(&mut v11[8] as *mut *mut u8);
        v12 = *(&mut v11[0x10] as *mut u64);
      }
    }
    else {
      v13 = &mut v11[1];
      v12 = v4 as u64;
    }
    if (v3 <= v12 && (memcmp(v2,v13,v3) == 0)) {
      v13 = &mut v11[0x20];
      if v13 == a1 {
        return v11;
      }
      /* kuna: unstructured goto to label_102d15194 */ panic!("kuna: unstructured goto to label_102d15194");
    }
    v13 = &mut v11[0x20];
    v11 = &mut v11[0x158];
    if !(v13 != a1) {
      break;
    }
  }
  v11 = core::ptr::null_mut__;
  /* kuna: unstructured goto to label_102d150c8 */ panic!("kuna: unstructured goto to label_102d150c8");
// label_102d15194:
  loop {
    v12 = v13[0x138] as u64;
    v10 = v12 - 0x17;
    if v13[0x138] <= 0x17 {
      v10 = 0;
    }
    if v10 != 0 { // branch-flip
      if v10 != 1 { // branch-flip
        v6 = *(&mut v13[0x148] as *mut u64);
        v5 = (*(&mut v13[0x140] as *mut i64) + 0x10) as *mut u8;
      }
      else {
        v5 = *(&mut v13[0x140] as *mut *mut u8);
        v6 = *(&mut v13[0x148] as *mut u64);
      }
    }
    else {
      v5 = &mut v13[0x139];
      v6 = v12;
    }
    if (v3 <= v6 && (memcmp(v2,v5,v3) == 0)) {
      v6 = *v11 as u64;
      v9 = v6 - 0x17;
      if *v11 <= 0x17 {
        v9 = 0;
      }
      if v9 != 0 { // branch-flip
        if v9 != 1 {
          v6 = *(&mut v11[0x10] as *mut u64);
          v5 = (*(&mut v11[8] as *mut i64) + 0x10) as *mut u8;
          /* kuna: unstructured goto to label_102d15224 */ panic!("kuna: unstructured goto to label_102d15224");
        }
        v5 = *(&mut v11[8] as *mut *mut u8);
        v6 = *(&mut v11[0x10] as *mut u64);
        if v10 != 2 {
          /* kuna: unstructured goto to label_102d1523c */ panic!("kuna: unstructured goto to label_102d1523c");
        }
// label_102d15168:
        v12 = *(&mut v13[0x148] as *mut u64);
        v8 = (*(&mut v13[0x140] as *mut i64) + 0x10) as *mut u8;
      }
      else {
        v5 = &mut v11[1];
// label_102d15224:
        if v10 == 2 {
          /* kuna: unstructured goto to label_102d15168 */ panic!("kuna: unstructured goto to label_102d15168");
        }
// label_102d1523c:
        if v10 != 1 { // branch-flip
          v8 = &mut v13[0x139];
        }
        else {
          v8 = *(&mut v13[0x140] as *mut *mut u8);
          v12 = *(&mut v13[0x148] as *mut u64);
        }
      }
      if (__RNvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog17compare_model_ids(v5,v6,v8,v12) as u8) <= b'\0' {
        v11 = &mut v13[0x138];
      }
    }
    v13 = &mut v13[0x158];
    if !(v13 != a1) {
      break;
    }
  }
// label_102d150c8:
  v7 = v1;
  if v11 != core::ptr::null_mut__ {
    return v11;
  }
  /* kuna: unstructured goto to label_102d150d0 */ panic!("kuna: unstructured goto to label_102d150d0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d24dc0; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE13store_api_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_router::OpenRouterModelProvider, delta_model_providers::open_router::OpenRouterCatalogModel>>::store_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE13store_api_keyB4_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: i32; // w19
  let mut v2: u64; // stack - 0x100 | stack - 0xf0 | w8 | w9 | x25
  let mut v3: [u8; 16]; // q0 | stack - 0xe0
  let mut v4: bool; // tmpzr | zr
  let mut v5: bool; // tmpzr
  let mut v6: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v7: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v8: i64; // q0 | tmp_ldxn | x8
  let mut v9: *mut (); // x0 | x26
  let mut v10: *mut i64; // x0 | x1 | x20 | x24 | x28
  let mut v11: *mut i64; // x0
  let mut v12: u64; // x0
  let mut v13: i64; // x28 | x8
  let mut v14: u32; // stack - 0x12c | w20 | w8
  let mut v15: *mut i64; // x1 | x20 | x28
  let mut v16: i64; // x22
  let mut v17: i64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v18: *mut (); // x27
  let mut v19: [u8; 16]; // q0 | stack - 0x120
  let mut v20: i64; // d8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x110
  let mut v22: *mut (); // stack - 0xf8 | x0 | x26
  let mut v23: u64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v24: [u8; 16]; // q2 | stack - 0xd0
  let mut v25: [u8; 16]; // q1 | stack - 0xc0
  let mut v26: i64; // d0 | stack - 0xb0
  let mut v27: i64; // q0 | stack - 0xa8
  let mut v28: i64; // d0 | stack - 0xa0
  let mut v29: i64; // q0 | stack - 0x98
  let mut v30: i64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88
  let mut v32: i64; // stack - 0x80 | x8
  
  v19 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
  v1 = *((a1 as i64 + 0xa0) as *mut i32);
  if v1 == 0 {
    /* kuna: unstructured goto to label_102d24ea0 */ panic!("kuna: unstructured goto to label_102d24ea0");
  }
  v14 = *((a1 as i64 + 0xa4) as *mut u32);
  v16 = *((a1 as i64 + 0xa8) as *mut i64);
  if (v16 != -1 && (v6 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v6 + 1, v6 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d25188) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v21._0_16_ = *((a1 as i64 + 0xb0) as *mut [u8; 16]);
  v6 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
  if v2 as i32 != 0 {
    v4 = v1 == v2 as i32;
    v5 = v14 == v2._4_4_;
    if v22 != 0xffffffffffffffff as *mut () {
      v7 = *((v22 as i64 + 8) as *mut i64);
      *((v22 as i64 + 8) as *mut i64) = v7 + -1;
      LORelease();
      if v7 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      }
    }
    if v4 && v5 {
      v17 = *((a1 as i64 + 0x78) as *mut u64);
      v10 = (v14 as u64) as *mut i64;
      loop {
        v15 = a2;
        if 0 <= v17 {
          if v17 != 0 { // branch-flip
            v18 = *((a1 as i64 + 0x70) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a2 = 0x1 as *mut i64;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d24e94 */ panic!("kuna: unstructured goto to label_102d24e94");
            }
            memcpy(v9,v18,v17);
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
            v22 = v9;
          }
          else {
            v22 = 0x1 as *mut ();
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
          }
          if v13 != -1 {
            v20 = a3[1];
            v13 = a3[2];
            if (v13 == -1 || (v8 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x10966b5a0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x408,8) as *mut i64;
              if v10 != core::ptr::null_mut__ { // branch-flip
                v8 = v15[1];
                *v10 = *v15;
                v10[1] = v8;
                v10[2] = v15[2];
                v10[3] = v17;
                v10[4] = v22 as i64;
                v10[5] = v17;
                *(&mut v10[6] as *mut [u8; 16]) = NEON_ext(v19,v19,8,1);
                v10[8] = v7;
                *(&mut v10[9] as *mut i32) = v1;
                *((v10 as i64 + 0x4c) as *mut u32) = v14;
                v10[10] = v16;
                v10[0xb] = v21._0_8_;
                v10[0xc] = v21._8_8_;
                v10[0xd] = v20;
                v10[0xe] = v13;
                v7 = a3[4];
                v10[0xf] = a3[3];
                v10[0x10] = v7;
                v10[0x17] = v26;
                v10[0x18] = v27;
                v10[0x19] = v28;
                v10[0x1a] = v29;
                v10[0x1b] = v30;
                v10[0x1c] = v31;
                v10[0x1d] = v32;
                *(&mut v10[0x11] as *mut [u8; 16]) = v3._0_16_;
                *(&mut v10[0x13] as *mut [u8; 16]) = v24._0_16_;
                *(&mut v10[0x15] as *mut [u8; 16]) = v25._0_16_;
                *(&mut v10[0x80] as *mut u8) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                if v11 != core::ptr::null_mut__ {
                  *v11 = v10 as i64;
                  v11[1] = 0x10966ad58;
                  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECshdRJxU4jLHg_21delta_model_providers(a0,v6 + 0x298,v11,0x10966ad78,0x10966b5a0);
                  return;
                }
              }
              else {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x408);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
            (*(SoftwareBreakpoint(1,0x102d25188) as *mut *const ()))();
            return;
          }
          v2 = v17;
          v23 = v17;
          __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtBI_12ModelCatalogNtNtBK_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_key0EBK_(&mut v2,v6);
          __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE20refresh_settings_keyB4_(a1,a3);
          *a0 = 1;
          a0[1] = 0;
          a2 = v15;
          if (v1 == 0 || (v16 == -1)) {
            /* kuna: unstructured goto to label_102d250c0 */ panic!("kuna: unstructured goto to label_102d250c0");
          }
          /* kuna: unstructured goto to label_102d25098 */ panic!("kuna: unstructured goto to label_102d25098");
        }
        a2 = core::ptr::null_mut__;
        v15 = v10;
// label_102d24e94:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v17);
// label_102d24ea0:
        v14 = v15 as u32;
        v6 = *a3;
        __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
        if v2 as i32 != 0 {
          /* kuna: unstructured goto to label_102d25120 */ panic!("kuna: unstructured goto to label_102d25120");
        }
        v17 = *((a1 as i64 + 0x78) as *mut u64);
        v10 = v15;
      }
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  if v16 != -1 {
// label_102d25098:
    v6 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    }
  }
// label_102d250c0:
  v6 = *a2;
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v6,1); // tail-call
    return;
  }
  return;
// label_102d25120:
  if v22 != 0xffffffffffffffff as *mut () {
    v6 = *((v22 as i64 + 8) as *mut i64);
    *((v22 as i64 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  /* kuna: unstructured goto to label_102d250c0 */ panic!("kuna: unstructured goto to label_102d250c0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d25188; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE18install_if_currentB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_router::OpenRouterModelProvider, delta_model_providers::open_router::OpenRouterCatalogModel>>::install_if_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE18install_if_currentB4_(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64, mut a3: *mut u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x8d8 | stack - 0x8e0
  let mut v2: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x8c8 | stack - 0x8d0
  let mut v3: [u8; 16]; // q0 | stack - 0x448 | stack - 0x450 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x90
  let mut v4: [[u8; 16]; 2]; // q0 | stack - 0x300 | stack - 0x308 | stack - 0x590 | x8
  let mut v5: i64; // stack - 0x8e0 | x9
  let mut v6: [i64; 7]; // stack - 0x800 | x8
  let mut v7: [u8; 56]; // stack - 0x6c8
  let mut v8: u64; // d0 | stack - 0x310 | stack - 0x450 | stack - 0x7c8
  let mut v9: u64; // d0 | stack - 0x310 | stack - 0x7c8 | stack - 0x948
  let mut v10: i64; // stack - 0x910 | x0 | x8
  let mut v11: u64; // stack - 0x948
  let mut v12: i64; // q0 | stack - 0x308 | stack - 0x590 | stack - 0x7c0 | stack - 0x940 | x8
  let mut v13: [u8; 256]; // stack - 0x690 | w8
  let mut v14: i64; // stack - 0x8f8 | stack - 0x900 | x8
  let mut v15: [u8; 296]; // stack - 0x438
  let mut v16: bool; // tmpzr | zr
  let mut v17: i64; // stack - 0x8e8 | stack - 0x8f8 | tmp_ldxn | x21 | x23 | x28 | x8 | x9
  let mut v18: *mut i64; // x0 | x22
  let mut v19: u64; // x0
  let mut v20: *mut i64; // x8
  let mut v21: i64; // x19 | x20 | x8
  let mut v22: i64; // stack - 0x8e8 | tmp_ldxn | x19 | x20 | x21 | x23 | x8
  let mut v23: *mut i64; // x21
  let mut v24: u64; // x22 | x8
  let mut v25: *mut u64; // x22
  let mut v26: [u8; 16]; // x1:x0
  let mut v27: i64; // stack - 0x940
  let mut v28: u64; // d0 | stack - 0x938
  let mut v29: u64; // q0 | stack - 0x930
  let mut v30: u64; // stack - 0x928
  let mut v31: u64; // d1 | ram 0x10966b5c8 | stack - 0x920
  let mut v32: u64; // q1 | ram 0x10966b5d0 | stack - 0x918
  let mut v33: i64; // stack - 0x908 | x1 | x8
  let mut v34: i64; // stack - 0x8e8 | stack - 0x8f8 | stack - 0x900 | x21 | x28 | x8 | x9
  let mut v35: i64; // stack - 0x8f0 | x9
  let mut v36: i64; // stack - 0x8e8 | x21 | x8
  let mut v37: u64; // d0 | stack - 0x8d8
  let mut v38: u64; // q0 | stack - 0x8d0
  let mut v39: u64; // d1 | stack - 0x8c8
  let mut v40: u64; // d0 | q1 | stack - 0x8c0
  let mut v41: u64; // d0 | q0 | stack - 0x8b8
  let mut v42: u64; // d1 | q0 | stack - 0x8b0
  let mut v43: u64; // d1 | q1 | stack - 0x8a8
  let mut v44: u64; // d0 | q1 | stack - 0x8a0
  let mut v45: u64; // d2 | q0 | stack - 0x898
  let mut v46: u64; // d1 | q2 | stack - 0x890
  let mut v47: u64; // d3 | q1 | stack - 0x888
  let mut v48: u64; // d0 | q3 | stack - 0x880
  let mut v49: u64; // d0 | q0 | stack - 0x878
  let mut v50: u64; // d1 | q0 | stack - 0x870
  let mut v51: u64; // d1 | q1 | stack - 0x868
  let mut v52: u64; // d0 | q1 | stack - 0x860
  let mut v53: u64; // d2 | q0 | stack - 0x858
  let mut v54: u64; // d1 | q2 | stack - 0x850
  let mut v55: [u8; 16]; // d0 | q1 | q3 | stack - 0x848
  let mut v56: [u8; 16]; // d1 | q0 | stack - 0x838
  let mut v57: [u8; 16]; // d0 | q1 | stack - 0x828
  let mut v58: [u8; 16]; // d1 | q0 | q2 | stack - 0x818
  let mut v59: u64; // q1 | stack - 0x808 | x8
  let mut v60: u64; // d0 | stack - 0x7c8
  let mut v61: i64; // q0 | stack - 0x7c0
  let mut v62: u64; // stack - 0x7b8 | x8
  let mut v63: u64; // d0 | stack - 0x2e8 | stack - 0x570
  let mut v64: u64; // q0 | stack - 0x2e0 | stack - 0x568
  let mut v65: u64; // d1 | stack - 0x2d8 | stack - 0x560
  let mut v66: u64; // q1 | stack - 0x2d0 | stack - 0x558
  let mut v67: u64; // d0 | stack - 0x2c8 | stack - 0x550
  let mut v68: u64; // q0 | stack - 0x2c0 | stack - 0x548
  let mut v69: u64; // d1 | stack - 0x2b8 | stack - 0x540
  let mut v70: u64; // q1 | stack - 0x2b0 | stack - 0x538
  let mut v71: u64; // d0 | stack - 0x2a8 | stack - 0x530
  let mut v72: u64; // q0 | stack - 0x2a0 | stack - 0x528
  let mut v73: u64; // d1 | stack - 0x298 | stack - 0x520
  let mut v74: u64; // q1 | stack - 0x290 | stack - 0x518
  let mut v75: u64; // d0 | stack - 0x288 | stack - 0x510
  let mut v76: u64; // q0 | stack - 0x280 | stack - 0x508
  let mut v77: u64; // d1 | stack - 0x278 | stack - 0x500
  let mut v78: u64; // q1 | stack - 0x270 | stack - 0x4f8
  let mut v79: u64; // d0 | stack - 0x268 | stack - 0x4f0
  let mut v80: u64; // q0 | stack - 0x260 | stack - 0x4e8
  let mut v81: u64; // d1 | stack - 0x258 | stack - 0x4e0
  let mut v82: u64; // q1 | stack - 0x250 | stack - 0x4d8
  let mut v83: u64; // d0 | stack - 0x248 | stack - 0x4d0
  let mut v84: u64; // q0 | stack - 0x240 | stack - 0x4c8
  let mut v85: u64; // d0 | stack - 0x238 | stack - 0x4c0
  let mut v86: u64; // q0 | stack - 0x230 | stack - 0x4b8
  let mut v87: i64; // q0 | stack - 0x308 | stack - 0x448 | stack - 0x7c0
  let mut v88: u64; // stack - 0x300 | stack - 0x440 | stack - 0x7b8 | x8
  let mut v89: u64; // d0 | stack - 0x300 | stack - 0x7b8 | stack - 0x938 | x8
  let mut v90: u64; // q0 | stack - 0x2f8 | stack - 0x930
  let mut v91: u64; // stack - 0x2f0 | stack - 0x928
  let mut v92: u64; // d0 | stack - 0x2e8 | stack - 0x920
  let mut v93: [u8; 16]; // d1 | q0 | q2 | stack - 0x2e0 | stack - 0x910 | stack - 0x918
  let mut v94: i64; // q1 | stack - 0x2d0 | stack - 0x908 | x8
  let mut v95: u64; // d0 | stack - 0x2c8
  let mut v96: u64; // q0 | stack - 0x2c0
  let mut v97: u64; // d1 | stack - 0x2b8
  let mut v98: u64; // q1 | stack - 0x2b0
  let mut v99: u64; // d0 | stack - 0x2a8
  let mut v100: u64; // q0 | stack - 0x2a0
  let mut v101: u64; // d1 | stack - 0x298
  let mut v102: u64; // q1 | stack - 0x290
  let mut v103: u64; // d0 | stack - 0x288
  let mut v104: u64; // q0 | stack - 0x280
  let mut v105: u64; // d1 | stack - 0x278
  let mut v106: u64; // q1 | stack - 0x270
  let mut v107: u64; // d0 | stack - 0x268
  let mut v108: u64; // q0 | stack - 0x260
  let mut v109: u64; // d1 | stack - 0x258
  let mut v110: u64; // q1 | stack - 0x250
  let mut v111: u64; // d0 | stack - 0x248
  let mut v112: u64; // q0 | stack - 0x240
  let mut v113: u64; // d0 | stack - 0x238
  let mut v114: u64; // q0 | stack - 0x230
  let mut v115: u64; // d0 | stack - 0x1b0 | stack - 0x8c0
  let mut v116: u64; // q0 | stack - 0x1a8 | stack - 0x8b8
  let mut v117: u64; // d1 | stack - 0x1a0 | stack - 0x8b0
  let mut v118: u64; // q1 | stack - 0x198 | stack - 0x8a8
  let mut v119: u64; // d0 | stack - 0x190 | stack - 0x8a0
  let mut v120: u64; // q0 | stack - 0x188 | stack - 0x898
  let mut v121: u64; // d1 | stack - 0x180 | stack - 0x890
  let mut v122: u64; // q1 | stack - 0x178 | stack - 0x888
  let mut v123: u64; // d0 | stack - 0x170 | stack - 0x880
  let mut v124: u64; // q0 | stack - 0x168 | stack - 0x878
  let mut v125: u64; // d1 | stack - 0x160 | stack - 0x870
  let mut v126: u64; // q1 | stack - 0x158 | stack - 0x868
  let mut v127: u64; // d0 | stack - 0x150 | stack - 0x860
  let mut v128: u64; // q0 | stack - 0x148 | stack - 0x858
  let mut v129: u64; // d1 | stack - 0x140 | stack - 0x850
  let mut v130: u64; // q1 | stack - 0x138 | stack - 0x848
  let mut v131: u64; // d0 | stack - 0x130 | stack - 0x840
  let mut v132: u64; // q0 | stack - 0x128 | stack - 0x838
  let mut v133: u64; // d1 | stack - 0x120 | stack - 0x830
  let mut v134: u64; // q1 | stack - 0x118 | stack - 0x828
  let mut v135: u64; // d0 | stack - 0x110 | stack - 0x820
  let mut v136: u64; // q0 | stack - 0x108 | stack - 0x818
  let mut v137: u64; // d1 | stack - 0x100 | stack - 0x810
  let mut v138: u64; // q1 | stack - 0x808 | stack - 0xf8
  let mut v139: u64; // stack - 0x440 | stack - 0x7b8 | stack - 0x80 | x8
  
  if a0[0x1a] != a1 {
    v18 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
    v22 = a2[1];
    v17 = a2[2];
    if v17 != 0 {
      v21 = v22;
      loop {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(v21);
        v21 += 0xe0;
        v17 -= 1;
        if !(v17 != 0) {
          break;
        }
      }
    }
    if *a2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,*a2 * 0xe0,8);
    }
    return v18;
  }
  if a0[9] != 0 {
    v24 = a0[7];
    if v24 != 0 { // branch-flip
      _quirks_memset_memset(a0[6],0xff,v24 + 9);
      if 8 <= v24 {
        v24 = (v24 + 1 >> 3) * 7;
      }
    }
    else {
      v24 = 0;
    }
    a0[8] = v24;
    a0[9] = 0;
  }
  v22 = a0[5];
  a0[5] = 0;
  if v22 != 0 {
    v25 = (a0[4] + 0xe8) as *mut u64;
    loop {
      if 0x19 <= *(&mut v25[-1] as *mut u8) {
        v17 = *(*v25 as *mut i64);
        *(*v25 as *mut i64) = v17 + -1;
        LORelease();
        if v17 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v25);
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(&mut v25[-0x1d]);
      v25 = &mut v25[0x20];
      v22 -= 1;
      if !(v22 != 0) {
        break;
      }
    }
  }
  v18 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v33 = SUB168(v26,8);
    v10 = SUB168(v26,0);
    v18[1] = v33;
    *(&mut v18[2] as *mut u8) = 1;
  }
  else {
    v10 = *v18;
    v33 = v18[1];
  }
  v30 = SUB168(dat_10966b5b8,8);
  v29 = SUB168(dat_10966b5b8,0);
  v31 = dat_10966b5c8;
  v32 = dat_10966b5d0;
  *v18 = v10 + 1;
  v11 = 0;
  v27 = 8;
  v28 = 0;
  v35 = *a2;
  v14 = a2[1];
  v22 = v14 + a2[2] * 0xe0;
  v34 = v14;
  v36 = v22;
  if a2[2] != 0 {
    v17 = v14 + 0xe0;
    v34 = v14;
    loop {
      loop {
        if *((v17 + -0xe0) as *mut i64) == 2 {
          /* kuna: unstructured goto to label_102d25698 */ panic!("kuna: unstructured goto to label_102d25698");
        }
        v37 = *((v17 + -0xd8) as *mut u64);
        v38 = *((v17 + -0xd0) as *mut u64);
        v39 = *((v17 + -200) as *mut u64);
        v40 = *((v17 + -0xc0) as *mut u64);
        v41 = *((v17 + -0xb8) as *mut u64);
        v42 = *((v17 + -0xb0) as *mut u64);
        v43 = *((v17 + -0xa8) as *mut u64);
        v44 = *((v17 + -0xa0) as *mut u64);
        v45 = *((v17 + -0x98) as *mut u64);
        v46 = *((v17 + -0x90) as *mut u64);
        v47 = *((v17 + -0x88) as *mut u64);
        v48 = *((v17 + -0x80) as *mut u64);
        v49 = *((v17 + -0x78) as *mut u64);
        v50 = *((v17 + -0x70) as *mut u64);
        v51 = *((v17 + -0x68) as *mut u64);
        v52 = *((v17 + -0x60) as *mut u64);
        v53 = *((v17 + -0x58) as *mut u64);
        v54 = *((v17 + -0x50) as *mut u64);
        v55._0_16_ = *((v17 + -0x48) as *mut [u8; 16]);
        v56._0_16_ = *((v17 + -0x38) as *mut [u8; 16]);
        v57._0_16_ = *((v17 + -0x28) as *mut [u8; 16]);
        v58._0_16_ = *((v17 + -0x18) as *mut [u8; 16]);
        v59 = *((v17 + -8) as *mut u64);
        v5 = *((v17 + -0xe0) as *mut i64);
        (*(a0[0x12] as *mut *const ()))(v6,&mut v5);
        if v6[0] == 2 {
          break;
        }
        memcpy(v7,v6,0x138);
        if v13[0] != 0x19 { // branch-flip
          v8 = v60;
          v87 = v61;
          v131 = v55._8_8_;
          v132 = v56._0_8_;
          v133 = v56._8_8_;
          v134 = v57._0_8_;
          v135 = v57._8_8_;
          v136 = v58._0_8_;
          v137 = v58._8_8_;
          v138 = v59;
          v123 = v48;
          v124 = v49;
          v125 = v50;
          v126 = v51;
          v127 = v52;
          v128 = v53;
          v129 = v54;
          v130 = v55._0_8_;
          v115 = v40;
          v116 = v41;
          v117 = v42;
          v118 = v43;
          v119 = v44;
          v120 = v45;
          v121 = v46;
          v122 = v47;
          v1._8_8_ = v37;
          v1._0_8_ = v5;
          v2._8_8_ = v39;
          v2._0_8_ = v38;
          v88 = v62;
          v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut a0[10],&mut v8);
          v3._8_8_ = v61;
          v3._0_8_ = v60;
          v139 = v62;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelE11insert_fullB1G_(&mut v9,&mut a0[3],v19,v3,v1);
          v79 = v107;
          v80 = v108;
          v81 = v109;
          v82 = v110;
          v83 = v111;
          v84 = v112;
          v85 = v113;
          v86 = v114;
          v71 = v99;
          v72 = v100;
          v73 = v101;
          v74 = v102;
          v75 = v103;
          v76 = v104;
          v77 = v105;
          v78 = v106;
          v63 = v92;
          v64 = v93._0_8_;
          v65 = v93._8_8_;
          v66 = v94;
          v67 = v95;
          v68 = v96;
          v69 = v97;
          v70 = v98;
          v4[0]._8_8_ = v89;
          v4[0]._0_8_ = v12;
          if v12 != 2 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(v4);
          }
          v9 = v60;
          v12 = v61;
          v89 = v62;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,v13);
          v8 = v9;
          v87 = v12;
          v131 = v55._8_8_;
          v132 = v56._0_8_;
          v133 = v56._8_8_;
          v134 = v57._0_8_;
          v135 = v57._8_8_;
          v136 = v58._0_8_;
          v137 = v58._8_8_;
          v138 = v59;
          v123 = v48;
          v124 = v49;
          v125 = v50;
          v126 = v51;
          v127 = v52;
          v128 = v53;
          v129 = v54;
          v130 = v55._0_8_;
          v115 = v40;
          v116 = v41;
          v117 = v42;
          v118 = v43;
          v119 = v44;
          v120 = v45;
          v121 = v46;
          v122 = v47;
          v1._8_8_ = v37;
          v1._0_8_ = v5;
          v2._8_8_ = v39;
          v2._0_8_ = v38;
          v88 = v89;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelE11insert_fullB1J_(&mut v9,&mut a0[3],&mut v8,v1);
          v79 = v107;
          v80 = v108;
          v81 = v109;
          v82 = v110;
          v83 = v111;
          v84 = v112;
          v85 = v113;
          v86 = v114;
          v71 = v99;
          v72 = v100;
          v73 = v101;
          v74 = v102;
          v75 = v103;
          v76 = v104;
          v77 = v105;
          v78 = v106;
          v63 = v92;
          v64 = v93._0_8_;
          v65 = v93._8_8_;
          v66 = v94;
          v67 = v95;
          v68 = v96;
          v69 = v97;
          v70 = v98;
          v4[0]._8_8_ = v89;
          v4[0]._0_8_ = v12;
          if v12 != 2 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(v4);
          }
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,v13);
        }
        v8 = v9;
        v87 = v12;
        v88 = v89;
        memcpy(v1,v6,0x138);
        v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,&mut v8);
        v3._8_8_ = v87;
        v3._0_8_ = v8;
        v139 = v88;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(&mut v9,&mut v11,v19,v3,v1);
        memcpy(v4,&mut v12,0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCseVDtDuS7p7U_14language_model13LanguageModelEECshdRJxU4jLHg_21delta_model_providers(v4);
        v21 = v17 + 0xe0;
        v16 = v17 == v22;
        v17 = v21;
        if v16 {
          /* kuna: unstructured goto to label_102d25694 */ panic!("kuna: unstructured goto to label_102d25694");
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(&mut v5);
      v21 = v17 + 0xe0;
      v16 = v17 != v22;
      v17 = v21;
      if !(v16) {
        break;
      }
    }
// label_102d25694:
    v17 = v22;
// label_102d25698:
    v34 = v17;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v14);
  v89 = v28;
  v90 = v29;
  v93._8_8_ = v10;
  v93._0_8_ = v32;
  v92 = v31;
  v91 = v30;
  v94 = v33;
  v12 = v27;
  v9 = v11;
  (*(a0[0x13] as *mut *const ()))(v15,&mut v9);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = 1;
    v18[1] = 1;
    memcpy(&mut v18[2],v15,0x128);
    v22 = *v18;
    *v18 = v22 + 1;
    if 0 <= v22 {
      v23 = &mut a0[1];
      if *a0 != 0 { // branch-flip
        if *a0 != 1 { // branch-flip
          v22 = *(*v23 as *mut i64);
          *(*v23 as *mut i64) = v22 + -1;
          LORelease();
          if v22 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v23);
          }
        }
        else {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v23);
          v20 = *v23 as *mut i64;
          if v20 != core::ptr::null_mut__ {
            v22 = *v20;
            *v20 = v22 + -1;
            LORelease();
            if v22 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v23);
            }
          }
        }
      }
      else {
        v22 = *(*v23 as *mut i64);
        *(*v23 as *mut i64) = v22 + -1;
        LORelease();
        if v22 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v23);
        }
      }
      *a0 = 0;
      a0[1] = v18 as i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return v18;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
  }
  v18 = (*(SoftwareBreakpoint(1,0x102d25800) as *mut *const ()))() as *mut i64; // jump-as-call
  return v18;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d25800; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE20refresh_settings_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_router::OpenRouterModelProvider, delta_model_providers::open_router::OpenRouterCatalogModel>>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE20refresh_settings_keyB4_(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // stack - 0x140 | w10 | w24
  let mut v2: u32; // stack - 0x13c | w26 | w9
  let mut v3: i64; // stack - 0x148 | x10 | x9
  let mut v4: i64; // x26
  let mut v5: i64; // stack - 0x150 | x11 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x78
  let mut v7: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v8: i32; // stack - 0x130 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0xe8 | stack - 0xf0 | w8 | w9
  let mut v10: *mut i64; // stack - 0x80 | x0
  let mut v11: u64; // stack - 0x110
  let mut v12: i64; // stack - 0x158 | tmp_ldxn | x21 | x8
  let mut v13: i64; // tmp_ldxn | x21 | x8
  let mut v14: i64; // q0 | tmp_ldxn | x8
  let mut v15: i64; // tmp_ldxn | x0 | x19 | x27 | x8
  let mut v16: *mut i64; // stack - 0x168 | x0 | x23 | x9
  let mut v17: *mut u64; // x0 | x19 | x22 | x25 | x26
  let mut v18: *mut i64; // stack - 0xf0 | x0 | x1 | x21 | x24 | x8
  let mut v19: *mut i64; // x0 | x28 | x8
  let mut v20: i32; // w19 | w9
  let mut v21: u32; // w12
  let mut v22: u32; // w12
  let mut v23: u32; // w12
  let mut v24: u32; // w12
  let mut v25: u32; // w12
  let mut v26: u32; // stack - 0x15c | w12 | w8
  let mut v27: u64; // x19 | x8
  let mut v28: u64; // x22
  let mut v29: *mut i64; // x22
  let mut v30: *mut (); // x23
  let mut v31: i64; // x23
  let mut v32: *mut u64; // x0 | x20 | x25 | x26
  let mut v33: i64; // stack - 0x170 | x23 | x28
  let mut v34: [u8; 12]; // w1:x0
  let mut v35: i32; // stack - 0x12c | w9
  let mut v36: i64; // q0 | stack - 0x128 | stack - 0xe8 | x0
  let mut v37: u64; // d1 | stack - 0x120 | stack - 0xe0
  let mut v38: u64; // q1 | stack - 0x118 | stack - 0xd8
  let mut v39: *mut u64; // stack - 0x108 | x0 | x19
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0
  let mut v41: [u8; 16]; // d1 | q1 | q2 | stack - 0x118 | stack - 0x120 | stack - 0xd8 | stack - 0xe0
  let mut v42: [u8; 16]; // q1 | stack - 0xd0
  let mut v43: i64; // d0 | stack - 0xc0
  let mut v44: i64; // q0 | stack - 0xb8
  let mut v45: i64; // d0 | stack - 0xb0
  let mut v46: i64; // q0 | stack - 0xa8
  let mut v47: i64; // d2 | stack - 0xa0
  let mut v48: i64; // q2 | stack - 0x98
  let mut v49: i64; // stack - 0x90 | x8
  let mut v50: u64; // stack - 0x78
  let mut v51: u64; // stack - 0x70 | x8
  
  v33 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v8,v33);
  v15 = __RNvCse8sEpx4w0MC_14delta_settings7current(v33);
  v15 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(v15 + 0x1e0,a0[0xe],a0[0xf]);
  if v15 != 0 { // branch-flip
    v30 = *((v15 + 8) as *mut *mut ());
    v28 = *((v15 + 0x10) as *mut u64);
    v20 = *(&mut a0[0x14] as *mut i32);
    if v20 == 0 {
      /* kuna: unstructured goto to label_102d258a0 */ panic!("kuna: unstructured goto to label_102d258a0");
    }
// label_102d25864:
    if ((v8 != 0 && (v20 == v8)) && (*((a0 as i64 + 0xa4) as *mut i32) == v35)) {
      /* kuna: unstructured goto to label_102d258b0 */ panic!("kuna: unstructured goto to label_102d258b0");
    }
    v9._4_4_ = v35;
    v9._0_4_ = v8;
    v9._8_8_ = v36;
    v41._8_8_ = v38;
    v41._0_8_ = v37;
// label_102d25920:
    v15 = a0[0x15];
    if v15 != -1 {
      v12 = *((v15 + 8) as *mut i64);
      *((v15 + 8) as *mut i64) = v12 + -1;
      LORelease();
      if v12 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
      }
    }
  }
  else {
    v30 = core::ptr::null_mut__;
    v20 = *(&mut a0[0x14] as *mut i32);
    if v20 != 0 {
      /* kuna: unstructured goto to label_102d25864 */ panic!("kuna: unstructured goto to label_102d25864");
    }
// label_102d258a0:
    if v8 != 0 { // branch-flip
      v9._4_4_ = v35;
      v9._0_4_ = v8;
      v9._8_8_ = v36;
      v41._8_8_ = v38;
      v41._0_8_ = v37;
    }
    else {
// label_102d258b0:
      v18 = a0[0x18] as *mut i64;
      if v18 != core::ptr::null_mut__ { // branch-flip
        v15 = *v18;
        *v18 = v15 + 1;
        if v15 < 0 {
          (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v18 = *(*(&mut a0[0x18] as *mut [u8; 16]) as *mut *mut i64);
        v9._0_16_ = *(&mut a0[0x18] as *mut [u8; 16]);
        if ((v30 != core::ptr::null_mut__ && (a0[0x19] == v28)) && (memcmp(&mut v18[2],v30,v28) == 0)) {
          v15 = *v18;
          *v18 = v15 + -1;
          LORelease();
          if v15 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
          }
          /* kuna: unstructured goto to label_102d25e88 */ panic!("kuna: unstructured goto to label_102d25e88");
        }
        v15 = *v18;
        *v18 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
        }
      }
      else if v30 == core::ptr::null_mut__ {
// label_102d25e88:
        if v8 == 0 {
          return;
        }
        if v36 == -1 {
          return;
        }
        v15 = *((v36 + 8) as *mut i64);
        *((v36 + 8) as *mut i64) = v15 + -1;
        LORelease();
        if v15 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,0x50,8);
        return;
      }
      v9._4_4_ = v35;
      v9._0_4_ = v8;
      v9._8_8_ = v36;
      v41._8_8_ = v38;
      v41._0_8_ = v37;
      if *(&mut a0[0x14] as *mut i32) != 0 {
        /* kuna: unstructured goto to label_102d25920 */ panic!("kuna: unstructured goto to label_102d25920");
      }
    }
  }
  *(&mut a0[0x14] as *mut [u8; 16]) = v9._0_16_;
  *(&mut a0[0x16] as *mut [u8; 16]) = v41._0_16_;
  if v30 != core::ptr::null_mut__ { // branch-flip
    v7._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v28);
    v18 = SUB168(v7._0_16_,8);
    v17 = SUB168(v7._0_16_,0);
    v32 = v17;
    if v18 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,v17) as *mut u64;
    }
    if v32 != core::ptr::null_mut__ {
      *v32 = 1;
      v32[1] = 1;
      memcpy(&mut v32[2],v30,v28);
      v18 = a0[0x18] as *mut i64;
      /* kuna: unstructured goto to label_102d259c4 */ panic!("kuna: unstructured goto to label_102d259c4");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v18);
// label_102d25a38:
    v27 = 0;
// label_102d25a3c:
    a0[8] = v27;
    a0[9] = 0;
  }
  else {
    v32 = core::ptr::null_mut__;
    v18 = a0[0x18] as *mut i64;
// label_102d259c4:
    if v18 != core::ptr::null_mut__ {
      v15 = *v18;
      *v18 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x18]);
      }
    }
    v18 = &mut a0[0x18];
    *v18 = v32 as i64;
    a0[0x19] = v28;
    if a0[9] != 0 {
      v27 = a0[7];
      if v27 == 0 {
        /* kuna: unstructured goto to label_102d25a38 */ panic!("kuna: unstructured goto to label_102d25a38");
      }
      _quirks_memset_memset(a0[6],0xff,v27 + 9);
      if 8 <= v27 {
        v27 = (v27 + 1 >> 3) * 7;
      }
      /* kuna: unstructured goto to label_102d25a3c */ panic!("kuna: unstructured goto to label_102d25a3c");
    }
  }
  v15 = a0[5];
  a0[5] = 0;
  if v15 != 0 {
    v17 = (a0[4] + 0xe8) as *mut u64;
    loop {
      if 0x19 <= *(&mut v17[-1] as *mut u8) {
        v12 = *(*v17 as *mut i64);
        *(*v17 as *mut i64) = v12 + -1;
        LORelease();
        if v12 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v17);
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelEBF_(&mut v17[-0x1d]);
      v17 = &mut v17[0x20];
      v15 -= 1;
      if !(v15 != 0) {
        break;
      }
    }
  }
  v16 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
  v29 = &mut a0[1];
  v26 = v21; // branch-flip
  if *a0 != 0 {
    if *a0 != 1 { // branch-flip
      v15 = *(*v29 as *mut i64);
      *(*v29 as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v29);
        v26 = v25;
      }
    }
    else {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v29);
      v19 = *v29 as *mut i64;
      v26 = v22;
      if v19 != core::ptr::null_mut__ {
        v15 = *v19;
        *v19 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v29);
          v26 = v23;
        }
      }
    }
  }
  else {
    v15 = *(*v29 as *mut i64);
    *(*v29 as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v29);
      v26 = v24;
    }
  }
  *a0 = 0;
  a0[1] = v16 as i64;
  v12 = a0[0x10];
  v4 = a0[0x11];
  v3 = a0[0xc];
  v5 = a0[0xd];
  v15 = a0[0x1a] + 1;
  a0[0x1a] = v15;
  v20 = *(&mut a0[0x14] as *mut i32);
  if v20 != 0 { // branch-flip
    v26 = *((a0 as i64 + 0xa4) as *mut u32);
    v9._0_16_ = *(&mut a0[0x16] as *mut [u8; 16]);
    v32 = a0[0x15] as *mut u64;
    if (v32 != 0xffffffffffffffff as *mut u64 && (v13 = v32[1], v32[1] = v13 + 1, v13 < 0)) {
      (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))();
      return;
    }
    v18 = *v18 as *mut i64;
    v40._0_16_ = v9._0_16_;
  }
  else {
    v18 = *v18 as *mut i64;
  }
  if v18 == core::ptr::null_mut__ {
    v9._0_16_ = ZEXT816(8) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v41._8_8_;
    v41._0_16_ = v7._0_16_ << 0x40;
    v10 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE18install_if_currentB4_(a0,v15,v9,a1) as *mut i64;
    v15 = *v10;
    *v10 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v10);
    }
    v11 = 1;
    v39 = core::ptr::null_mut__;
    if (v20 != 0 && (v32 != 0xffffffffffffffff as *mut u64)) {
      v15 = v32[1];
      v32[1] = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
      }
    }
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11); // return-dupe
    return;
  }
  v13 = *v18;
  *v18 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))();
    return;
  }
  v13 = a0[0x19];
  v1 = *(&mut a1[1] as *mut u32);
  v2 = *((a1 as i64 + 0xc) as *mut u32);
  v31 = a1[2];
  if (v31 != -1 && (v14 = *((v31 + 8) as *mut i64), *((v31 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v33,0x10966b5d8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d8,8) as *mut i64;
  if v19 != core::ptr::null_mut__ { // branch-flip
    v19[8] = v40._0_8_;
    v19[9] = v40._8_8_;
    v14 = a1[4];
    v19[0xd] = a1[3];
    v19[0xe] = v14;
    v19[0x15] = v43;
    v19[0x16] = v44;
    v19[0x17] = v45;
    v19[0x18] = v46;
    v19[0x19] = v47;
    v19[0x1a] = v48;
    *(&mut v19[0xf] as *mut [u8; 16]) = v9._0_16_;
    *(&mut v19[0x11] as *mut [u8; 16]) = v41._0_16_;
    *v19 = v4;
    v19[1] = v18 as i64;
    v19[2] = v13;
    v19[3] = v12;
    v19[4] = v3;
    v19[5] = v5;
    *(&mut v19[6] as *mut i32) = v20;
    *((v19 as i64 + 0x34) as *mut u32) = v26;
    v19[7] = v32 as i64;
    v19[10] = v15;
    *(&mut v19[0xb] as *mut u32) = v1;
    *((v19 as i64 + 0x5c) as *mut u32) = v2;
    v19[0xc] = v31;
    v19[0x1b] = v49;
    *(&mut v19[0x13] as *mut [u8; 16]) = v42._0_16_;
    *(&mut v19[0x7a] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d25ed0 */ panic!("kuna: unstructured goto to label_102d25ed0");
    }
    *v32 = v19 as u64;
    v32[1] = 0x10966ad98;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v33 + 0x298,v32,0x10966adb8,0x10966b5d8);
    v7._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(&mut v10);
    v18 = SUB168(v7._0_16_,0);
    if v16[8] == 0 {
      if (v18 != core::ptr::null_mut__ && (v15 = *v18, *v18 = v15 + 1, v15 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))();
        return;
      }
      v15 = *v16;
      *v16 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v29);
      }
      *a0 = 1;
      a0[1] = v18 as i64;
      a0[2] = -1;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v33,v1,v2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v32 != core::ptr::null_mut__ {
      *v32 = v18 as u64;
      v32[1] = SUB168(v7._0_16_,8);
      *(&mut v32[4] as *mut u8) = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v10,v33 + 0x278,2);
      v34 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v17 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v17 = 0x109672d48;
      v17[1] = 0x111;
      v17[2] = 0;
      *(&mut v17[4] as *mut u8) = 0;
      v17[5] = 0x10966b610;
      v17[6] = SUB128(v34,0);
      *(&mut v17[7] as *mut i32) = SUB124(v34,8);
      v6._8_8_ = v50;
      v6._0_8_ = v10 as u64;
      *(&mut v17[8] as *mut [u8; 16]) = v6._0_16_;
      v17[10] = v51;
      v17[0xb] = v32 as u64;
      v17[0xc] = 0x10966b5f0;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v17,0);
      v11 = 2;
      v39 = v17;
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3d8);
// label_102d25ed0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  (*(SoftwareBreakpoint(1,0x102d25eec) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d25ef0; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE6configB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_router::OpenRouterModelProvider, delta_model_providers::open_router::OpenRouterCatalogModel>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: i64)
{
  let mut v1: i64; // stack - 0x108 | x0 | x8
  let mut v2: u64; // stack - 0xd0 | x10 | x8
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x78 | stack - 0x80 | stack - 0xf0
  let mut v4: [u8; 16]; // q0 | q2 | stack - 0x100 | stack - 0x78 | stack - 0x80
  let mut v5: [u8; 16]; // q0 | q1 | stack - 0x78 | stack - 0x80 | stack - 0xf0
  let mut v6: [u8; 16]; // q0 | stack - 0x78 | stack - 0x80
  let mut v7: u64; // d0 | stack - 0xc0
  let mut v8: u64; // d0 | stack - 0xa8
  let mut v9: u64; // stack - 0x80 | x8
  let mut v10: *mut u64; // x0 | x20 | x25
  let mut v11: i64; // x0 | x21
  let mut v12: i64; // stack - 0x108 | x0 | x25 | x8
  let mut v13: u8; // w9
  let mut v14: u8; // w9
  let mut v15: u8; // w9
  let mut v16: u8; // w9
  let mut v17: u64; // x9
  let mut v18: u64; // x9
  let mut v19: u64; // x9
  let mut v20: u64; // x9
  let mut v21: u64; // x9
  let mut v22: u64; // x9
  let mut v23: u64; // stack - 0x120 | x12 | x23 | x24 | x8 | x9
  let mut v24: u64; // x9
  let mut v25: u64; // x12
  let mut v26: u64; // x12
  let mut v27: u64; // x12
  let mut v28: u64; // x12
  let mut v29: u64; // x12
  let mut v30: u64; // x12
  let mut v31: u64; // x12
  let mut v32: u64; // x12
  let mut v33: u64; // x12
  let mut v34: i64; // x13
  let mut v35: i64; // stack - 0x128 | x13 | x22 | x23 | x24
  let mut v36: u64; // x0 | x23 | x9
  let mut v37: i64; // x23 | x24 | x25
  let mut v38: u64; // stack - 0x110 | stack - 0xe0 | x23 | x24 | x25 | x28
  let mut v39: i64; // x0 | x22 | x25
  let mut v40: u64; // stack - 0xe0 | x11 | x25
  let mut v41: u64; // stack - 0x110 | stack - 0x120 | x12 | x23 | x25 | x8 | x9
  let mut v42: *mut [u8; 16]; // stack - 0x118 | x0 | x26 | x8
  let mut v43: *mut [u8; 16]; // stack - 0xd8 | x0 | x27
  let mut v44: *mut [u8; 16]; // stack - 0xd8 | x0 | x26 | x27
  let mut v45: i64; // x27
  let mut v46: u64; // x24 | x28
  let mut v47: [u8; 16]; // q2 | stack - 0x100
  let mut v48: i64; // stack - 0xc8 | x0 | x11 | x8
  let mut v49: u64; // q0 | stack - 0xb8
  let mut v50: u64; // stack - 0xb0 | x10
  let mut v51: u64; // q0 | stack - 0xa0
  let mut v52: u64; // stack - 0x98 | x10
  let mut v53: u64; // d0 | stack - 0x78 | stack - 0x90
  let mut v54: u64; // q0 | stack - 0x70 | stack - 0x88
  let mut v55: u64; // d0 | stack - 0x78
  let mut v56: u64; // q0 | stack - 0x70 | x8
  
  v10 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router22OpenRouterCatalogModelE3getBO_EB1K_(a1 + 0x18,a2 + 0x38) as *mut u64;
  if v10 != core::ptr::null_mut__ {
    v38 = 0x555555555555555;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,&mut v10[6]);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v10[9]);
    v46 = v10[0xe];
    v35 = v46 * 0x18;
    if 0x555555555555556 <= v46 { // branch-flip
      v36 = 0;
    }
    else {
      v44 = *v10 as *mut [u8; 16];
      v2 = v10[1];
      v23 = v25;
      v16 = v13;
      if v35 == 0 {
        /* kuna: unstructured goto to label_102d26044 */ panic!("kuna: unstructured goto to label_102d26044");
      }
      v39 = v10[0xd];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = 8;
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,8);
      v16 = v17 as u8;
      if v11 != 0 {
        v23 = v26;
        if v46 != 0 {
          v37 = 0;
          v36 = v17;
          v38 = v46;
          loop {
            v16 = v36 as u8;
            if v35 - v37 == 0 {
              break;
            }
            v38 -= 1;
            v12 = v39 + 0x18;
            v42 = (v11 + v37) as *mut [u8; 16];
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,v39);
            v16 = v18 as u8;
            v3._8_8_ = v55;
            v3._0_8_ = v9;
            *v42 = v3._0_16_;
            *(v42[1] as *mut u64) = v56;
            v37 += 0x18;
            v39 = v12;
            v36 = v18;
            v23 = v27;
            if !(v38 != 0) {
              break;
            }
          }
        }
        v40 = v10[0x11];
        v35 = v40 * 0x18;
        v43 = v44;
        if v40 <= 0x555555555555555 {
          /* kuna: unstructured goto to label_102d2605c */ panic!("kuna: unstructured goto to label_102d2605c");
        }
        loop {
          v38 = 0;
          loop {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v38,v35);
            v23 = v28;
            v16 = v14;
// label_102d26044:
            v11 = 8;
            v40 = v10[0x11];
            v35 = v40 * 0x18;
            v43 = v44;
            if v38 < v40 {
              break;
            }
// label_102d2605c:
            if v35 == 0 {
              v39 = 8;
              /* kuna: unstructured goto to label_102d260e0 */ panic!("kuna: unstructured goto to label_102d260e0");
            }
            v44 = v10[0x10] as *mut [u8; 16];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v38 = 8;
            v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,8);
            v16 = v19 as u8;
            if v39 != 0 {
              v23 = v29;
              if v40 == 0 {
                /* kuna: unstructured goto to label_102d260e0 */ panic!("kuna: unstructured goto to label_102d260e0");
              }
              v37 = 0;
              v36 = v19;
              v38 = v40;
              /* kuna: unstructured goto to label_102d26094 */ panic!("kuna: unstructured goto to label_102d26094");
            }
          }
        }
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v36,v35);
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(&mut a0[1],a2);
  *a0 = 2;
  return;
  loop {
    v38 -= 1;
    v42 = (v39 + v37) as *mut [u8; 16];
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,v44);
    v16 = v20 as u8;
    v4._8_8_ = v55;
    v4._0_8_ = v9;
    *v42 = v4._0_16_;
    *(v42[1] as *mut u64) = v56;
    v37 += 0x18;
    v44 = &mut v44[1][8] as *mut [u8; 16];
    v36 = v20;
    v23 = v30;
    if v38 == 0 {
      break;
    }
// label_102d26094:
    v16 = v36 as u8;
    if v35 == v37 {
      break;
    }
  }
// label_102d260e0:
  v38 = v10[0x14];
  v35 = v38 * 0x18;
  v44 = v43;
  if v38 <= 0x555555555555555 {
    /* kuna: unstructured goto to label_102d2610c */ panic!("kuna: unstructured goto to label_102d2610c");
  }
  v41 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v41,v35);
    v23 = v31;
    v40 = v41;
    v16 = v15;
// label_102d2610c:
    if v35 == 0 {
      v48 = 8;
      /* kuna: unstructured goto to label_102d2619c */ panic!("kuna: unstructured goto to label_102d2619c");
    }
    v44 = v10[0x13] as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = 8;
    v48 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v35,8);
    v16 = v21 as u8;
    if !(v48 == 0) {
      break;
    }
  }
  v23 = v32; // branch-flip
  if v38 != 0 {
    v37 = 0;
    v36 = v21;
    v41 = v38;
    loop {
      v16 = v36 as u8;
      if v35 - v37 == 0 {
        break;
      }
      v41 -= 1;
      v42 = &mut v44[1][8] as *mut [u8; 16];
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,v44);
      v16 = v22 as u8;
      v5._8_8_ = v55;
      v5._0_8_ = v9;
      *((v48 + v37) as *mut [u8; 16]) = v5._0_16_;
      *(((v48 + v37) as *mut [u8; 16])[1] as *mut u64) = v56;
      v37 += 0x18;
      v44 = v42;
      v36 = v22;
      v23 = v33;
      if !(v41 != 0) {
        break;
      }
    }
    v44 = v43;
  }
  else {
    v44 = v43;
  }
// label_102d2619c:
  v35 = v10[0x15];
  v47 = *(&mut v10[4] as *mut [u8; 16]);
  v5._0_16_ = *(&mut v10[2] as *mut [u8; 16]);
  v3._0_16_ = v5._0_16_;
  v4._0_16_ = v47;
  if v35 != -2 { // branch-flip
    v23 = v10[0x18] ^ 0x8000000000000000;
    if 0 <= (v10[0x18] as i64) {
      v23 = 2;
    }
    if v23 != 0 { // branch-flip
      if v23 != 1 { // branch-flip
        v23 = v10[0x1a];
        v37 = v23 * 0x18;
        if v23 <= 0x555555555555555 {
          /* kuna: unstructured goto to label_102d2621c */ panic!("kuna: unstructured goto to label_102d2621c");
        }
        v36 = 0;
        loop {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v36,v37);
          v23 = v24;
          v35 = v34;
// label_102d2621c:
          if v37 == 0 {
            v23 = 0;
            v42 = 0x8 as *mut [u8; 16];
            /* kuna: unstructured goto to label_102d262cc */ panic!("kuna: unstructured goto to label_102d262cc");
          }
          v12 = v10[0x19];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,8) as *mut [u8; 16];
          v36 = 8;
          if !(v42 == core::ptr::null_mut__) {
            break;
          }
        }
        if v23 != 0 { // branch-flip
          v45 = 0;
          v41 = v23;
          loop {
            if v37 - v45 == 0 {
              break;
            }
            v41 -= 1;
            v1 = v12 + 0x18;
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,v12);
            v6._8_8_ = v55;
            v6._0_8_ = v9;
            *(&mut (*v42)[v45] as *mut [u8; 16]) = v6._0_16_;
            *((&mut (*v42)[v45] as *mut [u8; 16])[1] as *mut u64) = v56;
            v45 += 0x18;
            v12 = v1;
            if !(v41 != 0) {
              break;
            }
          }
          v44 = v43;
        }
        else {
          v23 = 0;
        }
        v3._0_16_ = v5._0_16_;
        v4._0_16_ = v47;
      }
      else {
        v23 = 0x8000000000000001;
      }
    }
    else {
      v23 = 0x8000000000000000;
    }
// label_102d262cc:
    if v35 != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,&mut v10[0x15]);
      v53 = v55;
      v54 = v56;
      v3._0_16_ = v5._0_16_;
      v4._0_16_ = v47;
    }
    else {
      v9 = 0xffffffffffffffff;
    }
    v16 = *(&mut v10[0x1b] as *mut u8);
  }
  else {
    v9 = 0xfffffffffffffffe;
  }
  *(&mut a0[4] as *mut [u8; 16]) = v4._0_16_;
  a0[6] = v7;
  a0[7] = v49;
  a0[8] = v50;
  a0[9] = v8;
  a0[10] = v51;
  a0[0xb] = v52;
  a0[0xc] = v46;
  a0[0xd] = v11;
  a0[0xe] = v46;
  a0[0xf] = v40;
  a0[0x10] = v39;
  a0[0x11] = v40;
  a0[0x12] = v38;
  a0[0x13] = v48;
  a0[0x14] = v38;
  *a0 = v44 as u64;
  a0[1] = v2;
  *(&mut a0[2] as *mut [u8; 16]) = v3._0_16_;
  a0[0x15] = v9;
  a0[0x16] = v53;
  a0[0x17] = v54;
  a0[0x18] = v23;
  a0[0x19] = v42 as u64;
  a0[0x1a] = v23;
  *(&mut a0[0x1b] as *mut u8) = v16;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d26360; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE13store_api_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::google::GoogleModelProvider, google_ai::Model>>::store_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE13store_api_keyB4_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: i32; // w19
  let mut v2: u64; // stack - 0x100 | stack - 0xf0 | w8 | w9 | x25
  let mut v3: [u8; 16]; // q0 | stack - 0xe0
  let mut v4: bool; // tmpzr | zr
  let mut v5: bool; // tmpzr
  let mut v6: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v7: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v8: i64; // q0 | tmp_ldxn | x8
  let mut v9: *mut (); // x0 | x26
  let mut v10: *mut i64; // x0 | x1 | x20 | x24 | x28
  let mut v11: *mut i64; // x0
  let mut v12: u64; // x0
  let mut v13: i64; // x28 | x8
  let mut v14: u32; // stack - 0x12c | w20 | w8
  let mut v15: *mut i64; // x1 | x20 | x28
  let mut v16: i64; // x22
  let mut v17: i64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v18: *mut (); // x27
  let mut v19: [u8; 16]; // q0 | stack - 0x120
  let mut v20: i64; // d8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x110
  let mut v22: *mut (); // stack - 0xf8 | x0 | x26
  let mut v23: u64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v24: [u8; 16]; // q2 | stack - 0xd0
  let mut v25: [u8; 16]; // q1 | stack - 0xc0
  let mut v26: i64; // d0 | stack - 0xb0
  let mut v27: i64; // q0 | stack - 0xa8
  let mut v28: i64; // d0 | stack - 0xa0
  let mut v29: i64; // q0 | stack - 0x98
  let mut v30: i64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88
  let mut v32: i64; // stack - 0x80 | x8
  
  v19 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
  v1 = *((a1 as i64 + 0xa0) as *mut i32);
  if v1 == 0 {
    /* kuna: unstructured goto to label_102d26440 */ panic!("kuna: unstructured goto to label_102d26440");
  }
  v14 = *((a1 as i64 + 0xa4) as *mut u32);
  v16 = *((a1 as i64 + 0xa8) as *mut i64);
  if (v16 != -1 && (v6 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v6 + 1, v6 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d26728) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v21._0_16_ = *((a1 as i64 + 0xb0) as *mut [u8; 16]);
  v6 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
  if v2 as i32 != 0 {
    v4 = v1 == v2 as i32;
    v5 = v14 == v2._4_4_;
    if v22 != 0xffffffffffffffff as *mut () {
      v7 = *((v22 as i64 + 8) as *mut i64);
      *((v22 as i64 + 8) as *mut i64) = v7 + -1;
      LORelease();
      if v7 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      }
    }
    if v4 && v5 {
      v17 = *((a1 as i64 + 0x78) as *mut u64);
      v10 = (v14 as u64) as *mut i64;
      loop {
        v15 = a2;
        if 0 <= v17 {
          if v17 != 0 { // branch-flip
            v18 = *((a1 as i64 + 0x70) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a2 = 0x1 as *mut i64;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d26434 */ panic!("kuna: unstructured goto to label_102d26434");
            }
            memcpy(v9,v18,v17);
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
            v22 = v9;
          }
          else {
            v22 = 0x1 as *mut ();
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
          }
          if v13 != -1 {
            v20 = a3[1];
            v13 = a3[2];
            if (v13 == -1 || (v8 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x10966b5a0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x408,8) as *mut i64;
              if v10 != core::ptr::null_mut__ { // branch-flip
                v8 = v15[1];
                *v10 = *v15;
                v10[1] = v8;
                v10[2] = v15[2];
                v10[3] = v17;
                v10[4] = v22 as i64;
                v10[5] = v17;
                *(&mut v10[6] as *mut [u8; 16]) = NEON_ext(v19,v19,8,1);
                v10[8] = v7;
                *(&mut v10[9] as *mut i32) = v1;
                *((v10 as i64 + 0x4c) as *mut u32) = v14;
                v10[10] = v16;
                v10[0xb] = v21._0_8_;
                v10[0xc] = v21._8_8_;
                v10[0xd] = v20;
                v10[0xe] = v13;
                v7 = a3[4];
                v10[0xf] = a3[3];
                v10[0x10] = v7;
                v10[0x17] = v26;
                v10[0x18] = v27;
                v10[0x19] = v28;
                v10[0x1a] = v29;
                v10[0x1b] = v30;
                v10[0x1c] = v31;
                v10[0x1d] = v32;
                *(&mut v10[0x11] as *mut [u8; 16]) = v3._0_16_;
                *(&mut v10[0x13] as *mut [u8; 16]) = v24._0_16_;
                *(&mut v10[0x15] as *mut [u8; 16]) = v25._0_16_;
                *(&mut v10[0x80] as *mut u8) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                if v11 != core::ptr::null_mut__ {
                  *v11 = v10 as i64;
                  v11[1] = 0x10966add8;
                  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECshdRJxU4jLHg_21delta_model_providers(a0,v6 + 0x298,v11,0x10966ad78,0x10966b5a0);
                  return;
                }
              }
              else {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x408);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
            (*(SoftwareBreakpoint(1,0x102d26728) as *mut *const ()))();
            return;
          }
          v2 = v17;
          v23 = v17;
          __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtBI_12ModelCatalogNtNtBK_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_key0EBK_(&mut v2,v6);
          __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE20refresh_settings_keyB4_(a1,a3);
          *a0 = 1;
          a0[1] = 0;
          a2 = v15;
          if (v1 == 0 || (v16 == -1)) {
            /* kuna: unstructured goto to label_102d26660 */ panic!("kuna: unstructured goto to label_102d26660");
          }
          /* kuna: unstructured goto to label_102d26638 */ panic!("kuna: unstructured goto to label_102d26638");
        }
        a2 = core::ptr::null_mut__;
        v15 = v10;
// label_102d26434:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v17);
// label_102d26440:
        v14 = v15 as u32;
        v6 = *a3;
        __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
        if v2 as i32 != 0 {
          /* kuna: unstructured goto to label_102d266c0 */ panic!("kuna: unstructured goto to label_102d266c0");
        }
        v17 = *((a1 as i64 + 0x78) as *mut u64);
        v10 = v15;
      }
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  if v16 != -1 {
// label_102d26638:
    v6 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    }
  }
// label_102d26660:
  v6 = *a2;
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v6,1); // tail-call
    return;
  }
  return;
// label_102d266c0:
  if v22 != 0xffffffffffffffff as *mut () {
    v6 = *((v22 as i64 + 8) as *mut i64);
    *((v22 as i64 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  /* kuna: unstructured goto to label_102d26660 */ panic!("kuna: unstructured goto to label_102d26660");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d26728; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE18install_if_currentB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::google::GoogleModelProvider, google_ai::Model>>::install_if_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE18install_if_currentB4_(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64, mut a3: *mut u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x868 | stack - 0x870
  let mut v2: [u8; 16]; // q2 | stack - 0x1c0 | stack - 0x858 | stack - 0x860
  let mut v3: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x848 | stack - 0x850
  let mut v4: [u8; 16]; // q0 | stack - 0x448 | stack - 0x450 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x90
  let mut v5: [u8; 16]; // q0 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x560
  let mut v6: [i64; 7]; // stack - 0x800 | x8
  let mut v7: i64; // stack - 0x8a0 | x0 | x8
  let mut v8: u64; // d0 | stack - 0x310 | stack - 0x450 | stack - 0x7c8
  let mut v9: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x308 | stack - 0x310 | stack - 0x590 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x8d0 | stack - 0x8d8 | x8
  let mut v10: u64; // stack - 0x8d8
  let mut v11: i64; // d1 | stack - 0x308 | stack - 0x590 | x8
  let mut v12: i64; // stack - 0x870 | x9
  let mut v13: [u8; 56]; // stack - 0x6c8
  let mut v14: [u8; 256]; // stack - 0x690 | w8
  let mut v15: *mut i64; // stack - 0x888 | stack - 0x890 | x8
  let mut v16: [u8; 296]; // stack - 0x438
  let mut v17: i64; // tmp_ldxn | x19 | x8
  let mut v18: *mut i64; // stack - 0x888 | stack - 0x890 | x0 | x21 | x28 | x8 | x9
  let mut v19: u64; // stack - 0x2d8 | stack - 0x560 | x0
  let mut v20: *mut i64; // stack - 0x878 | stack - 0x888 | x22 | x28 | x8 | x9
  let mut v21: i64; // x20
  let mut v22: *mut i64; // stack - 0x878 | x22 | x23 | x8
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: u64; // stack - 0x8d0
  let mut v25: u64; // d0 | stack - 0x8c8
  let mut v26: u64; // q0 | stack - 0x8c0
  let mut v27: u64; // stack - 0x8b8
  let mut v28: u64; // d1 | ram 0x10966b5c8 | stack - 0x8b0
  let mut v29: u64; // q1 | ram 0x10966b5d0 | stack - 0x8a8
  let mut v30: i64; // stack - 0x898 | x1 | x8
  let mut v31: *mut i64; // stack - 0x878 | stack - 0x888 | stack - 0x890 | x22 | x28 | x8 | x9
  let mut v32: i64; // stack - 0x880 | x9
  let mut v33: *mut i64; // stack - 0x878 | x22 | x8
  let mut v34: i64; // d0 | stack - 0x868
  let mut v35: i64; // q0 | stack - 0x860 | x1
  let mut v36: i64; // d1 | stack - 0x858
  let mut v37: i64; // q1 | stack - 0x850
  let mut v38: i64; // d2 | stack - 0x848 | x1
  let mut v39: i64; // d0 | q2 | stack - 0x840
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0x838 | x1
  let mut v41: [u8; 16]; // d2 | q0 | q1 | stack - 0x828
  let mut v42: [u8; 16]; // d0 | q2 | stack - 0x818
  let mut v43: i64; // q0 | stack - 0x808 | x8
  let mut v44: u64; // d0 | stack - 0x310 | stack - 0x7c8
  let mut v45: u64; // q0 | stack - 0x308 | stack - 0x7c0
  let mut v46: u64; // stack - 0x7b8 | x8
  let mut v47: u64; // q1 | stack - 0x300 | stack - 0x588
  let mut v48: i64; // q1 | stack - 0x2e0 | stack - 0x568 | x1
  let mut v49: i64; // d1 | stack - 0x2c8 | stack - 0x550 | x1
  let mut v50: u64; // q1 | stack - 0x2c0 | stack - 0x548
  let mut v51: u64; // d2 | stack - 0x2b8 | stack - 0x540
  let mut v52: u64; // q2 | stack - 0x2b0 | stack - 0x538
  let mut v53: u64; // d1 | stack - 0x2a8 | stack - 0x530
  let mut v54: u64; // q1 | stack - 0x2a0 | stack - 0x528
  let mut v55: u64; // q0 | stack - 0x308 | stack - 0x448 | stack - 0x7c0
  let mut v56: u64; // stack - 0x300 | stack - 0x440 | stack - 0x7b8 | x8
  let mut v57: u64; // d0 | q1 | stack - 0x300 | stack - 0x588 | stack - 0x7b8 | stack - 0x8c8 | x8
  let mut v58: i64; // q0 | stack - 0x2f8 | stack - 0x580 | stack - 0x8c0 | x1
  let mut v59: u64; // stack - 0x2f0 | stack - 0x578 | stack - 0x8b8
  let mut v60: u64; // stack - 0x2e8 | stack - 0x8b0
  let mut v61: i64; // stack - 0x2e0 | stack - 0x8a8
  let mut v62: i64; // stack - 0x2d8 | stack - 0x8a0
  let mut v63: i64; // stack - 0x2d0 | stack - 0x898 | x8
  let mut v64: i64; // d1 | stack - 0x2c8 | stack - 0x550
  let mut v65: u64; // q1 | stack - 0x2c0 | stack - 0x548
  let mut v66: u64; // d2 | stack - 0x2b8 | stack - 0x540
  let mut v67: u64; // q2 | stack - 0x2b0 | stack - 0x538
  let mut v68: u64; // d1 | stack - 0x2a8 | stack - 0x530
  let mut v69: u64; // q1 | stack - 0x2a0 | stack - 0x528
  let mut v70: i64; // d0 | stack - 0x1a0 | stack - 0x840
  let mut v71: u64; // q0 | stack - 0x198 | stack - 0x838
  let mut v72: u64; // d0 | stack - 0x190 | stack - 0x830
  let mut v73: u64; // q0 | stack - 0x188 | stack - 0x828
  let mut v74: u64; // d2 | stack - 0x180 | stack - 0x820
  let mut v75: u64; // q2 | stack - 0x178 | stack - 0x818
  let mut v76: u64; // d0 | stack - 0x170 | stack - 0x810
  let mut v77: i64; // q0 | stack - 0x168 | stack - 0x808
  let mut v78: u64; // stack - 0x440 | stack - 0x7b8 | stack - 0x80 | x8
  
  if a0[0x1a] != a1 {
    v18 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
    v17 = a2[1];
    v21 = a2[2];
    if v21 != 0 {
      v22 = (v17 + 0x28) as *mut i64;
      loop {
        if v22[-3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22[-2],v22[-3],1);
        }
        if *v22 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22[1],*v22,1);
        }
        if v22[3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22[4],v22[3],1);
        }
        v22 = &mut v22[0xe];
        v21 -= 1;
        if !(v21 != 0) {
          break;
        }
      }
    }
    if *a2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,*a2 * 0x70,8);
    }
    return v18;
  }
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCsjE2xHDBRdFN_9google_ai5ModelE5clearCshdRJxU4jLHg_21delta_model_providers(&mut a0[3]);
  v18 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
    v23 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v30 = SUB168(v23,8);
    v7 = SUB168(v23,0);
    v18[1] = v30;
    *(&mut v18[2] as *mut u8) = 1;
  }
  else {
    v7 = *v18;
    v30 = v18[1];
  }
  v27 = SUB168(dat_10966b5b8,8);
  v26 = SUB168(dat_10966b5b8,0);
  v28 = dat_10966b5c8;
  v29 = dat_10966b5d0;
  *v18 = v7 + 1;
  v10 = 0;
  v24 = 8;
  v25 = 0;
  v32 = *a2;
  v18 = a2[1] as *mut i64;
  v22 = &mut v18[a2[2] * 0xe];
  v15 = v18;
  v31 = v18;
  v33 = v22;
  if a2[2] != 0 {
    loop {
      v20 = &mut v18[0xe];
      if *v18 == 2 {
        /* kuna: unstructured goto to label_102d26b50 */ panic!("kuna: unstructured goto to label_102d26b50");
      }
      v34 = v18[1];
      v35 = v18[2];
      v36 = v18[3];
      v37 = v18[4];
      v38 = v18[5];
      v39 = v18[6];
      v40._0_16_ = *(&mut v18[7] as *mut [u8; 16]);
      v41._0_16_ = *(&mut v18[9] as *mut [u8; 16]);
      v42._0_16_ = *(&mut v18[0xb] as *mut [u8; 16]);
      v43 = v18[0xd];
      v12 = *v18;
      (*(a0[0x12] as *mut *const ()))(v6,&mut v12);
      if v6[0] != 2 { // branch-flip
        memcpy(v13,v6,0x138);
        if v14[0] != 0x19 { // branch-flip
          v8 = v44;
          v55 = v45;
          v3._8_8_ = v38;
          v3._0_8_ = v37;
          v70 = v39;
          v71 = v40._0_8_;
          v72 = v40._8_8_;
          v73 = v41._0_8_;
          v74 = v41._8_8_;
          v75 = v42._0_8_;
          v76 = v42._8_8_;
          v77 = v43;
          v1._8_8_ = v34;
          v1._0_8_ = v12;
          v2._8_8_ = v36;
          v2._0_8_ = v35;
          v56 = v46;
          v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut a0[10],&mut v8);
          v4._8_8_ = v45;
          v4._0_8_ = v44;
          v78 = v46;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCsjE2xHDBRdFN_9google_ai5ModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v9,&mut a0[3],v19,v4,v1);
          v5._8_8_ = v63;
          v5._0_8_ = v62;
          v49 = v64;
          v50 = v65;
          v51 = v66;
          v52 = v67;
          v53 = v68;
          v54 = v69;
          v11 = v9._8_8_;
          v47 = v57;
          v48 = v61;
          if v9._8_8_ != 2 {
            v19 = v62;
            if v58 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v59,v58,1);
              v19 = v5._0_8_;
            }
            v5._0_8_ = v19;
            if v48 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._0_8_,v48,1);
            }
            if v49 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v49,1);
            }
          }
          v9._8_8_ = v45;
          v9._0_8_ = v44;
          v57 = v46;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,v14);
          v8 = v9._0_8_;
          v55 = v9._8_8_;
          v3._8_8_ = v38;
          v3._0_8_ = v37;
          v70 = v39;
          v71 = v40._0_8_;
          v72 = v40._8_8_;
          v73 = v41._0_8_;
          v74 = v41._8_8_;
          v75 = v42._0_8_;
          v76 = v42._8_8_;
          v77 = v43;
          v1._8_8_ = v34;
          v1._0_8_ = v12;
          v2._8_8_ = v36;
          v2._0_8_ = v35;
          v56 = v57;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCsjE2xHDBRdFN_9google_ai5ModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v9,&mut a0[3],&mut v8,v1);
          v49 = v64;
          v50 = v65;
          v51 = v66;
          v52 = v67;
          v53 = v68;
          v54 = v69;
          v11 = v9._8_8_;
          v47 = v57;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCsjE2xHDBRdFN_9google_ai5ModelEECshdRJxU4jLHg_21delta_model_providers(&mut v11);
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,v14);
        }
        v8 = v9._0_8_;
        v55 = v9._8_8_;
        v56 = v57;
        memcpy(v1,v6,0x138);
        v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v7,&mut v8);
        v4._8_8_ = v55;
        v4._0_8_ = v8;
        v78 = v56;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v9,&mut v10,v19,v4,v1);
        memcpy(&mut v11,&mut v9[8],0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCseVDtDuS7p7U_14language_model13LanguageModelEECshdRJxU4jLHg_21delta_model_providers(&mut v11);
      }
      else {
        if v35 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v35,1);
        }
        if v38 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
        }
        if v40._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41._0_8_,v40._8_8_,1);
        }
      }
      v18 = v20;
      if !(v20 != v22) {
        break;
      }
    }
    v20 = v22;
// label_102d26b50:
    v31 = v20;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsjE2xHDBRdFN_9google_ai5ModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v15);
  v9._8_8_ = v24;
  v9._0_8_ = v10;
  v57 = v25;
  v58 = v26;
  v60 = v28;
  v59 = v27;
  v62 = v7;
  v61 = v29;
  v63 = v30;
  (*(a0[0x13] as *mut *const ()))(v16,v9);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = 1;
    v18[1] = 1;
    memcpy(&mut v18[2],v16,0x128);
    v17 = *v18;
    *v18 = v17 + 1;
    if 0 <= v17 {
      v22 = &mut a0[1];
      if *a0 != 0 { // branch-flip
        if *a0 != 1 { // branch-flip
          v17 = *(*v22 as *mut i64);
          *(*v22 as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v22);
          }
        }
        else {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v22);
          v20 = *v22 as *mut i64;
          if v20 != core::ptr::null_mut__ {
            v17 = *v20;
            *v20 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v22);
            }
          }
        }
      }
      else {
        v17 = *(*v22 as *mut i64);
        *(*v22 as *mut i64) = v17 + -1;
        LORelease();
        if v17 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v22);
        }
      }
      *a0 = 0;
      a0[1] = v18 as i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return v18;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
  }
  v18 = (*(SoftwareBreakpoint(1,0x102d26cb8) as *mut *const ()))() as *mut i64; // jump-as-call
  return v18;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d26cb8; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE20refresh_settings_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::google::GoogleModelProvider, google_ai::Model>>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE20refresh_settings_keyB4_(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // stack - 0x148 | w10 | w24
  let mut v2: u32; // stack - 0x144 | w25 | w8
  let mut v3: i64; // stack - 0x158 | x21 | x9
  let mut v4: i64; // x22
  let mut v5: i64; // stack - 0x150 | x10 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x78
  let mut v7: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v8: i32; // stack - 0x130 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0xe8 | stack - 0xf0 | w8 | w9
  let mut v10: *mut i64; // stack - 0x80 | x0
  let mut v11: u64; // stack - 0x110
  let mut v12: i64; // tmp_ldxn | x25 | x8
  let mut v13: i64; // tmp_ldxn | x19 | x8
  let mut v14: i64; // q0 | tmp_ldxn | x8
  let mut v15: i64; // tmp_ldxn | x0 | x26 | x8
  let mut v16: *mut i64; // stack - 0x140 | x0 | x19 | x9
  let mut v17: *mut u64; // x0 | x20 | x25 | x26
  let mut v18: *mut u64; // x0 | x19 | x25 | x26
  let mut v19: *mut i64; // stack - 0xf0 | x0 | x1 | x21 | x24 | x8
  let mut v20: *mut i64; // x0 | x27 | x8
  let mut v21: i32; // w28 | w9
  let mut v22: u32; // w11
  let mut v23: u32; // w11
  let mut v24: u32; // w11
  let mut v25: u32; // w11
  let mut v26: u32; // w11
  let mut v27: u32; // stack - 0x15c | w11 | w8
  let mut v28: i64; // x21
  let mut v29: u64; // x22
  let mut v30: *mut (); // x23
  let mut v31: i64; // stack - 0x168 | x22 | x27
  let mut v32: [u8; 12]; // w1:x0
  let mut v33: i32; // stack - 0x12c | w9
  let mut v34: i64; // q0 | stack - 0x128 | stack - 0xe8 | x0
  let mut v35: u64; // d1 | stack - 0x120 | stack - 0xe0
  let mut v36: u64; // q1 | stack - 0x118 | stack - 0xd8
  let mut v37: *mut u64; // stack - 0x108 | x0 | x19
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0
  let mut v39: [u8; 16]; // d1 | q1 | q2 | stack - 0x118 | stack - 0x120 | stack - 0xd8 | stack - 0xe0
  let mut v40: [u8; 16]; // q1 | stack - 0xd0
  let mut v41: i64; // d0 | stack - 0xc0
  let mut v42: i64; // q0 | stack - 0xb8
  let mut v43: i64; // d0 | stack - 0xb0
  let mut v44: i64; // q0 | stack - 0xa8
  let mut v45: i64; // d2 | stack - 0xa0
  let mut v46: i64; // q2 | stack - 0x98
  let mut v47: i64; // stack - 0x90 | x8
  let mut v48: u64; // stack - 0x78
  let mut v49: u64; // stack - 0x70 | x8
  
  v31 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v8,v31);
  v15 = __RNvCse8sEpx4w0MC_14delta_settings7current(v31);
  v15 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(v15 + 0x1e0,a0[0xe],a0[0xf]);
  if v15 == 0 {
    v30 = core::ptr::null_mut__;
    v21 = *(&mut a0[0x14] as *mut i32);
    if v21 != 0 {
      /* kuna: unstructured goto to label_102d26d1c */ panic!("kuna: unstructured goto to label_102d26d1c");
    }
// label_102d26d58:
    if v8 != 0 {
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      /* kuna: unstructured goto to label_102d26e08 */ panic!("kuna: unstructured goto to label_102d26e08");
    }
// label_102d26d68:
    v19 = a0[0x18] as *mut i64;
    if v19 == core::ptr::null_mut__ {
      if v30 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d272a0 */ panic!("kuna: unstructured goto to label_102d272a0");
      }
// label_102d26dc8:
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      if *(&mut a0[0x14] as *mut i32) != 0 {
        /* kuna: unstructured goto to label_102d26dd8 */ panic!("kuna: unstructured goto to label_102d26dd8");
      }
      /* kuna: unstructured goto to label_102d26e08 */ panic!("kuna: unstructured goto to label_102d26e08");
    }
    v15 = *v19;
    *v19 = v15 + 1;
    if v15 < 0 {
      (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v19 = *(*(&mut a0[0x18] as *mut [u8; 16]) as *mut *mut i64);
    v9._0_16_ = *(&mut a0[0x18] as *mut [u8; 16]);
    if ((v30 == core::ptr::null_mut__ || (a0[0x19] != v29)) || (memcmp(&mut v19[2],v30,v29) != 0)) {
      v15 = *v19;
      *v19 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
      }
      /* kuna: unstructured goto to label_102d26dc8 */ panic!("kuna: unstructured goto to label_102d26dc8");
    }
// label_102d27284:
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
    }
// label_102d272a0:
    if v8 == 0 {
      return;
    }
    if v34 != -1 {
      v15 = *((v34 + 8) as *mut i64);
      *((v34 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x50,8);
        return;
      }
      return;
    }
    return;
  }
  v30 = *((v15 + 8) as *mut *mut ());
  v29 = *((v15 + 0x10) as *mut u64);
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 == 0 {
    /* kuna: unstructured goto to label_102d26d58 */ panic!("kuna: unstructured goto to label_102d26d58");
  }
// label_102d26d1c:
  if ((v8 != 0 && (v21 == v8)) && (*((a0 as i64 + 0xa4) as *mut i32) == v33)) {
    /* kuna: unstructured goto to label_102d26d68 */ panic!("kuna: unstructured goto to label_102d26d68");
  }
  v9._4_4_ = v33;
  v9._0_4_ = v8;
  v9._8_8_ = v34;
  v39._8_8_ = v36;
  v39._0_8_ = v35;
// label_102d26dd8:
  v15 = a0[0x15];
  if v15 != -1 {
    v12 = *((v15 + 8) as *mut i64);
    *((v15 + 8) as *mut i64) = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
    }
  }
// label_102d26e08:
  *(&mut a0[0x14] as *mut [u8; 16]) = v9._0_16_;
  *(&mut a0[0x16] as *mut [u8; 16]) = v39._0_16_;
  if v30 != core::ptr::null_mut__ { // branch-flip
    v7._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v29);
    v19 = SUB168(v7._0_16_,8);
    v18 = SUB168(v7._0_16_,0);
    v17 = v18;
    if v19 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,v18) as *mut u64;
    }
    if v17 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v18,v19);
      /* kuna: unstructured goto to label_102d27284 */ panic!("kuna: unstructured goto to label_102d27284");
    }
    *v17 = 1;
    v17[1] = 1;
    memcpy(&mut v17[2],v30,v29);
    v19 = a0[0x18] as *mut i64;
  }
  else {
    v17 = core::ptr::null_mut__;
    v19 = a0[0x18] as *mut i64;
  }
  if v19 != core::ptr::null_mut__ {
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x18]);
    }
  }
  v19 = &mut a0[0x18];
  *v19 = v17 as i64;
  a0[0x19] = v29;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCsjE2xHDBRdFN_9google_ai5ModelE5clearCshdRJxU4jLHg_21delta_model_providers(&mut a0[3]);
  v16 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
  v27 = v22; // branch-flip
  if *a0 != 0 {
    if *a0 != 1 { // branch-flip
      v15 = *(a0[1] as *mut i64);
      *(a0[1] as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[1]);
        v27 = v26;
      }
    }
    else {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a0[1]);
      v20 = a0[1] as *mut i64;
      v27 = v23;
      if v20 != core::ptr::null_mut__ {
        v15 = *v20;
        *v20 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut a0[1]);
          v27 = v24;
        }
      }
    }
  }
  else {
    v15 = *(a0[1] as *mut i64);
    *(a0[1] as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      v27 = v25;
    }
  }
  *a0 = 0;
  a0[1] = v16 as i64;
  v12 = a0[0x10];
  v4 = a0[0x11];
  v3 = a0[0xc];
  v5 = a0[0xd];
  v15 = a0[0x1a] + 1;
  a0[0x1a] = v15;
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 != 0 { // branch-flip
    v27 = *((a0 as i64 + 0xa4) as *mut u32);
    v9._0_16_ = *(&mut a0[0x16] as *mut [u8; 16]);
    v30 = a0[0x15] as *mut ();
    if (v30 != 0xffffffffffffffff as *mut () && (v13 = *((v30 as i64 + 8) as *mut i64), *((v30 as i64 + 8) as *mut i64) = v13 + 1, v13 < 0)) {
      (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))();
      return;
    }
    v19 = *v19 as *mut i64;
    v38._0_16_ = v9._0_16_;
  }
  else {
    v19 = *v19 as *mut i64;
  }
  if v19 == core::ptr::null_mut__ {
    v9._0_16_ = ZEXT816(8) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v39._8_8_;
    v39._0_16_ = v7._0_16_ << 0x40;
    v10 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE18install_if_currentB4_(a0,v15,v9,a1) as *mut i64;
    v15 = *v10;
    *v10 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v10);
    }
    v11 = 1;
    v37 = core::ptr::null_mut__;
    if (v21 != 0 && (v30 != 0xffffffffffffffff as *mut ())) {
      v15 = *((v30 as i64 + 8) as *mut i64);
      *((v30 as i64 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x50,8);
      }
    }
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11); // return-dupe
    return;
  }
  v13 = *v19;
  *v19 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))();
    return;
  }
  v28 = a0[0x19];
  v1 = *(&mut a1[1] as *mut u32);
  v2 = *((a1 as i64 + 0xc) as *mut u32);
  v13 = a1[2];
  if (v13 != -1 && (v14 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v31,0x10966b5d8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d8,8) as *mut i64;
  if v20 != core::ptr::null_mut__ { // branch-flip
    v20[8] = v38._0_8_;
    v20[9] = v38._8_8_;
    v14 = a1[4];
    v20[0xd] = a1[3];
    v20[0xe] = v14;
    v20[0x15] = v41;
    v20[0x16] = v42;
    v20[0x17] = v43;
    v20[0x18] = v44;
    v20[0x19] = v45;
    v20[0x1a] = v46;
    *(&mut v20[0xf] as *mut [u8; 16]) = v9._0_16_;
    *(&mut v20[0x11] as *mut [u8; 16]) = v39._0_16_;
    *v20 = v4;
    v20[1] = v19 as i64;
    v20[2] = v28;
    v20[3] = v12;
    v20[4] = v3;
    v20[5] = v5;
    *(&mut v20[6] as *mut i32) = v21;
    *((v20 as i64 + 0x34) as *mut u32) = v27;
    v20[7] = v30 as i64;
    v20[10] = v15;
    *(&mut v20[0xb] as *mut u32) = v1;
    *((v20 as i64 + 0x5c) as *mut u32) = v2;
    v20[0xc] = v13;
    v20[0x1b] = v47;
    *(&mut v20[0x13] as *mut [u8; 16]) = v40._0_16_;
    *(&mut v20[0x7a] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v17 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d272e8 */ panic!("kuna: unstructured goto to label_102d272e8");
    }
    *v17 = v20 as u64;
    v17[1] = 0x10966adf8;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v31 + 0x298,v17,0x10966adb8,0x10966b5d8);
    v7._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(&mut v10);
    v19 = SUB168(v7._0_16_,0);
    if v16[8] == 0 {
      if (v19 != core::ptr::null_mut__ && (v15 = *v19, *v19 = v15 + 1, v15 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))();
        return;
      }
      v15 = *v16;
      *v16 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      }
      *a0 = 1;
      a0[1] = v19 as i64;
      a0[2] = -1;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v31,v1,v2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v17 != core::ptr::null_mut__ {
      *v17 = v19 as u64;
      v17[1] = SUB168(v7._0_16_,8);
      *(&mut v17[4] as *mut u8) = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v10,v31 + 0x278,2);
      v32 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v18 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v18 = 0x109672d48;
      v18[1] = 0x111;
      v18[2] = 0;
      *(&mut v18[4] as *mut u8) = 0;
      v18[5] = 0x10966b610;
      v18[6] = SUB128(v32,0);
      *(&mut v18[7] as *mut i32) = SUB124(v32,8);
      v6._8_8_ = v48;
      v6._0_8_ = v10 as u64;
      *(&mut v18[8] as *mut [u8; 16]) = v6._0_16_;
      v18[10] = v49;
      v18[0xb] = v17 as u64;
      v18[0xc] = 0x10966b628;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v18,0);
      v11 = 2;
      v37 = v18;
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3d8);
// label_102d272e8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  (*(SoftwareBreakpoint(1,0x102d27304) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d27308; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE6configB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::google::GoogleModelProvider, google_ai::Model>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: u64)
{
  let mut v1: u64; // d3 | stack - 0xd0 | x25
  let mut v2: u64; // q3 | stack - 0xc8 | x26
  let mut v3: u8; // stack - 0x68 | w9
  let mut v4: u64; // d0 | stack - 0xc0
  let mut v5: u64; // q1 | stack - 0xa8
  let mut v6: *mut u64; // x0 | x20
  let mut v7: *mut (); // x22
  let mut v8: u64; // x23 | x8
  let mut v9: u64; // d0 | stack - 0x70 | x24
  let mut v10: u64; // d8 | q2 | stack - 0x78
  let mut v11: u64; // q0 | stack - 0xb8
  let mut v12: u64; // d1 | stack - 0xb0
  let mut v13: u64; // d0 | stack - 0xa0
  let mut v14: u64; // q0 | stack - 0x98
  let mut v15: u64; // d0 | stack - 0x80 | stack - 0x90 | x21
  let mut v16: *mut (); // q0 | stack - 0x88 | x0
  let mut v17: u64; // d2 | stack - 0x80 | stack - 0x90 | x21
  let mut v18: [u8; 7]; // stack - 0x67
  
  v6 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCsjE2xHDBRdFN_9google_ai5ModelE3getBO_ECshdRJxU4jLHg_21delta_model_providers(a1 + 0x18,a2 + 0x38) as *mut u64;
  if v6 != core::ptr::null_mut__ {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,&mut v6[2]);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,&mut v6[5]);
    a2 = v6[10];
    if 0 <= (a2 as i64) {
      v9 = v6[0xc];
      v1 = *v6;
      v2 = v6[1];
      v10 = v6[0xb];
      if a2 != 0 { // branch-flip
        v7 = v6[9] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v8 = 1;
        v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
        if v16 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102d2736c */ panic!("kuna: unstructured goto to label_102d2736c");
        }
        v15 = a2;
        memcpy(v16,v7,a2);
        v17 = a2;
      }
      else {
        v15 = 0;
        v16 = 0x1 as *mut ();
        v17 = 0;
      }
      v8 = 0;
      a0[7] = v13;
      a0[8] = v14;
      a0[9] = v15;
      a0[10] = v16 as u64;
      a0[3] = v4;
      a0[4] = v11;
      a0[5] = v12;
      a0[6] = v5;
      a0[0xb] = v17;
      a0[0xc] = v10;
      v3 = *(&mut v6[0xd] as *mut u8);
      a0[1] = v1;
      a0[2] = v2;
      a0[0xd] = v9;
      a0[0xe] = CONCAT71(v18,v3);
      /* kuna: unstructured goto to label_102d27420 */ panic!("kuna: unstructured goto to label_102d27420");
    }
    v8 = 0;
// label_102d2736c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,a2);
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(&mut a0[1],a2);
  v8 = 1;
// label_102d27420:
  *a0 = v8;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d27444; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE13store_api_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::baseten::BasetenModelProvider, delta_model_providers::baseten::BasetenCatalogModel>>::store_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE13store_api_keyB4_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: i32; // w19
  let mut v2: u64; // stack - 0x100 | stack - 0xf0 | w8 | w9 | x25
  let mut v3: [u8; 16]; // q0 | stack - 0xe0
  let mut v4: bool; // tmpzr | zr
  let mut v5: bool; // tmpzr
  let mut v6: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v7: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v8: i64; // q0 | tmp_ldxn | x8
  let mut v9: *mut (); // x0 | x26
  let mut v10: *mut i64; // x0 | x1 | x20 | x24 | x28
  let mut v11: *mut i64; // x0
  let mut v12: u64; // x0
  let mut v13: i64; // x28 | x8
  let mut v14: u32; // stack - 0x12c | w20 | w8
  let mut v15: *mut i64; // x1 | x20 | x28
  let mut v16: i64; // x22
  let mut v17: i64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v18: *mut (); // x27
  let mut v19: [u8; 16]; // q0 | stack - 0x120
  let mut v20: i64; // d8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x110
  let mut v22: *mut (); // stack - 0xf8 | x0 | x26
  let mut v23: u64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v24: [u8; 16]; // q2 | stack - 0xd0
  let mut v25: [u8; 16]; // q1 | stack - 0xc0
  let mut v26: i64; // d0 | stack - 0xb0
  let mut v27: i64; // q0 | stack - 0xa8
  let mut v28: i64; // d0 | stack - 0xa0
  let mut v29: i64; // q0 | stack - 0x98
  let mut v30: i64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88
  let mut v32: i64; // stack - 0x80 | x8
  
  v19 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
  v1 = *((a1 as i64 + 0xa0) as *mut i32);
  if v1 == 0 {
    /* kuna: unstructured goto to label_102d27524 */ panic!("kuna: unstructured goto to label_102d27524");
  }
  v14 = *((a1 as i64 + 0xa4) as *mut u32);
  v16 = *((a1 as i64 + 0xa8) as *mut i64);
  if (v16 != -1 && (v6 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v6 + 1, v6 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d2780c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v21._0_16_ = *((a1 as i64 + 0xb0) as *mut [u8; 16]);
  v6 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
  if v2 as i32 != 0 {
    v4 = v1 == v2 as i32;
    v5 = v14 == v2._4_4_;
    if v22 != 0xffffffffffffffff as *mut () {
      v7 = *((v22 as i64 + 8) as *mut i64);
      *((v22 as i64 + 8) as *mut i64) = v7 + -1;
      LORelease();
      if v7 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      }
    }
    if v4 && v5 {
      v17 = *((a1 as i64 + 0x78) as *mut u64);
      v10 = (v14 as u64) as *mut i64;
      loop {
        v15 = a2;
        if 0 <= v17 {
          if v17 != 0 { // branch-flip
            v18 = *((a1 as i64 + 0x70) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a2 = 0x1 as *mut i64;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d27518 */ panic!("kuna: unstructured goto to label_102d27518");
            }
            memcpy(v9,v18,v17);
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
            v22 = v9;
          }
          else {
            v22 = 0x1 as *mut ();
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
          }
          if v13 != -1 {
            v20 = a3[1];
            v13 = a3[2];
            if (v13 == -1 || (v8 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x10966b5a0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x408,8) as *mut i64;
              if v10 != core::ptr::null_mut__ { // branch-flip
                v8 = v15[1];
                *v10 = *v15;
                v10[1] = v8;
                v10[2] = v15[2];
                v10[3] = v17;
                v10[4] = v22 as i64;
                v10[5] = v17;
                *(&mut v10[6] as *mut [u8; 16]) = NEON_ext(v19,v19,8,1);
                v10[8] = v7;
                *(&mut v10[9] as *mut i32) = v1;
                *((v10 as i64 + 0x4c) as *mut u32) = v14;
                v10[10] = v16;
                v10[0xb] = v21._0_8_;
                v10[0xc] = v21._8_8_;
                v10[0xd] = v20;
                v10[0xe] = v13;
                v7 = a3[4];
                v10[0xf] = a3[3];
                v10[0x10] = v7;
                v10[0x17] = v26;
                v10[0x18] = v27;
                v10[0x19] = v28;
                v10[0x1a] = v29;
                v10[0x1b] = v30;
                v10[0x1c] = v31;
                v10[0x1d] = v32;
                *(&mut v10[0x11] as *mut [u8; 16]) = v3._0_16_;
                *(&mut v10[0x13] as *mut [u8; 16]) = v24._0_16_;
                *(&mut v10[0x15] as *mut [u8; 16]) = v25._0_16_;
                *(&mut v10[0x80] as *mut u8) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                if v11 != core::ptr::null_mut__ {
                  *v11 = v10 as i64;
                  v11[1] = 0x10966ae18;
                  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECshdRJxU4jLHg_21delta_model_providers(a0,v6 + 0x298,v11,0x10966ad78,0x10966b5a0);
                  return;
                }
              }
              else {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x408);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
            (*(SoftwareBreakpoint(1,0x102d2780c) as *mut *const ()))();
            return;
          }
          v2 = v17;
          v23 = v17;
          __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtBI_12ModelCatalogNtNtBK_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_key0EBK_(&mut v2,v6);
          __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE20refresh_settings_keyB4_(a1,a3);
          *a0 = 1;
          a0[1] = 0;
          a2 = v15;
          if (v1 == 0 || (v16 == -1)) {
            /* kuna: unstructured goto to label_102d27744 */ panic!("kuna: unstructured goto to label_102d27744");
          }
          /* kuna: unstructured goto to label_102d2771c */ panic!("kuna: unstructured goto to label_102d2771c");
        }
        a2 = core::ptr::null_mut__;
        v15 = v10;
// label_102d27518:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v17);
// label_102d27524:
        v14 = v15 as u32;
        v6 = *a3;
        __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
        if v2 as i32 != 0 {
          /* kuna: unstructured goto to label_102d277a4 */ panic!("kuna: unstructured goto to label_102d277a4");
        }
        v17 = *((a1 as i64 + 0x78) as *mut u64);
        v10 = v15;
      }
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  if v16 != -1 {
// label_102d2771c:
    v6 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    }
  }
// label_102d27744:
  v6 = *a2;
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v6,1); // tail-call
    return;
  }
  return;
// label_102d277a4:
  if v22 != 0xffffffffffffffff as *mut () {
    v6 = *((v22 as i64 + 8) as *mut i64);
    *((v22 as i64 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  /* kuna: unstructured goto to label_102d27744 */ panic!("kuna: unstructured goto to label_102d27744");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d2780c; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE18install_if_currentB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::baseten::BasetenModelProvider, delta_model_providers::baseten::BasetenCatalogModel>>::install_if_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE18install_if_currentB4_(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64, mut a3: *mut u64) -> *mut i64
{
  let mut v1: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x840 | stack - 0x848
  let mut v2: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x830 | stack - 0x838
  let mut v3: [u8; 16]; // q0 | stack - 0x448 | stack - 0x450 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x90
  let mut v4: [u8; 16]; // q0 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x560 | x8
  let mut v5: i64; // d0 | stack - 0x1d0 | stack - 0x868
  let mut v6: [u8; 56]; // stack - 0x6c8
  let mut v7: i64; // q1 | stack - 0x898 | x0 | x8
  let mut v8: u64; // d0 | stack - 0x310 | stack - 0x450 | stack - 0x7c8
  let mut v9: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x308 | stack - 0x310 | stack - 0x590 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x8c8 | stack - 0x8d0 | x8
  let mut v10: u64; // stack - 0x8d0
  let mut v11: i64; // d1 | stack - 0x308 | stack - 0x590 | x8
  let mut v12: [i64; 7]; // stack - 0x800 | x8
  let mut v13: i64; // d0 | stack - 0x868 | x9
  let mut v14: [u8; 256]; // stack - 0x690 | w8
  let mut v15: *mut i64; // stack - 0x880 | stack - 0x888 | x23
  let mut v16: [u8; 296]; // stack - 0x438
  let mut v17: i64; // d1 | stack - 0x2c8 | stack - 0x550 | stack - 0x820 | tmp_ldxn | x21 | x8
  let mut v18: *mut i64; // stack - 0x880 | stack - 0x888 | x0 | x19 | x21 | x23 | x8
  let mut v19: u64; // x0
  let mut v20: *mut i64; // stack - 0x870 | stack - 0x880 | x22 | x23 | x8
  let mut v21: *mut u64; // x19
  let mut v22: *mut i64; // stack - 0x870 | x22 | x23
  let mut v23: i64; // q1 | stack - 0x2c0 | stack - 0x548 | x25
  let mut v24: [u8; 16]; // x1:x0
  let mut v25: u64; // stack - 0x8c8
  let mut v26: u64; // stack - 0x8c0
  let mut v27: u64; // stack - 0x8b8
  let mut v28: u64; // d0 | stack - 0x8b0
  let mut v29: u64; // d1 | q0 | ram 0x10966b5c8 | stack - 0x8a8
  let mut v30: u64; // d1 | q1 | ram 0x10966b5d0 | stack - 0x8a0
  let mut v31: i64; // stack - 0x890 | x1 | x8
  let mut v32: *mut i64; // stack - 0x870 | stack - 0x880 | stack - 0x888 | x22 | x23
  let mut v33: i64; // stack - 0x878 | x8
  let mut v34: *mut i64; // stack - 0x870 | x22 | x23
  let mut v35: i64; // d1 | q0 | stack - 0x860
  let mut v36: i64; // d1 | q1 | stack - 0x858
  let mut v37: i64; // d0 | q1 | stack - 0x850
  let mut v38: i64; // q0 | stack - 0x848 | x1
  let mut v39: u64; // stack - 0x840
  let mut v40: u64; // stack - 0x838
  let mut v41: i64; // stack - 0x830 | x8
  let mut v42: i64; // d0 | stack - 0x828 | x8
  let mut v43: [u8; 16]; // d1 | q0 | q1 | stack - 0x820 | x1 | x21
  let mut v44: [u8; 16]; // q1 | q2 | stack - 0x810 | x8
  let mut v45: u64; // d0 | stack - 0x310 | stack - 0x7c8
  let mut v46: u64; // q0 | stack - 0x308 | stack - 0x7c0
  let mut v47: u64; // stack - 0x7b8 | x8
  let mut v48: u64; // q1 | stack - 0x300 | stack - 0x588
  let mut v49: i64; // d1 | stack - 0x2c8 | stack - 0x550 | x21
  let mut v50: i64; // q1 | stack - 0x2c0 | stack - 0x548 | x25
  let mut v51: i64; // d2 | stack - 0x2b8 | stack - 0x540 | x1
  let mut v52: u64; // q2 | stack - 0x2b0 | stack - 0x538
  let mut v53: u64; // stack - 0x2a8 | stack - 0x530 | x8
  let mut v54: u64; // q0 | stack - 0x308 | stack - 0x448 | stack - 0x7c0
  let mut v55: u64; // stack - 0x300 | stack - 0x440 | stack - 0x7b8 | x8
  let mut v56: u64; // q1 | stack - 0x300 | stack - 0x588 | stack - 0x7b8 | stack - 0x8c0 | x8
  let mut v57: u64; // stack - 0x2f8 | stack - 0x8b8
  let mut v58: u64; // d0 | stack - 0x2f0 | stack - 0x8b0
  let mut v59: i64; // q0 | stack - 0x2e8 | stack - 0x570 | stack - 0x8a8 | x1
  let mut v60: u64; // d1 | stack - 0x2e0 | stack - 0x568 | stack - 0x8a0
  let mut v61: i64; // q1 | stack - 0x2d8 | stack - 0x898
  let mut v62: i64; // stack - 0x2d0 | stack - 0x890 | x8
  let mut v63: i64; // d1 | stack - 0x2c8 | stack - 0x550
  let mut v64: i64; // q1 | stack - 0x2c0 | stack - 0x548
  let mut v65: i64; // d2 | stack - 0x2b8 | stack - 0x540
  let mut v66: u64; // q2 | stack - 0x2b0 | stack - 0x538
  let mut v67: u64; // stack - 0x2a8 | stack - 0x530 | x8
  let mut v68: i64; // q0 | stack - 0x1c8 | stack - 0x860
  let mut v69: i64; // d1 | stack - 0x1c0 | stack - 0x858
  let mut v70: i64; // q1 | stack - 0x1b8 | stack - 0x850
  let mut v71: i64; // d0 | stack - 0x190 | stack - 0x828
  let mut v72: u64; // q0 | stack - 0x188 | stack - 0x820
  let mut v73: u64; // d1 | stack - 0x180 | stack - 0x818
  let mut v74: u64; // q1 | stack - 0x178 | stack - 0x810
  let mut v75: u64; // stack - 0x170 | stack - 0x808 | x8
  let mut v76: u64; // stack - 0x440 | stack - 0x7b8 | stack - 0x80 | x8
  
  if a0[0x1a] != a1 {
    v18 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(a2);
    if *a2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],*a2 * 0x68,8);
    }
    return v18;
  }
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelE5clearB1G_(&mut a0[3]);
  v18 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
    v24 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v31 = SUB168(v24,8);
    v7 = SUB168(v24,0);
    v18[1] = v31;
    *(&mut v18[2] as *mut u8) = 1;
  }
  else {
    v7 = *v18;
    v31 = v18[1];
  }
  v30 = dat_10966b5d0;
  v29 = dat_10966b5c8;
  v28 = SUB168(dat_10966b5b8,8);
  v27 = SUB168(dat_10966b5b8,0);
  *v18 = v7 + 1;
  v10 = 0;
  v25 = 8;
  v26 = 0;
  v33 = *a2;
  v18 = a2[1] as *mut i64;
  v22 = &mut v18[a2[2] * 0xd];
  v15 = v18;
  v32 = v18;
  v34 = v22;
  if a2[2] != 0 {
    loop {
      v20 = &mut v18[0xd];
      if *v18 == 2 {
        /* kuna: unstructured goto to label_102d27c70 */ panic!("kuna: unstructured goto to label_102d27c70");
      }
      v37 = v18[3];
      v38 = v18[4];
      v35 = v18[1];
      v36 = v18[2];
      v43._0_16_ = *(&mut v18[9] as *mut [u8; 16]);
      v44._0_16_ = *(&mut v18[0xb] as *mut [u8; 16]);
      v40 = SUB168(*(&mut v18[5] as *mut [u8; 16]),8);
      v39 = SUB168(*(&mut v18[5] as *mut [u8; 16]),0);
      v42 = SUB168(*(&mut v18[7] as *mut [u8; 16]),8);
      v41 = SUB168(*(&mut v18[7] as *mut [u8; 16]),0);
      v13 = *v18;
      (*(a0[0x12] as *mut *const ()))(v12,&mut v13);
      if v12[0] != 2 { // branch-flip
        memcpy(v6,v12,0x138);
        if v14[0] != 0x19 { // branch-flip
          v8 = v45;
          v54 = v46;
          v55 = v47;
          v71 = v42;
          v72 = v43._0_8_;
          v73 = v43._8_8_;
          v74 = v44._0_8_;
          v75 = v44._8_8_;
          v5 = v13;
          v68 = v35;
          v69 = v36;
          v70 = v37;
          v1._8_8_ = v39;
          v1._0_8_ = v38;
          v2._8_8_ = v41;
          v2._0_8_ = v40;
          v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut a0[10],&mut v8);
          v3._8_8_ = v46;
          v3._0_8_ = v45;
          v76 = v47;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelE11insert_fullB1G_(v9,&mut a0[3],v19,v3,&mut v5);
          v4._8_8_ = v62;
          v4._0_8_ = v61;
          v49 = v63;
          v50 = v64;
          v51 = v65;
          v52 = v66;
          v53 = v67;
          v11 = v9._8_8_;
          v48 = v56;
          if v9._8_8_ != 2 {
            if v59 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v59,1);
            }
            if (v51 != -1 && (v51 != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v51,1);
            }
            v17 = v49;
            if v50 != 0 {
              v21 = (v49 + 8) as *mut u64;
              v23 = v50;
              loop {
                if v21[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
                }
                v21 = &mut v21[3];
                v23 -= 1;
                if !(v23 != 0) {
                  break;
                }
              }
            }
            if v4._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v4._8_8_ * 0x18,8);
            }
          }
          v9._8_8_ = v46;
          v9._0_8_ = v45;
          v56 = v47;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,v14);
          v8 = v9._0_8_;
          v54 = v9._8_8_;
          v55 = v56;
          v71 = v42;
          v72 = v43._0_8_;
          v73 = v43._8_8_;
          v74 = v44._0_8_;
          v75 = v44._8_8_;
          v5 = v13;
          v68 = v35;
          v69 = v36;
          v70 = v37;
          v1._8_8_ = v39;
          v1._0_8_ = v38;
          v2._8_8_ = v41;
          v2._0_8_ = v40;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelE11insert_fullB1J_(v9,&mut a0[3],&mut v8,&mut v5);
          v49 = v63;
          v50 = v64;
          v51 = v65;
          v52 = v66;
          v53 = v67;
          v11 = v9._8_8_;
          v48 = v56;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelEEB11_(&mut v11);
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,v14);
        }
        v8 = v9._0_8_;
        v54 = v9._8_8_;
        v55 = v56;
        memcpy(&mut v5,v6,0x138);
        v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v7,&mut v8);
        v3._8_8_ = v54;
        v3._0_8_ = v8;
        v76 = v55;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v9,&mut v10,v19,v3,&mut v5);
        memcpy(&mut v11,&mut v9[8],0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCseVDtDuS7p7U_14language_model13LanguageModelEECshdRJxU4jLHg_21delta_model_providers(&mut v11);
      }
      else {
        if v38 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
        }
        if (v43._8_8_ != -1 && (v43._8_8_ != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v44._0_8_,v43._8_8_,1);
        }
        if v43._0_8_ != 0 {
          v21 = (v42 + 8) as *mut u64;
          v17 = v43._0_8_;
          loop {
            if v21[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v21,v21[-1],1);
            }
            v21 = &mut v21[3];
            v17 -= 1;
            if !(v17 != 0) {
              break;
            }
          }
        }
        if v41 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v41 * 0x18,8);
        }
      }
      v18 = v20;
      if !(v20 != v22) {
        break;
      }
    }
    v20 = v22;
// label_102d27c70:
    v32 = v20;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB10_(&mut v15);
  v58 = v28;
  v59 = v29;
  v60 = v30;
  v61 = v7;
  v62 = v31;
  v9._8_8_ = v25;
  v9._0_8_ = v10;
  v57 = v27;
  v56 = v26;
  (*(a0[0x13] as *mut *const ()))(v16,v9);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = 1;
    v18[1] = 1;
    memcpy(&mut v18[2],v16,0x128);
    v17 = *v18;
    *v18 = v17 + 1;
    if 0 <= v17 {
      v22 = &mut a0[1];
      if *a0 != 0 { // branch-flip
        if *a0 != 1 { // branch-flip
          v17 = *(*v22 as *mut i64);
          *(*v22 as *mut i64) = v17 + -1;
          LORelease();
          if v17 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v22);
          }
        }
        else {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v22);
          v20 = *v22 as *mut i64;
          if v20 != core::ptr::null_mut__ {
            v17 = *v20;
            *v20 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v22);
            }
          }
        }
      }
      else {
        v17 = *(*v22 as *mut i64);
        *(*v22 as *mut i64) = v17 + -1;
        LORelease();
        if v17 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v22);
        }
      }
      *a0 = 0;
      a0[1] = v18 as i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return v18;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
  }
  v18 = (*(SoftwareBreakpoint(1,0x102d27dd4) as *mut *const ()))() as *mut i64; // jump-as-call
  return v18;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d27dd4; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE20refresh_settings_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::baseten::BasetenModelProvider, delta_model_providers::baseten::BasetenCatalogModel>>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE20refresh_settings_keyB4_(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // stack - 0x148 | w10 | w24
  let mut v2: u32; // stack - 0x144 | w25 | w8
  let mut v3: i64; // stack - 0x158 | x21 | x9
  let mut v4: i64; // x22
  let mut v5: i64; // stack - 0x150 | x10 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x78
  let mut v7: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v8: i32; // stack - 0x130 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0xe8 | stack - 0xf0 | w8 | w9
  let mut v10: *mut i64; // stack - 0x80 | x0
  let mut v11: u64; // stack - 0x110
  let mut v12: i64; // tmp_ldxn | x25 | x8
  let mut v13: i64; // tmp_ldxn | x19 | x8
  let mut v14: i64; // q0 | tmp_ldxn | x8
  let mut v15: i64; // tmp_ldxn | x0 | x26 | x8
  let mut v16: *mut i64; // stack - 0x140 | x0 | x19 | x9
  let mut v17: *mut u64; // x0 | x20 | x25 | x26
  let mut v18: *mut u64; // x0 | x19 | x25 | x26
  let mut v19: *mut i64; // stack - 0xf0 | x0 | x1 | x21 | x24 | x8
  let mut v20: *mut i64; // x0 | x27 | x8
  let mut v21: i32; // w28 | w9
  let mut v22: u32; // w11
  let mut v23: u32; // w11
  let mut v24: u32; // w11
  let mut v25: u32; // w11
  let mut v26: u32; // w11
  let mut v27: u32; // stack - 0x15c | w11 | w8
  let mut v28: i64; // x21
  let mut v29: u64; // x22
  let mut v30: *mut (); // x23
  let mut v31: i64; // stack - 0x168 | x22 | x27
  let mut v32: [u8; 12]; // w1:x0
  let mut v33: i32; // stack - 0x12c | w9
  let mut v34: i64; // q0 | stack - 0x128 | stack - 0xe8 | x0
  let mut v35: u64; // d1 | stack - 0x120 | stack - 0xe0
  let mut v36: u64; // q1 | stack - 0x118 | stack - 0xd8
  let mut v37: *mut u64; // stack - 0x108 | x0 | x19
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0
  let mut v39: [u8; 16]; // d1 | q1 | q2 | stack - 0x118 | stack - 0x120 | stack - 0xd8 | stack - 0xe0
  let mut v40: [u8; 16]; // q1 | stack - 0xd0
  let mut v41: i64; // d0 | stack - 0xc0
  let mut v42: i64; // q0 | stack - 0xb8
  let mut v43: i64; // d0 | stack - 0xb0
  let mut v44: i64; // q0 | stack - 0xa8
  let mut v45: i64; // d2 | stack - 0xa0
  let mut v46: i64; // q2 | stack - 0x98
  let mut v47: i64; // stack - 0x90 | x8
  let mut v48: u64; // stack - 0x78
  let mut v49: u64; // stack - 0x70 | x8
  
  v31 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v8,v31);
  v15 = __RNvCse8sEpx4w0MC_14delta_settings7current(v31);
  v15 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(v15 + 0x1e0,a0[0xe],a0[0xf]);
  if v15 == 0 {
    v30 = core::ptr::null_mut__;
    v21 = *(&mut a0[0x14] as *mut i32);
    if v21 != 0 {
      /* kuna: unstructured goto to label_102d27e38 */ panic!("kuna: unstructured goto to label_102d27e38");
    }
// label_102d27e74:
    if v8 != 0 {
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      /* kuna: unstructured goto to label_102d27f24 */ panic!("kuna: unstructured goto to label_102d27f24");
    }
// label_102d27e84:
    v19 = a0[0x18] as *mut i64;
    if v19 == core::ptr::null_mut__ {
      if v30 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d283bc */ panic!("kuna: unstructured goto to label_102d283bc");
      }
// label_102d27ee4:
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      if *(&mut a0[0x14] as *mut i32) != 0 {
        /* kuna: unstructured goto to label_102d27ef4 */ panic!("kuna: unstructured goto to label_102d27ef4");
      }
      /* kuna: unstructured goto to label_102d27f24 */ panic!("kuna: unstructured goto to label_102d27f24");
    }
    v15 = *v19;
    *v19 = v15 + 1;
    if v15 < 0 {
      (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v19 = *(*(&mut a0[0x18] as *mut [u8; 16]) as *mut *mut i64);
    v9._0_16_ = *(&mut a0[0x18] as *mut [u8; 16]);
    if ((v30 == core::ptr::null_mut__ || (a0[0x19] != v29)) || (memcmp(&mut v19[2],v30,v29) != 0)) {
      v15 = *v19;
      *v19 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
      }
      /* kuna: unstructured goto to label_102d27ee4 */ panic!("kuna: unstructured goto to label_102d27ee4");
    }
// label_102d283a0:
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
    }
// label_102d283bc:
    if v8 == 0 {
      return;
    }
    if v34 != -1 {
      v15 = *((v34 + 8) as *mut i64);
      *((v34 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x50,8);
        return;
      }
      return;
    }
    return;
  }
  v30 = *((v15 + 8) as *mut *mut ());
  v29 = *((v15 + 0x10) as *mut u64);
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 == 0 {
    /* kuna: unstructured goto to label_102d27e74 */ panic!("kuna: unstructured goto to label_102d27e74");
  }
// label_102d27e38:
  if ((v8 != 0 && (v21 == v8)) && (*((a0 as i64 + 0xa4) as *mut i32) == v33)) {
    /* kuna: unstructured goto to label_102d27e84 */ panic!("kuna: unstructured goto to label_102d27e84");
  }
  v9._4_4_ = v33;
  v9._0_4_ = v8;
  v9._8_8_ = v34;
  v39._8_8_ = v36;
  v39._0_8_ = v35;
// label_102d27ef4:
  v15 = a0[0x15];
  if v15 != -1 {
    v12 = *((v15 + 8) as *mut i64);
    *((v15 + 8) as *mut i64) = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
    }
  }
// label_102d27f24:
  *(&mut a0[0x14] as *mut [u8; 16]) = v9._0_16_;
  *(&mut a0[0x16] as *mut [u8; 16]) = v39._0_16_;
  if v30 != core::ptr::null_mut__ { // branch-flip
    v7._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v29);
    v19 = SUB168(v7._0_16_,8);
    v18 = SUB168(v7._0_16_,0);
    v17 = v18;
    if v19 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,v18) as *mut u64;
    }
    if v17 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v18,v19);
      /* kuna: unstructured goto to label_102d283a0 */ panic!("kuna: unstructured goto to label_102d283a0");
    }
    *v17 = 1;
    v17[1] = 1;
    memcpy(&mut v17[2],v30,v29);
    v19 = a0[0x18] as *mut i64;
  }
  else {
    v17 = core::ptr::null_mut__;
    v19 = a0[0x18] as *mut i64;
  }
  if v19 != core::ptr::null_mut__ {
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x18]);
    }
  }
  v19 = &mut a0[0x18];
  *v19 = v17 as i64;
  a0[0x19] = v29;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelE5clearB1G_(&mut a0[3]);
  v16 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
  v27 = v22; // branch-flip
  if *a0 != 0 {
    if *a0 != 1 { // branch-flip
      v15 = *(a0[1] as *mut i64);
      *(a0[1] as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[1]);
        v27 = v26;
      }
    }
    else {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a0[1]);
      v20 = a0[1] as *mut i64;
      v27 = v23;
      if v20 != core::ptr::null_mut__ {
        v15 = *v20;
        *v20 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut a0[1]);
          v27 = v24;
        }
      }
    }
  }
  else {
    v15 = *(a0[1] as *mut i64);
    *(a0[1] as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      v27 = v25;
    }
  }
  *a0 = 0;
  a0[1] = v16 as i64;
  v12 = a0[0x10];
  v4 = a0[0x11];
  v3 = a0[0xc];
  v5 = a0[0xd];
  v15 = a0[0x1a] + 1;
  a0[0x1a] = v15;
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 != 0 { // branch-flip
    v27 = *((a0 as i64 + 0xa4) as *mut u32);
    v9._0_16_ = *(&mut a0[0x16] as *mut [u8; 16]);
    v30 = a0[0x15] as *mut ();
    if (v30 != 0xffffffffffffffff as *mut () && (v13 = *((v30 as i64 + 8) as *mut i64), *((v30 as i64 + 8) as *mut i64) = v13 + 1, v13 < 0)) {
      (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))();
      return;
    }
    v19 = *v19 as *mut i64;
    v38._0_16_ = v9._0_16_;
  }
  else {
    v19 = *v19 as *mut i64;
  }
  if v19 == core::ptr::null_mut__ {
    v9._0_16_ = ZEXT816(8) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v39._8_8_;
    v39._0_16_ = v7._0_16_ << 0x40;
    v10 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE18install_if_currentB4_(a0,v15,v9,a1) as *mut i64;
    v15 = *v10;
    *v10 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v10);
    }
    v11 = 1;
    v37 = core::ptr::null_mut__;
    if (v21 != 0 && (v30 != 0xffffffffffffffff as *mut ())) {
      v15 = *((v30 as i64 + 8) as *mut i64);
      *((v30 as i64 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x50,8);
      }
    }
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11); // return-dupe
    return;
  }
  v13 = *v19;
  *v19 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))();
    return;
  }
  v28 = a0[0x19];
  v1 = *(&mut a1[1] as *mut u32);
  v2 = *((a1 as i64 + 0xc) as *mut u32);
  v13 = a1[2];
  if (v13 != -1 && (v14 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v31,0x10966b5d8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d8,8) as *mut i64;
  if v20 != core::ptr::null_mut__ { // branch-flip
    v20[8] = v38._0_8_;
    v20[9] = v38._8_8_;
    v14 = a1[4];
    v20[0xd] = a1[3];
    v20[0xe] = v14;
    v20[0x15] = v41;
    v20[0x16] = v42;
    v20[0x17] = v43;
    v20[0x18] = v44;
    v20[0x19] = v45;
    v20[0x1a] = v46;
    *(&mut v20[0xf] as *mut [u8; 16]) = v9._0_16_;
    *(&mut v20[0x11] as *mut [u8; 16]) = v39._0_16_;
    *v20 = v4;
    v20[1] = v19 as i64;
    v20[2] = v28;
    v20[3] = v12;
    v20[4] = v3;
    v20[5] = v5;
    *(&mut v20[6] as *mut i32) = v21;
    *((v20 as i64 + 0x34) as *mut u32) = v27;
    v20[7] = v30 as i64;
    v20[10] = v15;
    *(&mut v20[0xb] as *mut u32) = v1;
    *((v20 as i64 + 0x5c) as *mut u32) = v2;
    v20[0xc] = v13;
    v20[0x1b] = v47;
    *(&mut v20[0x13] as *mut [u8; 16]) = v40._0_16_;
    *(&mut v20[0x7a] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v17 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d28404 */ panic!("kuna: unstructured goto to label_102d28404");
    }
    *v17 = v20 as u64;
    v17[1] = 0x10966ae38;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v31 + 0x298,v17,0x10966adb8,0x10966b5d8);
    v7._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(&mut v10);
    v19 = SUB168(v7._0_16_,0);
    if v16[8] == 0 {
      if (v19 != core::ptr::null_mut__ && (v15 = *v19, *v19 = v15 + 1, v15 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))();
        return;
      }
      v15 = *v16;
      *v16 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      }
      *a0 = 1;
      a0[1] = v19 as i64;
      a0[2] = -1;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v31,v1,v2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v17 != core::ptr::null_mut__ {
      *v17 = v19 as u64;
      v17[1] = SUB168(v7._0_16_,8);
      *(&mut v17[4] as *mut u8) = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v10,v31 + 0x278,2);
      v32 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v18 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v18 = 0x109672d48;
      v18[1] = 0x111;
      v18[2] = 0;
      *(&mut v18[4] as *mut u8) = 0;
      v18[5] = 0x10966b610;
      v18[6] = SUB128(v32,0);
      *(&mut v18[7] as *mut i32) = SUB124(v32,8);
      v6._8_8_ = v48;
      v6._0_8_ = v10 as u64;
      *(&mut v18[8] as *mut [u8; 16]) = v6._0_16_;
      v18[10] = v49;
      v18[0xb] = v17 as u64;
      v18[0xc] = 0x10966b648;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v18,0);
      v11 = 2;
      v37 = v18;
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3d8);
// label_102d28404:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  (*(SoftwareBreakpoint(1,0x102d28420) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d28424; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE6configB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::baseten::BasetenModelProvider, delta_model_providers::baseten::BasetenCatalogModel>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: i64)
{
  let mut v1: i64; // x0 | x26
  let mut v2: u64; // stack - 0xc0 | x24
  let mut v3: u64; // stack - 0xb8 | x10
  let mut v4: u64; // stack - 0xb0 | x9
  let mut v5: u64; // x28
  let mut v6: [u8; 16]; // q0 | stack - 0x70 | stack - 0x78
  let mut v7: u64; // d0 | stack - 0xa8
  let mut v8: u64; // stack - 0x78 | x23
  let mut v9: *mut u64; // x0 | x21
  let mut v10: i64; // x0 | x21
  let mut v11: i64; // x20
  let mut v12: u64; // x22
  let mut v13: i64; // x22
  let mut v14: u64; // stack - 0x78 | x23
  let mut v15: u64; // x24 | x25
  let mut v16: u64; // x24 | x25
  let mut v17: i64; // x0 | x26
  let mut v18: u64; // q0 | stack - 0xa0
  let mut v19: u64; // stack - 0x98 | x8
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x68 | stack - 0x70 | stack - 0x90
  let mut v21: u64; // stack - 0x70
  let mut v22: u64; // stack - 0x68 | x8
  
  v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers7baseten19BasetenCatalogModelE3getBO_EB1K_(a1 + 0x18,a2 + 0x38) as *mut u64;
  if v9 == core::ptr::null_mut__ {
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2); // tail-call
    return;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,&mut v9[4]);
  if v9[10] != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v9[10]);
    v20._8_8_ = v22;
    v20._0_8_ = v21;
    v14 = v8;
  }
  else {
    v14 = 0xffffffffffffffff;
  }
  v16 = v9[9];
  v11 = v16 * 0x18;
  if v16 <= 0x555555555555555 {
    /* kuna: unstructured goto to label_102d284ec */ panic!("kuna: unstructured goto to label_102d284ec");
  }
  v12 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,v11);
// label_102d284ec:
    v2 = *v9;
    v4 = v9[1];
    v3 = v9[2];
    v5 = v9[3];
    if v11 == 0 {
      v10 = 8;
      /* kuna: unstructured goto to label_102d28578 */ panic!("kuna: unstructured goto to label_102d28578");
    }
    v17 = v9[8];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 8;
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,8);
    if !(v10 == 0) {
      break;
    }
  }
  if v16 != 0 {
    v13 = 0;
    v15 = v16;
    loop {
      if v11 - v13 == 0 {
        break;
      }
      v15 -= 1;
      v1 = v17 + 0x18;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,v17);
      v6._8_8_ = v21;
      v6._0_8_ = v8;
      *((v10 + v13) as *mut [u8; 16]) = v6._0_16_;
      *(((v10 + v13) as *mut [u8; 16])[1] as *mut u64) = v22;
      v13 += 0x18;
      v17 = v1;
      if !(v15 != 0) {
        break;
      }
    }
  }
// label_102d28578:
  a0[5] = v7;
  a0[6] = v18;
  a0[0xc] = v20._0_8_;
  a0[0xd] = v20._8_8_;
  a0[2] = v4;
  a0[3] = v3;
  a0[4] = v5;
  a0[7] = v19;
  a0[8] = v16;
  a0[9] = v10;
  a0[10] = v16;
  a0[0xb] = v14;
  *a0 = 0xffffffffffffffff;
  a0[1] = v2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d285c8; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE13store_api_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::store_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE13store_api_keyB4_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: i32; // w19
  let mut v2: u64; // stack - 0x100 | stack - 0xf0 | w8 | w9 | x25
  let mut v3: [u8; 16]; // q0 | stack - 0xe0
  let mut v4: bool; // tmpzr | zr
  let mut v5: bool; // tmpzr
  let mut v6: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v7: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v8: i64; // q0 | tmp_ldxn | x8
  let mut v9: *mut (); // x0 | x26
  let mut v10: *mut i64; // x0 | x1 | x20 | x24 | x28
  let mut v11: *mut i64; // x0
  let mut v12: u64; // x0
  let mut v13: i64; // x28 | x8
  let mut v14: u32; // stack - 0x12c | w20 | w8
  let mut v15: *mut i64; // x1 | x20 | x28
  let mut v16: i64; // x22
  let mut v17: i64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v18: *mut (); // x27
  let mut v19: [u8; 16]; // q0 | stack - 0x120
  let mut v20: i64; // d8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x110
  let mut v22: *mut (); // stack - 0xf8 | x0 | x26
  let mut v23: u64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v24: [u8; 16]; // q2 | stack - 0xd0
  let mut v25: [u8; 16]; // q1 | stack - 0xc0
  let mut v26: i64; // d0 | stack - 0xb0
  let mut v27: i64; // q0 | stack - 0xa8
  let mut v28: i64; // d0 | stack - 0xa0
  let mut v29: i64; // q0 | stack - 0x98
  let mut v30: i64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88
  let mut v32: i64; // stack - 0x80 | x8
  
  v19 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
  v1 = *((a1 as i64 + 0xa0) as *mut i32);
  if v1 == 0 {
    /* kuna: unstructured goto to label_102d286a8 */ panic!("kuna: unstructured goto to label_102d286a8");
  }
  v14 = *((a1 as i64 + 0xa4) as *mut u32);
  v16 = *((a1 as i64 + 0xa8) as *mut i64);
  if (v16 != -1 && (v6 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v6 + 1, v6 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d28990) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v21._0_16_ = *((a1 as i64 + 0xb0) as *mut [u8; 16]);
  v6 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
  if v2 as i32 != 0 {
    v4 = v1 == v2 as i32;
    v5 = v14 == v2._4_4_;
    if v22 != 0xffffffffffffffff as *mut () {
      v7 = *((v22 as i64 + 8) as *mut i64);
      *((v22 as i64 + 8) as *mut i64) = v7 + -1;
      LORelease();
      if v7 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      }
    }
    if v4 && v5 {
      v17 = *((a1 as i64 + 0x78) as *mut u64);
      v10 = (v14 as u64) as *mut i64;
      loop {
        v15 = a2;
        if 0 <= v17 {
          if v17 != 0 { // branch-flip
            v18 = *((a1 as i64 + 0x70) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a2 = 0x1 as *mut i64;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d2869c */ panic!("kuna: unstructured goto to label_102d2869c");
            }
            memcpy(v9,v18,v17);
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
            v22 = v9;
          }
          else {
            v22 = 0x1 as *mut ();
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
          }
          if v13 != -1 {
            v20 = a3[1];
            v13 = a3[2];
            if (v13 == -1 || (v8 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x10966b5a0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x408,8) as *mut i64;
              if v10 != core::ptr::null_mut__ { // branch-flip
                v8 = v15[1];
                *v10 = *v15;
                v10[1] = v8;
                v10[2] = v15[2];
                v10[3] = v17;
                v10[4] = v22 as i64;
                v10[5] = v17;
                *(&mut v10[6] as *mut [u8; 16]) = NEON_ext(v19,v19,8,1);
                v10[8] = v7;
                *(&mut v10[9] as *mut i32) = v1;
                *((v10 as i64 + 0x4c) as *mut u32) = v14;
                v10[10] = v16;
                v10[0xb] = v21._0_8_;
                v10[0xc] = v21._8_8_;
                v10[0xd] = v20;
                v10[0xe] = v13;
                v7 = a3[4];
                v10[0xf] = a3[3];
                v10[0x10] = v7;
                v10[0x17] = v26;
                v10[0x18] = v27;
                v10[0x19] = v28;
                v10[0x1a] = v29;
                v10[0x1b] = v30;
                v10[0x1c] = v31;
                v10[0x1d] = v32;
                *(&mut v10[0x11] as *mut [u8; 16]) = v3._0_16_;
                *(&mut v10[0x13] as *mut [u8; 16]) = v24._0_16_;
                *(&mut v10[0x15] as *mut [u8; 16]) = v25._0_16_;
                *(&mut v10[0x80] as *mut u8) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                if v11 != core::ptr::null_mut__ {
                  *v11 = v10 as i64;
                  v11[1] = 0x10966ae58;
                  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECshdRJxU4jLHg_21delta_model_providers(a0,v6 + 0x298,v11,0x10966ad78,0x10966b5a0);
                  return;
                }
              }
              else {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x408);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
            (*(SoftwareBreakpoint(1,0x102d28990) as *mut *const ()))();
            return;
          }
          v2 = v17;
          v23 = v17;
          __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtBI_12ModelCatalogNtNtBK_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_key0EBK_(&mut v2,v6);
          __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE20refresh_settings_keyB4_(a1,a3);
          *a0 = 1;
          a0[1] = 0;
          a2 = v15;
          if (v1 == 0 || (v16 == -1)) {
            /* kuna: unstructured goto to label_102d288c8 */ panic!("kuna: unstructured goto to label_102d288c8");
          }
          /* kuna: unstructured goto to label_102d288a0 */ panic!("kuna: unstructured goto to label_102d288a0");
        }
        a2 = core::ptr::null_mut__;
        v15 = v10;
// label_102d2869c:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v17);
// label_102d286a8:
        v14 = v15 as u32;
        v6 = *a3;
        __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
        if v2 as i32 != 0 {
          /* kuna: unstructured goto to label_102d28928 */ panic!("kuna: unstructured goto to label_102d28928");
        }
        v17 = *((a1 as i64 + 0x78) as *mut u64);
        v10 = v15;
      }
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  if v16 != -1 {
// label_102d288a0:
    v6 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    }
  }
// label_102d288c8:
  v6 = *a2;
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v6,1); // tail-call
    return;
  }
  return;
// label_102d28928:
  if v22 != 0xffffffffffffffff as *mut () {
    v6 = *((v22 as i64 + 8) as *mut i64);
    *((v22 as i64 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  /* kuna: unstructured goto to label_102d288c8 */ panic!("kuna: unstructured goto to label_102d288c8");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d28990; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE18install_if_currentB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::install_if_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE18install_if_currentB4_(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64, mut a3: *mut u64) -> *mut i64
{
  let mut v1: *mut u64; // stack - 0x818 | stack - 0x828 | x25
  let mut v2: u64; // stack - 0x810 | x22
  let mut v3: [u8; 16]; // q0 | stack - 0x448 | stack - 0x450 | stack - 0x90
  let mut v4: [i64; 7]; // stack - 0x800 | x8
  let mut v5: u64; // stack - 0x810 | x22
  let mut v6: [u8; 56]; // stack - 0x6c8
  let mut v7: [u8; 16]; // q0 | stack - 0x310 | stack - 0x590 | stack - 0x7c8
  let mut v8: [u8; 8]; // stack - 0x1c8
  let mut v9: [u8; 16]; // d0 | q0 | q1 | stack - 0x308 | stack - 0x310 | stack - 0x688 | stack - 0x68f | stack - 0x690 | stack - 0x7c8 | stack - 0x870 | stack - 0x878
  let mut v10: i64; // q1 | stack - 0x840 | x0 | x8
  let mut v11: u64; // d0 | stack - 0x310 | stack - 0x450
  let mut v12: u64; // stack - 0x878
  let mut v13: u8; // stack - 0x690 | w8
  let mut v14: *mut u64; // stack - 0x828 | stack - 0x830 | x24
  let mut v15: [u8; 296]; // stack - 0x438
  let mut v16: i64; // tmp_ldxn | x8
  let mut v17: *mut i64; // stack - 0x1b8 | stack - 0x808 | x0 | x19 | x21
  let mut v18: u64; // x0
  let mut v19: *mut i64; // x8
  let mut v20: *mut i64; // x22
  let mut v21: *mut u64; // stack - 0x828 | stack - 0x830 | x24
  let mut v22: [u8; 16]; // x1:x0
  let mut v23: u64; // stack - 0x870
  let mut v24: u64; // stack - 0x868
  let mut v25: u64; // stack - 0x860
  let mut v26: u64; // d0 | stack - 0x858
  let mut v27: u64; // d1 | q0 | ram 0x10966b5c8 | stack - 0x850
  let mut v28: u64; // d1 | q1 | ram 0x10966b5d0 | stack - 0x848
  let mut v29: i64; // stack - 0x838 | x1 | x8
  let mut v30: *mut u64; // stack - 0x818 | stack - 0x828 | stack - 0x830 | x24 | x25
  let mut v31: i64; // stack - 0x820 | x8
  let mut v32: *mut u64; // stack - 0x818 | stack - 0x828 | x25
  let mut v33: *mut i64; // stack - 0x808 | x21
  let mut v34: [u8; 16]; // q0 | stack - 0x7c8
  let mut v35: u64; // stack - 0x300 | stack - 0x7b8 | x8
  let mut v36: [u8; 7]; // stack - 0x68f
  let mut v37: u64; // q0 | stack - 0x308 | stack - 0x688
  let mut v38: u64; // stack - 0x300 | stack - 0x680 | x8
  let mut v39: u64; // stack - 0x300 | stack - 0x580 | stack - 0x7b8 | x8
  let mut v40: u64; // q0 | stack - 0x308 | stack - 0x448
  let mut v41: u64; // stack - 0x300 | stack - 0x440 | x8
  let mut v42: [u8; 16]; // q0 | stack - 0x300 | stack - 0x680 | stack - 0x7b8 | stack - 0x860 | stack - 0x868 | x8
  let mut v43: u64; // d0 | stack - 0x2f0 | stack - 0x858
  let mut v44: u64; // q0 | stack - 0x2e8 | stack - 0x850
  let mut v45: u64; // d1 | stack - 0x2e0 | stack - 0x848
  let mut v46: i64; // q1 | stack - 0x2d8 | stack - 0x840
  let mut v47: i64; // stack - 0x2d0 | stack - 0x838 | x8
  let mut v48: i64; // stack - 0x1c0 | x8
  let mut v49: *mut i64; // stack - 0x1b8 | x21
  let mut v50: u64; // stack - 0x440 | stack - 0x80 | x8
  
  if a0[0x1a] != a1 {
    v17 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(a2);
    if *a2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],*a2 << 4,8);
    }
    return v17;
  }
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE5clearCshdRJxU4jLHg_21delta_model_providers(&mut a0[3]);
  v17 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v17[2] as *mut u8) != 0x1 { // branch-flip
    v22 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v29 = SUB168(v22,8);
    v10 = SUB168(v22,0);
    v17[1] = v29;
    *(&mut v17[2] as *mut u8) = 1;
  }
  else {
    v10 = *v17;
    v29 = v17[1];
  }
  v26 = SUB168(dat_10966b5b8,8);
  v25 = SUB168(dat_10966b5b8,0);
  v27 = dat_10966b5c8;
  v28 = dat_10966b5d0;
  *v17 = v10 + 1;
  v12 = 0;
  v23 = 8;
  v24 = 0;
  v31 = *a2;
  v21 = a2[1] as *mut u64;
  v1 = &mut v21[a2[2] * 2];
  v14 = v21;
  v30 = v21;
  v32 = v1;
  if a2[2] != 0 {
    loop {
      v2 = *v21;
      v17 = v21[1] as *mut i64;
      v5 = v2;
      v33 = v17;
      (*(a0[0x12] as *mut *const ()))(v4,&mut v5);
      if v4[0] != 2 { // branch-flip
        memcpy(v6,v4,0x138);
        if v13 != 0x19 { // branch-flip
          v7._0_16_ = v34._0_16_;
          v39 = v35;
          v18 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut a0[10],v7);
          v9._0_16_ = v34._0_16_;
          v42._0_8_ = v35;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v8,&mut a0[3],v18,v9,v2,v17);
          if v48 == 6 {
            v17 = v49;
            if *v49 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49[1],*v49,1);
            }
            if v17[3] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[4],v17[3],1);
            }
            if v17[6] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[7],v17[6],1);
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x58,8);
          }
          v9._1_7_ = v36;
          v9[0] = v13;
          v9._8_8_ = v37;
          v42._0_8_ = v38;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,&mut v13);
          v7._0_16_ = v9._0_16_;
          v39 = v42._0_8_;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v8,&mut a0[3],v7,v2,v17);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelEECshdRJxU4jLHg_21delta_model_providers(v48,v49);
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v9,&mut v13);
        }
        v11 = v9._0_8_;
        v40 = v9._8_8_;
        v41 = v42._0_8_;
        memcpy(v8,v6,0x138);
        v18 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,&mut v11);
        v3._8_8_ = v40;
        v3._0_8_ = v11;
        v50 = v41;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(v9,&mut v12,v18,v3,v8);
        memcpy(v7,&mut v9[8],0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCseVDtDuS7p7U_14language_model13LanguageModelEECshdRJxU4jLHg_21delta_model_providers(v7);
      }
      else if 6 <= v2 {
        if *v17 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],*v17,1);
        }
        if v17[3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[4],v17[3],1);
        }
        if v17[6] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[7],v17[6],1);
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x58,8);
      }
      v21 = &mut v21[2];
      if !(v21 != v1) {
        break;
      }
    }
    v30 = v1;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v14);
  v43 = v26;
  v44 = v27;
  v45 = v28;
  v46 = v10;
  v47 = v29;
  v42._8_8_ = v25;
  v42._0_8_ = v24;
  v9._8_8_ = v23;
  v9._0_8_ = v12;
  (*(a0[0x13] as *mut *const ()))(v15,v9);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
  if v17 != core::ptr::null_mut__ { // branch-flip
    *v17 = 1;
    v17[1] = 1;
    memcpy(&mut v17[2],v15,0x128);
    v16 = *v17;
    *v17 = v16 + 1;
    if 0 <= v16 {
      v20 = &mut a0[1];
      if *a0 != 0 { // branch-flip
        if *a0 != 1 { // branch-flip
          v16 = *(*v20 as *mut i64);
          *(*v20 as *mut i64) = v16 + -1;
          LORelease();
          if v16 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v20);
          }
        }
        else {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v20);
          v19 = *v20 as *mut i64;
          if v19 != core::ptr::null_mut__ {
            v16 = *v19;
            *v19 = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v20);
            }
          }
        }
      }
      else {
        v16 = *(*v20 as *mut i64);
        *(*v20 as *mut i64) = v16 + -1;
        LORelease();
        if v16 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v20);
        }
      }
      *a0 = 0;
      a0[1] = v17 as i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return v17;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
  }
  v17 = (*(SoftwareBreakpoint(1,0x102d28df8) as *mut *const ()))() as *mut i64; // jump-as-call
  return v17;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d28df8; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE20refresh_settings_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE20refresh_settings_keyB4_(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // stack - 0x148 | w10 | w24
  let mut v2: u32; // stack - 0x144 | w25 | w8
  let mut v3: i64; // stack - 0x158 | x21 | x9
  let mut v4: i64; // x22
  let mut v5: i64; // stack - 0x150 | x10 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x78
  let mut v7: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v8: i32; // stack - 0x130 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0xe8 | stack - 0xf0 | w8 | w9
  let mut v10: *mut i64; // stack - 0x80 | x0
  let mut v11: u64; // stack - 0x110
  let mut v12: i64; // tmp_ldxn | x25 | x8
  let mut v13: i64; // tmp_ldxn | x19 | x8
  let mut v14: i64; // q0 | tmp_ldxn | x8
  let mut v15: i64; // tmp_ldxn | x0 | x26 | x8
  let mut v16: *mut i64; // stack - 0x140 | x0 | x19 | x9
  let mut v17: *mut u64; // x0 | x20 | x25 | x26
  let mut v18: *mut u64; // x0 | x19 | x25 | x26
  let mut v19: *mut i64; // stack - 0xf0 | x0 | x1 | x21 | x24 | x8
  let mut v20: *mut i64; // x0 | x27 | x8
  let mut v21: i32; // w28 | w9
  let mut v22: u32; // w11
  let mut v23: u32; // w11
  let mut v24: u32; // w11
  let mut v25: u32; // w11
  let mut v26: u32; // w11
  let mut v27: u32; // stack - 0x15c | w11 | w8
  let mut v28: i64; // x21
  let mut v29: u64; // x22
  let mut v30: *mut (); // x23
  let mut v31: i64; // stack - 0x168 | x22 | x27
  let mut v32: [u8; 12]; // w1:x0
  let mut v33: i32; // stack - 0x12c | w9
  let mut v34: i64; // q0 | stack - 0x128 | stack - 0xe8 | x0
  let mut v35: u64; // d1 | stack - 0x120 | stack - 0xe0
  let mut v36: u64; // q1 | stack - 0x118 | stack - 0xd8
  let mut v37: *mut u64; // stack - 0x108 | x0 | x19
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0
  let mut v39: [u8; 16]; // d1 | q1 | q2 | stack - 0x118 | stack - 0x120 | stack - 0xd8 | stack - 0xe0
  let mut v40: [u8; 16]; // q1 | stack - 0xd0
  let mut v41: i64; // d0 | stack - 0xc0
  let mut v42: i64; // q0 | stack - 0xb8
  let mut v43: i64; // d0 | stack - 0xb0
  let mut v44: i64; // q0 | stack - 0xa8
  let mut v45: i64; // d2 | stack - 0xa0
  let mut v46: i64; // q2 | stack - 0x98
  let mut v47: i64; // stack - 0x90 | x8
  let mut v48: u64; // stack - 0x78
  let mut v49: u64; // stack - 0x70 | x8
  
  v31 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v8,v31);
  v15 = __RNvCse8sEpx4w0MC_14delta_settings7current(v31);
  v15 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(v15 + 0x1e0,a0[0xe],a0[0xf]);
  if v15 == 0 {
    v30 = core::ptr::null_mut__;
    v21 = *(&mut a0[0x14] as *mut i32);
    if v21 != 0 {
      /* kuna: unstructured goto to label_102d28e5c */ panic!("kuna: unstructured goto to label_102d28e5c");
    }
// label_102d28e98:
    if v8 != 0 {
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      /* kuna: unstructured goto to label_102d28f48 */ panic!("kuna: unstructured goto to label_102d28f48");
    }
// label_102d28ea8:
    v19 = a0[0x18] as *mut i64;
    if v19 == core::ptr::null_mut__ {
      if v30 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d293e0 */ panic!("kuna: unstructured goto to label_102d293e0");
      }
// label_102d28f08:
      v9._4_4_ = v33;
      v9._0_4_ = v8;
      v9._8_8_ = v34;
      v39._8_8_ = v36;
      v39._0_8_ = v35;
      if *(&mut a0[0x14] as *mut i32) != 0 {
        /* kuna: unstructured goto to label_102d28f18 */ panic!("kuna: unstructured goto to label_102d28f18");
      }
      /* kuna: unstructured goto to label_102d28f48 */ panic!("kuna: unstructured goto to label_102d28f48");
    }
    v15 = *v19;
    *v19 = v15 + 1;
    if v15 < 0 {
      (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v19 = *(*(&mut a0[0x18] as *mut [u8; 16]) as *mut *mut i64);
    v9._0_16_ = *(&mut a0[0x18] as *mut [u8; 16]);
    if ((v30 == core::ptr::null_mut__ || (a0[0x19] != v29)) || (memcmp(&mut v19[2],v30,v29) != 0)) {
      v15 = *v19;
      *v19 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
      }
      /* kuna: unstructured goto to label_102d28f08 */ panic!("kuna: unstructured goto to label_102d28f08");
    }
// label_102d293c4:
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
    }
// label_102d293e0:
    if v8 == 0 {
      return;
    }
    if v34 != -1 {
      v15 = *((v34 + 8) as *mut i64);
      *((v34 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,0x50,8);
        return;
      }
      return;
    }
    return;
  }
  v30 = *((v15 + 8) as *mut *mut ());
  v29 = *((v15 + 0x10) as *mut u64);
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 == 0 {
    /* kuna: unstructured goto to label_102d28e98 */ panic!("kuna: unstructured goto to label_102d28e98");
  }
// label_102d28e5c:
  if ((v8 != 0 && (v21 == v8)) && (*((a0 as i64 + 0xa4) as *mut i32) == v33)) {
    /* kuna: unstructured goto to label_102d28ea8 */ panic!("kuna: unstructured goto to label_102d28ea8");
  }
  v9._4_4_ = v33;
  v9._0_4_ = v8;
  v9._8_8_ = v34;
  v39._8_8_ = v36;
  v39._0_8_ = v35;
// label_102d28f18:
  v15 = a0[0x15];
  if v15 != -1 {
    v12 = *((v15 + 8) as *mut i64);
    *((v15 + 8) as *mut i64) = v12 + -1;
    LORelease();
    if v12 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
    }
  }
// label_102d28f48:
  *(&mut a0[0x14] as *mut [u8; 16]) = v9._0_16_;
  *(&mut a0[0x16] as *mut [u8; 16]) = v39._0_16_;
  if v30 != core::ptr::null_mut__ { // branch-flip
    v7._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v29);
    v19 = SUB168(v7._0_16_,8);
    v18 = SUB168(v7._0_16_,0);
    v17 = v18;
    if v19 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,v18) as *mut u64;
    }
    if v17 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v18,v19);
      /* kuna: unstructured goto to label_102d293c4 */ panic!("kuna: unstructured goto to label_102d293c4");
    }
    *v17 = 1;
    v17[1] = 1;
    memcpy(&mut v17[2],v30,v29);
    v19 = a0[0x18] as *mut i64;
  }
  else {
    v17 = core::ptr::null_mut__;
    v19 = a0[0x18] as *mut i64;
  }
  if v19 != core::ptr::null_mut__ {
    v15 = *v19;
    *v19 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x18]);
    }
  }
  v19 = &mut a0[0x18];
  *v19 = v17 as i64;
  a0[0x19] = v29;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE5clearCshdRJxU4jLHg_21delta_model_providers(&mut a0[3]);
  v16 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
  v27 = v22; // branch-flip
  if *a0 != 0 {
    if *a0 != 1 { // branch-flip
      v15 = *(a0[1] as *mut i64);
      *(a0[1] as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[1]);
        v27 = v26;
      }
    }
    else {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a0[1]);
      v20 = a0[1] as *mut i64;
      v27 = v23;
      if v20 != core::ptr::null_mut__ {
        v15 = *v20;
        *v20 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut a0[1]);
          v27 = v24;
        }
      }
    }
  }
  else {
    v15 = *(a0[1] as *mut i64);
    *(a0[1] as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      v27 = v25;
    }
  }
  *a0 = 0;
  a0[1] = v16 as i64;
  v12 = a0[0x10];
  v4 = a0[0x11];
  v3 = a0[0xc];
  v5 = a0[0xd];
  v15 = a0[0x1a] + 1;
  a0[0x1a] = v15;
  v21 = *(&mut a0[0x14] as *mut i32);
  if v21 != 0 { // branch-flip
    v27 = *((a0 as i64 + 0xa4) as *mut u32);
    v9._0_16_ = *(&mut a0[0x16] as *mut [u8; 16]);
    v30 = a0[0x15] as *mut ();
    if (v30 != 0xffffffffffffffff as *mut () && (v13 = *((v30 as i64 + 8) as *mut i64), *((v30 as i64 + 8) as *mut i64) = v13 + 1, v13 < 0)) {
      (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))();
      return;
    }
    v19 = *v19 as *mut i64;
    v38._0_16_ = v9._0_16_;
  }
  else {
    v19 = *v19 as *mut i64;
  }
  if v19 == core::ptr::null_mut__ {
    v9._0_16_ = ZEXT816(8) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v39._8_8_;
    v39._0_16_ = v7._0_16_ << 0x40;
    v10 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE18install_if_currentB4_(a0,v15,v9,a1) as *mut i64;
    v15 = *v10;
    *v10 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v10);
    }
    v11 = 1;
    v37 = core::ptr::null_mut__;
    if (v21 != 0 && (v30 != 0xffffffffffffffff as *mut ())) {
      v15 = *((v30 as i64 + 8) as *mut i64);
      *((v30 as i64 + 8) as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x50,8);
      }
    }
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11); // return-dupe
    return;
  }
  v13 = *v19;
  *v19 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))();
    return;
  }
  v28 = a0[0x19];
  v1 = *(&mut a1[1] as *mut u32);
  v2 = *((a1 as i64 + 0xc) as *mut u32);
  v13 = a1[2];
  if (v13 != -1 && (v14 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v31,0x10966b5d8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d8,8) as *mut i64;
  if v20 != core::ptr::null_mut__ { // branch-flip
    v20[8] = v38._0_8_;
    v20[9] = v38._8_8_;
    v14 = a1[4];
    v20[0xd] = a1[3];
    v20[0xe] = v14;
    v20[0x15] = v41;
    v20[0x16] = v42;
    v20[0x17] = v43;
    v20[0x18] = v44;
    v20[0x19] = v45;
    v20[0x1a] = v46;
    *(&mut v20[0xf] as *mut [u8; 16]) = v9._0_16_;
    *(&mut v20[0x11] as *mut [u8; 16]) = v39._0_16_;
    *v20 = v4;
    v20[1] = v19 as i64;
    v20[2] = v28;
    v20[3] = v12;
    v20[4] = v3;
    v20[5] = v5;
    *(&mut v20[6] as *mut i32) = v21;
    *((v20 as i64 + 0x34) as *mut u32) = v27;
    v20[7] = v30 as i64;
    v20[10] = v15;
    *(&mut v20[0xb] as *mut u32) = v1;
    *((v20 as i64 + 0x5c) as *mut u32) = v2;
    v20[0xc] = v13;
    v20[0x1b] = v47;
    *(&mut v20[0x13] as *mut [u8; 16]) = v40._0_16_;
    *(&mut v20[0x7a] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v17 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d29428 */ panic!("kuna: unstructured goto to label_102d29428");
    }
    *v17 = v20 as u64;
    v17[1] = 0x10966ae78;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v31 + 0x298,v17,0x10966adb8,0x10966b5d8);
    v7._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(&mut v10);
    v19 = SUB168(v7._0_16_,0);
    if v16[8] == 0 {
      if (v19 != core::ptr::null_mut__ && (v15 = *v19, *v19 = v15 + 1, v15 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))();
        return;
      }
      v15 = *v16;
      *v16 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut a0[1]);
      }
      *a0 = 1;
      a0[1] = v19 as i64;
      a0[2] = -1;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v31,v1,v2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v17 != core::ptr::null_mut__ {
      *v17 = v19 as u64;
      v17[1] = SUB168(v7._0_16_,8);
      *(&mut v17[4] as *mut u8) = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v10,v31 + 0x278,2);
      v32 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v18 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v18 = 0x109672d48;
      v18[1] = 0x111;
      v18[2] = 0;
      *(&mut v18[4] as *mut u8) = 0;
      v18[5] = 0x10966b610;
      v18[6] = SUB128(v32,0);
      *(&mut v18[7] as *mut i32) = SUB124(v32,8);
      v6._8_8_ = v48;
      v6._0_8_ = v10 as u64;
      *(&mut v18[8] as *mut [u8; 16]) = v6._0_16_;
      v18[10] = v49;
      v18[0xb] = v17 as u64;
      v18[0xc] = 0x10966b668;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v18,0);
      v11 = 2;
      v37 = v18;
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3d8);
// label_102d29428:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  (*(SoftwareBreakpoint(1,0x102d29444) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d29448; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE6configB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::open_ai::OpenAiModelProvider, openai_subscribed::ChatGptModel>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: *mut u64)
{
  let mut v1: u8; // stack - 0x68 | w27
  let mut v2: u8; // stack - 0x66 | w28
  let mut v3: u8; // stack - 0x67 | w8
  let mut v4: u64; // d0 | stack - 0xb8
  let mut v5: u64; // q1 | stack - 0xa0
  let mut v6: *mut i64; // x0
  let mut v7: i64; // x21
  let mut v8: i64; // stack - 0x78 | stack - 0x88 | x22
  let mut v9: *mut (); // x23
  let mut v10: u64; // x24
  let mut v11: i64; // x25
  let mut v12: u64; // q0 | stack - 0x70 | x26
  let mut v13: u64; // q0 | stack - 0xb0
  let mut v14: u64; // d1 | stack - 0xa8
  let mut v15: u64; // d0 | stack - 0x98
  let mut v16: u64; // q0 | stack - 0x90
  let mut v17: u64; // d1 | stack - 0x78 | stack - 0x88 | x22
  let mut v18: *mut (); // q1 | stack - 0x80 | x0
  let mut v19: u64; // d0 | stack - 0x78 | stack - 0x88 | x22
  let mut v20: [u8; 5]; // stack - 0x65
  
  v6 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE3getBO_ECshdRJxU4jLHg_21delta_model_providers(a1 + 0x18,&mut a2[7]) as *mut i64;
  if v6 == core::ptr::null_mut__ {
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2); // return-dupe, tail-call
    return;
  }
  v11 = *v6;
  if v11 != 6 {
    /* kuna: unstructured goto to label_102d29590 */ panic!("kuna: unstructured goto to label_102d29590");
  }
  v7 = v6[1];
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  a2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x58,8) as *mut u64;
  if a2 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x58); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v7);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v7 + 0x18);
  v8 = *((v7 + 0x40) as *mut u64);
  if v8 <= -1 {
    v10 = 0;
// label_102d294d0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v8);
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2);
    return;
  }
  v12 = *((v7 + 0x48) as *mut u64);
  v1 = *((v7 + 0x50) as *mut u8);
  v2 = *((v7 + 0x52) as *mut u8);
  if v8 != 0 { // branch-flip
    v9 = *((v7 + 0x38) as *mut *mut ());
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
    if v18 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d294d0 */ panic!("kuna: unstructured goto to label_102d294d0");
    }
    v17 = v8;
    memcpy(v18,v9,v8);
    v19 = v8;
  }
  else {
    v17 = 0;
    v18 = 0x1 as *mut ();
    v19 = 0;
  }
  v3 = *((v7 + 0x51) as *mut u8);
  a2[4] = v15;
  a2[5] = v16;
  a2[6] = v17;
  a2[7] = v18 as u64;
  *a2 = v4;
  a2[1] = v13;
  a2[2] = v14;
  a2[3] = v5;
  a2[8] = v19;
  a2[9] = v12;
  a2[10] = CONCAT53(v20,CONCAT12(v2,CONCAT11(v3,v1)));
// label_102d29590:
  a0[1] = v11;
  a0[2] = a2 as u64;
  *a0 = 0xffffffffffffffff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d295c8; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::anthropic::AnthropicModelProvider, anthropic::Model>>::store_api_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_keyB4_(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: i32; // w19
  let mut v2: u64; // stack - 0x100 | stack - 0xf0 | w8 | w9 | x25
  let mut v3: [u8; 16]; // q0 | stack - 0xe0
  let mut v4: bool; // tmpzr | zr
  let mut v5: bool; // tmpzr
  let mut v6: i64; // tmp_ldxn | x1 | x21 | x8
  let mut v7: i64; // q0 | tmp_ldxn | x27 | x8
  let mut v8: i64; // q0 | tmp_ldxn | x8
  let mut v9: *mut (); // x0 | x26
  let mut v10: *mut i64; // x0 | x1 | x20 | x24 | x28
  let mut v11: *mut i64; // x0
  let mut v12: u64; // x0
  let mut v13: i64; // x28 | x8
  let mut v14: u32; // stack - 0x12c | w20 | w8
  let mut v15: *mut i64; // x1 | x20 | x28
  let mut v16: i64; // x22
  let mut v17: i64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v18: *mut (); // x27
  let mut v19: [u8; 16]; // q0 | stack - 0x120
  let mut v20: i64; // d8
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x110
  let mut v22: *mut (); // stack - 0xf8 | x0 | x26
  let mut v23: u64; // stack - 0x100 | stack - 0xf0 | x25
  let mut v24: [u8; 16]; // q2 | stack - 0xd0
  let mut v25: [u8; 16]; // q1 | stack - 0xc0
  let mut v26: i64; // d0 | stack - 0xb0
  let mut v27: i64; // q0 | stack - 0xa8
  let mut v28: i64; // d0 | stack - 0xa0
  let mut v29: i64; // q0 | stack - 0x98
  let mut v30: i64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88
  let mut v32: i64; // stack - 0x80 | x8
  
  v19 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
  v1 = *((a1 as i64 + 0xa0) as *mut i32);
  if v1 == 0 {
    /* kuna: unstructured goto to label_102d296a8 */ panic!("kuna: unstructured goto to label_102d296a8");
  }
  v14 = *((a1 as i64 + 0xa4) as *mut u32);
  v16 = *((a1 as i64 + 0xa8) as *mut i64);
  if (v16 != -1 && (v6 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v6 + 1, v6 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d29990) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v21._0_16_ = *((a1 as i64 + 0xb0) as *mut [u8; 16]);
  v6 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
  if v2 as i32 != 0 {
    v4 = v1 == v2 as i32;
    v5 = v14 == v2._4_4_;
    if v22 != 0xffffffffffffffff as *mut () {
      v7 = *((v22 as i64 + 8) as *mut i64);
      *((v22 as i64 + 8) as *mut i64) = v7 + -1;
      LORelease();
      if v7 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      }
    }
    if v4 && v5 {
      v17 = *((a1 as i64 + 0x78) as *mut u64);
      v10 = (v14 as u64) as *mut i64;
      loop {
        v15 = a2;
        if 0 <= v17 {
          if v17 != 0 { // branch-flip
            v18 = *((a1 as i64 + 0x70) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a2 = 0x1 as *mut i64;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102d2969c */ panic!("kuna: unstructured goto to label_102d2969c");
            }
            memcpy(v9,v18,v17);
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
            v22 = v9;
          }
          else {
            v22 = 0x1 as *mut ();
            v7 = *((a1 as i64 + 0xd0) as *mut i64) + 1;
            *((a1 as i64 + 0xd0) as *mut i64) = v7;
            v13 = *v15;
          }
          if v13 != -1 {
            v20 = a3[1];
            v13 = a3[2];
            if (v13 == -1 || (v8 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x10966b5a0);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x408,8) as *mut i64;
              if v10 != core::ptr::null_mut__ { // branch-flip
                v8 = v15[1];
                *v10 = *v15;
                v10[1] = v8;
                v10[2] = v15[2];
                v10[3] = v17;
                v10[4] = v22 as i64;
                v10[5] = v17;
                *(&mut v10[6] as *mut [u8; 16]) = NEON_ext(v19,v19,8,1);
                v10[8] = v7;
                *(&mut v10[9] as *mut i32) = v1;
                *((v10 as i64 + 0x4c) as *mut u32) = v14;
                v10[10] = v16;
                v10[0xb] = v21._0_8_;
                v10[0xc] = v21._8_8_;
                v10[0xd] = v20;
                v10[0xe] = v13;
                v7 = a3[4];
                v10[0xf] = a3[3];
                v10[0x10] = v7;
                v10[0x17] = v26;
                v10[0x18] = v27;
                v10[0x19] = v28;
                v10[0x1a] = v29;
                v10[0x1b] = v30;
                v10[0x1c] = v31;
                v10[0x1d] = v32;
                *(&mut v10[0x11] as *mut [u8; 16]) = v3._0_16_;
                *(&mut v10[0x13] as *mut [u8; 16]) = v24._0_16_;
                *(&mut v10[0x15] as *mut [u8; 16]) = v25._0_16_;
                *(&mut v10[0x80] as *mut u8) = 0;
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
                if v11 != core::ptr::null_mut__ {
                  *v11 = v10 as i64;
                  v11[1] = 0x10966ae98;
                  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECshdRJxU4jLHg_21delta_model_providers(a0,v6 + 0x298,v11,0x10966ad78,0x10966b5a0);
                  return;
                }
              }
              else {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x408);
              }
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
            }
            (*(SoftwareBreakpoint(1,0x102d29990) as *mut *const ()))();
            return;
          }
          v2 = v17;
          v23 = v17;
          __RINvCse8sEpx4w0MC_14delta_settings6updateNCNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtBI_12ModelCatalogNtNtBK_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE13store_api_key0EBK_(&mut v2,v6);
          __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE20refresh_settings_keyB4_(a1,a3);
          *a0 = 1;
          a0[1] = 0;
          a2 = v15;
          if (v1 == 0 || (v16 == -1)) {
            /* kuna: unstructured goto to label_102d298c8 */ panic!("kuna: unstructured goto to label_102d298c8");
          }
          /* kuna: unstructured goto to label_102d298a0 */ panic!("kuna: unstructured goto to label_102d298a0");
        }
        a2 = core::ptr::null_mut__;
        v15 = v10;
// label_102d2969c:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a2,v17);
// label_102d296a8:
        v14 = v15 as u32;
        v6 = *a3;
        __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v2,v6);
        if v2 as i32 != 0 {
          /* kuna: unstructured goto to label_102d29928 */ panic!("kuna: unstructured goto to label_102d29928");
        }
        v17 = *((a1 as i64 + 0x78) as *mut u64);
        v10 = v15;
      }
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  if v16 != -1 {
// label_102d298a0:
    v6 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    }
  }
// label_102d298c8:
  v6 = *a2;
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v6,1); // tail-call
    return;
  }
  return;
// label_102d29928:
  if v22 != 0xffffffffffffffff as *mut () {
    v6 = *((v22 as i64 + 8) as *mut i64);
    *((v22 as i64 + 8) as *mut i64) = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
    }
  }
  v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_Settings_account_was_detached_,0x1d);
  *a0 = 1;
  a0[1] = v12;
  /* kuna: unstructured goto to label_102d298c8 */ panic!("kuna: unstructured goto to label_102d298c8");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d29990; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE18install_if_currentB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::anthropic::AnthropicModelProvider, anthropic::Model>>::install_if_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE18install_if_currentB4_(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64, mut a3: *mut u64) -> *mut i64
{
  let mut v1: i64; // x8
  let mut v2: [u8; 16]; // q0 | stack - 0x1d0 | stack - 0x898 | stack - 0x8a0
  let mut v3: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x888 | stack - 0x890
  let mut v4: [u8; 16]; // q0 | stack - 0x448 | stack - 0x450 | stack - 0x7c0 | stack - 0x7c8 | stack - 0x90
  let mut v5: [[u8; 16]; 2]; // q0 | stack - 0x300 | stack - 0x308 | stack - 0x590 | x8
  let mut v6: i64; // stack - 0x8a0 | x9
  let mut v7: [i64; 7]; // stack - 0x800 | x8
  let mut v8: [u8; 56]; // stack - 0x6c8
  let mut v9: u64; // d0 | stack - 0x310 | stack - 0x450 | stack - 0x7c8
  let mut v10: u64; // d0 | stack - 0x310 | stack - 0x7c8 | stack - 0x908
  let mut v11: i64; // stack - 0x8d0 | x0 | x8
  let mut v12: u64; // stack - 0x908
  let mut v13: i64; // q0 | stack - 0x308 | stack - 0x590 | stack - 0x7c0 | stack - 0x900 | x8
  let mut v14: [u8; 256]; // stack - 0x690 | w8
  let mut v15: i64; // stack - 0x8b8 | stack - 0x8c0 | x8
  let mut v16: [u8; 296]; // stack - 0x438
  let mut v17: bool; // tmpzr | zr
  let mut v18: *mut i64; // x0 | x22
  let mut v19: u64; // x0
  let mut v20: i64; // stack - 0x8a8 | stack - 0x8b8 | x21 | x23 | x28 | x8 | x9
  let mut v21: *mut i64; // x8
  let mut v22: i64; // stack - 0x8a8 | tmp_ldxn | x21 | x22 | x8
  let mut v23: *mut i64; // x21
  let mut v24: u64; // x22 | x8
  let mut v25: [u8; 16]; // x1:x0
  let mut v26: i64; // stack - 0x900
  let mut v27: u64; // d0 | stack - 0x8f8
  let mut v28: u64; // q0 | stack - 0x8f0
  let mut v29: u64; // stack - 0x8e8
  let mut v30: u64; // d1 | ram 0x10966b5c8 | stack - 0x8e0
  let mut v31: u64; // q1 | ram 0x10966b5d0 | stack - 0x8d8
  let mut v32: i64; // stack - 0x8c8 | x1 | x8
  let mut v33: i64; // stack - 0x8a8 | stack - 0x8b8 | stack - 0x8c0 | x21 | x28 | x8 | x9
  let mut v34: i64; // stack - 0x8b0 | x9
  let mut v35: i64; // stack - 0x8a8 | x21 | x8
  let mut v36: u64; // d0 | stack - 0x898
  let mut v37: u64; // q0 | stack - 0x890
  let mut v38: u64; // d1 | stack - 0x888
  let mut v39: u64; // d0 | q1 | stack - 0x880
  let mut v40: u64; // d0 | q0 | stack - 0x878
  let mut v41: u64; // d1 | q0 | stack - 0x870
  let mut v42: u64; // d1 | q1 | stack - 0x868
  let mut v43: u64; // d0 | q1 | stack - 0x860
  let mut v44: u64; // d2 | q0 | stack - 0x858
  let mut v45: u64; // d1 | q2 | stack - 0x850
  let mut v46: [u8; 16]; // d0 | q1 | q3 | stack - 0x848
  let mut v47: [u8; 16]; // d1 | q0 | stack - 0x838
  let mut v48: [u8; 16]; // d0 | q1 | stack - 0x828
  let mut v49: [u8; 16]; // d1 | q0 | q2 | stack - 0x818
  let mut v50: u64; // q1 | stack - 0x808 | x8
  let mut v51: u64; // d0 | stack - 0x7c8
  let mut v52: i64; // q0 | stack - 0x7c0
  let mut v53: u64; // stack - 0x7b8 | x8
  let mut v54: u64; // d0 | stack - 0x2e8 | stack - 0x570
  let mut v55: u64; // q0 | stack - 0x2e0 | stack - 0x568
  let mut v56: u64; // d1 | stack - 0x2d8 | stack - 0x560
  let mut v57: u64; // q1 | stack - 0x2d0 | stack - 0x558
  let mut v58: u64; // d0 | stack - 0x2c8 | stack - 0x550
  let mut v59: u64; // q0 | stack - 0x2c0 | stack - 0x548
  let mut v60: u64; // d1 | stack - 0x2b8 | stack - 0x540
  let mut v61: u64; // q1 | stack - 0x2b0 | stack - 0x538
  let mut v62: u64; // d0 | stack - 0x2a8 | stack - 0x530
  let mut v63: u64; // q0 | stack - 0x2a0 | stack - 0x528
  let mut v64: u64; // d1 | stack - 0x298 | stack - 0x520
  let mut v65: u64; // q1 | stack - 0x290 | stack - 0x518
  let mut v66: u64; // d0 | stack - 0x288 | stack - 0x510
  let mut v67: u64; // q0 | stack - 0x280 | stack - 0x508
  let mut v68: u64; // d1 | stack - 0x278 | stack - 0x500
  let mut v69: u64; // q1 | stack - 0x270 | stack - 0x4f8
  let mut v70: i64; // q0 | stack - 0x308 | stack - 0x448 | stack - 0x7c0
  let mut v71: u64; // stack - 0x300 | stack - 0x440 | stack - 0x7b8 | x8
  let mut v72: u64; // d0 | stack - 0x300 | stack - 0x7b8 | stack - 0x8f8 | x8
  let mut v73: u64; // q0 | stack - 0x2f8 | stack - 0x8f0
  let mut v74: u64; // stack - 0x2f0 | stack - 0x8e8
  let mut v75: u64; // d0 | stack - 0x2e8 | stack - 0x8e0
  let mut v76: [u8; 16]; // d1 | q0 | q2 | stack - 0x2e0 | stack - 0x8d0 | stack - 0x8d8
  let mut v77: i64; // q1 | stack - 0x2d0 | stack - 0x8c8 | x8
  let mut v78: u64; // d0 | stack - 0x2c8
  let mut v79: u64; // q0 | stack - 0x2c0
  let mut v80: u64; // d1 | stack - 0x2b8
  let mut v81: u64; // q1 | stack - 0x2b0
  let mut v82: u64; // d0 | stack - 0x2a8
  let mut v83: u64; // q0 | stack - 0x2a0
  let mut v84: u64; // d1 | stack - 0x298
  let mut v85: u64; // q1 | stack - 0x290
  let mut v86: u64; // d0 | stack - 0x288
  let mut v87: u64; // q0 | stack - 0x280
  let mut v88: u64; // d1 | stack - 0x278
  let mut v89: u64; // q1 | stack - 0x270
  let mut v90: u64; // d0 | stack - 0x1b0 | stack - 0x880
  let mut v91: u64; // q0 | stack - 0x1a8 | stack - 0x878
  let mut v92: u64; // d1 | stack - 0x1a0 | stack - 0x870
  let mut v93: u64; // q1 | stack - 0x198 | stack - 0x868
  let mut v94: u64; // d0 | stack - 0x190 | stack - 0x860
  let mut v95: u64; // q0 | stack - 0x188 | stack - 0x858
  let mut v96: u64; // d1 | stack - 0x180 | stack - 0x850
  let mut v97: u64; // q1 | stack - 0x178 | stack - 0x848
  let mut v98: u64; // d0 | stack - 0x170 | stack - 0x840
  let mut v99: u64; // q0 | stack - 0x168 | stack - 0x838
  let mut v100: u64; // d1 | stack - 0x160 | stack - 0x830
  let mut v101: u64; // q1 | stack - 0x158 | stack - 0x828
  let mut v102: u64; // d0 | stack - 0x150 | stack - 0x820
  let mut v103: u64; // q0 | stack - 0x148 | stack - 0x818
  let mut v104: u64; // d1 | stack - 0x140 | stack - 0x810
  let mut v105: u64; // q1 | stack - 0x138 | stack - 0x808
  let mut v106: u64; // stack - 0x440 | stack - 0x7b8 | stack - 0x80 | x8
  
  if a0[0x1a] != a1 {
    v18 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs7j3tK6xlNDT_9anthropic5ModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(a2);
    if *a2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],*a2 * 0xa0,8);
    }
    return v18;
  }
  if a0[9] != 0 {
    v24 = a0[7];
    if v24 != 0 { // branch-flip
      _quirks_memset_memset(a0[6],0xff,v24 + 9);
      if 8 <= v24 {
        v24 = (v24 + 1 >> 3) * 7;
      }
    }
    else {
      v24 = 0;
    }
    a0[8] = v24;
    a0[9] = 0;
  }
  v22 = a0[4];
  v20 = a0[5];
  a0[5] = 0;
  while v20 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCsdUSM20XaA0S_8indexmap6BucketNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs7j3tK6xlNDT_9anthropic5ModelEECshdRJxU4jLHg_21delta_model_providers(v22);
    v22 += 0xc0;
    v20 -= 1;
  }
  v18 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
    v25 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v32 = SUB168(v25,8);
    v11 = SUB168(v25,0);
    v18[1] = v32;
    *(&mut v18[2] as *mut u8) = 1;
  }
  else {
    v11 = *v18;
    v32 = v18[1];
  }
  v29 = SUB168(dat_10966b5b8,8);
  v28 = SUB168(dat_10966b5b8,0);
  v30 = dat_10966b5c8;
  v31 = dat_10966b5d0;
  *v18 = v11 + 1;
  v12 = 0;
  v26 = 8;
  v27 = 0;
  v34 = *a2;
  v15 = a2[1];
  v22 = v15 + a2[2] * 0xa0;
  v33 = v15;
  v35 = v22;
  if a2[2] != 0 {
    v20 = v15 + 0xa0;
    v33 = v15;
    loop {
      loop {
        if *((v20 + -0xa0) as *mut i64) == -1 {
          /* kuna: unstructured goto to label_102d29dc8 */ panic!("kuna: unstructured goto to label_102d29dc8");
        }
        v36 = *((v20 + -0x98) as *mut u64);
        v37 = *((v20 + -0x90) as *mut u64);
        v38 = *((v20 + -0x88) as *mut u64);
        v39 = *((v20 + -0x80) as *mut u64);
        v40 = *((v20 + -0x78) as *mut u64);
        v41 = *((v20 + -0x70) as *mut u64);
        v42 = *((v20 + -0x68) as *mut u64);
        v43 = *((v20 + -0x60) as *mut u64);
        v44 = *((v20 + -0x58) as *mut u64);
        v45 = *((v20 + -0x50) as *mut u64);
        v46._0_16_ = *((v20 + -0x48) as *mut [u8; 16]);
        v47._0_16_ = *((v20 + -0x38) as *mut [u8; 16]);
        v48._0_16_ = *((v20 + -0x28) as *mut [u8; 16]);
        v49._0_16_ = *((v20 + -0x18) as *mut [u8; 16]);
        v50 = *((v20 + -8) as *mut u64);
        v6 = *((v20 + -0xa0) as *mut i64);
        (*(a0[0x12] as *mut *const ()))(v7,&mut v6);
        if v7[0] == 2 {
          break;
        }
        memcpy(v8,v7,0x138);
        if v14[0] != 0x19 { // branch-flip
          v9 = v51;
          v70 = v52;
          v98 = v46._8_8_;
          v99 = v47._0_8_;
          v100 = v47._8_8_;
          v101 = v48._0_8_;
          v102 = v48._8_8_;
          v103 = v49._0_8_;
          v104 = v49._8_8_;
          v105 = v50;
          v90 = v39;
          v91 = v40;
          v92 = v41;
          v93 = v42;
          v94 = v43;
          v95 = v44;
          v96 = v45;
          v97 = v46._0_8_;
          v2._8_8_ = v36;
          v2._0_8_ = v6;
          v3._8_8_ = v38;
          v3._0_8_ = v37;
          v71 = v53;
          v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut a0[10],&mut v9);
          v4._8_8_ = v52;
          v4._0_8_ = v51;
          v106 = v53;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs7j3tK6xlNDT_9anthropic5ModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(&mut v10,&mut a0[3],v19,v4,v2);
          v62 = v82;
          v63 = v83;
          v64 = v84;
          v65 = v85;
          v66 = v86;
          v67 = v87;
          v68 = v88;
          v69 = v89;
          v54 = v75;
          v55 = v76._0_8_;
          v56 = v76._8_8_;
          v57 = v77;
          v58 = v78;
          v59 = v79;
          v60 = v80;
          v61 = v81;
          v5[0]._8_8_ = v72;
          v5[0]._0_8_ = v13;
          if v13 != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs7j3tK6xlNDT_9anthropic5ModelECshdRJxU4jLHg_21delta_model_providers(v5);
          }
          v10 = v51;
          v13 = v52;
          v72 = v53;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v10,v14);
          v9 = v10;
          v70 = v13;
          v98 = v46._8_8_;
          v99 = v47._0_8_;
          v100 = v47._8_8_;
          v101 = v48._0_8_;
          v102 = v48._8_8_;
          v103 = v49._0_8_;
          v104 = v49._8_8_;
          v105 = v50;
          v90 = v39;
          v91 = v40;
          v92 = v41;
          v93 = v42;
          v94 = v43;
          v95 = v44;
          v96 = v45;
          v97 = v46._0_8_;
          v2._8_8_ = v36;
          v2._0_8_ = v6;
          v3._8_8_ = v38;
          v3._0_8_ = v37;
          v71 = v72;
          __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs7j3tK6xlNDT_9anthropic5ModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(&mut v10,&mut a0[3],&mut v9,v2);
          v62 = v82;
          v63 = v83;
          v64 = v84;
          v65 = v85;
          v66 = v86;
          v67 = v87;
          v68 = v88;
          v69 = v89;
          v54 = v75;
          v55 = v76._0_8_;
          v56 = v76._8_8_;
          v57 = v77;
          v58 = v78;
          v59 = v79;
          v60 = v80;
          v61 = v81;
          v5[0]._8_8_ = v72;
          v5[0]._0_8_ = v13;
          if v13 != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs7j3tK6xlNDT_9anthropic5ModelECshdRJxU4jLHg_21delta_model_providers(v5);
          }
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v10,v14);
        }
        v9 = v10;
        v70 = v13;
        v71 = v72;
        memcpy(v2,v7,0x138);
        v19 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v11,&mut v9);
        v4._8_8_ = v70;
        v4._0_8_ = v9;
        v106 = v71;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE11insert_fullCshdRJxU4jLHg_21delta_model_providers(&mut v10,&mut v12,v19,v4,v2);
        memcpy(v5,&mut v13,0x138);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCseVDtDuS7p7U_14language_model13LanguageModelEECshdRJxU4jLHg_21delta_model_providers(v5);
        v1 = v20 + 0xa0;
        v17 = v20 == v22;
        v20 = v1;
        if v17 {
          /* kuna: unstructured goto to label_102d29dc4 */ panic!("kuna: unstructured goto to label_102d29dc4");
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs7j3tK6xlNDT_9anthropic5ModelECshdRJxU4jLHg_21delta_model_providers(&mut v6);
      v1 = v20 + 0xa0;
      v17 = v20 != v22;
      v20 = v1;
      if !(v17) {
        break;
      }
    }
// label_102d29dc4:
    v20 = v22;
// label_102d29dc8:
    v33 = v20;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCs7j3tK6xlNDT_9anthropic5ModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v15);
  v72 = v27;
  v73 = v28;
  v76._8_8_ = v11;
  v76._0_8_ = v31;
  v75 = v30;
  v74 = v29;
  v77 = v32;
  v13 = v26;
  v10 = v12;
  (*(a0[0x13] as *mut *const ()))(v16,&mut v10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut i64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = 1;
    v18[1] = 1;
    memcpy(&mut v18[2],v16,0x128);
    v22 = *v18;
    *v18 = v22 + 1;
    if 0 <= v22 {
      v23 = &mut a0[1];
      if *a0 != 0 { // branch-flip
        if *a0 != 1 { // branch-flip
          v22 = *(*v23 as *mut i64);
          *(*v23 as *mut i64) = v22 + -1;
          LORelease();
          if v22 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v23);
          }
        }
        else {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v23);
          v21 = *v23 as *mut i64;
          if v21 != core::ptr::null_mut__ {
            v22 = *v21;
            *v21 = v22 + -1;
            LORelease();
            if v22 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v23);
            }
          }
        }
      }
      else {
        v22 = *(*v23 as *mut i64);
        *(*v23 as *mut i64) = v22 + -1;
        LORelease();
        if v22 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v23);
        }
      }
      *a0 = 0;
      a0[1] = v18 as i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      return v18;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
  }
  v18 = (*(SoftwareBreakpoint(1,0x102d29f30) as *mut *const ()))() as *mut i64; // jump-as-call
  return v18;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d29f30; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE20refresh_settings_keyB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::anthropic::AnthropicModelProvider, anthropic::Model>>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE20refresh_settings_keyB4_(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // stack - 0x134 | w24 | w9
  let mut v2: u32; // stack - 0x138 | w26 | w8
  let mut v3: i64; // stack - 0x148 | x11
  let mut v4: i64; // x13 | x23
  let mut v5: i64; // stack - 0x150 | x12 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x78
  let mut v7: [u8; 16]; // stack - 0xd8 | x1:x0
  let mut v8: i32; // stack - 0x130 | w8
  let mut v9: [u8; 16]; // q0 | stack - 0x100 | stack - 0x128 | stack - 0x12c | stack - 0x130 | stack - 0xe8 | stack - 0xf0 | w8 | w9
  let mut v10: *mut i64; // stack - 0x80 | x0
  let mut v11: u64; // stack - 0x110
  let mut v12: i64; // stack - 0x140 | tmp_ldxn | x10 | x19 | x8
  let mut v13: i64; // stack - 0x160 | tmp_ldxn | x8 | x9
  let mut v14: i64; // q0 | tmp_ldxn | x8
  let mut v15: i64; // tmp_ldxn | x0 | x22 | x27 | x8
  let mut v16: *mut i64; // stack - 0x168 | x0 | x23 | x9
  let mut v17: *mut u64; // x0 | x19 | x25 | x26
  let mut v18: *mut i64; // stack - 0xf0 | x0 | x1 | x21 | x24 | x8
  let mut v19: *mut i64; // x0 | x28 | x8
  let mut v20: i32; // w19 | w9
  let mut v21: u32; // w14
  let mut v22: u32; // w14
  let mut v23: u32; // w14
  let mut v24: u32; // w14
  let mut v25: u32; // w14
  let mut v26: u32; // stack - 0x154 | w14 | w8
  let mut v27: u64; // x19 | x8
  let mut v28: i64; // x21
  let mut v29: u64; // x22
  let mut v30: *mut i64; // x22
  let mut v31: *mut (); // x23
  let mut v32: *mut u64; // x0 | x20 | x25 | x26
  let mut v33: i64; // stack - 0x170 | x23 | x28
  let mut v34: [u8; 12]; // w1:x0
  let mut v35: i32; // stack - 0x12c | w9
  let mut v36: i64; // q0 | stack - 0x128 | stack - 0xe8 | x0
  let mut v37: u64; // d1 | stack - 0x120 | stack - 0xe0
  let mut v38: u64; // q1 | stack - 0x118 | stack - 0xd8
  let mut v39: *mut u64; // stack - 0x108 | x0 | x19
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0
  let mut v41: [u8; 16]; // d1 | q1 | q2 | stack - 0x118 | stack - 0x120 | stack - 0xd8 | stack - 0xe0
  let mut v42: [u8; 16]; // q1 | stack - 0xd0
  let mut v43: i64; // d0 | stack - 0xc0
  let mut v44: i64; // q0 | stack - 0xb8
  let mut v45: i64; // d0 | stack - 0xb0
  let mut v46: i64; // q0 | stack - 0xa8
  let mut v47: i64; // d2 | stack - 0xa0
  let mut v48: i64; // q2 | stack - 0x98
  let mut v49: i64; // stack - 0x90 | x8
  let mut v50: u64; // stack - 0x78
  let mut v51: u64; // stack - 0x70 | x8
  
  v33 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v8,v33);
  v15 = __RNvCse8sEpx4w0MC_14delta_settings7current(v33);
  v15 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(v15 + 0x1e0,a0[0xe],a0[0xf]);
  if v15 != 0 { // branch-flip
    v31 = *((v15 + 8) as *mut *mut ());
    v29 = *((v15 + 0x10) as *mut u64);
    v20 = *(&mut a0[0x14] as *mut i32);
    if v20 == 0 {
      /* kuna: unstructured goto to label_102d29fd0 */ panic!("kuna: unstructured goto to label_102d29fd0");
    }
// label_102d29f94:
    if ((v8 != 0 && (v20 == v8)) && (*((a0 as i64 + 0xa4) as *mut i32) == v35)) {
      /* kuna: unstructured goto to label_102d29fe0 */ panic!("kuna: unstructured goto to label_102d29fe0");
    }
    v9._4_4_ = v35;
    v9._0_4_ = v8;
    v9._8_8_ = v36;
    v41._8_8_ = v38;
    v41._0_8_ = v37;
// label_102d2a058:
    v15 = a0[0x15];
    if v15 != -1 {
      v12 = *((v15 + 8) as *mut i64);
      *((v15 + 8) as *mut i64) = v12 + -1;
      LORelease();
      if v12 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
      }
    }
  }
  else {
    v31 = core::ptr::null_mut__;
    v20 = *(&mut a0[0x14] as *mut i32);
    if v20 != 0 {
      /* kuna: unstructured goto to label_102d29f94 */ panic!("kuna: unstructured goto to label_102d29f94");
    }
// label_102d29fd0:
    if v8 != 0 { // branch-flip
      v9._4_4_ = v35;
      v9._0_4_ = v8;
      v9._8_8_ = v36;
      v41._8_8_ = v38;
      v41._0_8_ = v37;
    }
    else {
// label_102d29fe0:
      v18 = a0[0x18] as *mut i64;
      if v18 != core::ptr::null_mut__ { // branch-flip
        v15 = *v18;
        *v18 = v15 + 1;
        if v15 < 0 {
          (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v18 = *(*(&mut a0[0x18] as *mut [u8; 16]) as *mut *mut i64);
        v9._0_16_ = *(&mut a0[0x18] as *mut [u8; 16]);
        if ((v31 != core::ptr::null_mut__ && (a0[0x19] == v29)) && (memcmp(&mut v18[2],v31,v29) == 0)) {
          v15 = *v18;
          *v18 = v15 + -1;
          LORelease();
          if v15 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
          }
          /* kuna: unstructured goto to label_102d2a590 */ panic!("kuna: unstructured goto to label_102d2a590");
        }
        v15 = *v18;
        *v18 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
        }
      }
      else if v31 == core::ptr::null_mut__ {
// label_102d2a590:
        if v8 == 0 {
          return;
        }
        if v36 == -1 {
          return;
        }
        v15 = *((v36 + 8) as *mut i64);
        *((v36 + 8) as *mut i64) = v15 + -1;
        LORelease();
        if v15 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,0x50,8);
        return;
      }
      v9._4_4_ = v35;
      v9._0_4_ = v8;
      v9._8_8_ = v36;
      v41._8_8_ = v38;
      v41._0_8_ = v37;
      if *(&mut a0[0x14] as *mut i32) != 0 {
        /* kuna: unstructured goto to label_102d2a058 */ panic!("kuna: unstructured goto to label_102d2a058");
      }
    }
  }
  *(&mut a0[0x14] as *mut [u8; 16]) = v9._0_16_;
  *(&mut a0[0x16] as *mut [u8; 16]) = v41._0_16_;
  if v31 != core::ptr::null_mut__ { // branch-flip
    v7._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v29);
    v18 = SUB168(v7._0_16_,8);
    v17 = SUB168(v7._0_16_,0);
    v32 = v17;
    if v18 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,v17) as *mut u64;
    }
    if v32 != core::ptr::null_mut__ {
      *v32 = 1;
      v32[1] = 1;
      memcpy(&mut v32[2],v31,v29);
      v18 = a0[0x18] as *mut i64;
      /* kuna: unstructured goto to label_102d2a0fc */ panic!("kuna: unstructured goto to label_102d2a0fc");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v18);
// label_102d2a170:
    v27 = 0;
// label_102d2a174:
    a0[8] = v27;
    a0[9] = 0;
  }
  else {
    v32 = core::ptr::null_mut__;
    v18 = a0[0x18] as *mut i64;
// label_102d2a0fc:
    if v18 != core::ptr::null_mut__ {
      v15 = *v18;
      *v18 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x18]);
      }
    }
    v18 = &mut a0[0x18];
    *v18 = v32 as i64;
    a0[0x19] = v29;
    if a0[9] != 0 {
      v27 = a0[7];
      if v27 == 0 {
        /* kuna: unstructured goto to label_102d2a170 */ panic!("kuna: unstructured goto to label_102d2a170");
      }
      _quirks_memset_memset(a0[6],0xff,v27 + 9);
      if 8 <= v27 {
        v27 = (v27 + 1 >> 3) * 7;
      }
      /* kuna: unstructured goto to label_102d2a174 */ panic!("kuna: unstructured goto to label_102d2a174");
    }
  }
  v15 = a0[4];
  v12 = a0[5];
  a0[5] = 0;
  while v12 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCsdUSM20XaA0S_8indexmap6BucketNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs7j3tK6xlNDT_9anthropic5ModelEECshdRJxU4jLHg_21delta_model_providers(v15);
    v15 += 0xc0;
    v12 -= 1;
  }
  v16 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list() as *mut i64;
  v30 = &mut a0[1];
  v26 = v21; // branch-flip
  if *a0 != 0 {
    if *a0 != 1 { // branch-flip
      v15 = *(*v30 as *mut i64);
      *(*v30 as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v30);
        v26 = v25;
      }
    }
    else {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(v30);
      v19 = *v30 as *mut i64;
      v26 = v22;
      if v19 != core::ptr::null_mut__ {
        v15 = *v19;
        *v19 = v15 + -1;
        LORelease();
        if v15 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(v30);
          v26 = v23;
        }
      }
    }
  }
  else {
    v15 = *(*v30 as *mut i64);
    *(*v30 as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v30);
      v26 = v24;
    }
  }
  *a0 = 0;
  a0[1] = v16 as i64;
  v12 = a0[0x10];
  v4 = a0[0x11];
  v3 = a0[0xc];
  v5 = a0[0xd];
  v15 = a0[0x1a] + 1;
  a0[0x1a] = v15;
  v20 = *(&mut a0[0x14] as *mut i32);
  if v20 != 0 { // branch-flip
    v26 = *((a0 as i64 + 0xa4) as *mut u32);
    v9._0_16_ = *(&mut a0[0x16] as *mut [u8; 16]);
    v32 = a0[0x15] as *mut u64;
    if (v32 != 0xffffffffffffffff as *mut u64 && (v13 = v32[1], v32[1] = v13 + 1, v13 < 0)) {
      (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))();
      return;
    }
    v18 = *v18 as *mut i64;
    v40._0_16_ = v9._0_16_;
  }
  else {
    v18 = *v18 as *mut i64;
  }
  if v18 == core::ptr::null_mut__ {
    v9._0_16_ = ZEXT816(8) << 0x40;
    v7._8_8_ = 0;
    v7._0_8_ = v41._8_8_;
    v41._0_16_ = v7._0_16_ << 0x40;
    v10 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE18install_if_currentB4_(a0,v15,v9,a1) as *mut i64;
    v15 = *v10;
    *v10 = v15 + -1;
    LORelease();
    if v15 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(&mut v10);
    }
    v11 = 1;
    v39 = core::ptr::null_mut__;
    if (v20 != 0 && (v32 != 0xffffffffffffffff as *mut u64)) {
      v15 = v32[1];
      v32[1] = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
      }
    }
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11); // return-dupe
    return;
  }
  v13 = *v18;
  *v18 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))();
    return;
  }
  v13 = a0[0x19];
  v1 = *(&mut a1[1] as *mut u32);
  v2 = *((a1 as i64 + 0xc) as *mut u32);
  v28 = a1[2];
  if (v28 != -1 && (v14 = *((v28 + 8) as *mut i64), *((v28 + 8) as *mut i64) = v14 + 1, v14 < 0)) {
    (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))();
    return;
  }
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v33,0x10966b5d8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3d8,8) as *mut i64;
  if v19 != core::ptr::null_mut__ { // branch-flip
    v19[8] = v40._0_8_;
    v19[9] = v40._8_8_;
    v14 = a1[4];
    v19[0xd] = a1[3];
    v19[0xe] = v14;
    v19[0x15] = v43;
    v19[0x16] = v44;
    v19[0x17] = v45;
    v19[0x18] = v46;
    v19[0x19] = v47;
    v19[0x1a] = v48;
    *(&mut v19[0xf] as *mut [u8; 16]) = v9._0_16_;
    *(&mut v19[0x11] as *mut [u8; 16]) = v41._0_16_;
    *v19 = v4;
    v19[1] = v18 as i64;
    v19[2] = v13;
    v19[3] = v12;
    v19[4] = v3;
    v19[5] = v5;
    *(&mut v19[6] as *mut i32) = v20;
    *((v19 as i64 + 0x34) as *mut u32) = v26;
    v19[7] = v32 as i64;
    v19[10] = v15;
    *(&mut v19[0xb] as *mut u32) = v1;
    *((v19 as i64 + 0x5c) as *mut u32) = v2;
    v19[0xc] = v28;
    v19[0x1b] = v49;
    *(&mut v19[0x13] as *mut [u8; 16]) = v42._0_16_;
    *(&mut v19[0x7a] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v32 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d2a5d8 */ panic!("kuna: unstructured goto to label_102d2a5d8");
    }
    *v32 = v19 as u64;
    v32[1] = 0x10966aeb8;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v33 + 0x298,v32,0x10966adb8,0x10966b5d8);
    v7._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(&mut v10);
    v18 = SUB168(v7._0_16_,0);
    if v16[8] == 0 {
      if (v18 != core::ptr::null_mut__ && (v15 = *v18, *v18 = v15 + 1, v15 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))();
        return;
      }
      v15 = *v16;
      *v16 = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v30);
      }
      *a0 = 1;
      a0[1] = v18 as i64;
      a0[2] = -1;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v33,v1,v2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
    if v32 != core::ptr::null_mut__ {
      *v32 = v18 as u64;
      v32[1] = SUB168(v7._0_16_,8);
      *(&mut v32[4] as *mut u8) = 0;
      __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v10,v33 + 0x278,2);
      v34 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
      if v17 == core::ptr::null_mut__ {
        __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v17 = 0x109672d48;
      v17[1] = 0x111;
      v17[2] = 0;
      *(&mut v17[4] as *mut u8) = 0;
      v17[5] = 0x10966b610;
      v17[6] = SUB128(v34,0);
      *(&mut v17[7] as *mut i32) = SUB124(v34,8);
      v6._8_8_ = v50;
      v6._0_8_ = v10 as u64;
      *(&mut v17[8] as *mut [u8; 16]) = v6._0_16_;
      v17[10] = v51;
      v17[0xb] = v32 as u64;
      v17[0xc] = 0x10966b688;
      __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v17,0);
      v11 = 2;
      v39 = v17;
      __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorEE6detachCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3d8);
// label_102d2a5d8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  (*(SoftwareBreakpoint(1,0x102d2a5f4) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d2a5f8; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE6configB4_
// Demangled: <delta_model_providers::model_catalog::ModelCatalog<delta_model_providers::anthropic::AnthropicModelProvider, anthropic::Model>>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE6configB4_(mut a0: *mut u64, mut a1: i64, mut a2: i64) // return-dupe
{
  let mut v1: i64; // x0 | x27
  let mut v2: i32; // w8
  let mut v3: [u8; 16]; // q0 | stack - 0x88 | stack - 0x90
  let mut v4: u64; // d1 | stack - 0xd0
  let mut v5: u64; // d2 | q2 | stack - 0xb8 | stack - 0xe8
  let mut v6: u64; // stack - 0x90 | x9
  let mut v7: i64; // x0 | x22 | x24
  let mut v8: *mut (); // stack - 0x118 | x0
  let mut v9: i64; // x0 | x22
  let mut v10: i64; // x23 | x8
  let mut v11: i64; // stack - 0x138 | x0 | x27 | x8
  let mut v12: u64; // x9
  let mut v13: i64; // x20
  let mut v14: u32; // stack - 0x13c | w21
  let mut v15: *mut (); // x23
  let mut v16: u64; // stack - 0x130 | stack - 0x90 | x24 | x9
  let mut v17: u64; // x24
  let mut v18: u32; // w25
  let mut v19: u8; // stack - 0x140 | w26
  let mut v20: u64; // x26 | x28
  let mut v21: u64; // stack - 0x120 | x11 | x27
  let mut v22: u64; // stack - 0x128 | x28 | x8
  let mut v23: u64; // x26 | x28
  let mut v24: u32; // s8
  let mut v25: *mut (); // stack - 0x118 | x0 | x10
  let mut v26: u32; // s0 | stack - 0x110
  let mut v27: u64; // q1 | stack - 0xc8
  let mut v28: u64; // d2 | stack - 0xc0 | stack - 0xf0 | x8
  let mut v29: u64; // d3 | q2 | stack - 0xb0 | stack - 0xe0
  let mut v30: u64; // q3 | stack - 0xa8 | stack - 0xd8 | x8
  let mut v31: u64; // d0 | d2 | stack - 0x88 | stack - 0xa0
  let mut v32: u64; // q0 | q2 | stack - 0x80 | stack - 0x98
  let mut v33: u64; // d0 | stack - 0x88
  let mut v34: u64; // q0 | stack - 0x80 | x8
  
  v7 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCs7j3tK6xlNDT_9anthropic5ModelE3getBO_ECshdRJxU4jLHg_21delta_model_providers(a1 + 0x18,a2 + 0x38);
  if v7 == 0 {
    __RNvCseVDtDuS7p7U_14language_model17unavailable_error(&mut a0[1],a2);
    *a0 = 0xffffffffffffffff;
    return;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v7);
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,v7 + 0x18);
  v18 = *((v7 + 0x78) as *mut u32);
  v2 = v18 - 2;
  if v18 <= 1 {
    v2 = 1;
  }
  if v2 != 0 { // branch-flip
    if v2 != 1 {
      v18 = 4;
      v13 = *((v7 + 0x40) as *mut u64);
      /* kuna: unstructured goto to label_102d2a700 */ panic!("kuna: unstructured goto to label_102d2a700");
    }
    v14 = *((v7 + 0x7c) as *mut u32);
    v13 = *((v7 + 0x40) as *mut u64);
    if v13 <= -1 {
      /* kuna: unstructured goto to label_102d2a714 */ panic!("kuna: unstructured goto to label_102d2a714");
    }
// label_102d2a674:
    v21 = *((v7 + 0x80) as *mut u64);
    v22 = *((v7 + 0x88) as *mut u64);
    v24 = *((v7 + 0x90) as *mut u32);
    v26 = *((v7 + 0x94) as *mut u32);
    v19 = *((v7 + 0x98) as *mut u8);
    if v13 != 0 {
      v15 = *((v7 + 0x38) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = 1;
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v13,1) as *mut ();
      if v8 != core::ptr::null_mut__ {
        v25 = v8;
        memcpy(v8,v15,v13);
        v10 = *((v7 + 0x60) as *mut i64);
        /* kuna: unstructured goto to label_102d2a73c */ panic!("kuna: unstructured goto to label_102d2a73c");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v13); // crossjump-dupe
    }
  }
  else {
    v18 = 2;
    v13 = *((v7 + 0x40) as *mut u64);
// label_102d2a700:
    if 0 <= v13 {
      /* kuna: unstructured goto to label_102d2a674 */ panic!("kuna: unstructured goto to label_102d2a674");
    }
// label_102d2a714:
    v16 = 0;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v13);
  }
  v25 = 0x1 as *mut ();
  v10 = *((v7 + 0x60) as *mut i64);
  v8 = v25;
// label_102d2a73c:
  if v10 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v7 + 0x60);
    v31 = v33;
    v32 = v34;
    v16 = v6;
    v25 = v8;
  }
  else {
    v16 = 0xffffffffffffffff;
  }
  v23 = *((v7 + 0x58) as *mut u64);
  v10 = v23 * 0x18;
  if v23 <= 0x555555555555555 {
    /* kuna: unstructured goto to label_102d2a770 */ panic!("kuna: unstructured goto to label_102d2a770");
  }
  v17 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v17,v10);
    v16 = v12;
// label_102d2a770:
    if v10 == 0 {
      v9 = 8;
      /* kuna: unstructured goto to label_102d2a7f4 */ panic!("kuna: unstructured goto to label_102d2a7f4");
    }
    v11 = *((v7 + 0x50) as *mut i64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = 8;
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,8);
    if !(v9 == 0) {
      break;
    }
  }
  if v23 != 0 {
    v7 = 0;
    v20 = v23;
    loop {
      if v10 - v7 == 0 {
        break;
      }
      v20 -= 1;
      v1 = v11 + 0x18;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v11);
      v3._8_8_ = v33;
      v3._0_8_ = v6;
      *((v9 + v7) as *mut [u8; 16]) = v3._0_16_;
      *(((v9 + v7) as *mut [u8; 16])[1] as *mut u64) = v34;
      v7 += 0x18;
      v11 = v1;
      if !(v20 != 0) {
        break;
      }
    }
  }
// label_102d2a7f4:
  a0[0xd] = v31;
  a0[0xe] = v32;
  *a0 = v4;
  a0[1] = v27;
  a0[2] = v28;
  a0[3] = v5;
  a0[4] = v29;
  a0[5] = v30;
  a0[6] = v13;
  a0[7] = v25 as u64;
  a0[8] = v13;
  a0[9] = v23;
  a0[10] = v9;
  a0[0xb] = v23;
  a0[0xc] = v16;
  *(&mut a0[0xf] as *mut u32) = v18;
  *((a0 as i64 + 0x7c) as *mut u32) = v14;
  a0[0x10] = v21;
  a0[0x11] = v22;
  *(&mut a0[0x12] as *mut u32) = v24;
  *((a0 as i64 + 0x94) as *mut u32) = v26;
  *(&mut a0[0x13] as *mut u8) = v19;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d2af70; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog17compare_model_ids
// Demangled: delta_model_providers::model_catalog::compare_model_ids
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog17compare_model_ids(mut a0: *mut u8, mut a1: u64, mut a2: *mut u8, mut a3: u64) -> u32
{
  let mut v1: *mut u8; // x10
  let mut v2: *mut u8; // x11
  let mut v3: u8; // w10
  let mut v4: u8; // w11
  let mut v5: i64; // x12 | x9
  let mut v6: i64; // x13 | x8
  let mut v7: i32; // w0 | w8
  let mut v8: u32; // w0 | w8
  let mut v9: u64; // x21 | x26 | x3 | x8 | x9
  let mut v10: u64; // x8
  let mut v11: u64; // x1 | x19 | x20 | x8 | x9
  let mut v12: i64; // x12 | x9
  let mut v13: i64; // x13 | x8
  let mut v14: *mut u8; // x0 | x14 | x2 | x24 | x25
  let mut v15: u64; // x1 | x19 | x20
  let mut v16: u64; // x21 | x26 | x3
  
  if (a1 != 0 && (a3 != 0)) {
    v11 = 0;
    v9 = 0;
    loop {
      if ((((v11 != 0 && (v9 != 0)) && (v1 = &mut a0[v11] as *mut u8, v1[-1] == 0x2e)) && ((v2 = &mut a2[v9] as *mut u8, v2[-1] == 0x2e && (*v1 as u32 - 0x30 <= 9)))) && (*v2 as u32 - 0x30 <= 9)) {
        v12 = 0;
        v14 = a0;
        loop {
          if (v14[v11] as u8) as u32 - 0x3a <= 0xfffffff5 {
            v15 = v11 - v12;
            /* kuna: unstructured goto to label_102d2b058 */ panic!("kuna: unstructured goto to label_102d2b058");
          }
          v14 = &mut v14[1];
          v12 -= 1;
          if !(v11 - a1 != v12) {
            break;
          }
        }
        v15 = a1;
// label_102d2b058:
        v12 = 0;
        v14 = a2;
        loop {
          if (v14[v9] as u8) as u32 - 0x3a <= 0xfffffff5 {
            v16 = v9 - v12;
            /* kuna: unstructured goto to label_102d2b090 */ panic!("kuna: unstructured goto to label_102d2b090");
          }
          v14 = &mut v14[1];
          v12 -= 1;
          if !(v9 - a3 != v12) {
            break;
          }
        }
        v16 = a3;
// label_102d2b090:
        if (v15 < v11 || (a1 < v15)) {
          a3 = 0x10966b6f8;
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v11,v15,a1,0x10966b6f8);
          v9 = v10;
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v9,v16,a3,0x10966b6e0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v12 = 0;
        v5 = v15 - v11;
        if v5 != 0 {
          loop {
            if v1[v12] != 0x30 {
              /* kuna: unstructured goto to label_102d2b0c8 */ panic!("kuna: unstructured goto to label_102d2b0c8");
            }
            v12 += 1;
            if !(v5 != v12) {
              break;
            }
          }
          v12 = v5;
        }
// label_102d2b0c8:
        if (v16 < v9 || (a3 < v16)) {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v9,v16,a3,0x10966b6e0);
        }
        v13 = 0;
        v6 = v16 - v9;
        if v6 != 0 {
          loop {
            if v2[v13] != 0x30 {
              /* kuna: unstructured goto to label_102d2b100 */ panic!("kuna: unstructured goto to label_102d2b100");
            }
            v13 += 1;
            if !(v6 != v13) {
              break;
            }
          }
          v13 = v6;
        }
// label_102d2b100:
        v9 = v5 - v12;
        v11 = v6 - v13;
        v8 = (v11 < v9) as u32;
        if v9 < v11 {
          v8 = 0xffffffff;
        }
        if v9 == v11 {
          v7 = memcmp(&mut v1[v12],&mut v2[v13],v9);
          v8 = (0 < v7) as u32;
          if v7 <= -1 {
            v8 = 0xffffffff;
          }
        }
        v11 = v15;
        v9 = v16;
        if v8 & 0xff != 0 {
          return v8;
        }
      }
      else {
        v3 = a0[v11];
        v4 = a2[v9];
        if v3 != v4 {
          v8 = (v4 < v3) as u32;
          if v3 < v4 {
            v8 = 0xffffffff;
          }
          return v8;
        }
        v11 += 1;
        v9 += 1;
      }
      if !((v11 < a1 && (v9 < a3))) {
        break;
      }
    }
  }
  v8 = (a3 < a1) as u32;
  if a1 < a3 {
    v8 = 0xffffffff;
  }
  if a1 != a3 {
    return v8;
  }
  v7 = memcmp(a0,a2,a1);
  v8 = (0 < v7) as u32;
  if v7 <= -1 {
    v8 = 0xffffffff;
  }
  return v8;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d505e8; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider20refresh_settings_key
// Demangled: <delta_model_providers::opencode::OpenCodeModelProvider>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider20refresh_settings_key(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: u32; // w24
  let mut v2: u32; // w25
  let mut v3: u8; // w23
  let mut v4: u64; // tmp
  let mut v5: [u8; 16]; // q0 | stack - 0x738 | stack - 0x73c | stack - 0x740 | stack - 0x770 | x1:x0
  let mut v6: i32; // stack - 0x740 | w24 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0x6a0 | stack - 0x730
  let mut v8: [u8; 8]; // stack - 0x708
  let mut v9: [u8; 16]; // q0 | ram 0x10966c098 | ram 0x10966c0b0 | stack - 0x720 | w8 | x8
  let mut v10: i64; // d0 | stack - 0x758 | tmp_ldxn | x10 | x8 | x9
  let mut v11: i64; // q0 | tmp_ldxn | x28 | x8
  let mut v12: i64; // tmp_ldxn | x8
  let mut v13: i64; // tmp_ldxn | x0 | x20 | x27 | x8
  let mut v14: *mut (); // stack - 0x748 | x0 | x26
  let mut v15: *mut u64; // x0 | x22 | x24 | x26
  let mut v16: *mut u64; // x0 | x21 | x24 | x26
  let mut v17: *mut i64; // x0 | x23 | x24 | x25 | x8
  let mut v18: *mut i64; // x25 | x8
  let mut v19: *mut i64; // x25 | x8
  let mut v20: *mut u8; // x19
  let mut v21: i64; // x19
  let mut v22: i64; // stack - 0x738 | tmp_ldxn | x20 | x8
  let mut v23: i64; // tmp_ldxn | x20 | x21 | x8
  let mut v24: i32; // stack - 0x740 | w24 | w26
  let mut v25: *mut (); // x24
  let mut v26: i32; // stack - 0x73c | w25 | w9
  let mut v27: i64; // x1 | x25
  let mut v28: i32; // w24 | w26
  let mut v29: u64; // x20 | x28 | x8
  let mut v30: [u8; 12]; // w1:x0
  let mut v31: u64; // d0 | stack - 0x770
  let mut v32: u64; // q0 | stack - 0x768
  let mut v33: *mut (); // stack - 0x748 | x0
  let mut v34: i32; // stack - 0x73c | w25 | w9
  let mut v35: i64; // stack - 0x738 | x0 | x20
  let mut v36: [u8; 16]; // q0 | q1 | stack - 0x730
  let mut v37: u64; // ram 0x10966c0a8 | ram 0x10966c0c0 | stack - 0x710 | x8
  let mut v38: *mut u64; // stack - 0x700 | x0 | x21
  let mut v39: [u8; 16]; // q2 | stack - 0x6f8
  let mut v40: [u8; 16]; // q1 | stack - 0x6e8
  let mut v41: u64; // d0 | stack - 0x6d8
  let mut v42: u64; // q0 | stack - 0x6d0
  let mut v43: u64; // d0 | stack - 0x6c8
  let mut v44: u64; // q0 | stack - 0x6c0
  let mut v45: u64; // d2 | stack - 0x6b8
  let mut v46: u64; // q2 | stack - 0x6b0
  let mut v47: u64; // stack - 0x6a8 | x8
  let mut v48: u64; // stack - 0x690 | x8
  let mut v49: [u8; 16]; // q2 | stack - 0x6f8 | stack - 0xc0
  let mut v50: [u8; 16]; // q1 | stack - 0x6e8 | stack - 0xb0
  let mut v51: u64; // d0 | stack - 0x6d8 | stack - 0xa0
  let mut v52: u64; // q0 | stack - 0x6d0 | stack - 0x98
  let mut v53: u64; // d0 | stack - 0x6c8 | stack - 0x90
  let mut v54: u64; // q0 | stack - 0x6c0 | stack - 0x88
  let mut v55: u64; // d2 | stack - 0x6b8 | stack - 0x80
  let mut v56: u64; // q2 | stack - 0x6b0 | stack - 0x78
  let mut v57: u64; // stack - 0x6a8 | stack - 0x70 | x8
  
  v23 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v6,v23);
  if *(&mut a0[0x25] as *mut u8) != 0x1 { // branch-flip
    v9._0_16_ = dat_10966c098;
    v37 = dat_10966c0a8;
    v20 = _opencode_;
    v22 = 8;
  }
  else {
    v9._0_16_ = dat_10966c0b0;
    v37 = dat_10966c0c0;
    v20 = _opencode_goOpenCode_ZenOpenCode_Gozengo_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    v22 = 0xb;
  }
  v13 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(__RNvCse8sEpx4w0MC_14delta_settings7current(v23) + 0x1e0,v20,v22);
  if v13 != 0 { // branch-flip
    v21 = *((v13 + 0x10) as *mut u64);
    if v21 <= -1 {
      v27 = 0;
// label_102d506a4:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,v21);
      /* kuna: unstructured goto to label_102d506b0 */ panic!("kuna: unstructured goto to label_102d506b0");
    }
    if v21 == 0 {
      v33 = 0x1 as *mut ();
      v28 = *(&mut a0[0x17] as *mut i32);
      v24 = v6;
      /* kuna: unstructured goto to label_102d50734 */ panic!("kuna: unstructured goto to label_102d50734");
    }
    v25 = *((v13 + 8) as *mut *mut ());
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v27 = 1;
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v21,1) as *mut ();
    if v14 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d506a4 */ panic!("kuna: unstructured goto to label_102d506a4");
    }
    v33 = v14;
    memcpy(v14,v25,v21);
    v28 = *(&mut a0[0x17] as *mut i32);
    v24 = v6;
    if v28 != 0 {
      /* kuna: unstructured goto to label_102d50700 */ panic!("kuna: unstructured goto to label_102d50700");
    }
// label_102d50738:
    if v24 != 0 {
// label_102d50784:
      if v35 != -1 {
        v22 = *((v35 + 8) as *mut i64);
        *((v35 + 8) as *mut i64) = v22 + 1;
        if v22 < 0 {
          (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v28 = *(&mut a0[0x17] as *mut i32);
      }
      v7._0_16_ = v36._0_16_;
      v22 = v35;
      v26 = v34;
      if v28 != 0 {
        /* kuna: unstructured goto to label_102d507b8 */ panic!("kuna: unstructured goto to label_102d507b8");
      }
      /* kuna: unstructured goto to label_102d507e8 */ panic!("kuna: unstructured goto to label_102d507e8");
    }
// label_102d5073c:
    v13 = a0[0x15];
    if v13 == 0 {
      if v21 == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_102d50cb4 */ panic!("kuna: unstructured goto to label_102d50cb4");
      }
// label_102d5077c:
      v24 = v28;
      if v28 == 0 {
        /* kuna: unstructured goto to label_102d50870 */ panic!("kuna: unstructured goto to label_102d50870");
      }
      /* kuna: unstructured goto to label_102d50784 */ panic!("kuna: unstructured goto to label_102d50784");
    }
    if ((v21 == 0xffffffffffffffff || (a0[0x16] != v21)) || (memcmp((v13 + 0x10) as *mut (),v33,v21) != 0)) {
      /* kuna: unstructured goto to label_102d5077c */ panic!("kuna: unstructured goto to label_102d5077c");
    }
    if v21 == 0 {
      /* kuna: unstructured goto to label_102d50cb4 */ panic!("kuna: unstructured goto to label_102d50cb4");
    }
  }
  else {
// label_102d506b0:
    v21 = 0xffffffffffffffff;
    v28 = *(&mut a0[0x17] as *mut i32);
    v24 = v6;
// label_102d50734:
    v6 = v24;
    if v28 == 0 {
      /* kuna: unstructured goto to label_102d50738 */ panic!("kuna: unstructured goto to label_102d50738");
    }
// label_102d50700:
    v26 = v27 as i32;
    if v24 != 0 {
      if (v28 == v24 && (*((a0 as i64 + 0xbc) as *mut i32) == v34)) {
        /* kuna: unstructured goto to label_102d5073c */ panic!("kuna: unstructured goto to label_102d5073c");
      }
      /* kuna: unstructured goto to label_102d50784 */ panic!("kuna: unstructured goto to label_102d50784");
    }
// label_102d507b8:
    v13 = a0[0x18];
    if v13 != -1 {
      v10 = *((v13 + 8) as *mut i64);
      *((v13 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x50,8);
      }
    }
// label_102d507e8:
    *(&mut a0[0x17] as *mut i32) = v24;
    *((a0 as i64 + 0xbc) as *mut i32) = v26;
    a0[0x18] = v22;
    *(&mut a0[0x19] as *mut [u8; 16]) = v7._0_16_;
    while v21 != 0xffffffffffffffff {
      v5._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v21);
      v27 = SUB168(v5._0_16_,8);
      v16 = SUB168(v5._0_16_,0);
      v15 = v16;
      if v27 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v27,v16) as *mut u64;
      }
      if v15 != core::ptr::null_mut__ {
        *v15 = 1;
        v15[1] = 1;
        memcpy(&mut v15[2],v33,v21);
        v17 = a0[0x15] as *mut i64;
        /* kuna: unstructured goto to label_102d50854 */ panic!("kuna: unstructured goto to label_102d50854");
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v16,v27);
// label_102d50870:
      *(&mut a0[0x17] as *mut u32) = 0;
      *((a0 as i64 + 0xbc) as *mut i32) = v27 as i32;
      a0[0x18] = v22;
      *(&mut a0[0x19] as *mut [u8; 16]) = v7._0_16_;
    }
    v15 = core::ptr::null_mut__;
    v17 = a0[0x15] as *mut i64;
// label_102d50854:
    if v17 != core::ptr::null_mut__ {
      v22 = *v17;
      *v17 = v22 + -1;
      LORelease();
      if v22 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a0[0x15]);
      }
    }
    a0[0x15] = v15 as i64;
    a0[0x16] = v21;
    v22 = a0[0x1b];
    a0[0x1b] = v22 + 1;
    if *a0 != 0 {
      __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a0[1]);
      v17 = a0[1] as *mut i64;
      if v17 != core::ptr::null_mut__ {
        v13 = *v17;
        *v17 = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut a0[1]);
        }
      }
    }
    *a0 = 0;
    v13 = a0[0xf];
    if v13 != 0 {
      v17 = a0[0xc] as *mut i64;
      v19 = &mut v17[1];
      v10 = *v17;
      v29 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
      loop {
        while v29 == 0 {
          v18 = &mut v19[1];
          v10 = *v19;
          v17 = &mut v17[-0x18];
          v29 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v19 = v18;
        }
        v4 = (v29 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v29 >> 7 & 0xff00ff00ff00ff) << 8;
        v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
        v18 = v17[-(((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -2] as *mut i64;
        v10 = *v18;
        *v18 = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v17[-(((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) as i32) as i64 * 3 + -2]);
        }
        v29 = v29 - 1 & v29;
        v13 -= 1;
        if !(v13 != 0) {
          break;
        }
      }
      v29 = a0[0xd];
      if v29 != 0 { // branch-flip
        _quirks_memset_memset(a0[0xc],0xff,v29 + 9);
        if 8 <= v29 {
          v29 = (v29 + 1 >> 3) * 7;
        }
      }
      else {
        v29 = 0;
      }
      a0[0xe] = v29;
      a0[0xf] = 0;
    }
    v7._0_8_ = 0xffffffffffffffff;
    __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider21set_discovered_models(a0,v7);
    v1 = *(&mut a1[1] as *mut u32);
    v2 = *((a1 as i64 + 0xc) as *mut u32);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v23,v1,v2);
    v17 = a0[0x15] as *mut i64;
    if v17 != core::ptr::null_mut__ {
      v13 = *v17;
      *v17 = v13 + 1;
      if v13 < 0 {
        (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))();
        return;
      }
      v13 = a0[0x15];
      v10 = a0[0x16];
      v3 = *(&mut a0[0x25] as *mut u8);
      v11 = *(a0[0x12] as *mut i64);
      *(a0[0x12] as *mut i64) = v11 + 1;
      if v11 < 0 {
        (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))();
        return;
      }
      v5._0_16_ = *(&mut a0[0x12] as *mut [u8; 16]);
      v11 = a1[2];
      if (v11 != -1 && (v12 = *((v11 + 8) as *mut i64), *((v11 + 8) as *mut i64) = v12 + 1, v12 < 0)) {
        (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))();
        return;
      }
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v8,v23,0x10966c0c8);
      v51 = v41;
      v52 = v42;
      v53 = v43;
      v54 = v44;
      v55 = v45;
      v56 = v46;
      v57 = v47;
      v49._0_16_ = v39._0_16_;
      v50._0_16_ = v40._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x6b0,8) as *mut ();
      if v14 != core::ptr::null_mut__ { // branch-flip
        memcpy(v14,v7,0x638);
        *((v14 as i64 + 0x638) as *mut u32) = v1;
        *((v14 as i64 + 0x63c) as *mut u32) = v2;
        *((v14 as i64 + 0x640) as *mut i64) = v11;
        v11 = a1[4];
        *((v14 as i64 + 0x648) as *mut i64) = a1[3];
        *((v14 as i64 + 0x650) as *mut i64) = v11;
        v31 = SUB168(v5._0_16_,0);
        v32 = SUB168(v5._0_16_,8);
        *((v14 as i64 + 0x658) as *mut u64) = v31;
        *((v14 as i64 + 0x660) as *mut u64) = v32;
        *((v14 as i64 + 0x668) as *mut i64) = v13;
        *((v14 as i64 + 0x670) as *mut i64) = v10;
        *((v14 as i64 + 0x678) as *mut i64) = v22 + 1;
        v5._4_4_ = v34;
        v5._0_4_ = v6;
        v5._8_8_ = v35;
        *((v14 as i64 + 0x680) as *mut [u8; 16]) = v5._0_16_;
        *((v14 as i64 + 0x690) as *mut [u8; 16]) = v36._0_16_;
        *((v14 as i64 + 0x6a0) as *mut u8) = v3;
        *((v14 as i64 + 0x6a8) as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v15 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102d50d48 */ panic!("kuna: unstructured goto to label_102d50d48");
        }
        *v15 = v14 as u64;
        v15[1] = 0x10966baa0;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultINtNtB1D_4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB39_eEEEL_EEECshdRJxU4jLHg_21delta_model_providers(v7,v23 + 0x298,v15,0x10966bac0,0x10966c0c8);
        v5._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEE3newCshdRJxU4jLHg_21delta_model_providers(v7);
        v17 = SUB168(v5._0_16_,0);
        if (v17 != core::ptr::null_mut__ && (v22 = *v17, *v17 = v22 + 1, v22 < 0)) {
          (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))();
          return;
        }
        if *a0 != 0 {
          __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIB2v_eEEEENtNtNtB1X_3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a0[1]);
          v19 = a0[1] as *mut i64;
          if v19 != core::ptr::null_mut__ {
            v22 = *v19;
            *v19 = v22 + -1;
            LORelease();
            if v22 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultIBx_NtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListEIBx_eEEEEE9drop_slowB39_(&mut a0[1]);
            }
          }
        }
        *a0 = 1;
        a0[1] = v17 as i64;
        a0[2] = -1;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
        if v15 != core::ptr::null_mut__ {
          *v15 = v17 as u64;
          v15[1] = SUB168(v5._0_16_,8);
          *(&mut v15[4] as *mut u8) = 0;
          __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(v7,v23 + 0x278,2);
          v30 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x68,8) as *mut u64;
          if v16 == core::ptr::null_mut__ {
            __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *v16 = 0x109672d78;
          v16[1] = 0x111;
          v16[2] = 0;
          *(&mut v16[4] as *mut u8) = 0;
          v16[5] = 0x10966c100;
          v16[6] = SUB128(v30,0);
          *(&mut v16[7] as *mut i32) = SUB124(v30,8);
          *(&mut v16[8] as *mut [u8; 16]) = v7._0_16_;
          v16[10] = v48;
          v16[0xb] = v15 as u64;
          v16[0xc] = 0x10966c0e0;
          __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v16,0);
          v8[0] = 1;
          v38 = v16;
          __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCshdRJxU4jLHg_21delta_model_providers(v8);
          if 1 <= v21 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v21,1);
          }
          if v9[0] > 0x18 {
            v23 = *(v9._8_8_ as *mut i64);
            *(v9._8_8_ as *mut i64) = v23 + -1;
            LORelease();
            if v23 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9 as u64 | 8);
              return;
            }
            return;
          }
          return;
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x6b0);
// label_102d50d48:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
      (*(SoftwareBreakpoint(1,0x102d50d64) as *mut *const ()))();
      return;
    }
    if v21 <= 0 {
      /* kuna: unstructured goto to label_102d50cb4 */ panic!("kuna: unstructured goto to label_102d50cb4");
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v21,1);
// label_102d50cb4:
  if 0x19 <= v9[0] {
    v23 = *(v9._8_8_ as *mut i64);
    *(v9._8_8_ as *mut i64) = v23 + -1;
    LORelease();
    if v23 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9 as u64 | 8);
    }
  }
  if (v6 != 0 && (v35 != -1)) {
    v23 = *((v35 + 8) as *mut i64);
    *((v35 + 8) as *mut i64) = v23 + -1;
    LORelease();
    if v23 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,0x50,8);
    }
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d50d68; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider21set_discovered_models
// Demangled: <delta_model_providers::opencode::OpenCodeModelProvider>::set_discovered_models
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider21set_discovered_models(mut a0: *mut (), mut a1: *mut u64) // ternary
{
  let mut v1: *mut *const (); // x12 | x22
  let mut v2: u8; // w9
  let mut v3: u16; // w10
  let mut v4: [u8; 16]; // q0 | stack - 0x167 | stack - 0x168 | stack - 0x1d7 | stack - 0x1d8 | stack - 0x1df | stack - 0x1e0 | stack - 0x90 | w8
  let mut v5: [u8; 16]; // q0 | stack - 0x1d7 | stack - 0x1d8 | stack - 0x1df | stack - 0x1e0 | stack - 0x8f | stack - 0x90
  let mut v6: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1d7 | stack - 0x1d8 | stack - 0x1df | stack - 0x1e0
  let mut v7: [u8; 16]; // q0 | stack - 0x1d7 | stack - 0x1d8 | stack - 0x1df | stack - 0x1e0 | stack - 0x90
  let mut v8: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x1d7 | stack - 0x1d8
  let mut v9: [u8; 16]; // q1 | stack - 0x1a8
  let mut v10: [u8; 16]; // q3 | stack - 0x1a8
  let mut v11: [u8; 16]; // q2 | stack - 0x198 | stack - 0x1a0
  let mut v12: [u8; 16]; // q0 | stack - 0x188 | stack - 0x190
  let mut v13: [u8; 16]; // q2 | stack - 0x178 | stack - 0x180
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x14f | stack - 0x150 | stack - 0x167 | stack - 0x168 | stack - 0x1df | stack - 0x1e0 | stack - 0x81 | stack - 0x88 | stack - 0x8f | stack - 0x90 | w8
  let mut v15: [u8; 16]; // q0 | stack - 0x81 | stack - 0x88 | stack - 0x8f | stack - 0x90
  let mut v16: [u8; 16]; // q1 | stack - 0x78 | stack - 0x79 | stack - 0x7f | stack - 0x80
  let mut v17: u8; // stack - 0x1e0 | w24
  let mut v18: u8; // stack - 0x1e1 | w9
  let mut v19: *mut u8; // stack - 0x1b0 | x13 | x8
  let mut v20: u8; // stack - 0x150 | stack - 0x168 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x90 | stack - 0xf0 | w24 | w25 | w8
  let mut v21: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1a0 | stack - 0x1e0 | stack - 0xe8 | stack - 0xf0 | w8 | x20 | x22 | x8 | x9
  let mut v22: *mut u8; // d1 | stack - 0x110 | stack - 0xf0
  let mut v23: u8; // stack - 0x168 | stack - 0x1e0 | stack - 0x90 | w8
  let mut v24: u8; // stack - 0x168 | stack - 0x1e0 | w8
  let mut v25: [u8; 7]; // d0 | stack - 0x1df | stack - 0xb0
  let mut v26: u8; // stack - 0x130 | stack - 0x150 | stack - 0x1e0 | stack - 0x90 | w8
  let mut v27: [*mut i64; 2]; // q0 | stack - 0x160 | stack - 0x1d0 | stack - 0x1d8 | stack - 0x80 | x8
  let mut v28: [*mut u8; 2]; // stack - 0x1c0 | x8
  let mut v29: bool; // tmpzr | zr
  let mut v30: *mut u32; // stack - 0x1f0 | stack - 0x210 | x0 | x1 | x16 | x23
  let mut v31: *mut i64; // stack - 0x1e0 | x0
  let mut v32: *mut u8; // x0 | x22
  let mut v33: *mut u64; // x0 | x24
  let mut v34: u64; // stack - 0x1d8 | stack - 0x1e0 | x0 | x20
  let mut v35: *mut u32; // stack - 0x1f8 | x0
  let mut v36: *mut *const (); // x0 | x25
  let mut v37: *mut u32; // stack - 0x218 | x1 | x23
  let mut v38: u64; // stack - 0x1d8 | x8 | x9
  let mut v39: *mut u8; // stack - 0x1b0 | x8
  let mut v40: u64; // stack - 0x1d0 | x27 | x8
  let mut v41: i64; // stack - 0x1e0 | stack - 0x228 | tmp_ldxn | x0 | x1 | x28 | x8 | x9
  let mut v42: *mut u8; // stack - 0x1b0 | stack - 0x208 | x13 | x25
  let mut v43: u8; // stack - 0x218 | w15 | w24
  let mut v44: *mut u64; // x19
  let mut v45: *mut u8; // x20
  let mut v46: u64; // x20
  let mut v47: *mut *const (); // stack - 0x1c8 | stack - 0x1d8 | stack - 0x220 | x21
  let mut v48: u64; // x21
  let mut v49: *mut u32; // stack - 0x210 | x1 | x23
  let mut v50: u64; // stack - 0x208 | x24
  let mut v51: u8; // stack - 0x1e0 | stack - 0xf0 | w25 | w8
  let mut v52: *mut (); // x25
  let mut v53: u64; // x27 | x8
  let mut v54: u64; // stack - 0x210 | x14 | x27 | x28
  let mut v55: u64; // d0 | stack - 0x120 | stack - 0x1e0 | stack - 0x230 | x17 | x21 | x28 | x8
  let mut v56: u64; // stack - 0x200
  let mut v57: *mut u32; // stack - 0x1f8 | x0 | x11 | x9
  let mut v58: *mut u32; // stack - 0x1f0 | x0 | x10 | x16
  let mut v59: [u8; 7]; // stack - 0x167 | stack - 0x1d7 | stack - 0x1df | stack - 0x8f
  let mut v60: u8; // stack - 0x1d8 | stack - 0x1e0
  let mut v61: [u8; 7]; // stack - 0x1d7 | stack - 0x1df | stack - 0x88 | stack - 0xc8
  let mut v62: u8; // stack - 0x1d0 | stack - 0x80 | stack - 0x81 | stack - 0xc1
  let mut v63: [u8; 7]; // stack - 0x1cf | stack - 0xc0
  let mut v64: *mut *const (); // stack - 0x1c8 | stack - 0x1d8 | stack - 0x220 | x21 | x9
  let mut v65: i64; // d0 | stack - 0x1a8 | stack - 0x90 | x8
  let mut v66: i64; // d0 | q0 | stack - 0x1a0 | stack - 0x88 | x11 | x9
  let mut v67: u64; // q0 | stack - 0x198
  let mut v68: u64; // d0 | stack - 0x190
  let mut v69: u64; // q0 | stack - 0x188
  let mut v70: u64; // d1 | stack - 0x180
  let mut v71: u64; // q1 | stack - 0x178
  let mut v72: u64; // stack - 0x170 | x8
  let mut v73: [u8; 7]; // stack - 0x167 | stack - 0x1df
  let mut v74: u64; // stack - 0x140 | stack - 0x1d0 | x8
  let mut v75: [u8; 7]; // stack - 0x12f | stack - 0x1df | stack - 0x8f
  let mut v76: u64; // q0 | q2 | stack - 0x128
  let mut v77: u8; // stack - 0x120
  let mut v78: [u8; 7]; // stack - 0x11f
  let mut v79: *mut i64; // q1 | stack - 0x108 | x8
  let mut v80: u64; // stack - 0x100 | stack - 0x1d0 | x8
  let mut v81: u64; // stack - 0x100 | stack - 0x1d0 | stack - 0xe0 | x8
  let mut v82: u64; // d0 | stack - 0xd0
  let mut v83: [u8; 7]; // stack - 0x1d7 | stack - 0xc8
  let mut v84: u8; // stack - 0x1d0 | stack - 0xc1
  let mut v85: [u8; 7]; // stack - 0x1cf | stack - 0xc0
  let mut v86: u8; // d0 | stack - 0x1d8 | stack - 0xa9
  let mut v87: [u8; 7]; // stack - 0x1d7 | stack - 0xa8
  let mut v88: u8; // stack - 0x1d0 | stack - 0xa1
  let mut v89: [u8; 7]; // stack - 0x1cf | stack - 0xa0
  let mut v90: [u8; 7]; // stack - 0x167 | stack - 0x1df | stack - 0x8f | stack - 0xb0
  let mut v91: [u8; 7]; // stack - 0x1d7 | stack - 0x88
  let mut v92: u8; // stack - 0x1d0 | stack - 0x81
  let mut v93: u8; // stack - 0x1d0 | stack - 0x80 | stack - 0xa1
  let mut v94: [u8; 6]; // stack - 0x7f
  let mut v95: u8; // stack - 0x79
  let mut v96: u64; // stack - 0x78
  
  v18 = *((a0 as i64 + 0x128) as *mut u8);
  if *a1 != 0xffffffffffffffff { // branch-flip
    v34 = a1[1];
    v53 = a1[2];
    v40 = *a1;
// label_102d50da8:
    v64 = (v34 + v53 * 0x88) as i64;
    v59 = (v34 >> 8) as [u8; 7];
    v20 = v34 as u8;
    v63 = (v40 >> 8) as [u8; 7];
    v62 = v40 as u8;
    v28[0] = &mut v18;
    v60 = v20;
    v61 = v59;
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers8opencode15DiscoveredModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2T_8adapters3map3MapINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1G_ENCNvMs0_B1I_NtB1I_21OpenCodeModelProvider21set_discovered_modelss_0EEB1K_(&mut v19,&mut v20);
    v41 = *((a0 as i64 + 0x38) as *mut i64);
    if v41 != 0 {
      v38 = v41 * 8 + 8;
      v41 = v41 + v38 + 9;
      if v41 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x30) as *mut i64) - v38,v41,8);
      }
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers8opencode15DiscoveredModelEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB28_(a0 as i64 + 0x18);
    if *((a0 as i64 + 0x18) as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x18) as *mut i64) * 0xa8,8);
    }
    v9._8_8_ = v65;
    v9._0_8_ = v19 as u64;
    *((a0 as i64 + 0x28) as *mut i64) = v66;
    *((a0 as i64 + 0x30) as *mut u64) = v67;
    v12._8_8_ = v69;
    v12._0_8_ = v68;
    v13._8_8_ = v71;
    v13._0_8_ = v70;
    *((a0 as i64 + 0x38) as *mut [u8; 16]) = v12._0_16_;
    *((a0 as i64 + 0x48) as *mut [u8; 16]) = v13._0_16_;
    *((a0 as i64 + 0x58) as *mut u64) = v72;
    *((a0 as i64 + 0x18) as *mut [u8; 16]) = v9._0_16_;
    v41 = *((a0 as i64 + 0x20) as *mut i64);
    v38 = v41 + *((a0 as i64 + 0x28) as *mut i64) * 0xa8;
    v59 = ((v41 as u64) >> 8) as [u8; 7];
    v20 = v41 as u8;
    v61 = (v38 >> 8) as [u8; 7];
    v60 = v38 as u8;
    v63 = ((a0 as u64) >> 8) as [u8; 7];
    v62 = SUB81(a0,0);
    __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2z_8adapters3map3MapINtNtB6_4iter4IterBO_NtNtCshdRJxU4jLHg_21delta_model_providers8opencode15DiscoveredModelENCNvMs0_B4B_NtB4B_21OpenCodeModelProvider17derive_model_list0EEB4D_(&mut v19,&mut v20);
    v22 = _kimi_k3gpt_5_6_lunaopencode_goOpenCode_ZenOpenCode_Gozengo_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    v79 = 0x7 as *mut i64;
    v45 = _zengo_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    v32 = _go_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    v29 = *((a0 as i64 + 0x128) as *mut u8) == b'\0';
    v21._0_8_ = v32;
    if v29 {
      v21._0_8_ = v45;
    }
    v21._8_8_ = 2;
    if v29 {
      v21._8_8_ = 3;
    }
    v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
    v59 = ((v21 as u64) >> 8) as [u8; 7];
    v20 = v21 as u8;
    v61 = 0x102de8d;
    v60 = 0x70;
    v63 = ((&mut v22 as u64) >> 8) as [u8; 7];
    v62 = SUB81(&mut v22,0);
    v64 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v23,0x10939f26f,&mut v20);
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v24,&mut v23);
    v30 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(&mut v19,&mut v24) as *mut u32;
    if v24 == 0x19 {
      /* kuna: unstructured goto to label_102d50f74 */ panic!("kuna: unstructured goto to label_102d50f74");
    }
    v59 = v73;
    v20 = v24;
    v61 = ((v27[0] as u64) >> 8) as [u8; 7];
    v60 = v27[0] as u8;
    v63 = ((v27[1] as u64) >> 8) as [u8; 7];
    v62 = SUB81(v27[1],0);
    v4._1_7_ = v73;
    v4[0] = v24;
    v4[8] = v60;
    v4._9_7_ = v61;
    v92 = ((v27[0] as u64) >> 0x38) as u8;
    v91 = SUB167(v4._0_16_,8);
    v90 = v73;
    v23 = v24;
    v95 = ((v27[1] as u64) >> 0x38) as u8;
    v94 = ((v27[1] as u64) >> 8) as [u8; 6];
    v29 = v30 != 0x1 as *mut u32;
    v30 = v49;
    v93 = v62;
    if v29 {
      /* kuna: unstructured goto to label_102d50f9c */ panic!("kuna: unstructured goto to label_102d50f9c");
    }
// label_102d50f0c:
    v14._1_7_ = v90;
    v14[0] = v23;
    v14._8_7_ = v91;
    v14[0xf] = v92;
    v74 = CONCAT17(v95,CONCAT61(v94,v93));
  }
  else {
    v45 = 0xf0f0f0f0f0f0f0 as *mut u8;
    v31 = if v18 != b'\0' { 0x1099ec020 as *mut i64 } else { 0x1099ec040 as *mut i64 }; // branch-flip
    if *v31 != 0 {
      v59 = ((v31 as u64) >> 8) as [u8; 7];
      v20 = v31 as u8;
      v19 = &mut v20;
      __RNvMNtNtNtNtCs82bWklYMk3w_3std3sys4sync4once5queueNtB2_4Once4call(v31,1,&mut v19,0x10966f350,0x10966f378);
      v53 = v31[3];
      v47 = (v53 * 0x88) as *mut *const ();
      if 0xf0f0f0f0f0f0f1 <= v53 {
        /* kuna: unstructured goto to label_102d50f64 */ panic!("kuna: unstructured goto to label_102d50f64");
      }
// label_102d51540:
      if v47 != core::ptr::null_mut__ { // branch-flip
        v41 = v31[2];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v32 = 0x8 as *mut u8;
        v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v47,8);
        if v34 == 0 {
          /* kuna: unstructured goto to label_102d50f68 */ panic!("kuna: unstructured goto to label_102d50f68");
        }
        if v53 != 0 { // branch-flip
          v50 = 0;
          v56 = 1;
          loop {
            v1 = (v50 * 0x88) as *mut *const ();
            if v47 == v1 {
              break;
            }
            v36 = &mut v1[v41];
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,&mut v36[0x10]);
            if *(&mut v1[v41 + 0x28] as *mut i64) != -1 { // branch-flip
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut v1[v41 + 0x28]);
              v21._8_8_ = v66;
              v21._0_8_ = v65 as *mut u8;
              v54 = *(&mut v36[0x70] as *mut u64);
              v30 = *(v36 as *mut *mut u32);
              v55 = *(&mut v36[8] as *mut u64);
              v43 = v36[0x79];
              v42 = v19;
              if *(&mut v36[0x40] as *mut i64) == -1 {
                /* kuna: unstructured goto to label_102d51664 */ panic!("kuna: unstructured goto to label_102d51664");
              }
// label_102d515d4:
              v49 = *(&mut v1[v41 + 0x50] as *mut *mut u32);
              if (v49 as i64) < 0 {
                v56 = 0;
// label_102d51780:
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v56,v49);
                /* kuna: unstructured goto to label_102d5178c */ panic!("kuna: unstructured goto to label_102d5178c");
              }
              if v49 == core::ptr::null_mut__ {
                v37 = core::ptr::null_mut__;
                v57 = 0x1 as *mut u32;
                v36 = &mut v1[v41 + 0x58];
                if *(v36 as *mut i64) == -1 {
                  v39 = 0xffffffffffffffff as *mut u8;
                  /* kuna: unstructured goto to label_102d516d8 */ panic!("kuna: unstructured goto to label_102d516d8");
                }
                /* kuna: unstructured goto to label_102d5167c */ panic!("kuna: unstructured goto to label_102d5167c");
              }
              v52 = *(&mut v1[v41 + 0x48] as *mut *mut ());
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut u32;
              v58 = v30;
              if v35 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_102d51780 */ panic!("kuna: unstructured goto to label_102d51780");
              }
              v57 = v35;
              memcpy(v35,v52,v49 as u64);
              v36 = &mut v1[v41 + 0x58];
              v37 = v49;
              if *(v36 as *mut i64) != -1 {
                /* kuna: unstructured goto to label_102d5167c */ panic!("kuna: unstructured goto to label_102d5167c");
              }
              v39 = 0xffffffffffffffff as *mut u8;
            }
            else {
              v42 = 0xffffffffffffffff as *mut u8;
              v54 = *(&mut v36[0x70] as *mut u64);
              v30 = *(v36 as *mut *mut u32);
              v55 = *(&mut v36[8] as *mut u64);
              v43 = v36[0x79];
              if *(&mut v36[0x40] as *mut i64) != -1 {
                /* kuna: unstructured goto to label_102d515d4 */ panic!("kuna: unstructured goto to label_102d515d4");
              }
// label_102d51664:
              v37 = 0xffffffffffffffff as *mut u32;
              v36 = &mut v1[v41 + 0x58];
              v39 = *(v36 as *mut *mut u8);
              if v39 != 0xffffffffffffffff as *mut u8 {
// label_102d5167c:
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,v36);
                v90 = ((v65 as u64) >> 8) as [u8; 7];
                v23 = v65 as u8;
                v92 = ((v66 as u64) >> 0x38) as u8;
                v91 = v66 as [u8; 7];
                v39 = v19;
                v58 = v30;
              }
            }
// label_102d516d8:
            v50 += 1;
            v2 = v1[v41 + 0x78];
            v3 = *(&mut v1[v41 + 0x80] as *mut u16);
            v19 = CONCAT71(v59,v20) as *mut u8;
            v8[8] = v60;
            v8._0_8_ = v19 as u64;
            v8._9_7_ = v61;
            v65 = SUB168(v8._0_16_,8);
            v66 = CONCAT71(v63,v62);
            v22 = v21._0_8_;
            v79 = v21._8_8_ as *mut i64;
            v76 = CONCAT17(v92,v91);
            v75 = v90;
            v26 = v23;
            v1 = &mut v1[v34];
            *(v1 as *mut *mut u32) = v30;
            *(&mut v1[8] as *mut u64) = v55;
            *(&mut v1[0x10] as *mut [u8; 16]) = v8._0_16_;
            *(&mut v1[0x20] as *mut i64) = v66;
            *(&mut v1[0x28] as *mut *mut u8) = v42;
            *(&mut v1[0x30] as *mut *mut u8) = v21._0_8_;
            *(&mut v1[0x38] as *mut u64) = v21._8_8_;
            *(&mut v1[0x40] as *mut *mut u32) = v37;
            *(&mut v1[0x48] as *mut *mut u32) = v57;
            *(&mut v1[0x50] as *mut *mut u32) = v49;
            *(&mut v1[0x58] as *mut *mut u8) = v39;
            *(&mut v1[0x60] as *mut u64) = CONCAT71(v90,v23);
            *(&mut v1[0x68] as *mut u64) = v76;
            *(&mut v1[0x70] as *mut u64) = v54;
            v1[0x78] = v2;
            v1[0x79] = v43;
            *(&mut v1[0x80] as *mut u16) = v3;
            if !(v53 != v50) {
              break;
            }
          }
          v40 = v53;
        }
        else {
// label_102d5178c:
          v40 = 0;
        }
      }
      else {
        v53 = 0;
        v40 = 0;
        v34 = 8;
      }
      /* kuna: unstructured goto to label_102d50da8 */ panic!("kuna: unstructured goto to label_102d50da8");
    }
    v53 = v31[3];
    v47 = (v53 * 0x88) as *mut *const ();
    if v53 <= 0xf0f0f0f0f0f0f0 {
      /* kuna: unstructured goto to label_102d51540 */ panic!("kuna: unstructured goto to label_102d51540");
    }
// label_102d50f64:
    v32 = core::ptr::null_mut__;
// label_102d50f68:
    v30 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v32,v47) as *mut u32;
// label_102d50f74:
    __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v20,&mut v24);
    v5._1_7_ = v59;
    v5[0] = v20;
    v5[8] = v60;
    v5._9_7_ = v61;
    v92 = ((v61 as [u8; 7]) >> 0x30) as u8;
    v91 = SUB167(v5._0_16_,8);
    v90 = v59;
    v23 = v20;
    v95 = ((v63 as [u8; 7]) >> 0x30) as u8;
    v94 = v63 as [u8; 6];
    v93 = v62;
    if v30 == 0x1 as *mut u32 {
      /* kuna: unstructured goto to label_102d50f0c */ panic!("kuna: unstructured goto to label_102d50f0c");
    }
// label_102d50f9c:
    v14[0] = 0xff;
    if 0x19 <= v23 {
      v41 = *(CONCAT17(v92,v91) as *mut i64);
      *(CONCAT17(v92,v91) as *mut i64) = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v23 as u64 | 8);
      }
    }
  }
  if v14[0] != 0xff { // branch-flip
    if v14[0] != 0x19 { // branch-flip
      v59 = SUB167(v14._0_16_,1);
      v61 = SUB167(v14._0_16_,9);
      v60 = SUB161(v14._0_16_,8);
      v63 = ((v74 as u64) >> 8) as [u8; 7];
      v62 = v74 as u8;
      v20 = v14[0];
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v20,v14);
    }
    v91 = v61;
    v90 = (CONCAT17(v60,v59) >> 8) as [u8; 7];
    v23 = v59 as u8;
    v94 = ((v63 as [u8; 7]) >> 8) as [u8; 6];
    v93 = v63 as u8;
    v92 = v62;
    if v20 == 0xff {
      /* kuna: unstructured goto to label_102d51028 */ panic!("kuna: unstructured goto to label_102d51028");
    }
    v26 = v20;
    v76 = CONCAT71(v61,v60);
    v75 = v59;
    v55 = CONCAT62(v94,CONCAT11(v93,v62));
// label_102d5105c:
    v78 = ((v55 as u64) >> 8) as [u8; 7];
    v77 = v55 as u8;
  }
  else {
// label_102d51028:
    if v66 != 0 {
      if *((v65 + 0x138) as *mut u8) != 0x19 { // branch-flip
        v55 = *((v65 + 0x138) as *mut u64);
        v59 = ((v55 as u64) >> 8) as [u8; 7];
        v20 = v55 as u8;
        v61 = ((*((v65 + 0x140) as *mut u64) as u64) >> 8) as [u8; 7];
        v60 = *((v65 + 0x140) as *mut u64) as u8;
        v63 = ((*((v65 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
        v62 = *((v65 + 0x148) as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v20,(v65 + 0x138) as *mut u64);
      }
      v6._1_7_ = v59;
      v6[0] = v20;
      v6[8] = v60;
      v6._9_7_ = v61;
      v76 = SUB168(v6._0_16_,8);
      v75 = v59;
      v26 = v20;
      v55 = CONCAT71(v63,v62);
      /* kuna: unstructured goto to label_102d5105c */ panic!("kuna: unstructured goto to label_102d5105c");
    }
    v26 = 0xff;
  }
  v25 = 0x107e5cf3b;
  v86 = 0;
  v88 = 0;
  v87 = 0xc;
  v29 = *((a0 as i64 + 0x128) as *mut u8) == b'\0';
  v21._0_8_ = v32;
  if v29 {
    v21._0_8_ = v45;
  }
  v21._8_8_ = 2;
  if v29 {
    v21._8_8_ = 3;
  }
  v59 = ((v21 as u64) >> 8) as [u8; 7];
  v20 = v21 as u8;
  v61 = ((v47 as u64) >> 8) as [u8; 7];
  v60 = v47 as u8;
  v63 = ((&mut v25 as u64) >> 8) as [u8; 7];
  v62 = SUB81(&mut v25,0);
  v64 = v47;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v23,0x10939f26f,&mut v20);
  __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v22,&mut v23);
  v41 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(&mut v19,&mut v22);
  v61 = ((v79 as u64) >> 8) as [u8; 7];
  v60 = v79 as u8;
  v59 = ((v22 as u64) >> 8) as [u8; 7];
  v20 = v22 as u8;
  v63 = ((v80 as u64) >> 8) as [u8; 7];
  v62 = v80 as u8;
  if v41 != 1 { // branch-flip
    v21[0] = 0xff;
    if 0x19 <= v20 {
      v41 = *v79;
      *v79 = v41 + -1;
      LORelease();
      if v41 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v20 as u64 | 8);
      }
    }
  }
  else {
    v21._8_8_ = v79 as u64;
    v21._0_8_ = v22;
    v81 = v80;
  }
  if v21[0] != 0xff {
    if v21[0] != 0x19 { // branch-flip
      v59 = SUB167(v21._0_16_,1);
      v61 = SUB167(v21._0_16_,9);
      v60 = SUB161(v21._0_16_,8);
      v63 = ((v81 as u64) >> 8) as [u8; 7];
      v62 = v81 as u8;
      v20 = v21[0];
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v20,v21);
    }
    v51 = v20;
    v82 = CONCAT17(v60,v59);
    v83 = v61;
    v85 = v63;
    v84 = v62;
    if *((a0 as i64 + 0x128) as *mut u8) & 1 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
      if v58 != core::ptr::null_mut__ {
        *(&mut v58[1] as *mut u16) = 0x6d75;
        *v58 = 0x6964656d;
        if v51 == 0xff {
          v55 = 6;
          /* kuna: unstructured goto to label_102d511d0 */ panic!("kuna: unstructured goto to label_102d511d0");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
        if v57 != core::ptr::null_mut__ {
          *(&mut v57[1] as *mut u16) = 0x6d75;
          *v57 = 0x6964656d;
          v55 = 6;
          v54 = 6;
          if v26 != 0xff {
            /* kuna: unstructured goto to label_102d511dc */ panic!("kuna: unstructured goto to label_102d511dc");
          }
          /* kuna: unstructured goto to label_102d51300 */ panic!("kuna: unstructured goto to label_102d51300");
        }
      }
    }
    else {
      if v20 == 0xff {
        v48 = 0xffffffffffffffff;
        v46 = 0xffffffffffffffff;
        v55 = 0xffffffffffffffff;
        v54 = 0xffffffffffffffff;
        /* kuna: unstructured goto to label_102d5125c */ panic!("kuna: unstructured goto to label_102d5125c");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v57 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
      if v57 != core::ptr::null_mut__ {
        *(&mut v57[1] as *mut u16) = 0x6d75;
        *v57 = 0x6964656d;
        v54 = 6;
        /* kuna: unstructured goto to label_102d512a0 */ panic!("kuna: unstructured goto to label_102d512a0");
      }
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // return-dupe
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v51 = 0xff;
  v55 = 0xffffffffffffffff;
  v54 = 0xffffffffffffffff;
  if *((a0 as i64 + 0x128) as *mut u8) & 1 == 0 {
// label_102d512a0:
    v55 = 0xffffffffffffffff;
    v48 = 0xffffffffffffffff;
    v46 = 0xffffffffffffffff;
    /* kuna: unstructured goto to label_102d5125c */ panic!("kuna: unstructured goto to label_102d5125c");
  }
// label_102d511d0:
  v54 = 0xffffffffffffffff;
  if v26 != 0xff { // branch-flip
// label_102d511dc:
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v26,&mut v24) == 0 {
      /* kuna: unstructured goto to label_102d51300 */ panic!("kuna: unstructured goto to label_102d51300");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u8;
    if v32 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
    }
    builtin_strncpy(v32,_medium_,6);
    v46 = 6;
  }
  else {
// label_102d51300:
    v46 = 0xffffffffffffffff;
  }
  if v14[0] != 0xff { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
    if v30 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
    }
    *v30 = 0x68676968;
    v48 = 4;
  }
  else {
    v48 = 0xffffffffffffffff;
  }
// label_102d5125c:
  if v14[0] != 0xff { // branch-flip
    if v14[0] != 0x19 { // branch-flip
      v59 = SUB167(v14._0_16_,1);
      v20 = SUB161(v14._0_16_,0);
      v61 = SUB167(v14._0_16_,9);
      v60 = SUB161(v14._0_16_,8);
      v63 = ((v74 as u64) >> 8) as [u8; 7];
      v62 = v74 as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v20,v14);
    }
    v17 = v20;
    v50 = v20 as u64;
    v25 = v59;
    v86 = v60;
    v87 = v61;
    v89 = v63;
    v88 = v62;
    v61 = ((dat_10966bb10 as u64) >> 8) as [u8; 7];
    v60 = dat_10966bb10 as u8;
    v59 = ((dat_10966bb08 as u64) >> 8) as [u8; 7];
    v20 = dat_10966bb08 as u8;
    v63 = ((dat_10966bb18 as u64) >> 8) as [u8; 7];
    v62 = dat_10966bb18 as u8;
    v64 = dat_10966bb20 as *mut *const ();
    if v17 != 0xff {
      /* kuna: unstructured goto to label_102d514c8 */ panic!("kuna: unstructured goto to label_102d514c8");
    }
  }
  else {
    v59 = ((dat_10966bb08 as u64) >> 8) as [u8; 7];
    v20 = dat_10966bb08 as u8;
    v61 = ((dat_10966bb10 as u64) >> 8) as [u8; 7];
    v60 = dat_10966bb10 as u8;
    v63 = ((dat_10966bb18 as u64) >> 8) as [u8; 7];
    v62 = dat_10966bb18 as u8;
    v64 = dat_10966bb20 as *mut *const ();
  }
  loop {
    v7._1_7_ = v59;
    v7[0] = v20;
    v7[8] = v60;
    v7._9_7_ = v61;
    v92 = ((v61 as [u8; 7]) >> 0x30) as u8;
    v91 = SUB167(v7._0_16_,8);
    v90 = v59;
    v23 = v20;
    v96 = v64 as u64;
    v95 = ((v63 as [u8; 7]) >> 0x30) as u8;
    v94 = v63 as [u8; 6];
    v93 = v62;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
    if v33 != core::ptr::null_mut__ {
      break;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138);
// label_102d514c8:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs275vtTs9oZI_19language_model_core15LanguageModelIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs5yj3heXl1W2_12delta_common(&mut v20,1,v28,1);
    v92 = ((v87 as [u8; 7]) >> 0x30) as u8;
    v91 = CONCAT61(v87 as [u8; 6],v86);
    v90 = v25;
    v95 = ((v89 as [u8; 7]) >> 0x30) as u8;
    v94 = v89 as [u8; 6];
    v93 = v88;
    v23 = v50 as u8;
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCshdRJxU4jLHg_21delta_model_providers(&mut v20,&mut v23);
  }
  v10._8_8_ = v65;
  v10._0_8_ = v19 as u64;
  v11._8_8_ = v67;
  v11._0_8_ = v66;
  *(&mut v33[4] as *mut [u8; 16]) = v11._0_16_;
  v33[6] = v68;
  v33[7] = v69;
  v33[8] = v70;
  v33[9] = v71;
  *v33 = 1;
  v33[1] = 1;
  *(&mut v33[2] as *mut [u8; 16]) = v10._0_16_;
  v33[10] = v72;
  v33[0xb] = v55;
  v33[0xc] = v58 as u64;
  v33[0xd] = 6;
  v33[0xe] = v54;
  v33[0xf] = v57 as u64;
  v33[0x10] = 6;
  v33[0x11] = v46;
  v33[0x12] = v32 as u64;
  v33[0x13] = 6;
  v33[0x14] = v48;
  v33[0x15] = v30 as u64;
  v33[0x16] = 4;
  v33[0x17] = CONCAT71(v75,v26);
  v33[0x18] = v76;
  v33[0x19] = CONCAT71(v78,v77);
  v33[0x1a] = v21._0_8_ as u64;
  v33[0x1b] = v21._8_8_;
  v33[0x1c] = v81;
  *(&mut v33[0x1d] as *mut u8) = v51;
  *((v33 as i64 + 0xe9) as *mut u64) = v82;
  *((v33 as i64 + 0xf1) as *mut u64) = CONCAT17(v84,v83);
  v33[0x1f] = CONCAT71(v85,v84);
  v33[0x22] = v74;
  v33[0x20] = v14._0_8_;
  v33[0x21] = v14._8_8_;
  v15._1_7_ = v90;
  v15[0] = v23;
  v15._8_7_ = v91;
  v15[0xf] = v92;
  v16._1_6_ = v94;
  v16[0] = v93;
  v16[7] = v95;
  v16._8_8_ = v96;
  *(&mut v33[0x23] as *mut [u8; 16]) = v15._0_16_;
  *(&mut v33[0x25] as *mut [u8; 16]) = v16._0_16_;
  if 0x19 <= v24 {
    v41 = *v27[0];
    *v27[0] = v41 + -1;
    LORelease();
    if v41 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v27);
    }
  }
  v44 = (a0 as i64 + 0xa0) as *mut u64;
  v41 = *(*v44 as *mut i64);
  *(*v44 as *mut i64) = v41 + -1;
  LORelease();
  if v41 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v44);
  }
  *v44 = v33 as u64;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d517f0; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider3new
// Demangled: <delta_model_providers::opencode::OpenCodeModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider3new(mut a0: *mut (), mut a1: u8, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x88 | stack - 0x8f | stack - 0xef
  let mut v2: [u8; 15]; // stack - 0x78 | stack - 0x7f | stack - 0xdf
  let mut v3: [u8; 16]; // q1 | ram 0x10966bb18 | stack - 0x200 | stack - 0x78
  let mut v4: u64; // d1 | stack - 0x200 | stack - 0x78
  let mut v5: [u64; 3]; // stack - 0x1d8
  let mut v6: [u64; 3]; // stack - 0xa8
  let mut v7: *mut i64; // x0 | x24
  let mut v8: u64; // x0 | x26
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: [u8; 16]; // q0 | ram 0x10966bb08 | stack - 0x1f0 | stack - 0x88 | x1:x0
  let mut v11: u64; // q1 | stack - 0x1f8
  let mut v12: u64; // d0 | stack - 0x1f0
  let mut v13: u64; // q0 | stack - 0x1e8
  let mut v14: u64; // stack - 0x1c0
  let mut v15: u64; // stack - 0x1b8
  let mut v16: u64; // stack - 0x1b0
  let mut v17: u64; // d0 | stack - 0x1a8 | stack - 0x1f0
  let mut v18: u64; // q0 | stack - 0x1a0 | stack - 0x1e8
  let mut v19: u64; // d1 | stack - 0x198 | stack - 0x200 | stack - 0x78
  let mut v20: u64; // q1 | stack - 0x190 | stack - 0x1f8
  let mut v21: i64; // stack - 0x188 | x27
  let mut v22: i64; // stack - 0x150 | stack - 0x180 | x1 | x24
  let mut v23: u64; // d0 | stack - 0x178 | stack - 0x1f0
  let mut v24: u64; // q0 | stack - 0x170 | stack - 0x1e8
  let mut v25: u64; // d1 | stack - 0x168 | stack - 0x200 | stack - 0x78
  let mut v26: u64; // q1 | stack - 0x160 | stack - 0x1f8
  let mut v27: i64; // stack - 0x158 | x0 | x25
  let mut v28: i64; // stack - 0x150 | stack - 0x180 | x1 | x24
  let mut v29: u64; // stack - 0x148 | x1 | x22
  let mut v30: u64; // stack - 0x140 | x2 | x21
  let mut v31: u64; // stack - 0x138 | x0 | x26
  let mut v32: u64; // stack - 0x130
  let mut v33: u32; // stack - 0x120
  let mut v34: u64; // stack - 0x100
  let mut v35: u64; // stack - 0xf8
  let mut v36: u8; // stack - 0xf0
  let mut v37: u8; // stack - 0x70 | stack - 0xd0
  let mut v38: [u8; 7]; // stack - 0x6f | stack - 0xcf
  let mut v39: u64; // stack - 0xc8
  let mut v40: u64; // stack - 0xc0 | x0
  let mut v41: u64; // stack - 0xb8 | x1
  let mut v42: u8; // stack - 0xb0 | w0 | w23
  let mut v43: [u8; 7]; // stack - 0x8f
  let mut v44: [u8; 9]; // stack - 0x88
  let mut v45: [u8; 7]; // stack - 0x7f
  let mut v46: u64; // d1 | stack - 0x200 | stack - 0x78
  let mut v47: u8; // stack - 0x70
  let mut v48: [u8; 7]; // stack - 0x6f
  
  v7 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v7[2] as *mut u8) != 0x1 { // branch-flip
    v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v22 = SUB168(v10,8);
    v27 = SUB168(v10,0);
    v7[1] = v22;
    *(&mut v7[2] as *mut u8) = 1;
  }
  else {
    v27 = *v7;
    v22 = v7[1];
  }
  *v7 = v27 + 2;
  v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
  v3 = dat_10966bb18;
  v10 = dat_10966bb08;
  v45 = SUB167(dat_10966bb08,9);
  v44 = SUB169(dat_10966bb08,0);
  v48 = SUB167(dat_10966bb18,9);
  v47 = SUB161(dat_10966bb18,8);
  v46 = SUB168(dat_10966bb18,0);
  v4 = v46;
  v9 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers8opencode21OpenCodeModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs0_BV_BT_3new0EBX_(a4);
  v41 = SUB168(v9,8);
  v40 = SUB168(v9,0);
  v33 = 0;
  v11 = SUB168(v3,8);
  v12 = SUB168(v10,0);
  v13 = SUB168(v10,8);
  v23 = v12;
  v24 = v13;
  v25 = v4;
  v26 = v11;
  v5[0] = 0;
  v14 = 0;
  v15 = 8;
  v16 = 0;
  v17 = v12;
  v18 = v13;
  v19 = v4;
  v20 = v11;
  v31 = v8;
  v32 = 0;
  v34 = 0;
  v35 = 0;
  v36 = 0;
  v38 = v48;
  v39 = 0x10;
  v1._7_9_ = v44;
  v1._0_7_ = v43;
  v2._7_8_ = v46;
  v2._0_7_ = v45;
  v37 = v47;
  v6[0] = 0xffffffffffffffff;
  v21 = v27 + 1;
  v28 = v22;
  v29 = a2;
  v30 = a3;
  v42 = a1;
  __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider21set_discovered_models(v5,v6);
  __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider20refresh_settings_key(v5,a4);
  memcpy(a0,v5,0x130);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d51954; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode14language_model
// Demangled: delta_model_providers::opencode::language_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode14language_model(mut a0: *mut u64, mut a1: u32, mut a2: *mut u64) // return-dupe
{
  let mut v1: *mut u8; // stack - 0xf0 | x10 | x25 | x28
  let mut v2: u8; // w22 | w24 | w8
  let mut v3: [u8; 16]; // q0 | stack - 0x230 | x1:x0
  let mut v4: *mut *mut u8; // stack - 0x248 | stack - 0x258 | stack - 0xe8 | x21 | x23 | x8
  let mut v5: [*mut u8; 2]; // ram 0x10966c140 | ram 0x10966c158 | stack - 0x1c8 | stack - 0xa0 | x10 | x11 | x28 | x8
  let mut v6: *mut u8; // d0 | ram 0x10966c098 | ram 0x10966c0b0 | stack - 0x1f0 | stack - 0xf0 | x28 | x8
  let mut v7: *mut u8; // d0 | stack - 0x1c0 | stack - 0x270 | stack - 0x90 | stack - 0xa0 | stack - 0xf0 | x28
  let mut v8: [u8; 16]; // d0 | q0 | ram 0x10966c130 | ram 0x10966c148 | stack - 0x1d0 | stack - 0x1d8 | stack - 0xa8 | stack - 0xb0 | x21 | x23 | x8 | x9
  let mut v9: u64; // d0 | stack - 0x120 | stack - 0x220
  let mut v10: u64; // d0 | stack - 0x108 | stack - 0x208
  let mut v11: *mut u8; // stack - 0xc0 | x8
  let mut v12: i64; // stack - 0xd8 | x1
  let mut v13: *mut *const (); // stack - 0x160
  let mut v14: u8; // tmpzr | w27 | zr
  let mut v15: i64; // ram 0x1099fcbc0 | tmp_ldxn | tmp_stxn | x10
  let mut v16: *mut *const (); // stack - 0x250 | x0
  let mut v17: u64; // x1
  let mut v18: u64; // x1 | x24
  let mut v19: *mut u64; // stack - 0x278 | x0 | x26 | x8
  let mut v20: *mut *mut u8; // stack - 0x258 | stack - 0x80 | stack - 0x88 | stack - 0xe8 | x21
  let mut v21: u64; // stack - 0x138 | stack - 0x140 | x21
  let mut v22: u8; // w22
  let mut v23: *mut *mut u8; // stack - 0xb0 | x22 | x25
  let mut v24: *mut u64; // x0 | x22 | x26 | x8
  let mut v25: *mut *mut u8; // stack - 0x248 | stack - 0xa8 | x0 | x23
  let mut v26: *mut *mut u8; // stack - 0x248 | stack - 0x258 | stack - 0xe8 | x21 | x23 | x25 | x8
  let mut v27: u64; // x1 | x24
  let mut v28: *mut (); // stack - 0x250 | x0 | x24
  let mut v29: *mut *mut u8; // x1 | x23 | x25
  let mut v30: *mut u64; // x26
  let mut v31: *mut *const (); // stack - 0x250 | stack - 0x88 | stack - 0x90 | x0 | x27
  let mut v32: *mut u8; // stack - 0x270 | stack - 0x78 | stack - 0xa0 | x28
  let mut v33: *mut u8; // stack - 0x270 | stack - 0x90 | stack - 0xa0 | stack - 0xf0 | x28
  let mut v34: u32; // stack - 0x28c | w22
  let mut v35: u64; // stack - 0x288 | x24
  let mut v36: u64; // stack - 0x280 | x11 | x8
  let mut v37: *mut u64; // stack - 0x278 | x0 | x11 | x26 | x8
  let mut v38: *mut u8; // stack - 0x270 | stack - 0xa0 | x15 | x28
  let mut v39: u8; // stack - 0x264 | w22
  let mut v40: u8; // stack - 0x260 | w13 | w8
  let mut v41: *mut *const (); // stack - 0x250 | x0 | x11 | x24
  let mut v42: *mut *mut u8; // stack - 0x248 | stack - 0x258 | stack - 0xa8 | stack - 0xe8 | x0 | x21 | x22 | x23 | x8
  let mut v43: *mut *mut u8; // stack - 0x240 | x8
  let mut v44: u64; // stack - 0x238
  let mut v45: u64; // stack - 0x230
  let mut v46: u64; // stack - 0x228 | x11
  let mut v47: u64; // d0 | stack - 0x120 | stack - 0x220
  let mut v48: u64; // q0 | stack - 0x118 | stack - 0x218
  let mut v49: u64; // stack - 0x110 | stack - 0x210 | x10 | x11
  let mut v50: u64; // d0 | stack - 0x108 | stack - 0x208
  let mut v51: u64; // q0 | stack - 0x100 | stack - 0x200
  let mut v52: u64; // stack - 0x1f8 | stack - 0xf8 | x10 | x11
  let mut v53: *mut u8; // d0 | stack - 0x1f0 | stack - 0xf0
  let mut v54: u64; // stack - 0x1e8
  let mut v55: u64; // stack - 0x1e0 | stack - 0xe0 | x10 | x11
  let mut v56: *mut u8; // stack - 0x1d8
  let mut v57: u64; // q0 | stack - 0x1d0 | stack - 0xa8
  let mut v58: *mut u8; // stack - 0x1c8 | stack - 0xa0 | x10 | x11
  let mut v59: *mut u8; // d0 | stack - 0x1c0 | stack - 0x90
  let mut v60: *mut *mut u8; // q0 | stack - 0x1b8 | stack - 0x88
  let mut v61: *mut *mut u8; // stack - 0x1b0 | stack - 0x80 | x12
  let mut v62: u8; // stack - 0x1a8
  let mut v63: [u8; 7]; // stack - 0x1a7
  let mut v64: u64; // q0 | stack - 0x1a0
  let mut v65: u64; // stack - 0x198 | x11
  let mut v66: u8; // stack - 0x190
  let mut v67: [u8; 7]; // stack - 0x18f
  let mut v68: u64; // q0 | stack - 0x188
  let mut v69: u64; // stack - 0x180 | x13
  let mut v70: u8; // stack - 0x178
  let mut v71: [u8; 7]; // stack - 0x177
  let mut v72: u64; // q0 | stack - 0x170
  let mut v73: u64; // stack - 0x168 | x11
  let mut v74: u64; // stack - 0x158
  let mut v75: u64; // stack - 0x150
  let mut v76: u64; // stack - 0x148 | x12
  let mut v77: u64; // stack - 0x138 | stack - 0x140 | x21
  let mut v78: u64; // stack - 0x138 | stack - 0x140 | x21
  let mut v79: u32; // stack - 0x130
  let mut v80: u8; // stack - 0x12c
  let mut v81: u64; // stack - 0x12b
  let mut v82: u16; // stack - 0x123
  let mut v83: u64; // q0 | stack - 0x118 | stack - 0x218
  let mut v84: u64; // stack - 0x110 | stack - 0x210 | x10 | x11
  let mut v85: u64; // q0 | stack - 0x100 | stack - 0x200
  let mut v86: u64; // stack - 0x1f8 | stack - 0xf8 | x10 | x11
  let mut v87: *mut *mut u8; // q0 | stack - 0x1e8 | stack - 0xe8 | x21
  let mut v88: u64; // ram 0x10966c0a8 | ram 0x10966c0c0 | stack - 0x1e0 | stack - 0xe0 | x10 | x11 | x8
  let mut v89: u64; // stack - 0xd0 | x20
  let mut v90: u64; // stack - 0xc8 | x1
  let mut v91: u64; // stack - 0xb8 | x9
  let mut v92: *mut *mut u8; // q0 | stack - 0x1b8 | stack - 0x258 | stack - 0x88 | stack - 0xe8 | x21
  let mut v93: *mut *mut u8; // stack - 0x258 | stack - 0x80 | x12 | x21
  let mut v94: *mut u8; // stack - 0x78 | x28
  
  if a2[8] != -1 { // branch-flip
    v29 = a2[9] as *mut *mut u8;
    v24 = a2[10] as *mut u64;
    v20 = (v29 as i64 + v24 as i64) as *mut *mut u8;
    v19 = v24;
    v26 = v29;
    loop {
      if v19 == core::ptr::null_mut__ {
        v20 = core::ptr::null_mut__;
        v23 = core::ptr::null_mut__;
        v6 = core::ptr::null_mut__;
        v25 = 0x8 as *mut *mut u8;
        v31 = 0x1 as *mut *const ();
        v32 = 0x1 as *mut u8;
        /* kuna: unstructured goto to label_102d51a54 */ panic!("kuna: unstructured goto to label_102d51a54");
      }
      v25 = (v26 as i64 + 1) as *mut *mut u8;
      v2 = *(v26 as *mut u8);
      v23 = (v2 as u64) as *mut *mut u8;
      v19 = (v19 as i64 + -1) as *mut u64;
      v26 = v25;
      if !(v2 == 0) {
        break;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
      v18 = v17;
// label_102d51f44:
      v32 = &mut v31[v23 as i64] as *mut u8;
      if v18 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v26 = 0x8 as *mut *mut u8;
        v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,8) as *mut *mut u8;
        v27 = v18;
        if v25 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102d51c34 */ panic!("kuna: unstructured goto to label_102d51c34");
        }
      }
      else {
        v23 = core::ptr::null_mut__;
        v25 = 0x8 as *mut *mut u8;
      }
// label_102d51a54:
      v8._8_8_ = v25 as u64;
      v8._0_8_ = v23 as *mut u8;
      v4 = v5;
      v5[0] = core::ptr::null_mut__;
      v41 = core::ptr::null_mut__;
      v43 = &mut v6 as *mut *mut u8;
      v44 = 0;
      v42 = v25;
      v7 = v31 as *mut u8;
      v92 = v31 as *mut *mut u8;
      v93 = v20;
      v94 = v32;
      __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtCs275vtTs9oZI_19language_model_core15ReasoningEffortENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNvXs_NtNtB1W_8adapters9enumerateINtB31_9EnumeratepEB1Q_4fold9enumerateBX_uNCINvNtB33_3map8map_foldTjBX_ENtBZ_24LanguageModelEffortLeveluNCNCNvNtCshdRJxU4jLHg_21delta_model_providers8opencode14language_model0s_0NCINvNvB1Q_8for_each4callB4C_NCINvMsj_B8_INtB8_3VecB4C_E14extend_trustedINtB4d_3MapIB3t_BI_EB58_EE0E0E0E0EB5g_(&mut v7,&mut v4);
      v22 = *(&mut a2[0x10] as *mut u8);
      v40 = *((a2 as i64 + 0x81) as *mut u8);
      loop {
        v14 = v24 != core::ptr::null_mut__;
        v20 = v8._0_8_ as *mut *mut u8;
        v26 = v8._8_8_ as *mut *mut u8;
        v32 = v5[0];
        if v24 == core::ptr::null_mut__ {
          break;
        }
        v23 = (v29 as i64 + 1) as *mut *mut u8;
        v2 = *(v29 as *mut u8);
        v24 = (v24 as i64 + -1) as *mut u64;
        v29 = v23;
        if !(v2 != 0) {
          break;
        }
      }
      /* kuna: unstructured goto to label_102d51ab4 */ panic!("kuna: unstructured goto to label_102d51ab4");
    }
    *v16 = v2;
    v4 = 0x8 as *mut *mut u8;
    v41 = v16;
    v23 = 0x1 as *mut *mut u8;
    while  {
      v42 = v23;
      v25 != v20
    } {
      v26 = (v25 as i64 + 1) as *mut *mut u8;
      v2 = *(v25 as *mut u8);
      v27 = v2 as u64;
      v25 = v26;
      if v2 != 0 {
        if v23 == v4 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v4,v23,1,1,1);
          v16 = v41;
        }
        v16[v23 as i64] = v2;
        v23 = (v23 as i64 + 1) as *mut *mut u8;
      }
    }
    v6 = (v23 as i64 - (v23 != core::ptr::null_mut__) as u64) as *mut u8;
    v18 = v23 as i64 * 0x38;
    v20 = v4;
    v31 = v41;
    if v23 <= (0x249249249249249 as *mut *mut u8) {
      /* kuna: unstructured goto to label_102d51f44 */ panic!("kuna: unstructured goto to label_102d51f44");
    }
    v26 = core::ptr::null_mut__;
// label_102d51c34:
    v14 = SUB81(v31,0);
    v22 = SUB81(v23,0);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v26,v18);
  }
  else {
    v20 = core::ptr::null_mut__;
    v32 = core::ptr::null_mut__;
    v14 = 0;
    v22 = *(&mut a2[0x10] as *mut u8);
    v40 = *((a2 as i64 + 0x81) as *mut u8);
    v26 = 0x8 as *mut *mut u8;
// label_102d51ab4:
    v27 = v32 as i64 * 0x38;
    v3._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v27);
    v29 = SUB168(v3._0_16_,8);
    v24 = SUB168(v3._0_16_,0);
    if v29 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v29,v24) as *mut u64;
      /* kuna: unstructured goto to label_102d51ae4 */ panic!("kuna: unstructured goto to label_102d51ae4");
    }
  }
  v19 = v24;
// label_102d51ae4:
  if v19 != core::ptr::null_mut__ { // branch-flip
    *v19 = 1;
    v19[1] = 1;
    memcpy(&mut v19[2],v26,v27);
    if v20 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v20 as i64 * 0x38,8);
    }
    v24 = (*((a2 as i64 + 0x79) as *mut u8) as u64) as *mut u64;
    v34 = *((a2 as i64 + 0x79) as *mut u8) as u32;
    v36 = *a2;
    v35 = a2[1];
    v33 = a2[3] as *mut u8;
    v20 = a2[4] as *mut *mut u8;
    v8._0_8_ = _go_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    if a1 == 0 {
      v8._0_8_ = _zengo_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
    }
    v8._8_8_ = 2;
    if a1 == 0 {
      v8._8_8_ = 3;
    }
    v4 = v8 as *mut *mut u8;
    v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
    v42 = &mut v6;
    v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
    v6 = v33;
    v87 = v20;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x10939f26f,&mut v4);
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v9,&mut v7);
    v1 = v33;
    v26 = v20;
    if a2[5] != -1 {
      v1 = a2[6] as *mut u8;
      v26 = a2[7] as *mut *mut u8;
    }
    v30 = (a1 as u64) as *mut u64;
    if 0 <= (v26 as i64) {
      /* kuna: unstructured goto to label_102d51bbc */ panic!("kuna: unstructured goto to label_102d51bbc");
    }
    v30 = core::ptr::null_mut__;
    loop {
      v34 = v24 as u32;
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v30,v26);
// label_102d51bbc:
      v24 = v30;
      v37 = v19;
      v38 = v32;
      v39 = v22;
      if v26 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d51c50 */ panic!("kuna: unstructured goto to label_102d51c50");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v30 = 0x1 as *mut u64;
      v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,1) as *mut ();
      if !(v28 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v28,v1,v26 as u64);
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v24,v29);
    v33 = v32;
// label_102d51c50:
    v28 = 0x1 as *mut ();
  }
  v4 = v26;
  v41 = v28;
  v42 = v26;
  __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v10,&mut v4);
  if v24 as u64 & 1 != 0 { // branch-flip
    v6 = dat_10966c0b0;
    v87 = dat_10966c0b8 as *mut *mut u8;
    v88 = dat_10966c0c0;
    v8._0_16_ = dat_10966c148;
    v5[0] = dat_10966c158;
    v11 = 0x107e5cf6c as *mut u8;
    v91 = 2;
  }
  else {
    v6 = dat_10966c098;
    v87 = dat_10966c0a0 as *mut *mut u8;
    v88 = dat_10966c0a8;
    v8._0_16_ = dat_10966c130;
    v5[0] = dat_10966c140;
    v11 = 0x107e5cf69 as *mut u8;
    v91 = 3;
  }
  v4 = &mut v11;
  v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
  v42 = &mut v7;
  v43 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
  v7 = v33;
  v92 = v20;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v12,0x10939f260,&mut v4);
  v21 = a2[0xe];
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v7,v89,v90);
  if v12 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v12,1);
  }
  v15 = dat_1099fcbc0;
  dat_1099fcbc0 += 1;
  if v15 <= -1 {
    (*(SoftwareBreakpoint(1,0x102d51f38) as *mut *const ()))(); // jump-as-call
    return;
  }
  v47 = v9;
  v48 = v83;
  v49 = v84;
  v50 = v10;
  v51 = v85;
  v52 = v86;
  v53 = v6;
  v54 = v87 as u64;
  v55 = v88;
  v56 = v8._0_8_ as *mut u8;
  v57 = v8._8_8_;
  v62 = 0xff;
  v66 = 0xff;
  v58 = v5[0];
  v61 = v93;
  v70 = 0xff;
  v44 = 2;
  v81 = 0;
  v82 = 0;
  a0[9] = v84;
  a0[0xc] = v86;
  a0[0xf] = v88;
  a0[0x12] = v5[0] as u64;
  a0[0x18] = v65;
  a0[0x1b] = v69;
  v59 = v7;
  v60 = v92;
  v79 = 0x1000000;
  v80 = 0;
  v13 = STATIC_INNER_SLICE;
  v74 = 0;
  v75 = 0;
  v4 = core::ptr::null_mut__;
  v42 = core::ptr::null_mut__;
  a0[7] = v9;
  a0[8] = v83;
  a0[10] = v10;
  a0[0xb] = v85;
  a0[0xd] = v6 as u64;
  a0[0xe] = v87 as u64;
  a0[0x10] = v8._0_8_ as u64;
  a0[0x11] = v8._8_8_;
  a0[0x16] = CONCAT71(v63,0xff);
  a0[0x17] = v64;
  a0[0x19] = CONCAT71(v67,0xff);
  a0[0x1a] = v68;
  a0[0x15] = v93 as u64;
  a0[0x13] = v7 as u64;
  a0[0x14] = v92 as u64;
  *(&mut a0[0x25] as *mut u16) = 0;
  a0[0x1c] = CONCAT71(v71,0xff);
  a0[0x1d] = v72;
  a0[6] = v46;
  v3._8_8_ = v45;
  v3._0_8_ = 2;
  *(&mut a0[4] as *mut [u8; 16]) = v3._0_16_;
  *((a0 as i64 + 0x12a) as *mut u8) = v40;
  *((a0 as i64 + 299) as *mut u8) = v14;
  a0[0x1e] = v73;
  a0[0x1f] = v37 as u64;
  a0[0x20] = v38 as u64;
  a0[0x21] = 0;
  a0[0x22] = v76;
  *((a0 as i64 + 300) as *mut u32) = 0;
  *a0 = 0;
  a0[1] = v41 as u64;
  *(&mut a0[0x26] as *mut u8) = v39;
  *((a0 as i64 + 0x131) as *mut u16) = 0x101;
  *((a0 as i64 + 0x133) as *mut u8) = 1;
  *((a0 as i64 + 0x134) as *mut bool) = v34 != 3;
  *((a0 as i64 + 0x135) as *mut u16) = 0;
  a0[0x23] = v21;
  a0[0x24] = v21;
  a0[2] = v36;
  a0[3] = v35;
  v15 = dat_1099fcbc0 + -1;
  LORelease();
  if dat_1099fcbc0 != 1 {
    dat_1099fcbc0 = v15;
    return;
  }
  DataMemoryBarrier(2,1);
  dat_1099fcbc0 = v15;
  v77 = v21;
  v78 = v21;
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&mut v13);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d51f7c; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode19opencode_auth_paths
// Demangled: delta_model_providers::opencode::opencode_auth_paths
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode19opencode_auth_paths(mut a0: *mut i64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xd0
  let mut v2: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xc0
  let mut v3: [u8; 16]; // q0 | stack - 0x80 | stack - 0x90 | stack - 0xb0
  let mut v4: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x88 | x1
  let mut v5: i64; // stack - 0x88 | stack - 0xa0 | x23
  let mut v6: u64; // stack - 0xf8 | x20
  let mut v7: i64; // stack - 0x100 | x1 | x8
  let mut v8: i64; // stack - 0xe8 | x20
  let mut v9: i64; // stack - 0xa0 | x23 | x24 | x25
  let mut v10: i64; // stack - 0x88 | stack - 0xa0 | x1 | x23 | x24 | x25
  let mut v11: i64; // stack - 0x90 | stack - 0xa0 | x20 | x24
  let mut v12: *mut [u8; 16]; // stack - 0x98 | x21 | x8
  let mut v13: i64; // stack - 0x88 | stack - 0xa0 | x1 | x24
  let mut v14: i64; // stack - 0x88 | stack - 0xa0 | x25
  let mut v15: u64; // stack - 0xf8 | x20
  let mut v16: u64; // stack - 0xf0 | x21
  let mut v17: u64; // stack - 0xe0 | x21
  let mut v18: u64; // stack - 0xd8 | x1
  let mut v19: *mut [u8; 16]; // stack - 0x98 | x21 | x8
  let mut v20: i64; // stack - 0x90 | x20
  let mut v21: u64; // stack - 0x80
  let mut v22: u64; // stack - 0x78 | x8
  let mut v23: u64; // stack - 0x60 | stack - 0x78 | x8 | x9
  
  __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v7);
  __RNvCs1aoB3gXmycE_4dirs10config_dir(&mut v8);
  if v7 != -1 { // branch-flip
    v6 = v15;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v9,v15,v16,__local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_,0x1f);
    v11 = v9;
    v1._8_8_ = v20;
    v1._0_8_ = v19 as u64;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v9,v6,v16,__config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_,0x1a);
    v2._8_8_ = v20;
    v2._0_8_ = v19 as u64;
    v14 = v9;
    if v8 == -1 {
      /* kuna: unstructured goto to label_102d52078 */ panic!("kuna: unstructured goto to label_102d52078");
    }
// label_102d52018:
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v9,v17,v18,_opencode_auth_jsonx_goog_api_key_,0x12);
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8,1);
    }
    v3._8_8_ = v20;
    v3._0_8_ = v19 as u64;
    v5 = v9;
    v13 = v10;
  }
  else {
    v11 = -1;
    v14 = -1;
    if v8 != -1 {
      /* kuna: unstructured goto to label_102d52018 */ panic!("kuna: unstructured goto to label_102d52018");
    }
// label_102d52078:
    v5 = -1;
    v13 = v10;
  }
  v10 = v11;
  if v10 != -1 {
    v22 = SUB168(v1._0_16_,8);
    v21 = SUB168(v1._0_16_,0);
    v9 = 0;
    v19 = 0x8 as *mut [u8; 16];
    v20 = 0;
    if __RNvXsf_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs82bWklYMk3w_3std4path7PathBufNtB5_13SliceContains14slice_containsCshdRJxU4jLHg_21delta_model_providers(&mut v10,8,0) & 1 == 0 {
      v4._8_8_ = v21;
      v4._0_8_ = v10;
      v23 = v22;
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v9);
      *(v19[1] as *mut u64) = v23;
      *v19 = v4._0_16_;
      v11 = 1;
      v13 = v9;
      v12 = v19;
      /* kuna: unstructured goto to label_102d52114 */ panic!("kuna: unstructured goto to label_102d52114");
    }
    v13 = v10;
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v10,1);
      v13 = v10;
    }
  }
  v10 = v13;
  v13 = 0;
  v11 = 0;
  v12 = 0x8 as *mut [u8; 16];
// label_102d52114:
  if v14 != -1 {
    v22 = SUB168(v2._0_16_,8);
    v21 = SUB168(v2._0_16_,0);
    v9 = v13;
    v19 = v12;
    v20 = v11;
    v10 = v14;
    if __RNvXsf_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs82bWklYMk3w_3std4path7PathBufNtB5_13SliceContains14slice_containsCshdRJxU4jLHg_21delta_model_providers(&mut v10,v12,v11) & 1 != 0 { // branch-flip
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v10,1);
      }
    }
    else {
      v4._8_8_ = v21;
      v4._0_8_ = v10;
      v23 = v22;
      if v11 == v13 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v9);
        v12 = v19;
      }
      v12 = (v12 as i64 + v11 * 0x18) as *mut [u8; 16];
      *(v12[1] as *mut u64) = v23;
      *v12 = v4._0_16_;
      v11 += 1;
      v12 = v19;
      v13 = v9;
    }
  }
  if v5 != -1 {
    v22 = SUB168(v3._0_16_,8);
    v21 = SUB168(v3._0_16_,0);
    v9 = v13;
    v19 = v12;
    v20 = v11;
    v10 = v5;
    if __RNvXsf_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs82bWklYMk3w_3std4path7PathBufNtB5_13SliceContains14slice_containsCshdRJxU4jLHg_21delta_model_providers(&mut v10,v12,v11) & 1 != 0 { // branch-flip
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v10,1);
      }
    }
    else {
      v4._8_8_ = v21;
      v4._0_8_ = v10;
      v23 = v22;
      if v11 == v13 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&mut v9);
        v12 = v19;
      }
      v12 = (v12 as i64 + v11 * 0x18) as *mut [u8; 16];
      *(v12[1] as *mut u64) = v23;
      *v12 = v4._0_16_;
      v11 += 1;
      v12 = v19;
      v13 = v9;
    }
  }
  *a0 = v13;
  a0[1] = v12 as i64;
  a0[2] = v11;
  if (v7 != -1 && (v7 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v7,1);
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d52260; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode22protocol_for_transport
// Demangled: delta_model_providers::opencode::protocol_for_transport
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode22protocol_for_transport(mut a0: *mut i64, mut a1: i64) -> u64 // return-dupe x3
{
  if a1 == 0xe {
    if *a0 == 0x2f6b64732d696140 && *((a0 as i64 + 6) as *mut i64) == 0x69616e65706f2f6b {
      return 1;
    }
    if *a0 == 0x2f6b64732d696140 && *((a0 as i64 + 6) as *mut i64) == 0x656c676f6f672f6b {
      return 3;
    }
    return 0xff;
  }
  if a1 == 0x19 {
    if ((*a0 == 0x2f6b64732d696140 && a0[1] == 0x632d69616e65706f) && a0[2] == 0x6c62697461706d6f) && *(&mut a0[3] as *mut u8) == b'e' {
      return 2;
    }
    return 0xff;
  }
  if a1 == 0x11 {
    if (*a0 == 0x2f6b64732d696140 && a0[1] == 0x69706f7268746e61) && *(&mut a0[2] as *mut u8) == b'c' {
      return 0;
    }
    return 0xff;
  }
  return 0xff;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d52388; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode22read_opencode_api_keys
// Demangled: delta_model_providers::opencode::read_opencode_api_keys
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode22read_opencode_api_keys(mut a0: *mut i64, mut a1: i64, mut a2: i64)
{
  let mut v1: u64; // x27
  let mut v2: u64; // x23
  let mut v3: [u8; 16]; // q0 | stack - 0x117 | stack - 0x118 | stack - 0x90 | x27 | x28
  let mut v4: u8; // d1 | q1
  let mut v5: *mut u64; // d0 | ram 0x106fed4f0 | stack - 0x138 | stack - 0x1f0
  let mut v6: u64; // q0 | ram 0x106fed4f8 | stack - 0x130 | stack - 0x1e8
  let mut v7: u64; // d0 | ram 0x107790160 | stack - 0x190
  let mut v8: u64; // q0 | ram 0x107790168 | stack - 0x188
  let mut v9: u64; // d0 | ram 0x107790170 | stack - 0x1a0
  let mut v10: u64; // q0 | ram 0x107790178 | stack - 0x198
  let mut v11: *mut u64; // stack - 0x140 | x25
  let mut v12: *mut u64; // stack - 0x138 | x26 | x8
  let mut v13: *mut u64; // q0 | stack - 0x118 | stack - 0x130 | stack - 0xa8 | x0 | x19 | x8
  let mut v14: *mut u64; // d0 | ram 0x10966bb08 | stack - 0x138 | stack - 0x140 | stack - 0x160 | stack - 0x180 | stack - 0xb0 | x25 | x26 | x8
  let mut v15: [u8; 8]; // b1 | d0 | d1 | h1 | q1 | ram 0x10966f3f0 | s1 | stack - 0xb0 | x24 | x8
  let mut v16: u64; // stack - 0xe0 | x20
  let mut v17: *mut u64; // q0 | ram 0x10966bb10 | stack - 0x138 | stack - 0x158 | stack - 0x178 | stack - 0x1a8 | stack - 0xa8 | x0 | x19 | x8 | x9
  let mut v18: *mut u64; // stack - 0x120 | stack - 0x138 | x0 | x23 | x26 | x8
  let mut v19: *mut u64; // d0 | q0 | ram 0x106fed4f0 | ram 0x10966bb10 | stack - 0x118 | stack - 0x130 | stack - 0x138 | stack - 0x158 | stack - 0x178 | stack - 0x1f0 | stack - 0xa8 | x26 | x8 | x9
  let mut v20: *mut [u8; 16]; // x0
  let mut v21: i64; // d0 | stack - 0x90 | stack - 0xf0 | x0 | x27 | x8
  let mut v22: u64; // x10 | x11 | x12 | x14 | x21 | x8 | x9
  let mut v23: u64; // d0 | x10 | x12 | x28 | x8 | x9
  let mut v24: u64; // x11 | x12 | x8
  let mut v25: u64; // x11
  let mut v26: u64; // x11 | x12 | x13 | x9
  let mut v27: u64; // x13
  let mut v28: u8; // b0 | d0 | h0 | q1 | q2 | s0 | s1 | s2 | w19
  let mut v29: u64; // stack - 0x100 | stack - 0xa0 | x19
  let mut v30: u64; // stack - 0xe0 | x20
  let mut v31: i64; // stack - 0x1b0 | x21
  let mut v32: i64; // stack - 0x98 | stack - 0xf8 | x22
  let mut v33: *mut u64; // stack - 0x120 | x0 | x23
  let mut v34: *mut i64; // stack - 0x1e0 | x0 | x24 | x25
  let mut v35: [u8; 8]; // stack - 0x110 | stack - 0xb0 | x24
  let mut v36: *mut i64; // x25
  let mut v37: u64; // x26
  let mut v38: u64; // x28 | x9
  let mut v39: i64; // stack - 0x88 | stack - 0xe8 | x1 | x28
  let mut v40: i64; // d0 | stack - 0x118 | x1 | x10 | x11 | x20
  let mut v41: [u8; 16]; // d1 | q1 | x1:x0
  let mut v42: [u8; 16]; // b2 | d2 | h2 | q1 | q2 | ram 0x10966bb20 | ram 0x10966f400 | s2 | stack - 0x148 | stack - 0x168 | stack - 0x98 | stack - 0xa0 | x11 | x12 | x19 | x22
  let mut v43: u8; // h1 | q1 | q2 | s2
  let mut v44: u8; // d2 | q1 | q2 | s1
  let mut v45: u8; // d1 | d2 | q1 | q2
  let mut v46: u8; // d1 | d2 | q1 | q2
  let mut v47: u8; // d1 | d2 | q1 | q2
  let mut v48: *mut i64; // stack - 0x1e0 | x0 | x24
  let mut v49: *mut i64; // stack - 0x1d8 | x0 | x8
  let mut v50: u64; // stack - 0x1d0 | x2
  let mut v51: i64; // stack - 0x1c8 | x1 | x9
  let mut v52: *mut u64; // stack - 0x108 | stack - 0x1a8 | stack - 0xa8 | x8 | x9
  let mut v53: u8; // b2 | stack - 0x190
  let mut v54: u8; // h2 | stack - 0x18f
  let mut v55: u8; // s2 | stack - 0x18e
  let mut v56: u8; // s2 | stack - 0x18d
  let mut v57: u8; // d2 | stack - 0x18c
  let mut v58: u8; // d2 | stack - 0x18b
  let mut v59: u8; // d2 | stack - 0x18a
  let mut v60: u8; // d2 | stack - 0x189
  let mut v61: u8; // q2 | stack - 0x188
  let mut v62: u8; // q2 | stack - 0x187
  let mut v63: u8; // q2 | stack - 0x186
  let mut v64: u8; // q2 | stack - 0x185
  let mut v65: u8; // q2 | stack - 0x184
  let mut v66: u8; // q2 | stack - 0x183
  let mut v67: u8; // q2 | stack - 0x182
  let mut v68: u8; // q2 | stack - 0x181
  let mut v69: *mut u64; // d0 | ram 0x10966bb08 | stack - 0x140 | stack - 0x160 | stack - 0x180 | stack - 0xb0 | x8
  let mut v70: *mut u64; // q0 | ram 0x10966bb10 | stack - 0x138 | stack - 0x158 | stack - 0x178 | stack - 0xa8 | x9
  let mut v71: *mut u64; // d0 | d1 | ram 0x10966bb18 | stack - 0x130 | stack - 0x150 | stack - 0x170 | stack - 0xa0 | x10
  let mut v72: i64; // q1 | ram 0x10966bb20 | stack - 0x148 | stack - 0x168 | stack - 0x98
  let mut v73: *mut u64; // d0 | d1 | ram 0x10966bb18 | stack - 0x118 | stack - 0x130 | stack - 0x150 | stack - 0x170 | stack - 0xa0 | x10 | x8
  let mut v74: *mut u8; // q0 | q1 | stack - 0x128 | stack - 0x98
  let mut v75: u8; // stack - 0x118
  let mut v76: [u8; 7]; // stack - 0x117
  let mut v77: *mut i64; // stack - 0x110
  let mut v78: *mut u64; // stack - 0x108 | stack - 0x1a8 | stack - 0xa8 | x8 | x9
  let mut v79: u64; // stack - 0x100 | stack - 0xa0 | x19
  let mut v80: i64; // stack - 0x98 | stack - 0xf8 | x22
  let mut v81: i64; // stack - 0x90 | stack - 0xf0 | x0 | x27
  let mut v82: i64; // stack - 0x88 | stack - 0xe8 | x1 | x28
  let mut v83: *mut u64; // q0 | stack - 0xa8 | stack - 0xd8 | x0 | x19
  let mut v84: [u8; 16]; // q1 | stack - 0xa0 | stack - 0xd0
  let mut v85: [u8; 16]; // q0 | stack - 0x90 | stack - 0xc0
  let mut v86: i64; // stack - 0x80 | x13
  let mut v87: u64; // stack - 0x78 | x14
  let mut v88: u64; // stack - 0x70
  
  v48 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v48[2] as *mut u8) != 0x1 { // branch-flip
    v41._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v40 = SUB168(v41._0_16_,8);
    v33 = SUB168(v41._0_16_,0);
    *(&mut v48[2] as *mut u8) = 1;
    *v48 = v33 as i64 + 1;
    v48[1] = v40;
    v5 = dat_106fed4f0;
    v6 = dat_106fed4f8;
    v7 = s_107790160._0_8_;
    v8 = s_107790160._8_8_;
    v9 = s_107790160._16_8_;
    v10 = s_107790160._24_8_;
    v69 = dat_10966bb08;
    v70 = dat_10966bb10;
    v71 = dat_10966bb18;
    v72 = dat_10966bb20;
  }
  else {
    v33 = *v48 as *mut u64;
    v40 = v48[1];
    *v48 = v33 as i64 + 1;
    v5 = dat_106fed4f0;
    v6 = dat_106fed4f8;
    v7 = s_107790160._0_8_;
    v8 = s_107790160._8_8_;
    v9 = s_107790160._16_8_;
    v10 = s_107790160._24_8_;
    v69 = dat_10966bb08;
    v70 = dat_10966bb10;
    v71 = dat_10966bb18;
    v72 = dat_10966bb20;
  }
  dat_106fed4f0 = v5; // branch-flip
  dat_106fed4f8 = v6;
  if a2 != 0 {
    s_107790160._0_8_ = v7;
    s_107790160._8_8_ = v8;
    s_107790160._16_8_ = v9;
    s_107790160._24_8_ = v10;
    dat_10966bb08 = v69;
    dat_10966bb10 = v70;
    dat_10966bb18 = v71;
    dat_10966bb20 = v72;
    v31 = 0;
    v34 = v48;
    loop {
      while  {
        v21 = a1 + v31 * 0x18;
        __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v14,*((v21 + 8) as *mut u64),*((v21 + 0x10) as *mut u64));
        v11 = v14;
        v14 != 0xffffffffffffffff as *mut u64
      } {
        v13 = v73;
        v12 = v19;
        v14 = v19;
        v19 = v73;
        v73 = core::ptr::null_mut__;
        v74 = core::ptr::null_mut__;
        v18 = v12;
        v76 = ((v13 as u64) >> 8) as [u8; 7];
        v75 = v13 as u8;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCshdRJxU4jLHg_21delta_model_providers8opencode20OpenCodeProviderAuthEEB2E_(v15,&mut v14);
        v13 = v17; // branch-flip
        if v15._0_8_ != 0 {
          v16 = v15._0_8_ as u64;
          v83 = v17;
          v84._0_16_ = v42._0_16_;
          v85._0_16_ = v3._0_16_;
          v20 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut [u8; 16];
          if v20 == core::ptr::null_mut__ {
            __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v3._0_16_ = *v20;
          *(*v20 as *mut i64) = *(*v20 as *mut i64) + 1;
          v15._0_16_ = dat_10966f3f0;
          v42._0_16_ = dat_10966f400;
          v14 = &mut v16;
          v74 = _opencode_;
          v18 = 0x8 as *mut u64;
          v75 = 0;
          v77 = 0x107e5cf47 as *mut i64;
          v78 = 0xb as *mut u64;
          v79 = CONCAT71(v79._1_7_,1);
          v19 = v5;
          v73 = v6 as *mut u64;
          __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapNtCscXwbu1OqbOZ_8opencode20OpenCodeSubscriptionNtNtCshxvaOLs88l5_5alloc6string6StringNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendTBP_B1A_EE6extendINtNtNtB37_8adapters10filter_map9FilterMapINtNtNtB39_5array4iter8IntoIterTReBP_EKj2_ENCNvNtCshdRJxU4jLHg_21delta_model_providers8opencode23parse_opencode_api_keys0EEB5D_(v15,&mut v14);
          v35 = v15._0_8_;
          v52 = v17;
          v29 = v42._0_8_;
          v32 = v42._8_8_;
          v21 = v3._0_8_;
          v39 = v3._8_8_;
          __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCshdRJxU4jLHg_21delta_model_providers8opencode20OpenCodeProviderAuthEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1v_(&mut v16);
        }
        else {
          if *v17 != 1 { // branch-flip
            if (*v17 == 0 && (v17[2] != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],v17[2],1);
            }
          }
          else {
            v38 = v17[1] & 3;
            if 2 <= v38 - 2 && v38 != 0 {
              v19 = (v17[1] - 1) as *mut u64;
              v14 = CONCAT71(v14._1_7_,3) as *mut u64;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v19);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,0x28,8);
          if *(&mut v34[2] as *mut u8) != 0x1 { // branch-flip
            v41._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v39 = SUB168(v41._0_16_,8);
            v21 = SUB168(v41._0_16_,0);
            v34[1] = v39;
            *(&mut v34[2] as *mut u8) = 1;
          }
          else {
            v21 = *v34;
            v39 = v34[1];
          }
          v32 = 0;
          v29 = 0;
          v52 = core::ptr::null_mut__;
          *v34 = v21 + 1;
          v35 = 0x107e5cd10;
        }
        if v11 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v11,1);
        }
        v14 = v69;
        v19 = v70;
        v73 = v71;
        v74 = v72 as *mut u8;
        v76 = ((v40 as u64) >> 8) as [u8; 7];
        v75 = v40 as u8;
        v40 = *(v35 as *mut i64);
        if v52 != core::ptr::null_mut__ { // branch-flip
          v51 = v52 as i64 * 0x21 + 0x29;
          v49 = (v35 as i64 + (v52 as i64 * -4 + -4) * 8) as *mut i64;
          v50 = 8;
        }
        else {
          v50 = 0;
        }
        v18 = v33;
        v77 = v35 as *mut i64;
        v78 = v52;
        v79 = v29;
        v80 = v32;
        v81 = v21;
        v82 = v39;
        if v32 != 0 {
          v34 = (v35 as i64 + 8) as *mut i64;
          v38 = CONCAT17(-(0 <= v40),CONCAT16(-(b'\0' <= (((v40 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v40 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v40 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v40 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v40 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v40 as u64) >> 8) as u8)),-(b'\0' <= (v40 as u8))))))))) & 0x8080808080808080;
// label_102d52650:
          while v38 == 0 {
            v36 = &mut v34[1];
            v40 = *v34;
            v35 = (v35 as i64 + -0x100) as *mut i64;
            v38 = CONCAT17(-(0 <= v40),CONCAT16(-(b'\0' <= (((v40 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v40 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v40 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v40 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v40 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v40 as u64) >> 8) as u8)),-(b'\0' <= (v40 as u8))))))))) & 0x8080808080808080;
            v34 = v36;
          }
          v23 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
          v38 = v38 - 1 & v38;
          v23 = LZCOUNT(v23 >> 0x20 | v23 << 0x20) & 0x78;
          v32 -= 1;
          v37 = *((v35 as i64 + v23 * -4 + -0x18) as *mut u64);
          if v37 != 0xffffffffffffffff {
            v1 = *((v35 as i64 + v23 * -4 + -0x10) as *mut u64);
            v2 = *((v35 as i64 + v23 * -4 + -8) as *mut u64);
            v3[8] = v75;
            v3._0_8_ = v18 as u64;
            v3._9_7_ = v76;
            v30 = (*((v35 as i64 + v23 * -4 + -0x20) as *mut u8) as u8) as u64 & 1;
            v53 = v7 as u8;
            v54 = SUB81(v7,1);
            v55 = SUB81(v7,2);
            v56 = SUB81(v7,3);
            v57 = SUB81(v7,4);
            v58 = SUB81(v7,5);
            v59 = SUB81(v7,6);
            v60 = SUB81(v7,7);
            v61 = v8 as u8;
            v62 = SUB81(v8,1);
            v63 = SUB81(v8,2);
            v64 = SUB81(v8,3);
            v65 = SUB81(v8,4);
            v66 = SUB81(v8,5);
            v67 = SUB81(v8,6);
            v68 = SUB81(v8,7);
            v15[0] = v18 as u8 ^ v53;
            v43 = ((v18 as u64) >> 8) as u8;
            v15[1] = v43 ^ v54;
            v28 = ((v18 as u64) >> 0x10) as u8;
            v15[2] = v28 ^ v55;
            v44 = ((v18 as u64) >> 0x18) as u8;
            v15[3] = v44 ^ v56;
            v45 = ((v18 as u64) >> 0x20) as u8;
            v15[4] = v45 ^ v57;
            v46 = ((v18 as u64) >> 0x28) as u8;
            v15[5] = v46 ^ v58;
            v47 = ((v18 as u64) >> 0x30) as u8;
            v15[6] = v47 ^ v59;
            v4 = ((v18 as u64) >> 0x38) as u8;
            v15[7] = v4 ^ v60;
            v15[8] = v18 as u8 ^ v61;
            v15[9] = v43 ^ v62;
            v15[10] = v28 ^ v63;
            v15[0xb] = v44 ^ v64;
            v15[0xc] = v45 ^ v65;
            v15[0xd] = v46 ^ v66;
            v15[0xe] = v47 ^ v67;
            v15[0xf] = v4 ^ v68;
            v42[0] = v75 ^ v9 as u8;
            v42[1] = v76 as u8 ^ SUB81(v9,1);
            v43 = ((v76 as [u8; 7]) >> 8) as u8;
            v42[2] = v43 ^ SUB81(v9,2);
            v28 = ((v76 as [u8; 7]) >> 0x10) as u8;
            v42[3] = v28 ^ SUB81(v9,3);
            v44 = ((v76 as [u8; 7]) >> 0x18) as u8;
            v42[4] = v44 ^ SUB81(v9,4);
            v45 = ((v76 as [u8; 7]) >> 0x20) as u8;
            v42[5] = v45 ^ SUB81(v9,5);
            v46 = ((v76 as [u8; 7]) >> 0x28) as u8;
            v42[6] = v46 ^ SUB81(v9,6);
            v47 = ((v76 as [u8; 7]) >> 0x30) as u8;
            v42[7] = v47 ^ SUB81(v9,7);
            v42[8] = v75 ^ v10 as u8;
            v42[9] = v76 as u8 ^ SUB81(v10,1);
            v42[10] = v43 ^ SUB81(v10,2);
            v42[0xb] = v28 ^ SUB81(v10,3);
            v42[0xc] = v44 ^ SUB81(v10,4);
            v42[0xd] = v45 ^ SUB81(v10,5);
            v42[0xe] = v46 ^ SUB81(v10,6);
            v42[0xf] = v47 ^ SUB81(v10,7);
            v87 = 0;
            v88 = 0;
            v86 = 0;
            v16 = v30;
            __RNvXs3_NtNtCs8Mbv00yxnRz_4core4hash3sipINtB5_6HasherNtB5_11Sip13RoundsENtB7_6Hasher5writeCshdRJxU4jLHg_21delta_model_providers(v15,&mut v16,8);
            v40 = 0;
            v27 = v87 | v86 << 0x38;
            v26 = v27 ^ v42._8_8_;
            v23 = v42._0_8_ + v15._0_8_ as i64;
            v24 = v23 ^ ((v42._0_8_ as u64) >> 0x33 | v42._0_8_ << 0xd);
            v22 = v26 + v17 as i64 + v24;
            v26 = v26 + v17 as i64 ^ (v26 >> 0x30 | v26 << 0x10);
            v25 = v22 ^ (v24 >> 0x2f | v24 << 0x11);
            v23 = v26 + (v23 >> 0x20 | v23 << 0x20);
            v24 = v23 ^ (v26 >> 0x2b | v26 << 0x15);
            v23 = (v23 ^ v27) + v25;
            v25 = v23 ^ (v25 >> 0x33 | v25 << 0xd);
            v22 = v24 + ((v22 >> 0x20 | v22 << 0x20) ^ 0xff);
            v26 = v25 + v22;
            v22 ^= v24 >> 0x30 | v24 << 0x10;
            v25 = v26 ^ (v25 >> 0x2f | v25 << 0x11);
            v23 = v22 + (v23 >> 0x20 | v23 << 0x20);
            v24 = v25 + v23;
            v23 ^= v22 >> 0x2b | v22 << 0x15;
            v25 = v24 ^ (v25 >> 0x33 | v25 << 0xd);
            v22 = v23 + (v26 >> 0x20 | v26 << 0x20);
            v26 = v25 + v22;
            v22 ^= v23 >> 0x30 | v23 << 0x10;
            v25 = v26 ^ (v25 >> 0x2f | v25 << 0x11);
            v23 = v22 + (v24 >> 0x20 | v24 << 0x20);
            v24 = v23 ^ (v22 >> 0x2b | v22 << 0x15);
            v25 = v25 + v23 ^ (v25 >> 0x33 | v25 << 0xd);
            v23 = v24 + (v26 >> 0x20 | v26 << 0x20);
            v22 = v25 + v23;
            v23 ^= v24 >> 0x30 | v24 << 0x10;
            v22 = (v23 >> 0x2b | v23 << 0x15) ^ (v25 >> 0x2f | v25 << 0x11) ^ (v22 >> 0x20 | v22 << 0x20) ^ v22;
            v43 = (v22 >> 0x38) as u8;
            v28 = v43 >> 1;
            v26 = v22 & v19 as u64;
            v41._0_8_ = *((v14 as i64 + v26) as *mut u64);
            v41._8_8_ = 0;
            v23 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v28),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v28),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v28),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v28),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v28),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v28),CONCAT11(-((v41._0_8_ >> 8) as u8 == v28),-(v41._0_8_ as u8 == v28)))))))) & 0x8080808080808080;
            loop {
              if v23 == 0 {
// label_102d527f0:
                if NEON_umaxv(CONCAT17(-(SUB161(v41._0_16_,7) == 0xff),CONCAT16(-(SUB161(v41._0_16_,6) == 0xff),CONCAT15(-(SUB161(v41._0_16_,5) == 0xff),CONCAT14(-(SUB161(v41._0_16_,4) == 0xff),CONCAT13(-(SUB161(v41._0_16_,3) == 0xff),CONCAT12(-(SUB161(v41._0_16_,2) == 0xff),CONCAT11(-(SUB161(v41._0_16_,1) == 0xff),-(SUB161(v41._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
                  /* kuna: unstructured goto to label_102d52804 */ panic!("kuna: unstructured goto to label_102d52804");
                }
                if v73 != core::ptr::null_mut__ { // branch-flip
                  v22 = v19 as u64 & v22;
                  v40 = *((v14 as i64 + v22) as *mut i64);
                  v23 = CONCAT17(-(v40 < 0),CONCAT16(-((((v40 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v40 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v40 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v40 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v40 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v40 as u64) >> 8) as u8) < b'\0'),-((v40 as u8) < b'\0'))))))));
                }
                else {
                  __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCscXwbu1OqbOZ_8opencode20OpenCodeSubscriptionNtNtCshxvaOLs88l5_5alloc6string6StringEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1B_NtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECshdRJxU4jLHg_21delta_model_providers(&mut v14,1,&mut v18,1);
                  v22 = v19 as u64 & v22;
                  v40 = *((v14 as i64 + v22) as *mut i64);
                  v23 = CONCAT17(-(v40 < 0),CONCAT16(-((((v40 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v40 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v40 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v40 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v40 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v40 as u64) >> 8) as u8) < b'\0'),-((v40 as u8) < b'\0'))))))));
                }
                if v23 == 0 {
                  v40 = 8;
                  loop {
                    v22 = v22 + v40 & v19 as u64;
                    v21 = *((v14 as i64 + v22) as *mut i64);
                    v23 = CONCAT17(-(v21 < 0),CONCAT16(-((((v21 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v21 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v21 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v21 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v21 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v21 as u64) >> 8) as u8) < b'\0'),-((v21 as u8) < b'\0'))))))));
                    v40 += 8;
                    if !(v23 == 0) {
                      break;
                    }
                  }
                }
                v23 = (v23 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v23 & 0x5555555555555555) << 1;
                v23 = (v23 & 0xcccccccccccccccc) >> 2 | (v23 & 0x3333333333333333) << 2;
                v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                v23 = v22 + ((LZCOUNT(v23 >> 0x20 | v23 << 0x20) as u64) >> 3) & v19 as u64;
                v22 = *((v14 as i64 + v23) as *mut u8) as u64;
                if b'\0' <= *((v14 as i64 + v23) as *mut u8) {
                  v23 = *v14;
                  v23 = CONCAT17(-((v23 as i64) < 0),CONCAT16(-(((v23 >> 0x30) as u8) < b'\0'),CONCAT15(-(((v23 >> 0x28) as u8) < b'\0'),CONCAT14(-(((v23 >> 0x20) as u8) < b'\0'),CONCAT13(-(((v23 >> 0x18) as u8) < b'\0'),CONCAT12(-(((v23 >> 0x10) as u8) < b'\0'),CONCAT11(-(((v23 >> 8) as u8) < b'\0'),-((v23 as u8) < b'\0'))))))));
                  v23 = (v23 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v23 & 0x5555555555555555) << 1;
                  v23 = (v23 & 0xcccccccccccccccc) >> 2 | (v23 & 0x3333333333333333) << 2;
                  v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
                  v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
                  v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
                  v23 = (LZCOUNT(v23 >> 0x20 | v23 << 0x20) as u64) >> 3;
                  v22 = *((v14 as i64 + v23) as *mut u8) as u64;
                }
                *((v14 as i64 + v23) as *mut u8) = v43 >> 1;
                *((v14 as i64 + (v23 - 8 & v19 as u64) + 8) as *mut u8) = v43 >> 1;
                *(&mut v14[v23 * -4 + -4] as *mut u8) = v30 as u8;
                v14[v23 * -4 + -3] = v37;
                v14[v23 * -4 + -2] = v1;
                v14[v23 * -4 + -1] = v2;
                v73 = (v73 as i64 - (v22 & 1)) as *mut u64;
                v74 = (v74 as i64 + 1) as i64;
                /* kuna: unstructured goto to label_102d5264c */ panic!("kuna: unstructured goto to label_102d5264c");
              }
// label_102d527c4:
              v24 = (v23 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v23 >> 7 & 0xff00ff00ff00ff) << 8;
              v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
              if *(&mut v14[(v26 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v19 as u64) * -4 + -4] as *mut u8) as u32 == v30 as u32 {
                /* kuna: unstructured goto to label_102d52828 */ panic!("kuna: unstructured goto to label_102d52828");
              }
              v23 = v23 - 1 & v23;
            }
          }
          while v32 != 0 {
            v23 = v38;
            while v23 == 0 {
              v36 = &mut v34[1];
              v40 = *v34;
              v35 = (v35 as i64 + -0x100) as *mut i64;
              v38 = CONCAT17(-(0 <= v40),CONCAT16(-(b'\0' <= (((v40 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v40 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v40 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v40 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v40 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v40 as u64) >> 8) as u8)),-(b'\0' <= (v40 as u8))))))))) & 0x8080808080808080;
              v34 = v36;
              v23 = v38;
            }
            v23 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
            v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
            v23 = LZCOUNT(v23 >> 0x20 | v23 << 0x20) & 0x78;
            v40 = *((v35 as i64 + v23 * -4 + -0x18) as *mut i64);
            if v40 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v35 as i64 + v23 * -4 + -0x10) as *mut u64),v40,1);
            }
            v38 = v38 - 1 & v38;
            v32 -= 1;
          }
          /* kuna: unstructured goto to label_102d52930 */ panic!("kuna: unstructured goto to label_102d52930");
        }
// label_102d52930:
        if (v52 != core::ptr::null_mut__ && (v51 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v51,v50);
        }
        v17 = v19;
        v15._0_8_ = v14 as [u8; 8];
        v42._8_8_ = v74 as u64;
        v42._0_8_ = v73 as u64;
        v40 = CONCAT71(v76,v75);
        v69 = v14;
        v70 = v19;
        v71 = v73;
        v72 = v74 as i64;
        v31 += 1;
        v33 = v18;
        v34 = v48;
        if v31 == a2 {
          /* kuna: unstructured goto to label_102d52a3c */ panic!("kuna: unstructured goto to label_102d52a3c");
        }
      }
      if 2 <= (v19 as u64 & 3) - 2 && v19 as u64 & 3 != 0 {
        v17 = (v19 as i64 + -1) as *mut u64;
        v15[0] = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v17);
      }
      v17 = v70;
      v15._0_8_ = v69 as [u8; 8];
      v42._8_8_ = v72;
      v42._0_8_ = v71 as u64;
      v31 += 1;
      if !(v31 != a2) {
        break;
      }
    }
// label_102d52a3c:
  }
  else {
    s_107790160._0_8_ = v7;
    s_107790160._8_8_ = v8;
    s_107790160._16_8_ = v9;
    s_107790160._24_8_ = v10;
    dat_10966bb08 = v69;
    dat_10966bb10 = v70;
    dat_10966bb18 = v71;
    dat_10966bb20 = v72;
  }
  *a0 = v69 as i64;
  a0[1] = v70 as i64;
  a0[2] = v71 as i64;
  a0[3] = v72;
  a0[4] = v33 as i64;
  a0[5] = v40;
  return;
// label_102d52804:
  v40 += 8;
  v26 = v26 + v40 & v19 as u64;
  v41._0_8_ = *((v14 as i64 + v26) as *mut u64);
  v41._8_8_ = 0;
  v23 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v28),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v28),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v28),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v28),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v28),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v28),CONCAT11(-((v41._0_8_ >> 8) as u8 == v28),-(v41._0_8_ as u8 == v28)))))))) & 0x8080808080808080;
  if v23 != 0 {
    /* kuna: unstructured goto to label_102d527c4 */ panic!("kuna: unstructured goto to label_102d527c4");
  }
  /* kuna: unstructured goto to label_102d527f0 */ panic!("kuna: unstructured goto to label_102d527f0");
// label_102d52828:
  if v37 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v37,1);
  }
// label_102d5264c:
  if v32 == 0 {
    /* kuna: unstructured goto to label_102d52930 */ panic!("kuna: unstructured goto to label_102d52930");
  }
  /* kuna: unstructured goto to label_102d52650 */ panic!("kuna: unstructured goto to label_102d52650");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d52aac; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode23parse_discovered_models
// Demangled: delta_model_providers::opencode::parse_discovered_models
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode23parse_discovered_models(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: i32) // return-dupe x3
{
  let mut v1: *mut u8; // stack - 0x1e0 | x21 | x8 | x9
  let mut v2: [u8; 16]; // q0 | stack - 0xf0 | stack - 0xf8
  let mut v3: [u8; 16]; // q1 | stack - 0x120 | stack - 0xd0 | stack - 0xd8
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x168 | stack - 0x90 | stack - 0xd0 | stack - 0xd8
  let mut v5: [u8; 16]; // q0 | stack - 0x110 | stack - 0xc0 | stack - 0xc8
  let mut v6: i64; // q2 | stack - 0x180 | stack - 0xa8 | stack - 0xf0 | x8 | x9
  let mut v7: u64; // stack - 0xa0 | stack - 0xf8 | x25
  let mut v8: i64; // stack - 0xa8 | stack - 0xb0 | stack - 0xf0 | x20
  let mut v9: *mut u8; // stack - 0x1e0 | x21 | x8 | x9
  let mut v10: u64; // d2 | stack - 0x188 | stack - 0xa0 | stack - 0xb0 | stack - 0xd8 | stack - 0xf8 | x2 | x21 | x23 | x25 | x8
  let mut v11: [u8; 16]; // d0 | d1 | d2 | q0 | q1 | q2 | stack - 0x178 | stack - 0x180 | stack - 0x188 | stack - 0x88 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | stack - 0xf0 | stack - 0xf8 | w8 | x0 | x1 | x21 | x8 | x9
  let mut v12: i64; // stack - 0x1d0 | stack - 0xb0 | x8
  let mut v13: u64; // d2 | stack - 0x188 | stack - 0xb0 | stack - 0xf8 | x21
  let mut v14: u64; // stack - 0x140 | stack - 0xf8 | x1 | x8
  let mut v15: u64; // q0 | stack - 0x128 | stack - 0xe0
  let mut v16: u8; // stack - 0x61
  let mut v17: *mut u64; // x0 | x21
  let mut v18: u64; // d2 | stack - 0x158 | stack - 0x1d8 | stack - 0x80 | stack - 0xc8 | x0 | x24 | x8
  let mut v19: i64; // d2 | stack - 0x188 | stack - 0xb0 | stack - 0xf8 | x21 | x8 | x9
  let mut v20: *mut u64; // x19
  let mut v21: u64; // stack - 0xe8 | x26
  let mut v22: u64; // stack - 0x1d8 | x24
  let mut v23: u64; // stack - 0x1c8 | stack - 0xa8 | x0
  let mut v24: u64; // d0 | stack - 0x1c0 | stack - 0xa0
  let mut v25: u64; // q0 | stack - 0x1b8 | stack - 0x98
  let mut v26: [u8; 16]; // q1 | stack - 0x1b0 | stack - 0x90
  let mut v27: u64; // stack - 0x190 | stack - 0x70 | x9
  let mut v28: u64; // q2 | stack - 0x180 | stack - 0xa8 | stack - 0xf0 | x8 | x9
  let mut v29: u64; // d0 | d1 | q0 | stack - 0x178 | stack - 0xa0 | stack - 0xe8
  let mut v30: u64; // q0 | q1 | stack - 0x170 | stack - 0x98 | stack - 0xa0 | stack - 0xe0 | x8
  let mut v31: [u8; 16]; // d1 | d2 | q0 | q1 | q2 | stack - 0x150 | stack - 0x158 | stack - 0x78 | stack - 0x80 | stack - 0xc8 | x8
  let mut v32: u64; // q2 | stack - 0x148 | stack - 0x70 | x8 | x9
  let mut v33: u64; // stack - 0x138 | stack - 0xf0 | x0
  let mut v34: u64; // d0 | stack - 0x130 | stack - 0xe8
  let mut v35: u64; // stack - 0x100 | stack - 0xb8 | x9
  let mut v36: i64; // q2 | stack - 0x180 | stack - 0xa8 | stack - 0xb0 | stack - 0xd0 | stack - 0xf0 | x0 | x20 | x22 | x3 | x8
  let mut v37: u64; // d0 | d1 | stack - 0x178 | stack - 0xa0 | stack - 0xe8 | x26 | x8
  let mut v38: u64; // q0 | q1 | stack - 0x170 | stack - 0x98 | stack - 0xe0
  let mut v39: u64; // stack - 0xd8 | stack - 0xf8 | x2 | x23
  let mut v40: u64; // stack - 0xd0 | stack - 0xf0 | x22 | x3
  let mut v41: u64; // d2 | stack - 0x158 | stack - 0x80 | stack - 0xc8 | x8
  let mut v42: u64; // stack - 0xc0
  let mut v43: u64; // stack - 0xb8 | x9
  let mut v44: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x170 | stack - 0x178 | stack - 0x98 | stack - 0xa0 | stack - 0xe0 | stack - 0xe8 | x8
  let mut v45: u64; // q0 | q1 | stack - 0x170 | stack - 0x98 | stack - 0xa0 | stack - 0xe0 | x8
  let mut v46: [u8; 16]; // q0 | q1 | stack - 0x168 | stack - 0x88 | stack - 0x90 | stack - 0xa8 | stack - 0xb0 | x0 | x1
  let mut v47: u64; // d1 | d2 | stack - 0x158 | stack - 0x80 | stack - 0xc8 | x8
  let mut v48: u64; // d2 | q1 | q2 | stack - 0x150 | stack - 0x78
  let mut v49: u64; // q2 | stack - 0x148 | stack - 0x70 | x8 | x9
  
  v11._8_8_ = a2;
  v11._0_8_ = a1;
  v44 = 0;
  v45 = 0;
  v46._8_8_ = a2;
  v46._0_8_ = a1;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCshdRJxU4jLHg_21delta_model_providers8opencode23AvailableModelsResponseEB17_(&mut v10,v11);
  v8 = v36;
  v7 = v10;
  if v10 == 0xffffffffffffffff {
    v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCshdRJxU4jLHg_21delta_model_providers(v36);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v18;
    return;
  }
  v21 = v37;
  v1 = _opencode_goOpenCode_ZenOpenCode_Gozengo_local_share_opencode_auth_json_config_opencode_auth_jsonopencode_auth_jsonx_goog_api_key_;
  if a5 == 0 {
    v1 = _opencode_;
  }
  v18 = 0xb;
  if a5 == 0 {
    v18 = 8;
  }
  v37 = 0;
  v38 = 0;
  v9 = v1;
  v22 = v18;
  v10 = a3;
  v36 = a4;
  v39 = a3;
  v40 = a4;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECshdRJxU4jLHg_21delta_model_providers(v11,&mut v10);
  if v11._0_8_ == -1 {
    v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCshdRJxU4jLHg_21delta_model_providers(v11._8_8_);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v18;
    /* kuna: unstructured goto to label_102d52e78 */ panic!("kuna: unstructured goto to label_102d52e78");
  }
  v24 = v44;
  v25 = v45;
  v26._0_16_ = v46._0_16_;
  v27 = v49;
  v12 = v11._0_8_;
  v23 = v11._8_8_;
  v17 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(v1,v18,&mut v12) as *mut u64;
  if v17 == core::ptr::null_mut__ {
    v11._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers as u64;
    v11._0_8_ = &mut v9 as u64;
    v18 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10939f163,v11);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v18;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v12);
    /* kuna: unstructured goto to label_102d52e78 */ panic!("kuna: unstructured goto to label_102d52e78");
  }
  v19 = *v17 ^ 0x8000000000000000;
  if 0 <= (*v17 as i64) {
    v19 = 5;
  }
  if 3 <= v19 { // branch-flip
    if v19 == 3 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11 as u64 | 8,&mut v17[1]);
      v13 = 0x8000000000000003;
      /* kuna: unstructured goto to label_102d52c1c */ panic!("kuna: unstructured goto to label_102d52c1c");
    }
    if v19 == 4 {
      __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(v11 as u64 | 8,v17[2],v17[3]);
      v13 = 0x8000000000000004;
      /* kuna: unstructured goto to label_102d52c1c */ panic!("kuna: unstructured goto to label_102d52c1c");
    }
    v39 = SUB168(dat_10966f3f0,8);
    v38 = SUB168(dat_10966f3f0,0);
    v41 = SUB168(dat_10966f400,8);
    v40 = SUB168(dat_10966f400,0);
    v10 = 0;
    v36 = 8;
    v37 = 0;
    __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCshdRJxU4jLHg_21delta_model_providers(&mut v10,v17);
    v29 = v37;
    v30 = v38;
    v4._8_8_ = v40;
    v4._0_8_ = v39;
    v11._8_8_ = v36;
    v11._0_8_ = v10;
    v48 = v17[7];
    v32 = v17[8];
    v31._8_8_ = v48;
    v31._0_8_ = v41;
    v28 = v36;
    v19 = v10;
    v18 = v41;
    v6 = v36;
    v49 = v32;
    v47 = v41;
    v13 = v10;
    v46._0_16_ = v4._0_16_;
    v45 = v38;
    if (v10 as i64) <= -1 {
      /* kuna: unstructured goto to label_102d52e18 */ panic!("kuna: unstructured goto to label_102d52e18");
    }
// label_102d52db0:
    v46._0_16_ = v4._0_16_;
    v47 = v31._0_8_;
    v48 = v31._8_8_;
    v49 = v32;
    v11._8_8_ = v28;
    v11._0_8_ = v19;
    v44 = v29;
    v45 = v30;
    v13 = v19;
    __RINvXs1_NtNtCsiplOEWqr4uH_10serde_json5value2deINtNtBa_3map3MapNtNtCshxvaOLs88l5_5alloc6string6StringNtB8_5ValueENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCshdRJxU4jLHg_21delta_model_providers8opencodes0_1__NtB2W_19RichCatalogProviderNtB1P_11Deserialize11deserialize9___VisitorEB2Y_(&mut v10,v11);
  }
  else {
    if v19 != 0 { // branch-flip
      if v19 != 1 { // branch-flip
        v44 = v17[2];
        v11._8_8_ = v17[1];
        v13 = 0x8000000000000002;
      }
      else {
        v11[8] = *(&mut v17[1] as *mut u8);
        v13 = 0x8000000000000001;
      }
    }
    else {
      v13 = 0x8000000000000000;
    }
// label_102d52c1c:
    v31._8_8_ = v48;
    v31._0_8_ = v47;
    v18 = v47;
    v6 = v11._8_8_;
    v32 = v49;
    v28 = v11._8_8_;
    v19 = v13;
    v4._0_16_ = v46._0_16_;
    v29 = v44;
    v30 = v45;
// label_102d52e18:
    if v19 & 0x7fffffffffffffff != 4 { // branch-flip
      if v19 & 0x7fffffffffffffff == 5 {
        /* kuna: unstructured goto to label_102d52db0 */ panic!("kuna: unstructured goto to label_102d52db0");
      }
      v13 = v19;
      v44 = v29;
      v45 = v30;
      v36 = __RINvMsm_NtNtCsiplOEWqr4uH_10serde_json5value2deNtB8_5Value12invalid_typeNtNtBa_5error5ErrorECshdRJxU4jLHg_21delta_model_providers(&mut v13,&mut v16,0x10966ccb8);
      v10 = 0xfffffffffffffffe;
      v19 = v13;
    }
    else {
      v11._8_8_ = v29;
      v11._0_8_ = v6;
      v28 = v6;
      v32 = v49;
      v47 = v18;
      v44 = v30;
      __RINvNtNtCsiplOEWqr4uH_10serde_json5value2de11visit_arrayNtNvXNvNtCshdRJxU4jLHg_21delta_model_providers8opencodes0_1__NtBZ_19RichCatalogProviderNtNtCslyhr8wrNgdB_10serde_core2de11Deserialize11deserialize9___VisitorEB11_(&mut v10,v11);
    }
  }
  if (v19 <= -1 && (v19 != 0x8000000000000004)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v13);
  }
  if v10 != 0xfffffffffffffffe {
    v3._8_8_ = v40;
    v3._0_8_ = v39;
    v34 = v37;
    v15 = v38;
    v5._8_8_ = v42;
    v5._0_8_ = v41;
    v35 = v43;
    v14 = v10;
    v33 = v36;
    v44 = CONCAT88(v8 + v21 * 0x18,v7);
    v46._8_8_ = &mut v15 as u64;
    v46._0_8_ = &mut v14 as u64;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCshdRJxU4jLHg_21delta_model_providers8opencode15DiscoveredModelEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB4_9into_iter8IntoIterNtB13_14AvailableModelENCNvB13_23parse_discovered_modelss_0EE9from_iterB15_(&mut v10,v11);
    if (v21 != 0 && (v37 == 0)) {
      v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECshdRJxU4jLHg_21delta_model_providers(_OpenCode_model_metadata_did_not_contain_any_Delta_compatible_models_,0x43);
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      *(&mut (*a0)[8] as *mut u64) = v18;
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCshdRJxU4jLHg_21delta_model_providers8opencode15DiscoveredModelENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v10);
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v10 * 0x88,8);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCshdRJxU4jLHg_21delta_model_providers8opencode19RichCatalogProviderEBF_(&mut v14);
    }
    else {
      v2._8_8_ = v36;
      v2._0_8_ = v10;
      *a0 = v2._0_16_;
      *(a0[1] as *mut u64) = v37;
      if (v14 != 0xffffffffffffffff && (v14 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v14,1);
      }
      __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCshdRJxU4jLHg_21delta_model_providers8opencode16RichCatalogModelEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1v_(&mut v15);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v12);
    return;
  }
  v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCshdRJxU4jLHg_21delta_model_providers(v36);
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut u64) = v18;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v12);
// label_102d52e78:
  if v21 != 0 {
    v20 = (v8 + 8) as *mut u64;
    loop {
      if v20[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v20,v20[-1],1);
      }
      v20 = &mut v20[3];
      v21 -= 1;
      if !(v21 != 0) {
        break;
      }
    }
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7 * 0x18,8);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d52f28; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode25opencode_completion_error
// Demangled: delta_model_providers::opencode::opencode_completion_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode25opencode_completion_error(mut a0: *mut u64, mut a1: i32, mut a2: *mut u64) // ternary
{
  let mut v1: u8; // w8
  let mut v2: u16; // w22 | w8
  let mut v3: u64; // stack - 0x78 | x21
  let mut v4: u64; // stack - 0x70 | x22
  let mut v5: i64; // stack - 0x80 | x20
  let mut v6: u64; // stack - 0x88 | x22 | x8
  let mut v7: *mut i64; // stack - 0x68 | x8
  let mut v8: u8; // stack - 0x41
  let mut v9: *mut u8; // x0
  let mut v10: *mut [u8; 16]; // x8
  let mut v11: u64; // d0 | q0 | stack - 0x88 | stack - 0x90 | x0 | x10 | x22 | x8 | x9
  let mut v12: u64; // d1 | q0 | x20 | x8
  let mut v13: i64; // stack - 0x80 | tmp_ldxn | x20 | x8 | x9
  let mut v14: u64; // q1 | x9
  let mut v15: *mut i64; // x8 | x9
  let mut v16: u32; // w21
  let mut v17: bool; // w22
  let mut v18: [u8; 16]; // q0 | stack - 0xa0
  let mut v19: u64; // d0 | stack - 0xa0
  let mut v20: u64; // q0 | stack - 0x98
  let mut v21: u64; // stack - 0x78 | x21
  let mut v22: u64; // stack - 0x70 | x22
  let mut v23: *mut u8; // stack - 0x60 | x0
  let mut v24: u64; // stack - 0x58
  let mut v25: u64; // stack - 0x50 | stack - 0x88 | x22
  
  v10 = if a1 != 0 { 0x10966c148 as *mut [u8; 16] } else { 0x10966c130 as *mut [u8; 16] }; // branch-flip
  v18 = *v10;
  v11 = *(v10[1] as *mut u64);
  v12 = *a2;
  v13 = v12 - 0xf;
  if v12 <= 0xe {
    v13 = 2;
  }
  if v13 == 2 {
    if (0x12 <= a2[4] && (v15 = a2[3] as *mut i64, (*v15 == 0x656d796170206f4e && v15[1] == 0x6f6874656d20746e) && *(&mut v15[2] as *mut i16) == 0x2e64)) {
      v17 = 0;
      v2 = *(&mut a2[0xd] as *mut u16);
      v12 = a2[6];
      a0[5] = a2[5];
      a0[6] = v12;
      v12 = a2[8];
      a0[7] = a2[7];
      a0[8] = v12;
      v12 = a2[3];
      a0[2] = a2[2];
      a0[3] = v12;
      a0[4] = a2[4];
      a0[0xc] = v11;
      v16 = *(&mut a2[9] as *mut u32);
      *(&mut a0[0xd] as *mut u16) = v2;
      *(&mut a0[10] as *mut [u8; 16]) = v18;
      *(&mut a0[9] as *mut u32) = v16;
      *a0 = 7;
      v1 = *(&mut a2[10] as *mut u8);
      /* kuna: unstructured goto to label_102d531d4 */ panic!("kuna: unstructured goto to label_102d531d4");
    }
    v13 = v12 - (v12 != 0);
    v19 = SUB168(v18,0);
    v20 = SUB168(v18,8);
    if v13 != 2 { // branch-flip
      if v13 != 3 {
        /* kuna: unstructured goto to label_102d53124 */ panic!("kuna: unstructured goto to label_102d53124");
      }
      v2 = *(&mut a2[0xd] as *mut u16);
      v12 = a2[8];
      v16 = *(&mut a2[9] as *mut u32);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b,1) as *mut u8;
      if v9 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d53414 */ panic!("kuna: unstructured goto to label_102d53414");
      }
      *(v9 as *mut u64) = s_107e5d011._0_8_;
      *(&mut v9[8] as *mut u64) = s_107e5d011._8_8_;
      *(&mut v9[0x10] as *mut u64) = s_107e5d011._16_8_;
      *(&mut v9[0x18] as *mut u64) = CONCAT53(s_107e5d011._27_5_,s_107e5d011._24_3_);
      *(&mut v9[0x1b] as *mut u64) = CONCAT35(s_107e5d011._32_3_,s_107e5d011._27_5_);
      *(&mut v9[0x23] as *mut u64) = s_107e5d011._35_8_;
      a0[10] = v19;
      a0[0xb] = v20;
      a0[0xc] = v11;
      *(&mut a0[0xd] as *mut u16) = v2;
      *(&mut a0[5] as *mut [u8; 16]) = *(&mut a2[5] as *mut [u8; 16]);
      a0[7] = a2[7];
      v14 = 0x2b;
      a0[2] = 0x2b;
      a0[3] = v9 as u64;
      v11 = 4;
    }
    else {
      v2 = *(&mut a2[0xd] as *mut u16);
      v12 = a2[8];
      v16 = *(&mut a2[9] as *mut u32);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1) as *mut u8;
      if v9 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d53408 */ panic!("kuna: unstructured goto to label_102d53408");
      }
      *(v9 as *mut u64) = s_107e5cdf0._166_8_;
      *(&mut v9[8] as *mut u64) = CONCAT62(s_107e5cdf0._176_6_,s_107e5cdf0._174_2_);
      *(&mut v9[10] as *mut u64) = CONCAT26(s_107e5cdf0._182_2_,s_107e5cdf0._176_6_);
      *(&mut v9[0x12] as *mut u64) = s_107e5cdf0._184_8_;
      a0[10] = v19;
      a0[0xb] = v20;
      a0[0xc] = v11;
      *(&mut a0[0xd] as *mut u16) = v2;
      *(&mut a0[5] as *mut [u8; 16]) = *(&mut a2[5] as *mut [u8; 16]);
      a0[7] = a2[7];
      v14 = 0x1a;
      a0[2] = 0x1a;
      a0[3] = v9 as u64;
      v11 = 3;
    }
    v17 = 1;
    a0[4] = v14;
    a0[8] = v12;
    *(&mut a0[9] as *mut u32) = v16;
    *a0 = v11;
    v1 = *(&mut a2[10] as *mut u8);
// label_102d531d4:
    if 0x19 <= v1 {
      v15 = a2[0xb] as *mut i64;
      v13 = *v15;
      *v15 = v13 + -1;
      LORelease();
      if v13 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[0xb]);
      }
    }
    if (v17 && (a2[2] != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[3],a2[2],1); // tail-call
      return;
    }
    return;
  }
  if v13 != 10 {
// label_102d53124:
    v11 = a2[9];
    v12 = a2[10];
    v14 = a2[0xb];
    a0[8] = a2[8];
    a0[9] = v11;
    a0[10] = v12;
    a0[0xb] = v14;
    v11 = a2[0xd];
    a0[0xc] = a2[0xc];
    a0[0xd] = v11;
    v11 = a2[1];
    v12 = a2[2];
    v14 = a2[3];
    *a0 = *a2;
    a0[1] = v11;
    a0[2] = v12;
    a0[3] = v14;
    v14 = a2[5];
    v11 = a2[6];
    v12 = a2[7];
    a0[4] = a2[4];
    a0[5] = v14;
    a0[6] = v11;
    a0[7] = v12;
    return;
  }
  v6 = a2[1];
  v5 = 0;
  v21 = 1;
  v22 = 0;
  v24 = 0x60000020;
  v7 = &mut v5;
  v23 = 0x10966c3c8 as *mut u8;
  if __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v6,&mut v7) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_DisplayThis_provider_does_not_support_custom_models__,0x37,&mut v8,0x10966c060,0x10966c3f8);
// label_102d53408:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1a);
  }
  else {
    v4 = v22;
    v3 = v21;
    v13 = v5;
    if (__RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107e5d280,0x10,v21,v22) & 1 != 0 || (__RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107e5d290,0x10,v3,v4) & 1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1) as *mut u8;
      if v9 != core::ptr::null_mut__ {
        *(v9 as *mut u64) = s_107e5cdf0._166_8_;
        *(&mut v9[8] as *mut u64) = CONCAT62(s_107e5cdf0._176_6_,s_107e5cdf0._174_2_);
        *(&mut v9[10] as *mut u64) = CONCAT26(s_107e5cdf0._182_2_,s_107e5cdf0._176_6_);
        *(&mut v9[0x12] as *mut u64) = s_107e5cdf0._184_8_;
        v12 = 3;
        v14 = 0x1a;
// label_102d53248:
        *(&mut a0[10] as *mut [u8; 16]) = v18;
        a0[0xc] = v11;
        *(&mut a0[0xd] as *mut u16) = 0;
        a0[2] = v14;
        a0[3] = v9 as u64;
        a0[4] = v14;
        a0[5] = 0xffffffffffffffff;
        *(&mut a0[9] as *mut u32) = 0xffffffff;
        *a0 = v12;
        if v13 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13,1);
        }
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
        return;
      }
      /* kuna: unstructured goto to label_102d53408 */ panic!("kuna: unstructured goto to label_102d53408");
    }
    if (__RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(0x107e5d2a0,0x10,v3,v4) & 1 == 0 && (__RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(_403_ForbiddenOpenCode_couldn_t_complete_this_request__,0xd,v3,v4) & 1 == 0)) {
      v11 = v6;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1) as *mut u8;
      if v9 != core::ptr::null_mut__ {
        *(v9 as *mut [u8; 16]) = s_107e5d011._56_16_;
        *(&mut v9[0x10] as *mut [u8; 16]) = s_107e5d011._72_16_;
        *(&mut v9[0x20] as *mut u64) = s_107e5d011._88_8_;
        v7 = 0x28 as *mut i64;
        v23 = v9;
        v24 = 0x28;
        v25 = v11;
        v11 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCshdRJxU4jLHg_21delta_model_providers(&mut v7);
        *a0 = 0x19;
        a0[1] = v11;
        if v13 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v13,1);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2b,1) as *mut u8;
    if v9 != core::ptr::null_mut__ {
      *(v9 as *mut u64) = s_107e5d011._0_8_;
      *(&mut v9[8] as *mut u64) = s_107e5d011._8_8_;
      *(&mut v9[0x10] as *mut u64) = s_107e5d011._16_8_;
      *(&mut v9[0x18] as *mut u64) = CONCAT53(s_107e5d011._27_5_,s_107e5d011._24_3_);
      *(&mut v9[0x1b] as *mut u64) = CONCAT35(s_107e5d011._32_3_,s_107e5d011._27_5_);
      *(&mut v9[0x23] as *mut u64) = s_107e5d011._35_8_;
      v12 = 4;
      v14 = 0x2b;
      /* kuna: unstructured goto to label_102d53248 */ panic!("kuna: unstructured goto to label_102d53248");
    }
  }
// label_102d53414:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2b);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d5342c; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode26normalize_reasoning_effort
// Demangled: delta_model_providers::opencode::normalize_reasoning_effort
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode26normalize_reasoning_effort() -> u32
{
  let mut v1: bool; // tmpzr | zr
  let mut v2: *mut (); // x0 | x21
  let mut v3: *mut i32; // x0 | x20
  let mut v4: u64; // x1 | x19
  let mut v5: u64; // x8
  let mut v6: *mut u8; // x10 | x8
  let mut v7: *mut u8; // x10 | x8
  let mut v8: i64; // x9
  let mut v9: *mut u64; // x10
  let mut v10: *mut u64; // x10
  let mut v11: u32; // w21 | w8
  let mut v12: u64; // d3 | x22
  let mut v13: u8; // h3 | w10
  let mut v14: u8; // s3
  let mut v15: u8; // s3
  let mut v16: u8; // d3
  let mut v17: u8; // d3
  let mut v18: u8; // d3
  let mut v19: u8; // d3
  let mut v20: u64; // d4 | x10 | x11 | x8
  let mut v21: [u8; 16]; // x1:x0
  
  v21 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers();
  v4 = SUB168(v21,8);
  v2 = SUB168(v21,0);
  if 0 <= (v4 as i64) {
    /* kuna: unstructured goto to label_102d53458 */ panic!("kuna: unstructured goto to label_102d53458");
  }
  v12 = 0;
  loop {
    v2 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v12,v4) as *mut ();
// label_102d53458:
    if v4 == 0 {
      return 0xff;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = 1;
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1) as *mut i32;
    if !(v3 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v3,v2,v4);
  if 8 <= v4 { // branch-flip
    if 0x40 <= v4 { // branch-flip
      v5 = v4 & 0x7fffffffffffffc0;
      v20 = v4 & 0x7fffffffffffffc0;
      v6 = &mut v3[8] as *mut u8;
      loop {
        v6[-0x20] = -(((v6[-0x20] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x20];
        v6[-0x1f] = -(((v6[-0x1f] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1f];
        v6[-0x1e] = -(((v6[-0x1e] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1e];
        v6[-0x1d] = -(((v6[-0x1d] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1d];
        v6[-0x1c] = -(((v6[-0x1c] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1c];
        v6[-0x1b] = -(((v6[-0x1b] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1b];
        v6[-0x1a] = -(((v6[-0x1a] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x1a];
        v6[-0x19] = -(((v6[-0x19] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x19];
        v6[-0x18] = -(((v6[-0x18] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x18];
        v6[-0x17] = -(((v6[-0x17] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x17];
        v6[-0x16] = -(((v6[-0x16] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x16];
        v6[-0x15] = -(((v6[-0x15] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x15];
        v6[-0x14] = -(((v6[-0x14] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x14];
        v6[-0x13] = -(((v6[-0x13] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x13];
        v6[-0x12] = -(((v6[-0x12] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x12];
        v6[-0x11] = -(((v6[-0x11] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x11];
        v6[-0x10] = -(((v6[-0x10] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0x10];
        v6[-0xf] = -(((v6[-0xf] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0xf];
        v6[-0xe] = -(((v6[-0xe] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0xe];
        v6[-0xd] = -(((v6[-0xd] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0xd];
        v6[-0xc] = -(((v6[-0xc] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0xc];
        v6[-0xb] = -(((v6[-0xb] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-0xb];
        v6[-10] = -(((v6[-10] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-10];
        v6[-9] = -(((v6[-9] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-9];
        v6[-8] = -(((v6[-8] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-8];
        v6[-7] = -(((v6[-7] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-7];
        v6[-6] = -(((v6[-6] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-6];
        v6[-5] = -(((v6[-5] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-5];
        v6[-4] = -(((v6[-4] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-4];
        v6[-3] = -(((v6[-3] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-3];
        v6[-2] = -(((v6[-2] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-2];
        v6[-1] = -(((v6[-1] + 0xbf) as u8) < 0x1a) & 0x20 | v6[-1];
        v7 = &mut v6[0x40];
        *v6 = -(((*v6 + 0xbf) as u8) < 0x1a) & 0x20 | *v6;
        v6[1] = -(((v6[1] + 0xbf) as u8) < 0x1a) & 0x20 | v6[1];
        v6[2] = -(((v6[2] + 0xbf) as u8) < 0x1a) & 0x20 | v6[2];
        v6[3] = -(((v6[3] + 0xbf) as u8) < 0x1a) & 0x20 | v6[3];
        v6[4] = -(((v6[4] + 0xbf) as u8) < 0x1a) & 0x20 | v6[4];
        v6[5] = -(((v6[5] + 0xbf) as u8) < 0x1a) & 0x20 | v6[5];
        v6[6] = -(((v6[6] + 0xbf) as u8) < 0x1a) & 0x20 | v6[6];
        v6[7] = -(((v6[7] + 0xbf) as u8) < 0x1a) & 0x20 | v6[7];
        v6[8] = -(((v6[8] + 0xbf) as u8) < 0x1a) & 0x20 | v6[8];
        v6[9] = -(((v6[9] + 0xbf) as u8) < 0x1a) & 0x20 | v6[9];
        v6[10] = -(((v6[10] + 0xbf) as u8) < 0x1a) & 0x20 | v6[10];
        v6[0xb] = -(((v6[0xb] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0xb];
        v6[0xc] = -(((v6[0xc] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0xc];
        v6[0xd] = -(((v6[0xd] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0xd];
        v6[0xe] = -(((v6[0xe] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0xe];
        v6[0xf] = -(((v6[0xf] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0xf];
        v6[0x10] = -(((v6[0x10] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x10];
        v6[0x11] = -(((v6[0x11] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x11];
        v6[0x12] = -(((v6[0x12] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x12];
        v6[0x13] = -(((v6[0x13] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x13];
        v6[0x14] = -(((v6[0x14] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x14];
        v6[0x15] = -(((v6[0x15] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x15];
        v6[0x16] = -(((v6[0x16] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x16];
        v6[0x17] = -(((v6[0x17] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x17];
        v6[0x18] = -(((v6[0x18] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x18];
        v6[0x19] = -(((v6[0x19] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x19];
        v6[0x1a] = -(((v6[0x1a] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1a];
        v6[0x1b] = -(((v6[0x1b] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1b];
        v6[0x1c] = -(((v6[0x1c] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1c];
        v6[0x1d] = -(((v6[0x1d] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1d];
        v6[0x1e] = -(((v6[0x1e] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1e];
        v6[0x1f] = -(((v6[0x1f] + 0xbf) as u8) < 0x1a) & 0x20 | v6[0x1f];
        v20 -= 0x40;
        v6 = v7;
        if !(v20 != 0) {
          break;
        }
      }
      if v4 != v5 {
        v20 = v5;
        if v4 & 0x38 == 0 {
          /* kuna: unstructured goto to label_102d53584 */ panic!("kuna: unstructured goto to label_102d53584");
        }
        /* kuna: unstructured goto to label_102d53540 */ panic!("kuna: unstructured goto to label_102d53540");
      }
    }
    else {
      v20 = 0;
// label_102d53540:
      v5 = v4 & 0x7ffffffffffffff8;
      v8 = v20 - v5;
      v9 = (v3 as i64 + v20) as *mut u64;
      loop {
        v12 = *v9;
        v13 = ((v12 as u64) >> 8) as u8;
        v14 = ((v12 as u64) >> 0x10) as u8;
        v15 = ((v12 as u64) >> 0x18) as u8;
        v16 = ((v12 as u64) >> 0x20) as u8;
        v17 = ((v12 as u64) >> 0x28) as u8;
        v18 = ((v12 as u64) >> 0x30) as u8;
        v19 = ((v12 as u64) >> 0x38) as u8;
        v20 = CONCAT17(-(((v19 + 0xbf) as u8) < 0x1a),CONCAT16(-(((v18 + 0xbf) as u8) < 0x1a),CONCAT15(-(((v17 + 0xbf) as u8) < 0x1a),CONCAT14(-(((v16 + 0xbf) as u8) < 0x1a),CONCAT13(-(((v15 + 0xbf) as u8) < 0x1a),CONCAT12(-(((v14 + 0xbf) as u8) < 0x1a),CONCAT11(-(((v13 + 0xbf) as u8) < 0x1a),-(((v12 as u8 + 0xbf) as u8) < 0x1a)))))))) & 0x2020202020202020;
        v10 = &mut v9[1];
        *v9 = CONCAT17((v20 >> 0x38) as u8 | v19,CONCAT16((v20 >> 0x30) as u8 | v18,CONCAT15((v20 >> 0x28) as u8 | v17,CONCAT14((v20 >> 0x20) as u8 | v16,CONCAT13((v20 >> 0x18) as u8 | v15,CONCAT12((v20 >> 0x10) as u8 | v14,CONCAT11((v20 >> 8) as u8 | v13,v20 as u8 | v12 as u8)))))));
        v8 += 8;
        v9 = v10;
        if !(v8 != 0) {
          break;
        }
      }
      if v4 != v5 {
        /* kuna: unstructured goto to label_102d53584 */ panic!("kuna: unstructured goto to label_102d53584");
      }
    }
  }
  else {
    v5 = 0;
// label_102d53584:
    v8 = v4 - v5;
    v6 = (v3 as i64 + v5) as *mut u8;
    loop {
      v13 = 0x20;
      if 0x1a <= *v6 as u32 - 0x41 {
        v13 = 0;
      }
      v7 = &mut v6[1];
      *v6 = v13 | *v6;
      v8 -= 1;
      v6 = v7;
      if !(v8 != 0) {
        break;
      }
    }
  }
  v11 = 0xff;
  if 5 <= (v4 as i64) { // branch-flip
    if v4 != 5 { // branch-flip
      if v4 != 6 {
        if v4 == 7 {
          v11 = 1;
          if *v3 != 0x696e696d || *((v3 as i64 + 3) as *mut i32) != 0x6c616d69 {
            v11 = 0xffffffff;
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v4,1); // return-dupe
        return v11;
      }
      v1 = *v3 == 0x6964656d && *(&mut v3[1] as *mut i16) == 0x6d75;
      v11 = 3;
    }
    else {
      v1 = *v3 == 0x67696878 && *(&mut v3[1] as *mut u8) == b'h';
      v11 = 5;
    }
  }
  else if v4 != 3 { // branch-flip
    if v4 != 4 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v4,1);
      return v11;
    }
    if *v3 == 0x656e6f6e {
      v11 = 0;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v4,1);
      return v11;
    }
    v1 = *v3 == 0x68676968;
    v11 = 4;
  }
  else {
    if *(v3 as *mut i16) == 0x6f6c && *((v3 as i64 + 2) as *mut u8) == b'w' {
      v11 = 2;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v4,1);
      return v11;
    }
    v1 = *(v3 as *mut i16) == 0x616d && *((v3 as i64 + 2) as *mut u8) == b'x';
    v11 = 6;
  }
  if !v1 {
    v11 = 0xffffffff;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v4,1);
  return v11;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d53710; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode31prepare_tool_thought_signatures
// Demangled: delta_model_providers::opencode::prepare_tool_thought_signatures
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers8opencode31prepare_tool_thought_signatures(mut a0: *mut (), mut a1: i64) // return-dupe
{
  let mut v1: *mut i64; // x19
  let mut v2: i64; // x8
  let mut v3: u64; // x28
  let mut v4: *mut i64; // x19
  let mut v5: *mut i64; // stack - 0x70 | x0
  let mut v6: i64; // x1
  let mut v7: u64; // x1 | x8
  let mut v8: *mut i64; // x19
  let mut v9: *mut i64; // stack - 0x70 | x0 | x21 | x24
  let mut v10: *mut i64; // stack - 0x70 | x0 | x21 | x24
  let mut v11: u64; // x22 | x26
  let mut v12: i64; // x22 | x26
  let mut v13: u64; // x22 | x23 | x26
  let mut v14: *mut (); // stack - 0x68 | x25
  let mut v15: u64; // x25
  let mut v16: u64; // x22 | x23 | x26
  let mut v17: [u8; 16]; // x1:x0
  let mut v18: *mut i64; // stack - 0x70 | x0 | x21
  
  if a1 == 0 {
    return;
  }
  v14 = (a0 as i64 + a1 * 0x28) as *mut ();
  loop {
    v1 = *((a0 as i64 + 8) as *mut *mut i64);
    v2 = *((a0 as i64 + 0x10) as *mut i64);
    a0 = (a0 as i64 + 0x28) as *mut ();
    v4 = v1;
    while  {
      v8 = v4;
      v8 != &mut v1[v2 * 0x14]
    } {
      v4 = &mut v8[0x14];
      if 0 <= *v8 {
        v11 = v8[3];
        v10 = v8[4] as *mut i64;
        v13 = v8[5];
        v8[3] = -1;
        v8[4] = v9 as i64;
        v8[5] = v16;
        v12 = v11;
        if v11 != 0xffffffffffffffff {
          v3 = v13 - 0x15;
          v9 = v10;
          v16 = v13;
          if (0x15 <= v13 && ((*v10 == 0x706f2d61746c6564 && v10[1] == 0x6d2d65646f636e65) && *((v10 as i64 + 0xd) as *mut i64) == 0x3a6c65646f6d2d65)) {
            v15 = 0;
            loop {
              if 0x10 <= v3 - v15 { // branch-flip
                v17 = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,v10 as i64 + v15 + 0x15,v3 - v15);
                v7 = SUB168(v17,8);
                if SUB168(v17,0) != 1 {
                  break;
                }
              }
              else {
                v7 = 0;
                if v3 == v15 {
                  break;
                }
                while *((v10 as i64 + v7 + v15 + 0x15) as *mut u8) != b'\n' {
                  v7 += 1;
                  if v3 - v15 == v7 {
                    /* kuna: unstructured goto to label_102d53928 */ panic!("kuna: unstructured goto to label_102d53928");
                  }
                }
              }
              v7 += v15;
              v15 = v7 + 1;
              if (v7 < v3 && (*((v10 as i64 + v7 + 0x15) as *mut u8) == b'\n')) {
                v12 = v3 - v15;
                if v12 < 0 {
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v18);
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
                }
                if v12 != 0 { // branch-flip
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(1);
                  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut i64;
                  if v5 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12);
                  }
                  v18 = v5;
                }
                else {
                  v18 = 0x1 as *mut i64;
                  v5 = v18;
                }
                if v3 != v15 {
                  memcpy(v5,(v10 as i64 + v7 + 0x16) as *mut (),v12);
                  v18 = v5;
                }
                if v11 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v11,1);
                }
                v6 = v8[3];
                v9 = v18;
                v10 = v18;
                v11 = v12;
                v16 = v12;
                v13 = v12;
                if v6 == -1 || v6 == 0 {
                  /* kuna: unstructured goto to label_102d53800 */ panic!("kuna: unstructured goto to label_102d53800");
                }
                /* kuna: unstructured goto to label_102d537f4 */ panic!("kuna: unstructured goto to label_102d537f4");
              }
              if !(v15 <= v3) {
                break;
              }
            }
// label_102d53928:
            v6 = v8[3];
            if v6 != -1 && v6 != 0 {
// label_102d537f4:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8[4],v6,1);
              v9 = v10;
              v12 = v11;
              v16 = v13;
            }
          }
          else {
            v6 = v8[3];
            if v6 != -1 && v6 != 0 {
              /* kuna: unstructured goto to label_102d537f4 */ panic!("kuna: unstructured goto to label_102d537f4");
            }
          }
        }
// label_102d53800:
        v8[3] = v12;
        v8[4] = v9 as i64;
        v8[5] = v16;
      }
    }
    if a0 == v14 {
      return;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d71680; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB2_22AnthropicModelProvider3new
// Demangled: <delta_model_providers::anthropic::AnthropicModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB2_22AnthropicModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x158 | x24
  let mut v2: i64; // stack - 0x150 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x70 | stack - 0x77 | stack - 0xb7
  let mut v4: [u8; 15]; // stack - 0x60 | stack - 0x67 | stack - 0xa7
  let mut v5: u64; // stack - 0x1a8
  let mut v6: *mut i64; // x0
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u64; // stack - 0x1a0 | x0
  let mut v9: u64; // stack - 0x190
  let mut v10: u64; // stack - 0x188
  let mut v11: u64; // stack - 0x180
  let mut v12: u64; // d0 | ram 0x10966b5b8 | stack - 0x178
  let mut v13: u64; // q0 | ram 0x10966b5c0 | stack - 0x170
  let mut v14: u64; // d1 | ram 0x10966b5c8 | stack - 0x168
  let mut v15: u64; // q1 | ram 0x10966b5d0 | stack - 0x160
  let mut v16: i64; // stack - 0x158 | x24
  let mut v17: i64; // stack - 0x150 | x25
  let mut v18: *mut u8; // stack - 0x148
  let mut v19: u64; // stack - 0x140
  let mut v20: *mut u8; // stack - 0x138
  let mut v21: u64; // stack - 0x130
  let mut v22: *mut *const (); // stack - 0x128
  let mut v23: *mut *const (); // stack - 0x120
  let mut v24: *mut *const (); // stack - 0x118
  let mut v25: *mut *const (); // stack - 0x110
  let mut v26: u32; // stack - 0x108
  let mut v27: u64; // stack - 0xe8
  let mut v28: u64; // stack - 0xd8
  let mut v29: u64; // stack - 0xd0 | x0 | x22
  let mut v30: u64; // stack - 0xc8 | x1 | x21
  let mut v31: u64; // stack - 0xc0
  let mut v32: u8; // stack - 0xb8
  let mut v33: u8; // stack - 0x58 | stack - 0x98
  let mut v34: [u8; 7]; // stack - 0x57 | stack - 0x97
  let mut v35: u64; // stack - 0x90
  let mut v36: u64; // stack - 0x88 | x0
  let mut v37: u64; // stack - 0x80 | x1
  let mut v38: [u8; 7]; // stack - 0x77
  let mut v39: [u8; 9]; // stack - 0x70
  let mut v40: [u8; 7]; // stack - 0x67
  let mut v41: u64; // stack - 0x60
  let mut v42: u8; // stack - 0x58
  let mut v43: [u8; 7]; // stack - 0x57
  
  v6 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut i64;
  if v6 != core::ptr::null_mut__ {
    v1 = *v6;
    v2 = v6[1];
    *v6 = v1 + 1;
    v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v12 = dat_10966b5b8;
    v13 = dat_10966b5c0;
    v14 = dat_10966b5c8;
    v15 = dat_10966b5d0;
    v40 = SUB167(dat_10966cdc0,9);
    v39 = SUB169(dat_10966cdc0,0);
    v18 = _Anthropic_model_cataloganthropicinternal_error__entered_unreachable_code__a_rendezvous_task_was_polled_after_its_receiver_was_consumedinternal_error__entered_unreachable_code__a_rendezvous_task_was_detached_after_its_receiver_was_consumedArc_counter_overflow_;
    v19 = 0x17;
    v20 = _anthropicinternal_error__entered_unreachable_code__a_rendezvous_task_was_polled_after_its_receiver_was_consumedinternal_error__entered_unreachable_code__a_rendezvous_task_was_detached_after_its_receiver_was_consumedArc_counter_overflow_;
    v21 = 9;
    v22 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB7_22AnthropicModelProvider31new_with_catalog_fetch_executor0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBU_EE9call_onceB9_;
    v23 = __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB4_22AnthropicModelProvider19fetch_model_catalog;
    v24 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB7_22AnthropicModelProvider31new_with_catalog_fetch_executors_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtCs7j3tK6xlNDT_9anthropic5ModelEE9call_onceB9_;
    v25 = __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic20anthropic_model_list;
    v26 = 0;
    v9 = 0;
    v10 = 8;
    v11 = 0;
    v5 = 0;
    v27 = 0;
    v28 = 0;
    v43 = SUB167(dat_10966cdd0,9);
    v42 = SUB161(dat_10966cdd0,8);
    v41 = SUB168(dat_10966cdd0,0);
    v16 = v1;
    v17 = v2;
    v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers9anthropic22AnthropicModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_31new_with_catalog_fetch_executors0_0EBX_(a3);
    v37 = SUB168(v7,8);
    v36 = SUB168(v7,0);
    v3._7_9_ = v39;
    v3._0_7_ = v38;
    v4._7_8_ = v41;
    v4._0_7_ = v40;
    v31 = 0;
    v32 = 0;
    v34 = v43;
    v33 = v42;
    v35 = 0x10;
    v29 = a1;
    v30 = a2;
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE20refresh_settings_keyB4_(&mut v5,a3);
    memcpy(a0,&mut v5,0x130);
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d7231c; symbol: __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB4_22AnthropicModelProvider19fetch_model_catalog
// Demangled: <delta_model_providers::anthropic::AnthropicModelProvider>::fetch_model_catalog
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB4_22AnthropicModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut ())
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | q4 | stack - 0x4d0 | stack - 0x4f0 | x8 | x9
  let mut v4: *mut u8; // stack - 0x4e0
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut u64; // x0 | x20
  let mut v7: *mut u64; // x0 | x19
  let mut v8: u64; // x9
  let mut v9: i64; // x10
  let mut v10: u64; // x11
  let mut v11: i64; // x13
  let mut v12: [u8; 16]; // q0
  let mut v13: u64; // d2 | x0 | x21 | x22
  let mut v14: [u8; 16]; // q0 | q4 | stack - 0x4d0 | stack - 0x4f0
  let mut v15: [u8; 12]; // w1:x0
  let mut v16: u64; // stack - 0x4d8
  let mut v17: u64; // stack - 0x4c0 | x1 | x21 | x8
  let mut v18: u64; // stack - 0x4b8 | x2 | x20
  let mut v19: u8; // stack - 0x60
  
  v5 = **((a0 as i64 + 0xd8) as *mut *mut i64);
  **((a0 as i64 + 0xd8) as *mut *mut i64) = v5 + 1;
  if 0 <= v5 {
    if *((a3 as i64 + 0x408) as *mut i64) != 0 {
      v5 = 0;
      v14 = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
      v8 = *((a3 as i64 + 0x3f8) as *mut u64);
      v9 = *((a3 as i64 + 0x3f0) as *mut i64);
      v12 = ZEXT816(0x5050505050505050);
      v10 = v8 & 0xa05a40b7e54a9dbf;
      v13 = *((v9 + v10) as *mut u64);
      v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == SUB161(v12,7)),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == SUB161(v12,6)),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == SUB161(v12,5)),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == SUB161(v12,4)),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == SUB161(v12,3)),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == SUB161(v12,2)),CONCAT11(-(((v13 as u64) >> 8) as u8 == SUB161(v12,1)),-(v13 as u8 == SUB161(v12,0))))))))) & 0x8080808080808080;
// label_102d723ac:
      if v1 != 0 {
        v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
        v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
        v11 = v9 + (v10 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v8) * -0x20;
        if *((v11 + -0x18) as *mut i64) == -0x5fa5bf481ab56241 && *((v11 + -0x20) as *mut i64) == 0xdffa456594298a8 {
          v13 = *((v11 + -0x10) as *mut u64);
          (**((*((v11 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(v3,v13);
          if v3._8_8_ != -0x5fa5bf481ab56241 || v3._0_8_ != 0xdffa456594298a8 {
            /* kuna: unstructured goto to label_102d72584 */ panic!("kuna: unstructured goto to label_102d72584");
          }
          v19 = 0;
          v3._0_16_ = v14;
          v17 = a1;
          v18 = a2;
          v13 = __RINvMNtNtCs7ec5LqtXY90_5tokio7runtime6handleNtB3_6Handle5spawnNCNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic29fetch_anthropic_model_catalog0EB14_(v13,v3,0x10966cf20);
          __RNvMs_NtNtNtCs7ec5LqtXY90_5tokio7runtime4task3rawNtB4_7RawTask7ref_inc(v13);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u64;
          if v6 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102d72590 */ panic!("kuna: unstructured goto to label_102d72590");
          }
          *v6 = v13;
          v6[1] = v13;
          *(&mut v6[3] as *mut u8) = 0;
          __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(v3,a3 as i64 + 0x278,2);
          v15 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
          if v7 == core::ptr::null_mut__ {
            __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *v7 = 0x109672d18;
          v7[1] = 0x111;
          v7[2] = 0;
          *(&mut v7[4] as *mut u8) = 0;
          v7[5] = 0x10966cf58;
          v7[6] = SUB128(v15,0);
          *(&mut v7[7] as *mut i32) = SUB124(v15,8);
          *(&mut v7[8] as *mut [u8; 16]) = v3._0_16_;
          v7[10] = v17;
          v7[0xb] = v6 as u64;
          v7[0xc] = 0x10966cf38;
          __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECshdRJxU4jLHg_21delta_model_providers(v7,0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe8,8) as *mut u64;
          if v6 != core::ptr::null_mut__ {
            *v6 = 0x1a;
            v6[1] = v7 as u64;
            *(&mut v6[0x1c] as *mut u8) = 0;
            return;
          }
          /* kuna: unstructured goto to label_102d7259c */ panic!("kuna: unstructured goto to label_102d7259c");
        }
        v1 = v1 - 1 & v1;
        /* kuna: unstructured goto to label_102d723ac */ panic!("kuna: unstructured goto to label_102d723ac");
      }
      if NEON_umaxv(CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0xff),-(v13 as u8 == 0xff)))))))),1) & 1 == 0 {
        v5 += 8;
        v10 = v10 + v5 & v8;
        v13 = *((v9 + v10) as *mut u64);
        v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == SUB161(v12,7)),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == SUB161(v12,6)),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == SUB161(v12,5)),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == SUB161(v12,4)),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == SUB161(v12,3)),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == SUB161(v12,2)),CONCAT11(-(((v13 as u64) >> 8) as u8 == SUB161(v12,1)),-(v13 as u8 == SUB161(v12,0))))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_102d723ac */ panic!("kuna: unstructured goto to label_102d723ac");
      }
    }
    v4 = _gpui_tokio::GlobalTokiointernal_error__entered_unreachable_codeerrorchoicesusage_;
    v16 = 0x17;
    v3._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers as u64;
    v3._0_8_ = &mut v4 as u64;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10939f300,v3,0x10966c950);
// label_102d72584:
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10966d0f0);
// label_102d72590:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
// label_102d7259c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xe8);
  }
  (*(SoftwareBreakpoint(1,0x102d725ac) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d727e4; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic20anthropic_model_list
// Demangled: delta_model_providers::anthropic::anthropic_model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic20anthropic_model_list(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: i32; // w10 | w12
  let mut v2: i64; // x26
  let mut v3: u8; // w11
  let mut v4: [u8; 16]; // d0 | q0 | ram 0x10966cdc0 | stack - 0x97 | stack - 0x98 | stack - 0xa0 | stack - 0xe0
  let mut v5: [u8; 16]; // q0 | ram 0x10966cdc0 | stack - 0x97 | stack - 0x98 | stack - 0xe0
  let mut v6: [u8; 16]; // q0 | stack - 0x97 | stack - 0x98 | stack - 0x9f | stack - 0xa0 | stack - 0xe0
  let mut v7: u8; // stack - 0xa0 | w24
  let mut v8: u8; // stack - 0xa0 | stack - 0xe0 | w21 | w23 | w24 | w8
  let mut v9: u64; // d0 | stack - 0x80
  let mut v10: u8; // stack - 0xa0 | stack - 0xe0 | w21
  let mut v11: u64; // d0 | stack - 0xc0
  let mut v12: [u8; 16]; // d0 | q0 | stack - 0x120 | stack - 0xb8 | stack - 0xc0 | w8
  let mut v13: *mut u8; // x0
  let mut v14: *mut u8; // x0
  let mut v15: u8; // stack - 0x120 | stack - 0xa0 | w21 | w8
  let mut v16: u64; // q0 | x9
  let mut v17: i64; // x12 | x13 | x21
  let mut v18: *mut u64; // x12
  let mut v19: u64; // x13
  let mut v20: u64; // x14 | x8 | x9
  let mut v21: u8; // stack - 0xa0 | w23
  let mut v22: i64; // x25
  let mut v23: u64; // d0 | d1
  let mut v24: u64; // q0 | q1
  let mut v25: u64; // q1
  let mut v26: u64; // d0 | stack - 0x140
  let mut v27: [u8; 7]; // stack - 0x138 | stack - 0x97
  let mut v28: u8; // stack - 0x131 | stack - 0x90
  let mut v29: [u8; 7]; // stack - 0x130 | stack - 0x8f
  let mut v30: u64; // stack - 0x110 | stack - 0x90 | stack - 0xb0 | x8 | x9
  let mut v31: u64; // d0 | stack - 0x100
  let mut v32: [u8; 7]; // stack - 0x97 | stack - 0xf8
  let mut v33: u8; // stack - 0x90 | stack - 0xf1
  let mut v34: [u8; 7]; // stack - 0x8f | stack - 0xf0
  let mut v35: [u8; 7]; // stack - 0x9f | stack - 0xdf
  let mut v36: u64; // q0 | stack - 0xd8
  let mut v37: u8; // stack - 0x71 | stack - 0x90 | stack - 0xd0
  let mut v38: [u8; 7]; // stack - 0x70 | stack - 0x8f | stack - 0xcf
  let mut v39: u64; // q1 | ram 0x10966cdd8 | stack - 0x88 | stack - 0xc8
  let mut v40: u64; // q0 | stack - 0xb8
  let mut v41: u64; // stack - 0xb0 | x8
  let mut v42: [u8; 7]; // stack - 0x9f | stack - 0xdf
  let mut v43: u8; // stack - 0x98
  let mut v44: [u8; 7]; // stack - 0x97 | stack - 0xf8
  let mut v45: u8; // stack - 0x90 | stack - 0xd0 | stack - 0xf1
  let mut v46: [u8; 7]; // stack - 0x8f | stack - 0xcf | stack - 0xf0
  let mut v47: u64; // q1 | ram 0x10966cdd8 | stack - 0x88
  let mut v48: [u8; 7]; // stack - 0x78 | stack - 0x97
  let mut v49: u8; // stack - 0x71 | stack - 0x90
  let mut v50: [u8; 7]; // stack - 0x70 | stack - 0x8f
  
  v17 = a1[1];
  v2 = a1[2];
  v22 = v2 * 0x158;
  v13 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(v17,v17 + v22,0x10966d218,3) as *mut u8;
  if v13 != core::ptr::null_mut__ { // branch-flip
    if *v13 != 0x19 { // branch-flip
      v42 = ((*(v13 as *mut u64) as u64) >> 8) as [u8; 7];
      v8 = *(v13 as *mut u64) as u8;
      v44 = ((*(&mut v13[8] as *mut u64) as u64) >> 8) as [u8; 7];
      v43 = *(&mut v13[8] as *mut u64) as u8;
      v46 = ((*(&mut v13[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
      v45 = *(&mut v13[0x10] as *mut u64) as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,v13);
    }
    v26 = CONCAT17(v43,v42);
    v27 = v44;
    v29 = v46;
    v28 = v45;
    v21 = v8;
  }
  else {
    v21 = 0xff;
  }
  v13 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(v17,v17 + v22,0x10966d248,2) as *mut u8;
  if v13 != core::ptr::null_mut__ { // branch-flip
    if *v13 != 0x19 { // branch-flip
      v11 = *(v13 as *mut u64);
      v40 = *(&mut v13[8] as *mut u64);
      v41 = *(&mut v13[0x10] as *mut u64);
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v11,v13);
    }
    v12._8_8_ = v40;
    v12._0_8_ = v11;
    v30 = v41;
  }
  else {
    v12[0] = 0xff;
  }
  v13 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(v17,v17 + v22,0x10966d268,1) as *mut u8;
  if v13 != core::ptr::null_mut__ { // branch-flip
    if *v13 != 0x19 { // branch-flip
      v42 = ((*(v13 as *mut u64) as u64) >> 8) as [u8; 7];
      v8 = *(v13 as *mut u64) as u8;
      v44 = ((*(&mut v13[8] as *mut u64) as u64) >> 8) as [u8; 7];
      v43 = *(&mut v13[8] as *mut u64) as u8;
      v46 = ((*(&mut v13[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
      v45 = *(&mut v13[0x10] as *mut u64) as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,v13);
    }
    v31 = CONCAT17(v43,v42);
    v7 = v8;
    v32 = v44;
    v33 = v45;
    v34 = v46;
  }
  else {
    v7 = 0xff;
  }
  if v2 != 0 {
    v14 = (v17 + 0x138) as *mut u8;
    loop {
      v3 = *v14;
      v17 = v3 as u64 - 0x17;
      if v3 <= 0x17 {
        v17 = 0;
      }
      if v17 != 0 { // branch-flip
        if v17 != 1 { // branch-flip
          v17 = *(&mut v14[0x10] as *mut i64);
          v18 = (*(&mut v14[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *(&mut v14[8] as *mut *mut u64);
          v17 = *(&mut v14[0x10] as *mut i64);
        }
        if v17 == 0xf {
// label_102d729a8:
          v20 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
          v19 = v20 >> 0x20 | v20 << 0x20;
          v20 = 0x636c617564652d6f;
          if v19 != 0x636c617564652d6f { // branch-flip
// label_102d7294c:
            v1 = 1;
            if v19 < v20 {
              v1 = -1;
            }
            if v1 != 0 {
              /* kuna: unstructured goto to label_102d729d8 */ panic!("kuna: unstructured goto to label_102d729d8");
            }
          }
          else {
            v20 = (*((v18 as i64 + 7) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 7) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
            v19 = v20 >> 0x20 | v20 << 0x20;
            v20 = 0x6f7075732d352d35;
            if v19 != 0x6f7075732d352d35 {
              /* kuna: unstructured goto to label_102d7294c */ panic!("kuna: unstructured goto to label_102d7294c");
            }
          }
          if v3 != 0x19 { // branch-flip
            v42 = ((*(v14 as *mut u64) as u64) >> 8) as [u8; 7];
            v8 = *(v14 as *mut u64) as u8;
            v44 = ((*(&mut v14[8] as *mut u64) as u64) >> 8) as [u8; 7];
            v43 = *(&mut v14[8] as *mut u64) as u8;
            v46 = ((*(&mut v14[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
            v45 = *(&mut v14[0x10] as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,v14);
          }
          v15 = v8;
          v9 = CONCAT17(v43,v42);
          v48 = v44;
          v50 = v46;
          v49 = v45;
          v44 = ((dat_10966cdc8 as u64) >> 8) as [u8; 7];
          v43 = dat_10966cdc8 as u8;
          v42 = ((dat_10966cdc0 as u64) >> 8) as [u8; 7];
          v8 = dat_10966cdc0 as u8;
          v47 = dat_10966cdd8;
          v46 = ((dat_10966cdd0 as u64) >> 8) as [u8; 7];
          v45 = dat_10966cdd0 as u8;
          if v15 == 0xff {
            v5[8] = v43;
            v5._0_8_ = dat_10966cdc0;
            v5._9_7_ = v44;
            v36 = SUB168(v5._0_16_,8);
            v39 = dat_10966cdd8;
            v15 = v12[0];
            v10 = v8;
            v35 = v42;
            v37 = v45;
            v38 = v46;
            if v12[0] == 0xff {
              /* kuna: unstructured goto to label_102d72a90 */ panic!("kuna: unstructured goto to label_102d72a90");
            }
            /* kuna: unstructured goto to label_102d72a64 */ panic!("kuna: unstructured goto to label_102d72a64");
          }
          __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs275vtTs9oZI_19language_model_core15LanguageModelIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs5yj3heXl1W2_12delta_common(&mut v8,1,&mut v9,1);
          v36 = CONCAT71(v48,((v9 as u64) >> 0x38) as u8);
          v35 = v9 as [u8; 7];
          v38 = v50;
          v37 = v49;
          v10 = v15;
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCshdRJxU4jLHg_21delta_model_providers(&mut v8,&mut v10);
          v6._1_7_ = v42;
          v6[0] = v8;
          v6[8] = v43;
          v6._9_7_ = v44;
          v36 = SUB168(v6._0_16_,8);
          v35 = v42;
          v10 = v8;
          v39 = v47;
          v38 = v46;
          v37 = v45;
          if v12[0] != 0xff {
            /* kuna: unstructured goto to label_102d72a64 */ panic!("kuna: unstructured goto to label_102d72a64");
          }
          v15 = 0xff;
          /* kuna: unstructured goto to label_102d72a90 */ panic!("kuna: unstructured goto to label_102d72a90");
        }
      }
      else {
        v18 = &mut v14[1] as *mut u64;
        if v3 == 0xf {
          /* kuna: unstructured goto to label_102d729a8 */ panic!("kuna: unstructured goto to label_102d729a8");
        }
      }
// label_102d729d8:
      v14 = &mut v14[0x158];
      v22 -= 0x158;
      if !(v22 != 0) {
        break;
      }
    }
  }
  v42 = ((dat_10966cdc0 as u64) >> 8) as [u8; 7];
  v8 = dat_10966cdc0 as u8;
  v44 = ((dat_10966cdc8 as u64) >> 8) as [u8; 7];
  v43 = dat_10966cdc8 as u8;
  v46 = ((dat_10966cdd0 as u64) >> 8) as [u8; 7];
  v45 = dat_10966cdd0 as u8;
  v47 = dat_10966cdd8;
  v4[8] = v43;
  v4._0_8_ = dat_10966cdc0;
  v4._9_7_ = v44;
  v36 = SUB168(v4._0_16_,8);
  v39 = dat_10966cdd8;
  v10 = v8;
  v35 = v42;
  v37 = v45;
  v38 = v46;
  if v12[0] != 0xff { // branch-flip
// label_102d72a64:
    if v12[0] != 0x19 { // branch-flip
      v42 = SUB167(v12._0_16_,1);
      v8 = SUB161(v12._0_16_,0);
      v44 = SUB167(v12._0_16_,9);
      v43 = SUB161(v12._0_16_,8);
      v46 = ((v30 as u64) >> 8) as [u8; 7];
      v45 = v30 as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,v12);
    }
    v9 = CONCAT17(v43,v42);
    v48 = v44;
    v50 = v46;
    v49 = v45;
    v15 = v8;
  }
  else {
    v15 = 0xff;
  }
// label_102d72a90:
  a0[0x18] = v12._0_8_;
  a0[0x19] = v12._8_8_;
  a0[0x1a] = v30;
  v16 = a1[5];
  v23 = a1[6];
  v24 = a1[7];
  a0[4] = a1[4];
  a0[5] = v16;
  a0[6] = v23;
  a0[7] = v24;
  v16 = a1[8];
  v25 = a1[1];
  v23 = a1[2];
  v24 = a1[3];
  *a0 = *a1;
  a0[1] = v25;
  a0[2] = v23;
  a0[3] = v24;
  *(&mut a0[0x15] as *mut u8) = v21;
  a0[0x17] = CONCAT71(v29,v28);
  *((a0 as i64 + 0xa9) as *mut u64) = v26;
  *((a0 as i64 + 0xb1) as *mut u64) = CONCAT17(v28,v27);
  *(&mut a0[0x1b] as *mut u8) = v15;
  a0[0x1d] = CONCAT71(v50,v49);
  *((a0 as i64 + 0xd9) as *mut u64) = v9;
  *((a0 as i64 + 0xe1) as *mut u64) = CONCAT17(v49,v48);
  *(&mut a0[0x1e] as *mut u8) = v7;
  a0[0x20] = CONCAT71(v34,v33);
  *((a0 as i64 + 0xf1) as *mut u64) = v31;
  *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v33,v32);
  a0[8] = v16;
  a0[9] = 0xffffffffffffffff;
  a0[0xc] = 0xffffffffffffffff;
  a0[0xf] = 0xffffffffffffffff;
  a0[0x12] = 0xffffffffffffffff;
  a0[0x21] = CONCAT71(v35,v10);
  a0[0x22] = v36;
  a0[0x23] = CONCAT71(v38,v37);
  a0[0x24] = v39;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d72bc0; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic22into_anthropic_request
// Demangled: delta_model_providers::anthropic::into_anthropic_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic22into_anthropic_request(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64) // return-dupe x2
{
  let mut v1: i32; // w8
  let mut v2: i64; // d0 | stack - 0x168 | x8
  let mut v3: [u8; 16]; // q1 | ram 0x10966d1e8 | stack - 0x70 | w8 | x8
  let mut v4: u64; // stack - 0x50
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u32; // w3
  let mut v7: u64; // q0 | stack - 0x160 | x20
  let mut v8: u64; // d1 | stack - 0x158
  let mut v9: u64; // q1 | stack - 0x150
  let mut v10: u64; // d0 | stack - 0x148
  let mut v11: u64; // q0 | stack - 0x140
  let mut v12: u64; // d1 | stack - 0x138
  let mut v13: u64; // q1 | stack - 0x130
  let mut v14: u64; // d0 | stack - 0x128
  let mut v15: u64; // q0 | stack - 0x120
  let mut v16: u64; // d1 | stack - 0x118
  let mut v17: u64; // q1 | stack - 0x110
  let mut v18: u64; // d0 | stack - 0x108
  let mut v19: u64; // q0 | stack - 0x100
  let mut v20: u64; // d1 | stack - 0xf8
  let mut v21: u64; // q1 | stack - 0xf0
  let mut v22: u64; // d0 | stack - 0xe8
  let mut v23: u64; // q0 | stack - 0xe0
  let mut v24: u64; // d1 | stack - 0xd8
  let mut v25: u64; // q1 | stack - 0xd0
  let mut v26: u64; // d0 | stack - 0xc8
  let mut v27: u64; // q0 | stack - 0xc0
  let mut v28: u64; // d1 | stack - 0xb8
  let mut v29: u64; // q1 | stack - 0xb0
  let mut v30: u64; // d0 | stack - 0xa8
  let mut v31: u64; // q0 | stack - 0xa0
  let mut v32: u64; // d1 | stack - 0x98
  let mut v33: u64; // q1 | stack - 0x90
  let mut v34: u64; // d0 | stack - 0x88
  let mut v35: u64; // q0 | stack - 0x80
  let mut v36: u64; // stack - 0x78 | x8
  let mut v37: u64; // ram 0x10966d1f8 | stack - 0x60 | x8
  let mut v38: *mut u8; // stack - 0x48 | x0
  let mut v39: u64; // stack - 0x40
  let mut v40: u64; // q0 | stack - 0x160 | stack - 0x38 | x20
  
  v6 = *((a1 as i64 + 0x78) as *mut u32);
  v1 = v6 - 2;
  if v6 <= 1 {
    v1 = 1;
  }
  if v1 != 0 { // branch-flip
    if v1 != 1 { // branch-flip
      v6 = 4;
    }
    else {
      a5 = *((a1 as i64 + 0x7c) as *mut u32) as u64;
    }
  }
  else {
    v6 = 2;
  }
  v3._0_16_ = dat_10966d1e8;
  v37 = dat_10966d1f8;
  __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&mut v2,a2,a3,*((a1 as i64 + 0x88) as *mut u64),v6,a5,2,v3);
  if v2 != -1 {
    *(a0[0xc] as *mut u64) = v30;
    *(&mut a0[0xc][8] as *mut u64) = v31;
    *(a0[0xd] as *mut u64) = v32;
    *(&mut a0[0xd][8] as *mut u64) = v33;
    *(a0[0xe] as *mut u64) = v34;
    *(&mut a0[0xe][8] as *mut u64) = v35;
    *(a0[0xf] as *mut u64) = v36;
    *(a0[8] as *mut u64) = v22;
    *(&mut a0[8][8] as *mut u64) = v23;
    *(a0[9] as *mut u64) = v24;
    *(&mut a0[9][8] as *mut u64) = v25;
    *(a0[10] as *mut u64) = v26;
    *(&mut a0[10][8] as *mut u64) = v27;
    *(a0[0xb] as *mut u64) = v28;
    *(&mut a0[0xb][8] as *mut u64) = v29;
    *(a0[4] as *mut u64) = v14;
    *(&mut a0[4][8] as *mut u64) = v15;
    *(a0[5] as *mut u64) = v16;
    *(&mut a0[5][8] as *mut u64) = v17;
    *(a0[6] as *mut u64) = v18;
    *(&mut a0[6][8] as *mut u64) = v19;
    *(a0[7] as *mut u64) = v20;
    *(&mut a0[7][8] as *mut u64) = v21;
    *(*a0 as *mut i64) = v2;
    *(&mut (*a0)[8] as *mut u64) = v7;
    *(a0[1] as *mut u64) = v8;
    *(&mut a0[1][8] as *mut u64) = v9;
    *(a0[2] as *mut u64) = v10;
    *(&mut a0[2][8] as *mut u64) = v11;
    *(a0[3] as *mut u64) = v12;
    *(&mut a0[3][8] as *mut u64) = v13;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x32,1) as *mut u8;
  if v38 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x32); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v38[0x30] = b'c';
  v38[0x31] = b'.';
  *(v38 as *mut u64) = s_107e5d8d9._70_8_;
  *(&mut v38[8] as *mut u64) = s_107e5d8d9._78_8_;
  *(&mut v38[0x10] as *mut [u8; 16]) = s_107e5d8d9._86_16_;
  *(&mut v38[0x20] as *mut [u8; 16]) = s_107e5d8d9._102_16_;
  v4 = 0x32;
  v39 = 0x32;
  v40 = v7;
  *(a0[1] as *mut u64) = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCshdRJxU4jLHg_21delta_model_providers(&mut v4);
  *a0 = dat_107e30580;
  if v3[0] <= 0x18 {
    return;
  }
  v5 = *(v3._8_8_ as *mut i64);
  *(v3._8_8_ as *mut i64) = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v3 as u64 | 8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d858cc; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider13model_sources
// Demangled: <delta_model_providers::open_router::OpenRouterModelProvider>::model_sources
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider13model_sources(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut ()) // ternary
{
  let mut v1: u32; // w8
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | ram 0x107e5efb5 | ram 0x107e5efb6 | ram 0x107e5efb7 | ram 0x107e5efb8 | ram 0x107e5efb9 | ram 0x107e5efba | ram 0x107e5efbb | ram 0x107e5efbc | ram 0x107e5efbd | ram 0x107e5efbe | ram 0x107e5efbf | ram 0x107e5efc0 | ram 0x107e5efc1 | ram 0x107e5efc2 | ram 0x107e5efc3 | ram 0x107e5efc4 | x1:x0
  let mut v4: [u8; 16]; // q0 | ram 0x107e5efc5 | ram 0x107e5efc6 | ram 0x107e5efc7 | ram 0x107e5efc8 | ram 0x107e5efc9 | ram 0x107e5efca | ram 0x107e5efcb | ram 0x107e5efcc | ram 0x107e5efcd | ram 0x107e5efce | ram 0x107e5efcf | ram 0x107e5efd0 | ram 0x107e5efd1 | ram 0x107e5efd2 | ram 0x107e5efd3 | ram 0x107e5efd4
  let mut v5: [u8; 16]; // q0 | ram 0x107e5efe5 | ram 0x107e5efe6 | ram 0x107e5efe7 | ram 0x107e5efe8 | ram 0x107e5efe9 | ram 0x107e5efea | ram 0x107e5efeb | ram 0x107e5efec | ram 0x107e5efed | ram 0x107e5efee | ram 0x107e5efef | ram 0x107e5eff0 | ram 0x107e5eff1 | ram 0x107e5eff2 | ram 0x107e5eff3 | ram 0x107e5eff4
  let mut v6: [u8; 16]; // q0 | ram 0x107e5f040 | ram 0x107e5f041 | ram 0x107e5f042 | ram 0x107e5f043 | ram 0x107e5f044 | ram 0x107e5f045 | ram 0x107e5f046 | ram 0x107e5f047 | ram 0x107e5f048 | ram 0x107e5f049 | ram 0x107e5f04a | ram 0x107e5f04b | ram 0x107e5f04c | ram 0x107e5f04d | ram 0x107e5f04e | ram 0x107e5f04f
  let mut v7: [u8; 16]; // q0 | ram 0x107e5f05f | ram 0x107e5f060 | ram 0x107e5f061 | ram 0x107e5f062 | ram 0x107e5f063 | ram 0x107e5f064 | ram 0x107e5f065 | ram 0x107e5f066 | ram 0x107e5f067 | ram 0x107e5f068 | ram 0x107e5f069 | ram 0x107e5f06a | ram 0x107e5f06b | ram 0x107e5f06c | ram 0x107e5f06d | ram 0x107e5f06e
  let mut v8: [u8; 16]; // q0 | stack - 0x80 | stack - 0xa0 | stack - 0xd0 | stack - 0xe8
  let mut v9: [u8; 16]; // q0 | stack - 0x80 | stack - 0xd0 | w8 | x8 | x9
  let mut v10: i64; // q1 | stack - 0xf8 | x0
  let mut v11: u64; // d1 | stack - 0x130
  let mut v12: [u8; 8]; // q0 | ram 0x109670eb0 | stack - 0xa0 | w8
  let mut v13: [u8; 16]; // q0 | stack - 0xe8
  let mut v14: *mut i64; // stack - 0x98 | x8
  let mut v15: *mut i64; // x0 | x21 | x22
  let mut v16: *mut u8; // stack - 0x78 | stack - 0xc8 | x0
  let mut v17: u64; // d2 | x0
  let mut v18: *mut [u8; 16]; // stack - 0xc8 | x0 | x8
  let mut v19: u64; // stack - 0xc0 | x0 | x12 | x8
  let mut v20: *mut u64; // stack - 0x78 | x0
  let mut v21: i64; // x20 | x25 | x8
  let mut v22: u64; // x9
  let mut v23: i64; // tmp_ldxn | x10 | x19 | x8
  let mut v24: u64; // x1 | x11
  let mut v25: i64; // x13
  let mut v26: u64; // stack - 0xc0 | x22
  let mut v27: u64; // q1 | stack - 0x128
  let mut v28: u64; // d0 | stack - 0x120
  let mut v29: [u8; 16]; // d0 | q0 | ram 0x10966f3f0 | stack - 0x118
  let mut v30: [u8; 16]; // d1 | q0 | q1 | ram 0x10966f400 | stack - 0x108
  let mut v31: i64; // stack - 0xf0 | x1 | x8
  let mut v32: u64; // stack - 0xd8 | x8
  let mut v33: u64; // stack - 0x70 | stack - 0xc0 | x0 | x22 | x8
  let mut v34: *mut *const (); // stack - 0xb8 | x0
  let mut v35: u64; // stack - 0xb0 | x1
  let mut v36: u64; // ram 0x109670ec0 | stack - 0x90 | x8
  let mut v37: u64; // stack - 0x70 | stack - 0x90 | stack - 0xc0 | stack - 0xd8 | x0 | x8
  
  v15 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v15[2] as *mut u8) != 0x1 { // branch-flip
    v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v31 = SUB168(v3._0_16_,8);
    v10 = SUB168(v3._0_16_,0);
    v15[1] = v31;
    *(&mut v15[2] as *mut u8) = 1;
  }
  else {
    v10 = *v15;
    v31 = v15[1];
  }
  *v15 = v10 + 1;
  v11 = 0;
  v27 = 8;
  v28 = 0;
  v29._0_16_ = dat_10966f3f0;
  v30._0_16_ = dat_10966f400;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v26 = 0x18;
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1) as *mut u8;
  if v16 != core::ptr::null_mut__ { // branch-flip
    *(v16 as *mut [u8; 16]) = s_107e5ef3f._85_16_;
    *(&mut v16[0x10] as *mut u64) = s_107e5ef3f._101_8_;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x18;
    v33 = 0x18;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 0x19;
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    *(v16 as *mut u64) = s_107e5ef3f._109_8_;
    *(&mut v16[8] as *mut u64) = CONCAT71(s_107e5ef3f._118_7_,s_107e5ef3f[0x75]);
    v3[7] = s_107e5ef3f[0x7d];
    v3[8] = s_107e5ef3f[0x7e];
    v3[9] = s_107e5ef3f[0x7f];
    v3[10] = s_107e5ef3f[0x80];
    v3[0xb] = s_107e5ef3f[0x81];
    v3[0xc] = s_107e5ef3f[0x82];
    v3[0xd] = s_107e5ef3f[0x83];
    v3[0xe] = s_107e5ef3f[0x84];
    v3[0xf] = s_107e5ef3f[0x85];
    v3[0] = s_107e5ef3f[0x76];
    v3[1] = s_107e5ef3f[0x77];
    v3[2] = s_107e5ef3f[0x78];
    v3[3] = s_107e5ef3f[0x79];
    v3[4] = s_107e5ef3f[0x7a];
    v3[5] = s_107e5ef3f[0x7b];
    v3[6] = s_107e5ef3f[0x7c];
    *(&mut v16[9] as *mut [u8; 16]) = v3._0_16_;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x19;
    v33 = 0x19;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 0x17;
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut [u8; 16];
    if v18 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    v4[0xf] = s_107e5ef3f[0x95];
    v4[0] = s_107e5ef3f[0x86];
    v4[1] = s_107e5ef3f[0x87];
    v4[2] = s_107e5ef3f[0x88];
    v4[3] = s_107e5ef3f[0x89];
    v4[4] = s_107e5ef3f[0x8a];
    v4[5] = s_107e5ef3f[0x8b];
    v4[6] = s_107e5ef3f[0x8c];
    v4[7] = s_107e5ef3f[0x8d];
    v4[8] = s_107e5ef3f[0x8e];
    v4[9] = s_107e5ef3f[0x8f];
    v4[10] = s_107e5ef3f[0x90];
    v4[0xb] = s_107e5ef3f[0x91];
    v4[0xc] = s_107e5ef3f[0x92];
    v4[0xd] = s_107e5ef3f[0x93];
    v4[0xe] = s_107e5ef3f[0x94];
    *v18 = v4._0_16_;
    *(&mut (*v18)[0xf] as *mut u64) = CONCAT71(s_107e5ef3f._150_7_,s_107e5ef3f[0x95]);
    v9._8_8_ = v18 as u64;
    v9._0_8_ = 0x17;
    v33 = 0x17;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 0x19;
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    *(v16 as *mut u64) = s_107e5ef3f._157_8_;
    *(&mut v16[8] as *mut u64) = CONCAT71(s_107e5ef3f._166_7_,s_107e5ef3f[0xa5]);
    v5[7] = s_107e5ef3f[0xad];
    v5[8] = s_107e5ef3f[0xae];
    v5[9] = s_107e5ef3f[0xaf];
    v5[10] = s_107e5ef3f[0xb0];
    v5[0xb] = s_107e5ef3f[0xb1];
    v5[0xc] = s_107e5ef3f[0xb2];
    v5[0xd] = s_107e5ef3f[0xb3];
    v5[0xe] = s_107e5ef3f[0xb4];
    v5[0xf] = s_107e5ef3f[0xb5];
    v5[0] = s_107e5ef3f[0xa6];
    v5[1] = s_107e5ef3f[0xa7];
    v5[2] = s_107e5ef3f[0xa8];
    v5[3] = s_107e5ef3f[0xa9];
    v5[4] = s_107e5ef3f[0xaa];
    v5[5] = s_107e5ef3f[0xab];
    v5[6] = s_107e5ef3f[0xac];
    *(&mut v16[9] as *mut [u8; 16]) = v5._0_16_;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x19;
    v33 = 0x19;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 0x12;
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    v16[0x10] = b'o';
    v16[0x11] = b'l';
    *(v16 as *mut [u8; 16]) = s_107e5e810._66_16_;
    v26 = 0x12;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x12;
    v33 = 0x12;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    v16[0x10] = b'o';
    v16[0x11] = b'l';
    *(v16 as *mut [u8; 16]) = s_107e5e810._42_16_;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x12;
    v33 = 0x12;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = 0x13;
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut u8;
    if v16 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
    }
    v16[0xf] = b'l';
    v16[0x10] = b'u';
    v16[0x11] = b'n';
    v16[0x12] = b'a';
    *(v16 as *mut [u8; 16]) = s_107e5ef3f._182_16_;
    v9._8_8_ = v16 as u64;
    v9._0_8_ = 0x13;
    v33 = 0x13;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,v9);
    v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v8);
    v9._0_16_ = v8._0_16_;
    v33 = v37;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE11insert_fullB1G_(&mut v11,v17,v9,0);
    v3._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,*((a1 as i64 + 0xd8) as *mut u32),*((a1 as i64 + 0xdc) as *mut u32));
    v15 = SUB168(v3._0_16_,0);
    if v15 == core::ptr::null_mut__ {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::cloud_model_provider::CloudModelProviderHash_table_capacity_overflow_,0x36,s_10966f3a8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    (**((SUB168(v3._0_16_,8) + 0x18) as *mut *mut *const ()))(v9);
    if v9._8_8_ != -0x10827afd5dddd449 || v9._0_8_ != -0x6341a4e9be9b9562 {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::cloud_model_provider::CloudModelProviderHash_table_capacity_overflow_,0x36,s_10966f3a8);
    }
    if *v15 == 0 {
      v21 = *((v15[1] + 0x20) as *mut i64);
      if v21 != 0 {
        v21 *= 0x158;
        v26 = *((v15[1] + 0x18) as *mut i64) + 0x138;
        loop {
          v19 = __RNvMs_NtCs5yj3heXl1W2_12delta_common20cloud_model_providerNtB4_18CloudModelProvider6vendor(v15,v26);
          if (v19 as u32 ^ 0xffffffff) & 0xff != 0 {
            v1 = v19 as u32 & 0xff;
            if v1 != 1 && v19 & 0xff != 0 { // branch-flip
              if v1 == 2 {
                v18 = 0x109670e80 as *mut [u8; 16];
                /* kuna: unstructured goto to label_102d85ec8 */ panic!("kuna: unstructured goto to label_102d85ec8");
              }
              if v1 == 3 {
                v18 = 0x109670e98 as *mut [u8; 16];
                /* kuna: unstructured goto to label_102d85ec8 */ panic!("kuna: unstructured goto to label_102d85ec8");
              }
              v12._0_16_ = dat_109670eb0;
              v36 = dat_109670ec0;
            }
            else {
              v18 = if v19 & 0xff != 0 { 0x109670e68 as *mut [u8; 16] } else { 0x109670e50 as *mut [u8; 16] }; // branch-flip
// label_102d85ec8:
              v12._0_16_ = *v18;
              v36 = *(v18[1] as *mut u64);
            }
            v9._8_8_ = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
            v9._0_8_ = v12 as u64;
            v34 = __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v33 = v26;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x1093626f7,v9);
            __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v13,v8);
            if 0x19 <= v12[0] {
              v23 = *v14;
              *v14 = v23 + -1;
              LORelease();
              if v23 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
              }
            }
            v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v13);
            v8._0_16_ = v13._0_16_;
            v37 = v32;
            __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
            if v9[0] != 0xff { // branch-flip
              v8._0_16_ = v9._0_16_;
              v37 = v33;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,0);
            }
            else {
              v24 = *((v9._8_8_ + 0x10) as *mut u64);
              v19 = v33;
              if v24 <= v33 {
                /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
              }
            }
          }
          v26 += 0x158;
          v21 -= 0x158;
          if !(v21 != 0) {
            break;
          }
        }
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    a1 = 0x12 as *mut ();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u8;
    if v16 != core::ptr::null_mut__ {
      v16[0x10] = b'k';
      v16[0x11] = b'3';
      *(v16 as *mut [u8; 16]) = s_107e5ef3f._201_16_;
      v8._8_8_ = v16 as u64;
      v8._0_8_ = 0x12;
      v37 = 0x12;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v8);
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
      v8._0_16_ = v12._0_16_;
      v37 = v36;
      __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
      if v9[0] == 0xff {
        v24 = *((v9._8_8_ + 0x10) as *mut u64);
        v19 = v33;
        if v33 < v24 {
          /* kuna: unstructured goto to label_102d85f38 */ panic!("kuna: unstructured goto to label_102d85f38");
        }
// label_102d863e0:
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v24,0x109671100);
// label_102d863ec:
        a0[4] = v29._8_8_;
        a0[5] = v30._0_8_;
        a0[6] = v30._8_8_;
        a0[7] = v10;
        a0[8] = v31;
        *a0 = v11;
        a0[1] = v27;
        a0[2] = v28;
        a0[3] = v29._0_8_;
        return;
      }
      v8._0_16_ = v9._0_16_;
      v37 = v33;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,1);
// label_102d85f38:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a1 = 0xc as *mut ();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
      if v16 != core::ptr::null_mut__ {
        v16[8] = b'-';
        v16[9] = b'5';
        v16[10] = b'.';
        v16[0xb] = b'2';
        *(v16 as *mut u64) = s_107e5ef3f._219_8_;
        v8._8_8_ = v16 as u64;
        v8._0_8_ = 0xc;
        v37 = 0xc;
        __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v8);
        v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
        v8._0_16_ = v12._0_16_;
        v37 = v36;
        __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
        if v9[0] != 0xff { // branch-flip
          v8._0_16_ = v9._0_16_;
          v37 = v33;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,1);
        }
        else {
          v24 = *((v9._8_8_ + 0x10) as *mut u64);
          v19 = v33;
          if v24 <= v33 {
            /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        a1 = 0xd as *mut ();
        v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
        if v20 != core::ptr::null_mut__ {
          *v20 = CONCAT35(s_107e5ef3f._236_3_,s_107e5ef3f._231_5_);
          *((v20 as i64 + 5) as *mut u64) = CONCAT53(s_107e5ef3f._239_5_,s_107e5ef3f._236_3_);
          v8._8_8_ = v20 as u64;
          v8._0_8_ = 0xd;
          v37 = 0xd;
          __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v8);
          v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
          v8._0_16_ = v12._0_16_;
          v37 = v36;
          __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
          if v9[0] != 0xff { // branch-flip
            v8._0_16_ = v9._0_16_;
            v37 = v33;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,1);
          }
          else {
            v24 = *((v9._8_8_ + 0x10) as *mut u64);
            v19 = v33;
            if v24 <= v33 {
              /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          a1 = 0x1d as *mut ();
          v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1d,1) as *mut u8;
          if v16 != core::ptr::null_mut__ {
            *(v16 as *mut u64) = s_107e5ef3f._244_8_;
            *(&mut v16[8] as *mut u64) = CONCAT35(s_107e5ef3f._257_3_,s_107e5ef3f._252_5_);
            v6[3] = s_107e5ef3f[0x104];
            v6[4] = s_107e5ef3f[0x105];
            v6[5] = s_107e5ef3f[0x106];
            v6[6] = s_107e5ef3f[0x107];
            v6[7] = s_107e5ef3f[0x108];
            v6[8] = s_107e5ef3f[0x109];
            v6[9] = s_107e5ef3f[0x10a];
            v6[10] = s_107e5ef3f[0x10b];
            v6[0xb] = s_107e5ef3f[0x10c];
            v6[0xc] = s_107e5ef3f[0x10d];
            v6[0xd] = s_107e5ef3f[0x10e];
            v6[0xe] = s_107e5ef3f[0x10f];
            v6[0xf] = s_107e5ef3f[0x110];
            v6[0] = s_107e5ef3f[0x101];
            v6[1] = s_107e5ef3f[0x102];
            v6[2] = s_107e5ef3f[0x103];
            *(&mut v16[0xd] as *mut [u8; 16]) = v6._0_16_;
            v8._8_8_ = v16 as u64;
            v8._0_8_ = 0x1d;
            v37 = 0x1d;
            __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v8);
            v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
            v8._0_16_ = v12._0_16_;
            v37 = v36;
            __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
            if v9[0] != 0xff { // branch-flip
              v8._0_16_ = v9._0_16_;
              v37 = v33;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,1);
            }
            else {
              v24 = *((v9._8_8_ + 0x10) as *mut u64);
              v19 = v33;
              if v24 <= v33 {
                /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
              }
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a1 = 0x1f as *mut ();
            v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1f,1) as *mut u8;
            if v16 != core::ptr::null_mut__ {
              *(v16 as *mut u64) = s_107e5ef3f._273_8_;
              *(&mut v16[8] as *mut u64) = CONCAT17(s_107e5ef3f[0x120],s_107e5ef3f._281_7_);
              v7[1] = s_107e5ef3f[0x121];
              v7[2] = s_107e5ef3f[0x122];
              v7[3] = s_107e5ef3f[0x123];
              v7[4] = s_107e5ef3f[0x124];
              v7[5] = s_107e5ef3f[0x125];
              v7[6] = s_107e5ef3f[0x126];
              v7[7] = s_107e5ef3f[0x127];
              v7[8] = s_107e5ef3f[0x128];
              v7[9] = s_107e5ef3f[0x129];
              v7[10] = s_107e5ef3f[0x12a];
              v7[0xb] = s_107e5ef3f[299];
              v7[0xc] = s_107e5ef3f[300];
              v7[0xd] = s_107e5ef3f[0x12d];
              v7[0xe] = s_107e5ef3f[0x12e];
              v7[0xf] = s_107e5ef3f[0x12f];
              v7[0] = s_107e5ef3f[0x120];
              *(&mut v16[0xf] as *mut [u8; 16]) = v7._0_16_;
              v8._8_8_ = v16 as u64;
              v8._0_8_ = 0x1f;
              v37 = 0x1f;
              __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v8);
              v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
              v8._0_16_ = v12._0_16_;
              v37 = v36;
              __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
              if v9[0] != 0xff { // branch-flip
                v8._0_16_ = v9._0_16_;
                v37 = v33;
                __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,1);
              }
              else {
                v24 = *((v9._8_8_ + 0x10) as *mut u64);
                v19 = v33;
                if v24 <= v33 {
                  /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
                }
              }
              if *((a2 as i64 + 0x408) as *mut i64) != 0 {
                v21 = 0;
                v22 = *((a2 as i64 + 0x3f8) as *mut u64);
                v23 = *((a2 as i64 + 0x3f0) as *mut i64);
                v3._0_16_ = ZEXT816(0x6363636363636363);
                a1 = 0xd29df127ebeef59b as *mut ();
                v24 = v22 & 0xc71ac4e68ddd59f2;
                v17 = *((v23 + v24) as *mut u64);
                v19 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v3._0_16_,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v3._0_16_,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v3._0_16_,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v3._0_16_,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v3._0_16_,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v3._0_16_,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v3._0_16_,1)),-(v17 as u8 == SUB161(v3._0_16_,0))))))))) & 0x8080808080808080;
// label_102d86270:
                if v19 == 0 {
                  if NEON_umaxv(CONCAT17(-(((v17 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v17 as u64) >> 8) as u8 == 0xff),-(v17 as u8 == 0xff)))))))),1) & 1 == 0 {
                    v21 += 8;
                    v24 = v24 + v21 & v22;
                    v17 = *((v23 + v24) as *mut u64);
                    v19 = CONCAT17(-(((v17 as u64) >> 0x38) as u8 == SUB161(v3._0_16_,7)),CONCAT16(-(((v17 as u64) >> 0x30) as u8 == SUB161(v3._0_16_,6)),CONCAT15(-(((v17 as u64) >> 0x28) as u8 == SUB161(v3._0_16_,5)),CONCAT14(-(((v17 as u64) >> 0x20) as u8 == SUB161(v3._0_16_,4)),CONCAT13(-(((v17 as u64) >> 0x18) as u8 == SUB161(v3._0_16_,3)),CONCAT12(-(((v17 as u64) >> 0x10) as u8 == SUB161(v3._0_16_,2)),CONCAT11(-(((v17 as u64) >> 8) as u8 == SUB161(v3._0_16_,1)),-(v17 as u8 == SUB161(v3._0_16_,0))))))))) & 0x8080808080808080;
                    /* kuna: unstructured goto to label_102d86270 */ panic!("kuna: unstructured goto to label_102d86270");
                  }
                  /* kuna: unstructured goto to label_102d863ec */ panic!("kuna: unstructured goto to label_102d863ec");
                }
                v2 = (v19 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v19 >> 7 & 0xff00ff00ff00ff) << 8;
                v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                v25 = v23 + (v24 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v22) * -0x20;
                if *((v25 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v25 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
                  v19 = v19 - 1 & v19;
                  /* kuna: unstructured goto to label_102d86270 */ panic!("kuna: unstructured goto to label_102d86270");
                }
                v21 = *((v25 + -0x10) as *mut i64);
                (**((*((v25 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(v9,v21);
                if v9._8_8_ != -0x38e53b197222a60e || v9._0_8_ != -0x2d620ed814110a65 {
                  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10966d0d8);
                  /* kuna: unstructured goto to label_102d86448 */ panic!("kuna: unstructured goto to label_102d86448");
                }
                if *((v21 + 0x70) as *mut i64) != 0 {
                  v23 = *((v21 + 0x70) as *mut i64) * 0x30;
                  v21 = *((v21 + 0x68) as *mut i64) + 0x18;
                  /* kuna: unstructured goto to label_102d86358 */ panic!("kuna: unstructured goto to label_102d86358");
                }
              }
              /* kuna: unstructured goto to label_102d863ec */ panic!("kuna: unstructured goto to label_102d863ec");
            }
          }
        }
      }
    }
  }
  else {
// label_102d86448:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v26);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a1);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::cloud_model_provider::CloudModelProviderHash_table_capacity_overflow_,0x36,s_10966f3a8);
// label_102d86358:
  loop {
    if (*((v21 + -8) as *mut i64) == 10 && (**((v21 + -0x10) as *mut *mut i64) == 0x74756f726e65706f && *(&mut (*((v21 + -0x10) as *mut *mut i64))[1] as *mut i16) == 0x7265)) {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,v21);
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v12,v9);
      v17 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(&mut v10,v12);
      v8._0_16_ = v12._0_16_;
      v37 = v36;
      __RNvMNtNtCsdUSM20XaA0S_8indexmap5inner5entryINtNtNtB6_3map5entry5EntryNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE3newB21_(v9,&mut v11,v17,v8);
      if v9[0] != 0xff { // branch-flip
        v8._0_16_ = v9._0_16_;
        v37 = v33;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtNtCshdRJxU4jLHg_21delta_model_providers11open_router21OpenRouterModelSourceE13insert_uniqueB1G_(v34,v35,v8,2);
      }
      else {
        v24 = *((v9._8_8_ + 0x10) as *mut u64);
        v19 = v33;
        if v24 <= v33 {
          /* kuna: unstructured goto to label_102d863e0 */ panic!("kuna: unstructured goto to label_102d863e0");
        }
      }
    }
    v21 += 0x30;
    v23 -= 0x30;
    if !(v23 != 0) {
      break;
    }
  }
  /* kuna: unstructured goto to label_102d863ec */ panic!("kuna: unstructured goto to label_102d863ec");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d86484; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider16source_for_model
// Demangled: <delta_model_providers::open_router::OpenRouterModelProvider>::source_for_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider16source_for_model(mut a0: u64, mut a1: u64) -> u8
{
  let mut v1: i64; // stack - 0xa0 | x24
  let mut v2: u64; // stack - 0x98 | x23
  let mut v3: i64; // stack - 0xb8 | x8
  let mut v4: [u8; 16]; // stack - 0x80
  let mut v5: i64; // stack - 0xb0 | tmp_ldxn | x1 | x21 | x8
  let mut v6: u64; // stack - 0xa8 | x0 | x19 | x27
  let mut v7: u64; // x0 | x26
  let mut v8: u64; // x0
  let mut v9: u8; // b8 | d8 | h8 | s8 | w8
  let mut v10: i64; // x22 | x8
  let mut v11: u8; // w20
  let mut v12: *mut u64; // x21
  let mut v13: i64; // x28
  let mut v14: u64; // d9
  let mut v15: i64; // stack - 0xb0 | x21 | x8
  let mut v16: u64; // stack - 0xa8 | x19
  let mut v17: i64; // stack - 0xa0 | x24 | x9
  let mut v18: u64; // stack - 0x98 | x23 | x9
  
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider13model_sources(&mut v3,a0);
  if v16 != 0 {
    v5 = v15;
    if v16 != 1 { // branch-flip
      v7 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCs275vtTs9oZI_19language_model_core15LanguageModelIdECshdRJxU4jLHg_21delta_model_providers(v4,a1);
      v2 = v18;
      v1 = v17;
      v5 = v15;
      v10 = 0;
      v9 = (v7 >> 0x39) as u8;
      v7 &= v18;
      v14 = *((v17 + v7) as *mut u64);
      v6 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == v9),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == v9),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == v9),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == v9),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == v9),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == v9),CONCAT11(-(((v14 as u64) >> 8) as u8 == v9),-(v14 as u8 == v9)))))))) & 0x8080808080808080;
// label_102d86524:
      if v6 != 0 {
        v8 = (v6 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v6 >> 7 & 0xff00ff00ff00ff) << 8;
        v8 = (v8 & 0xffff0000ffff0000) >> 0x10 | (v8 & 0xffff0000ffff) << 0x10;
        v13 = v1 + (v7 + ((LZCOUNT(v8 >> 0x20 | v8 << 0x20) as u64) >> 3) & v2) * -8;
        v8 = *((v13 + -8) as *mut u64);
        if v16 <= v8 { // branch-flip
          v6 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v8,v16,0x1096736a8);
        }
        else {
          if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,v5 + v8 * 0x28) & 1 == 0 {
            v6 = v6 - 1 & v6;
            /* kuna: unstructured goto to label_102d86524 */ panic!("kuna: unstructured goto to label_102d86524");
          }
          v6 = *((v13 + -8) as *mut u64);
          if v6 < v16 {
            /* kuna: unstructured goto to label_102d865b0 */ panic!("kuna: unstructured goto to label_102d865b0");
          }
        }
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v6,v16,0x10966f3c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if NEON_umaxv(CONCAT17(-(((v14 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v14 as u64) >> 8) as u8 == 0xff),-(v14 as u8 == 0xff)))))))),1) & 1 == 0 {
        v10 += 8;
        v7 = v7 + v10 & v2;
        v14 = *((v1 + v7) as *mut u64);
        v6 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == v9),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == v9),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == v9),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == v9),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == v9),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == v9),CONCAT11(-(((v14 as u64) >> 8) as u8 == v9),-(v14 as u8 == v9)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_102d86524 */ panic!("kuna: unstructured goto to label_102d86524");
      }
    }
    else if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a1,v15) & 1 != 0 {
      v6 = 0;
// label_102d865b0:
      v11 = *((v5 + v6 * 0x28 + 0x20) as *mut u8);
      /* kuna: unstructured goto to label_102d865bc */ panic!("kuna: unstructured goto to label_102d865bc");
    }
  }
  v11 = 0xff;
// label_102d865bc:
  v10 = v18 * 8 + 8;
  v5 = v18 + v10 + 9;
  if v18 != 0 && v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17 - v10,v5,8);
  }
  if v16 != 0 {
    v12 = (v15 + 8) as *mut u64;
    v6 = v16;
    loop {
      if 0x19 <= *(&mut v12[-1] as *mut u8) {
        v5 = *(*v12 as *mut i64);
        *(*v12 as *mut i64) = v5 + -1;
        LORelease();
        if v5 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v12);
        }
      }
      v12 = &mut v12[5];
      v6 -= 1;
      if !(v6 != 0) {
        break;
      }
    }
  }
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v3 * 0x28,8);
  }
  return v11;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d87d78; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider3new
// Demangled: <delta_model_providers::open_router::OpenRouterModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut u64, mut a4: u64)
{
  let mut v1: i64; // stack - 0x188 | x26
  let mut v2: i64; // stack - 0x180 | x27
  let mut v3: [u8; 16]; // q0 | stack - 0x80 | stack - 0x87 | stack - 0xc7
  let mut v4: [u8; 15]; // stack - 0x70 | stack - 0x77 | stack - 0xb7
  let mut v5: u64; // stack - 0x1d8
  let mut v6: *mut i64; // x0
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u64; // stack - 0x1d0 | x0
  let mut v9: u64; // stack - 0x1c0
  let mut v10: u64; // stack - 0x1b8
  let mut v11: u64; // stack - 0x1b0
  let mut v12: u64; // d0 | ram 0x10966b5b8 | stack - 0x1a8
  let mut v13: u64; // q0 | ram 0x10966b5c0 | stack - 0x1a0
  let mut v14: u64; // d1 | ram 0x10966b5c8 | stack - 0x198
  let mut v15: u64; // q1 | ram 0x10966b5d0 | stack - 0x190
  let mut v16: i64; // stack - 0x188 | x26
  let mut v17: i64; // stack - 0x180 | x27
  let mut v18: *mut u8; // stack - 0x178
  let mut v19: u64; // stack - 0x170
  let mut v20: *mut u8; // stack - 0x168
  let mut v21: u64; // stack - 0x160
  let mut v22: *mut *const (); // stack - 0x158
  let mut v23: *mut *const (); // stack - 0x150
  let mut v24: *mut *const (); // stack - 0x148
  let mut v25: *mut *const (); // stack - 0x140
  let mut v26: u32; // stack - 0x138
  let mut v27: u64; // stack - 0x118
  let mut v28: u64; // stack - 0x108
  let mut v29: u64; // d0 | stack - 0x100
  let mut v30: u64; // q0 | stack - 0xf8
  let mut v31: u64; // d1 | stack - 0xf0
  let mut v32: u64; // q1 | stack - 0xe8
  let mut v33: u64; // stack - 0xe0 | x0 | x22
  let mut v34: u64; // stack - 0xd8 | x1 | x21
  let mut v35: u64; // stack - 0xd0
  let mut v36: u8; // stack - 0xc8
  let mut v37: u8; // stack - 0x68 | stack - 0xa8
  let mut v38: [u8; 7]; // stack - 0x67 | stack - 0xa7
  let mut v39: u64; // stack - 0xa0
  let mut v40: u64; // stack - 0x98 | x0
  let mut v41: u64; // stack - 0x90 | x1
  let mut v42: [u8; 7]; // stack - 0x87
  let mut v43: [u8; 9]; // stack - 0x80
  let mut v44: [u8; 7]; // stack - 0x77
  let mut v45: u64; // stack - 0x70
  let mut v46: u8; // stack - 0x68
  let mut v47: [u8; 7]; // stack - 0x67
  
  v6 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut i64;
  if v6 != core::ptr::null_mut__ {
    v1 = *v6;
    v2 = v6[1];
    *v6 = v1 + 1;
    v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v12 = dat_10966b5b8;
    v13 = dat_10966b5c0;
    v14 = dat_10966b5c8;
    v15 = dat_10966b5d0;
    v44 = SUB167(dat_10966f3f0,9);
    v43 = SUB169(dat_10966f3f0,0);
    v18 = _OpenRouter_model_catalog_;
    v19 = 0x18;
    v20 = _openrouterOpenRouter_model_catalog_;
    v21 = 10;
    v22 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB7_23OpenRouterModelProvider3new0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBX_EE9call_onceB9_;
    v23 = __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB4_23OpenRouterModelProvider19fetch_model_catalog;
    v24 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB7_23OpenRouterModelProvider3news_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtB7_22OpenRouterCatalogModelEE9call_onceB9_;
    v25 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB7_23OpenRouterModelProvider3news0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtCsdUSM20XaA0S_8indexmap3map8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEE9call_onceB9_;
    v26 = 0;
    v9 = 0;
    v10 = 8;
    v11 = 0;
    v5 = 0;
    v27 = 0;
    v28 = 0;
    v47 = SUB167(dat_10966f400,9);
    v46 = SUB161(dat_10966f400,8);
    v45 = SUB168(dat_10966f400,0);
    v16 = v1;
    v17 = v2;
    v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers11open_router23OpenRouterModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news1_0EBX_(a4);
    v41 = SUB168(v7,8);
    v40 = SUB168(v7,0);
    v29 = *a3;
    v30 = a3[1];
    v31 = a3[2];
    v32 = a3[3];
    v35 = 0;
    v36 = 0;
    v3._7_9_ = v43;
    v3._0_7_ = v42;
    v4._7_8_ = v45;
    v4._0_7_ = v44;
    v38 = v47;
    v37 = v46;
    v39 = 0x10;
    v33 = a1;
    v34 = a2;
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_11open_router23OpenRouterModelProviderNtB1g_22OpenRouterCatalogModelE20refresh_settings_keyB4_(&mut v5,a4);
    memcpy(a0,&mut v5,0x150);
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d88810; symbol: __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB4_23OpenRouterModelProvider19fetch_model_catalog
// Demangled: <delta_model_providers::open_router::OpenRouterModelProvider>::fetch_model_catalog
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB4_23OpenRouterModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut u64; // x0
  let mut v3: [u8; 16]; // q0 | stack - 0x30
  let mut v4: u64; // d0 | stack - 0x30
  let mut v5: u64; // q0 | stack - 0x28
  
  v1 = **((a0 as i64 + 0xf8) as *mut *mut i64);
  **((a0 as i64 + 0xf8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v3 = *((a0 as i64 + 0xf8) as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x248,8) as *mut u64;
    if v2 != core::ptr::null_mut__ {
      v4 = SUB168(v3,0);
      v5 = SUB168(v3,8);
      *v2 = v4;
      v2[1] = v5;
      v2[2] = a1;
      v2[3] = a2;
      *(&mut v2[0x48] as *mut u8) = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x248);
  }
  (*(SoftwareBreakpoint(1,0x102d8888c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d888ac; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router12effort_label
// Demangled: delta_model_providers::open_router::effort_label
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router12effort_label(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64)
{
  let mut v1: *mut i32; // tmp
  let mut v2: u32; // w11
  let mut v3: u8; // tmp
  let mut v4: u8; // w10
  let mut v5: *mut i64; // stack - 0x90 | x19
  let mut v6: [u8; 4]; // stack - 0xb8
  let mut v7: i64; // d0 | stack - 0xa8
  let mut v8: [i32; 4]; // stack - 0x70 | stack - 0x78 | stack - 0xb0 | w8
  let mut v9: *mut i64; // stack - 0x90 | x19 | x24
  let mut v10: *mut *mut i64; // stack - 0x58 | x8
  let mut v11: u64; // x2 | x8 | x9
  let mut v12: u64; // x8 | x9
  let mut v13: *mut u8; // x10 | x22
  let mut v14: i64; // x10 | x20
  let mut v15: *mut u8; // x10 | x22 | x9
  let mut v16: i64; // x23 | x9
  let mut v17: u32; // w0 | w11 | w25 | w9
  let mut v18: i32; // stack - 0xb4 | w9
  let mut v19: i32; // stack - 0xb0 | w8
  let mut v20: i64; // q0 | stack - 0xa0
  let mut v21: i64; // stack - 0x98 | x9
  let mut v22: u64; // stack - 0x88
  let mut v23: i64; // stack - 0x80 | x10 | x20
  let mut v24: *mut i32; // stack - 0x68 | x24
  let mut v25: u64; // stack - 0x60
  
  if a2 == 0 {
    *a0 = 0;
    a0[1] = 1;
    a0[2] = 0;
    return;
  }
  v15 = &mut a1[1];
  v17 = *a1 as u32;
  if (*a1 as u8) < b'\0' {
    if 0xe0 <= v17 { // branch-flip
      v2 = a1[2] & 0x3f | (a1[1] & 0x3f) << 6;
      if 0xf0 <= v17 { // branch-flip
        v15 = &mut a1[4];
        v17 = a1[3] & 0x3f | v2 << 6 | (v17 & 7) << 0x12;
      }
      else {
        v15 = &mut a1[3];
        v17 = v2 | (v17 & 0x1f) << 0xc;
      }
    }
    else {
      v15 = &mut a1[2];
      v17 = a1[1] & 0x3f | (v17 & 0x1f) << 6;
    }
  }
  __RNvNtNtNtCs8Mbv00yxnRz_4core7unicode12unicode_data11conversions8to_upper(v6,v17);
  v14 = 1;
  if v18 != 0 {
    v14 = 2;
  }
  if v19 != 0 {
    v14 = 3;
  }
  v7 = 0;
  v20 = 1;
  v21 = 0;
  v11 = &mut a1[a2] as i64 - v15 as i64;
  v12 = v11 >> 2;
  if v11 & 3 != 0 {
    v12 += 1;
  }
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v7,0,v12 + v14,1,1);
  v16 = 0;
  v9 = &mut v7;
  v22 = 0;
  v23 = v14;
  v8[2] = v19;
  v24 = v8;
  v25 = 3;
  v10 = &mut v9;
  loop {
    v1 = &mut v8[v16];
    v16 += 1;
    __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvNvNtNtNtNtBb_4iter6traits8iterator8Iterator8for_each4callcNCINvXsd_NtCshxvaOLs88l5_5alloc6stringNtB1Y_6StringINtNtBZ_7collect6ExtendcE6extendINtNtNtB11_8adapters5chain5ChainNtNtBb_4char11ToUppercaseNtNtNtBb_3str4iter5CharsEE0E0INtB7_5FnMutTucEE8call_mutCshdRJxU4jLHg_21delta_model_providers(&mut v10,*v1);
    v5 = v9;
    if !(v14 != v16) {
      break;
    }
  }
  loop {
    if v15 == &mut a1[a2] {
      *a0 = v7;
      a0[1] = v20;
      a0[2] = v21;
      return;
    }
    v13 = &mut v15[1];
    v17 = *v15 as u32;
    if b'\0' <= (*v15 as u8) { // branch-flip
      v14 = v5[2];
// label_102d88abc:
      if *v5 == v14 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(v5,v14,1,1,1);
      }
      *((v5[1] + v14) as *mut u8) = v17 as u8;
      v16 = 1;
    }
    else {
      if 0xe0 <= v17 { // branch-flip
        v2 = v15[2] & 0x3f | (v15[1] & 0x3f) << 6;
        if 0xf0 <= v17 { // branch-flip
          v13 = &mut v15[4];
          v17 = v15[3] & 0x3f | v2 << 6 | (v17 & 7) << 0x12;
          v14 = v5[2];
        }
        else {
          v13 = &mut v15[3];
          v17 = v2 | (v17 & 0x1f) << 0xc;
          v14 = v5[2];
        }
      }
      else {
        v13 = &mut v15[2];
        v17 = v15[1] & 0x3f | (v17 & 0x1f) << 6;
        v14 = v5[2];
      }
      if v17 <= 0x7f {
        /* kuna: unstructured goto to label_102d88abc */ panic!("kuna: unstructured goto to label_102d88abc");
      }
      v12 = 3;
      if 0x10000 <= v17 {
        v12 = 4;
      }
      v11 = 2;
      if 0x800 <= v17 {
        v11 = v12;
      }
      if v11 <= ((*v5 - v14) as u64) { // branch-flip
        v16 = v5[1];
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(v5,v14,v11,1,1);
        v16 = v5[1];
      }
      v4 = v17 as u8 & 0x3f | 0x80;
      v15 = (v16 + v14) as *mut u8;
      if 0x800 <= v17 { // branch-flip
        v3 = (v17 >> 6) as u8 & 0x3f | 0x80;
        if v17 >> 0x10 != 0 { // branch-flip
          *v15 = (v17 >> 0x12) as u8 | 0xf0;
          v15[1] = (v17 >> 0xc) as u8 & 0x3f | 0x80;
          v15[2] = v3;
          v15[3] = v4;
          v16 = 4;
        }
        else {
          *v15 = (v17 >> 0xc) as u8 | 0xe0;
          v15[1] = v3;
          v15[2] = v4;
          v16 = 3;
        }
      }
      else {
        *v15 = (v17 >> 6) as u8 | 0xc0;
        v15[1] = v4;
        v16 = 2;
      }
    }
    v5[2] = v16 + v14;
    v15 = v13;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d88c00; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router22open_router_http_error
// Demangled: delta_model_providers::open_router::open_router_http_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router22open_router_http_error(mut a0: u64, mut a1: u64, mut a2: *mut i64, mut a3: u64, mut a4: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x90 | stack - 0xb0 | x24
  let mut v2: [u8; 16]; // q0 | stack - 0x130 | stack - 0x138 | stack - 0xa0 | stack - 0xe8 | stack - 0xf0
  let mut v3: [u8; 16]; // q1 | stack - 0x100 | stack - 0x148 | stack - 0xa8 | stack - 0xb0 | stack - 0xf7 | stack - 0xf8 | x8
  let mut v4: i64; // d0 | stack - 0x148 | x8
  let mut v5: i64; // d0 | stack - 0x100 | stack - 0x148
  let mut v6: *mut u64; // x0 | x25
  let mut v7: u64; // x8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0xf8
  let mut v9: *mut i64; // q0 | stack - 0x140 | stack - 0xf8 | x0 | x24
  let mut v10: u64; // d1 | stack - 0x138
  let mut v11: u64; // q1 | stack - 0x130
  let mut v12: u64; // d0 | stack - 0x128
  let mut v13: [u8; 16]; // d1 | q0 | q1 | ram 0x10966f400 | stack - 0x120 | x8
  let mut v14: u64; // q1 | stack - 0x110
  let mut v15: u64; // stack - 0x108 | x8
  let mut v16: u8; // stack - 0xf8 | w8
  let mut v17: [u8; 7]; // stack - 0xf7
  let mut v18: u64; // d1 | stack - 0x138 | stack - 0xf0
  let mut v19: u64; // q1 | stack - 0x130 | stack - 0xe8
  let mut v20: u64; // d0 | stack - 0x128 | stack - 0xe0
  let mut v21: u64; // q0 | stack - 0x120 | stack - 0xd8
  let mut v22: u64; // d1 | stack - 0x118 | stack - 0xd0 | x8
  let mut v23: [u8; 16]; // q0 | q1 | stack - 0xc8 | x8
  let mut v24: u64; // d0 | stack - 0x128 | stack - 0x90 | stack - 0xb0 | stack - 0xe0 | x24
  let mut v25: i64; // q0 | stack - 0x120 | stack - 0x88 | stack - 0xa8 | stack - 0xd8 | x8
  let mut v26: u64; // d1 | stack - 0x118 | stack - 0x80 | stack - 0xd0
  let mut v27: u64; // q1 | stack - 0x110 | stack - 0x78 | stack - 0xc8
  let mut v28: u64; // stack - 0x108 | stack - 0x70 | stack - 0xc0 | x8
  
  v1 = *(*(&mut a2[1] as *mut [u8; 16]) as *mut u64);
  v25 = a2[2];
  v3._0_16_ = *(&mut a2[1] as *mut [u8; 16]);
  v2._0_16_ = ZEXT816(0);
  v24 = v1;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v4,v3);
  if v4 != -1 { // branch-flip
    v24 = v12;
    v25 = v13._0_8_;
    v26 = v13._8_8_;
    v27 = v14;
    v28 = v15;
    v2._8_8_ = v11;
    v2._0_8_ = v10;
    v3._8_8_ = v9 as u64;
    v3._0_8_ = v4;
    v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_error_,5,v3) as *mut u64;
    if v6 != core::ptr::null_mut__ {
      v7 = *v6 ^ 0x8000000000000000;
      if 0 <= (*v6 as i64) {
        v7 = 5;
      }
      if 3 <= (v7 as i64) { // branch-flip
        if v7 != 3 { // branch-flip
          if v7 != 4 { // branch-flip
            v12 = SUB168(dat_10966f3f0,8);
            v11 = SUB168(dat_10966f3f0,0);
            v13._0_16_ = dat_10966f400;
            v4 = 0;
            v9 = 0x8 as *mut i64;
            v10 = 0;
            __RNvXNtCsdUSM20XaA0S_8indexmap5innerINtB2_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtCs8Mbv00yxnRz_4core5clone5Clone10clone_fromCshdRJxU4jLHg_21delta_model_providers(&mut v4,v6);
            v5 = v4;
            v17 = ((v9 as u64) >> 8) as [u8; 7];
            v16 = SUB81(v9,0);
            v18 = v10;
            v19 = v11;
            v20 = v12;
            v21 = v13._0_8_;
            v22 = v13._8_8_;
            v23._0_16_ = *(&mut v6[7] as *mut [u8; 16]);
          }
          else {
            __RINvXNvMNtCshxvaOLs88l5_5alloc5sliceSp9to_vec_inNtNtCsiplOEWqr4uH_10serde_json5value5ValueNtB3_10ConvertVec6to_vecNtNtB8_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v5 as u64 | 8,v6[2],v6[3]);
            v5 = -0x7ffffffffffffffc;
          }
        }
        else {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5 as u64 | 8,&mut v6[1]);
          v5 = -0x7ffffffffffffffd;
        }
      }
      else if v7 != 0 { // branch-flip
        if v7 != 1 { // branch-flip
          v8 = *(&mut v6[1] as *mut [u8; 16]);
          v18 = SUB168(v8,8);
          v17 = SUB167(v8,1);
          v16 = SUB161(v8,0);
          v5 = -0x7ffffffffffffffe;
        }
        else {
          v16 = *(&mut v6[1] as *mut u8);
          v5 = -0x7fffffffffffffff;
        }
      }
      else {
        v5 = -0x8000000000000000;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(v3);
      v24 = v20;
      v25 = v21;
      v26 = v22;
      v27 = v23._0_8_;
      v28 = v23._8_8_;
      v3[8] = v16;
      v3._0_8_ = v5;
      v3._9_7_ = v17;
      v2._8_8_ = v19;
      v2._0_8_ = v18;
      __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router26open_router_provider_error(a0,v3,a1,a3,a4);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v5);
      if *a2 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,*a2,1);
      return;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(v3);
  }
  else {
    if *v9 != 1 { // branch-flip
      if (*v9 == 0 && (v9[2] != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[1],v9[2],1);
      }
    }
    else {
      v7 = v9[1] & 3;
      if 2 <= v7 - 2 && v7 != 0 {
        v3._8_8_ = v9[1] - 1;
        v3[0] = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v3[8]);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x28,8);
  }
  __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(a0,0x10966f4e0,a1,a2,a3,a4);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8b43c; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router25open_router_request_error
// Demangled: delta_model_providers::open_router::open_router_request_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router25open_router_request_error(mut a0: u64, mut a1: *mut i64)
{
  let mut v1: u16; // w22
  let mut v2: i64; // x20
  let mut v3: i64; // x21
  let mut v4: i64; // x22
  let mut v5: *mut u64; // x23
  let mut v6: [u8; 16]; // x1:x0
  
  v2 = *a1;
  if v2 < 0 {
    __RNvXs4_Cs6bkl8SmslFi_7open_aiNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_12RequestErrorE4from(a1); // tail-call
    return;
  }
  v3 = a1[6];
  v1 = *(&mut a1[7] as *mut u16);
  v6 = __RNvCsbnwP9qs21sf_19model_request_retry18retry_after_header(v3);
  __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router22open_router_http_error(a0,v1,&mut a1[3],SUB168(v6,0),SUB168(v6,8));
  if *((v3 + 0x50) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v3 + 0x48) as *mut u64),*((v3 + 0x50) as *mut i64) << 2,2);
  }
  v4 = *((v3 + 0x28) as *mut i64);
  if v4 != 0 {
    v5 = (*((v3 + 0x20) as *mut i64) + 0x30) as *mut u64;
    loop {
      if v5[2] != 0 {
        (**((v5[2] + 0x20) as *mut *mut *const ()))(v5[5],v5[3],v5[4]);
      }
      (**((v5[-3] + 0x20) as *mut *mut *const ()))(*v5,v5[-2],v5[-1]);
      v5 = &mut v5[0xd];
      v4 -= 1;
      if !(v4 != 0) {
        break;
      }
    }
  }
  if *((v3 + 0x18) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v3 + 0x20) as *mut u64),*((v3 + 0x18) as *mut i64) * 0x68,8);
  }
  v4 = *((v3 + 0x40) as *mut i64);
  if v4 != 0 {
    v5 = (*((v3 + 0x38) as *mut i64) + 0x38) as *mut u64;
    loop {
      (**((v5[-3] + 0x20) as *mut *mut *const ()))(*v5,v5[-2],v5[-1]);
      v5 = &mut v5[9];
      v4 -= 1;
      if !(v4 != 0) {
        break;
      }
    }
  }
  if *((v3 + 0x30) as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v3 + 0x38) as *mut u64),*((v3 + 0x30) as *mut i64) * 0x48,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,0x60,8);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v2,1); // tail-call
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8b5b0; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router26icon_for_open_router_model
// Demangled: delta_model_providers::open_router::icon_for_open_router_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router26icon_for_open_router_model(mut a0: *mut u8) -> u32 // return-dupe x7, return-dupe x6
{
  let mut v1: u8; // w15
  let mut v2: u32; // w16
  let mut v3: i64; // stack - 0x68 | x8
  let mut v4: *mut u8; // stack - 0x50 | x19
  let mut v5: u32; // w0
  let mut v6: u64; // x11 | x8
  let mut v7: i64; // x9
  let mut v8: *mut u8; // stack - 0x50 | x19 | x9
  let mut v9: u64; // x11 | x13 | x8
  let mut v10: u32; // w12 | w16
  let mut v11: u64; // x11 | x13
  let mut v12: *mut u8; // x13
  let mut v13: u64; // stack - 0x60 | x8
  let mut v14: i64; // stack - 0x38 | stack - 0x48 | x8
  let mut v15: u64; // stack - 0x40
  let mut v16: i64; // stack - 0x38 | stack - 0x48 | x8
  let mut v17: u64; // stack - 0x30
  let mut v18: u8; // stack - 0x28
  
  v6 = *a0 as u64;
  v7 = v6 - 0x17;
  if *a0 <= 0x17 {
    v7 = 0;
  }
  if v7 != 0 { // branch-flip
    if v7 != 1 { // branch-flip
      v6 = *(&mut a0[0x10] as *mut u64);
      v8 = (*(&mut a0[8] as *mut i64) + 0x10) as *mut u8;
    }
    else {
      v8 = *(&mut a0[8] as *mut *mut u8);
      v6 = *(&mut a0[0x10] as *mut u64);
    }
  }
  else {
    v8 = &mut a0[1];
  }
  v11 = 0;
  loop {
    if v11 == v6 {
      v9 = v6;
      break;
    }
    v12 = &mut (&mut v8[v11])[1];
    v1 = v8[v11];
    v10 = v1 as u32;
    if (v1 as u8) <= 0xff {
      if 0xe0 <= v10 { // branch-flip
        v2 = v8[v11 + 2] & 0x3f | (v8[v11 + 1] & 0x3f) << 6;
        if 0xf0 <= v10 { // branch-flip
          v12 = &mut v8[v11 + 4];
          v10 = v8[v11 + 3] & 0x3f | v2 << 6 | (v10 & 7) << 0x12;
        }
        else {
          v12 = &mut v8[v11 + 3];
          v10 = v2 | (v10 & 0x1f) << 0xc;
        }
      }
      else {
        v12 = &mut v8[v11 + 2];
        v10 = v8[v11 + 1] & 0x3f | (v10 & 0x1f) << 6;
      }
    }
    v9 = v11;
    v11 = v12 as i64 - v8 as i64;
    if !(v10 == 0x7e) {
      break;
    }
  }
  v14 = v6 - v9;
  v8 = &mut v8[v9];
  v15 = 0;
  v18 = 1;
  v17 = 0x2f0000002f;
  v4 = v8;
  v16 = v14;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v3,&mut v4);
  if v3 != 1 {
    v5 = 0x110000;
    return v5;
  }
  match v13 {
    4 => {
      /* kuna: unstructured goto to label_102d8b800 */ panic!("kuna: unstructured goto to label_102d8b800");
    }
    6 => {
      if *(v8 as *mut i32) == 0x6e65706f && *(&mut v8[4] as *mut i16) == 0x6961 {
        v5 = 0xd0000;
        return v5;
      }
      if *(v8 as *mut i32) != 0x676f6f67 || *(&mut v8[4] as *mut i16) != 0x656c {
        return 0x110000;
      }
      v5 = 0x80000;
      return v5;
    }
    8 => {
      if *(v8 as *mut i64) != 0x6b65657370656564 {
        return 0x110000;
      }
      v5 = 0x50000;
      return v5;
    }
    9 => {
      if *(v8 as *mut i64) != 0x69706f7268746e61 || v8[8] != 99 {
        return 0x110000;
      }
      v5 = 0x10000;
      return v5;
    }
    10 => {
      if *(v8 as *mut i64) != 0x746f68736e6f6f6d || *(&mut v8[8] as *mut i16) != 0x6961 {
        v5 = 0x110000;
        return v5;
      }
      return 0x101;
    }
    _ => {
      return 0x110000;
    }
    
  }
// label_102d8b800:
  if *(v8 as *mut i32) == 0x69612d78 {
    v5 = 0x130000;
    return v5;
  }
  if *(v8 as *mut i32) != 0x69612d7a {
    v5 = 0x110000;
    return v5;
  }
  return 0x401;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8b878; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router26open_router_provider_error
// Demangled: delta_model_providers::open_router::open_router_provider_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers11open_router26open_router_provider_error(mut a0: *mut u64, mut a1: u64, mut a2: u32, mut a3: u64, mut a4: u64)
{
  let mut v1: *mut u8; // stack - 0x90 | stack - 0xb8 | x0 | x11 | x26
  let mut v2: u8; // w9
  let mut v3: u32; // w10 | w11 | w9
  let mut v4: u64; // q0 | ram 0x10966f4e8
  let mut v5: u64; // stack - 0x98 | x25
  let mut v6: *mut u64; // stack - 0x80 | x8
  let mut v7: u8; // stack - 0x61
  let mut v8: *mut i64; // x0
  let mut v9: *mut (); // x0 | x24
  let mut v10: *mut u8; // stack - 0x90 | stack - 0xb8 | x0 | x19 | x26
  let mut v11: u64; // x8
  let mut v12: u32; // w0 | w1 | w10 | w21 | w22 | w8 | w9
  let mut v13: u64; // x1 | x10 | x21
  let mut v14: *mut i64; // x16
  let mut v15: *mut (); // x19
  let mut v16: u64; // x0 | x19 | x21
  let mut v17: i64; // x23
  let mut v18: i64; // stack - 0x88 | stack - 0xb0 | x0 | x12 | x21 | x25
  let mut v19: u64; // stack - 0x98 | x12 | x25
  let mut v20: bool; // w26
  let mut v21: i32; // w27
  let mut v22: u32; // stack - 0xa4 | w28 | w8
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: *mut i64; // stack - 0xc8 | x16 | x26
  let mut v25: *mut u8; // stack - 0x90 | stack - 0xb8 | x0 | x26
  let mut v26: u64; // stack - 0x88 | stack - 0xb0 | x12 | x25 | x28 | x3 | x8
  let mut v27: *mut u8; // stack - 0x90 | x26
  let mut v28: u64; // stack - 0x88 | x12
  let mut v29: u64; // stack - 0x78
  let mut v30: u64; // stack - 0x70
  
  v8 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_message_,7,a1) as *mut i64;
  if v8 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_102d8b8ec */ panic!("kuna: unstructured goto to label_102d8b8ec");
  }
  if *v8 != -0x7ffffffffffffffd {
    /* kuna: unstructured goto to label_102d8b8ec */ panic!("kuna: unstructured goto to label_102d8b8ec");
  }
  v17 = v8[3];
  if 0 <= v17 {
    /* kuna: unstructured goto to label_102d8bba4 */ panic!("kuna: unstructured goto to label_102d8bba4");
  }
  v16 = 0;
// label_102d8b8e0:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v17);
// label_102d8b8ec:
  v10 = _OpenRouter_returned_an_unknown_error_metadata_error_typebaseten_;
  v17 = 0x24;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x24,1) as *mut ();
// label_102d8b90c:
  v16 = 1;
  if v9 != core::ptr::null_mut__ {
    memcpy(v9,v10,v17);
    v8 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_codeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,a1) as *mut i64;
    if v8 != core::ptr::null_mut__ {
      loop {
        if *v8 == -0x7ffffffffffffffd {
          v18 = v8[3];
          if v18 <= -1 {
            v16 = 0;
// label_102d8b954:
            v8 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v18) as *mut i64;
            /* kuna: unstructured goto to label_102d8b960 */ panic!("kuna: unstructured goto to label_102d8b960");
          }
          v19 = v18;
          if v18 == 0 {
            v25 = 0x1 as *mut u8;
            v26 = 0;
            v12 = 1;
            /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
          }
          v15 = v8[2] as *mut ();
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v16 = 1;
          v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,1) as *mut u8;
          if v10 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_102d8b954 */ panic!("kuna: unstructured goto to label_102d8b954");
          }
          memcpy(v10,v15,v18);
          if v18 != 1 {
            /* kuna: unstructured goto to label_102d8b9b0 */ panic!("kuna: unstructured goto to label_102d8b9b0");
          }
// label_102d8ba04:
          v2 = *v10;
          v12 = 0x101;
          v25 = v10;
          if (v2 == b'+' || (v2 == b'-')) {
            v26 = 1;
            /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
          }
// label_102d8ba3c:
          v13 = (v2 == b'+') as u64;
          v1 = v10;
          if v2 == b'+' {
            v1 = &mut v10[1];
          }
          v11 = v18 - v13;
          v26 = v18;
          if 5 <= v11 {
            v12 = 0;
            /* kuna: unstructured goto to label_102d8bad4 */ panic!("kuna: unstructured goto to label_102d8bad4");
          }
          if v11 == 0 {
            v12 = 0;
            /* kuna: unstructured goto to label_102d8bb34 */ panic!("kuna: unstructured goto to label_102d8bb34");
          }
          v12 = (*v1 as u8) as u32 - 0x30;
          if 9 < v12 {
            /* kuna: unstructured goto to label_102d8bb28 */ panic!("kuna: unstructured goto to label_102d8bb28");
          }
          if v11 == 1 {
            /* kuna: unstructured goto to label_102d8bb34 */ panic!("kuna: unstructured goto to label_102d8bb34");
          }
          if 9 < (v1[1] as u8) as u32 - 0x30 {
            /* kuna: unstructured goto to label_102d8bb28 */ panic!("kuna: unstructured goto to label_102d8bb28");
          }
          v12 = ((v1[1] as u8) as u32 - 0x30) + v12 * 10;
          if v11 == 2 {
            /* kuna: unstructured goto to label_102d8bb34 */ panic!("kuna: unstructured goto to label_102d8bb34");
          }
          if 9 < (v1[2] as u8) as u32 - 0x30 {
            /* kuna: unstructured goto to label_102d8bb28 */ panic!("kuna: unstructured goto to label_102d8bb28");
          }
          v12 = ((v1[2] as u8) as u32 - 0x30) + v12 * 10;
          if v11 == 3 {
            /* kuna: unstructured goto to label_102d8bb34 */ panic!("kuna: unstructured goto to label_102d8bb34");
          }
          if 9 < (v1[3] as u8) as u32 - 0x30 {
            /* kuna: unstructured goto to label_102d8bb28 */ panic!("kuna: unstructured goto to label_102d8bb28");
          }
          v12 = (((v1[3] as u8) as u32 - 0x30) + v12 * 10) * 0x10000;
          /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
        }
// label_102d8b960:
        v5 = 0;
        v27 = 0x1 as *mut u8;
        v28 = 0;
        v30 = 0x60000020;
        v6 = &mut v5;
        v29 = 0x109670ec8;
        if __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v8,&mut v6) == 0 {
          v19 = v5;
          if v5 == 0xffffffffffffffff {
            v25 = v27;
            v26 = v28;
            v18 = 0;
            v20 = 1;
            /* kuna: unstructured goto to label_102d8bbf4 */ panic!("kuna: unstructured goto to label_102d8bbf4");
          }
          v18 = v28;
          v10 = v27;
          if v28 == 1 {
            /* kuna: unstructured goto to label_102d8ba04 */ panic!("kuna: unstructured goto to label_102d8ba04");
          }
// label_102d8b9b0:
          v25 = v10;
          if v18 != 0 {
            v2 = *v10;
            /* kuna: unstructured goto to label_102d8ba3c */ panic!("kuna: unstructured goto to label_102d8ba3c");
          }
          v12 = 1;
          v26 = v18;
          /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
        }
        v8 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_,0x37,&mut v7,0x109670ca0,0x109670f40) as *mut i64;
// label_102d8bba4:
        if v17 != 0 {
          /* kuna: unstructured goto to label_102d8bba8 */ panic!("kuna: unstructured goto to label_102d8bba8");
        }
        v9 = 0x1 as *mut ();
        v8 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_codeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,a1) as *mut i64;
        if v8 == core::ptr::null_mut__ {
          break;
        }
      }
    }
    v18 = 0;
    v19 = 0xffffffffffffffff;
    v20 = 1;
    /* kuna: unstructured goto to label_102d8bbf4 */ panic!("kuna: unstructured goto to label_102d8bbf4");
  }
  /* kuna: unstructured goto to label_102d8b8e0 */ panic!("kuna: unstructured goto to label_102d8b8e0");
// label_102d8bb34:
  v12 <<= 0x10;
  /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
// label_102d8bb28:
  v12 = 0x101;
  /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
// label_102d8bba8:
  v10 = v8[2] as *mut u8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,1) as *mut ();
  /* kuna: unstructured goto to label_102d8b90c */ panic!("kuna: unstructured goto to label_102d8b90c");
  loop {
    v12 = ((v12 & 0xffff) + (v12 & 0xffff) * 4) * 2;
    if v12 & 0xf0000 != 0 {
      v12 = 0x201;
      if 10 <= (v10[v13] as u8) as u32 - 0x30 {
        v12 = 0x101;
      }
      /* kuna: unstructured goto to label_102d8bb38 */ panic!("kuna: unstructured goto to label_102d8bb38");
    }
    v3 = (v10[v13] as u8) as u32 - 0x30;
    if 10 <= v3 {
      /* kuna: unstructured goto to label_102d8bb28 */ panic!("kuna: unstructured goto to label_102d8bb28");
    }
    v12 = (v12 & 0xffff) + (v3 & 0xffff);
    v13 += 1;
    v11 -= 1;
    if v12 >> 0x10 != 0 {
      break;
    }
// label_102d8bad4:
    if v11 == 0 {
      /* kuna: unstructured goto to label_102d8bb34 */ panic!("kuna: unstructured goto to label_102d8bb34");
    }
  }
  v12 = 0x201;
// label_102d8bb38:
  v20 = 0;
  v3 = 0;
  if ((v12 + 0xfc180000 < 0xfc7c0000) | v12) & 1 == 0 {
    v3 = v12 >> 0x10;
  }
  v18 = v3 as u64;
// label_102d8bbf4:
  v23 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(a1,__metadata_error_typebaseten_,0x14);
  v13 = SUB168(v23,8);
  v8 = SUB168(v23,0);
  v22 = a4 as u32;
  if v8 == core::ptr::null_mut__ {
    v24 = core::ptr::null_mut__;
    v21 = 1;
// label_102d8c2e8:
    v12 = v18 as u32;
    if a2 & 0xffff != 0 {
      v12 = a2;
    }
    v18 = v12 as u64;
    v3 = (v12 & 0xffff) - 0x19c;
    if 0xb <= v3 || 1 << ((v3 & 0x1f) as u64) & 0x403 == 0 { // branch-flip
      if v12 & 0xffff != 0 {
        /* kuna: unstructured goto to label_102d8c350 */ panic!("kuna: unstructured goto to label_102d8c350");
      }
      v16 = 0xe;
    }
    else {
      v16 = 10;
    }
    if v21 == 0 {
      /* kuna: unstructured goto to label_102d8c33c */ panic!("kuna: unstructured goto to label_102d8c33c");
    }
// label_102d8c31c:
    a4 = v19;
    v10 = v25;
    /* kuna: unstructured goto to label_102d8c4b8 */ panic!("kuna: unstructured goto to label_102d8c4b8");
  }
  if *v8 != -0x7ffffffffffffffd {
    v24 = core::ptr::null_mut__;
    v21 = 1;
    /* kuna: unstructured goto to label_102d8c2e8 */ panic!("kuna: unstructured goto to label_102d8c2e8");
  }
  v21 = 0;
  v24 = v8[2] as *mut i64;
  a4 = v8[3];
  match a4 {
    6 => {
      a4 = 6;
      if *(v24 as *mut i32) != 0x76726573 || *((v24 as i64 + 4) as *mut i16) != 0x7265 {
// label_102d8c2e4:
        v21 = 0;
        /* kuna: unstructured goto to label_102d8c2e8 */ panic!("kuna: unstructured goto to label_102d8c2e8");
      }
      /* kuna: unstructured goto to label_102d8bf98 */ panic!("kuna: unstructured goto to label_102d8bf98");
    }
    7 => {
      if *(v24 as *mut i32) != 0x75666572 || *((v24 as i64 + 3) as *mut i32) != 0x6c617375 { // branch-flip
        a4 = 7;
        if *(v24 as *mut i32) != 0x656d6974 || *((v24 as i64 + 3) as *mut i32) != 0x74756f65 {
          /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
        }
        v16 = 0xc;
        v13 = v18;
      }
      else {
        a4 = 7;
        v16 = 5;
        v13 = v18;
      }
    }
    8 => {
      a4 = 8;
      if *v24 != 0x64657070616d6e75 {
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
// label_102d8bf98:
      v16 = 0xd;
      v13 = v18;
    }
    9 => {
      a4 = 9;
      if *v24 != 0x6e756f665f746f6e || *(&mut v24[1] as *mut u8) != b'd' {
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      v16 = 6;
      v13 = v18;
    }
    0xd => {
      if *v24 != 0x7365636f72706e75 || *((v24 as i64 + 5) as *mut i64) != 0x656c626173736563 { // branch-flip
        a4 = 0xd;
        if *v24 != 0x5f64696c61766e69 || *((v24 as i64 + 5) as *mut i64) != 0x6567616d695f6469 {
          /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
        }
      }
      else {
        a4 = 0xd;
      }
      /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
    }
    0xe => {
      if *v24 != 0x69746e6568747561 || *((v24 as i64 + 6) as *mut i64) != 0x6e6f697461636974 {
        a4 = 0xe;
        if *v24 == 0x5f64696c61766e69 && *((v24 as i64 + 6) as *mut i64) == 0x74706d6f72705f64 {
          /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
        }
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      a4 = 0xe;
      v16 = 3;
      v13 = v18;
    }
    0xf => {
      if *v24 != 0x6f6e5f6567616d69 || *((v24 as i64 + 7) as *mut i64) != 0x646e756f665f746f {
        if ((*v24 != 0x745f676e69727473 || *((v24 as i64 + 7) as *mut i64) != 0x676e6f6c5f6f6f74 && (*v24 != 0x5f64696c61766e69 || *((v24 as i64 + 7) as *mut i64) != 0x747365757165725f)) && (*v24 != 0x6f745f6567616d69 || *((v24 as i64 + 7) as *mut i64) != 0x656772616c5f6f6f)) {
          a4 = 0xf;
          if *v24 != 0x6f745f6567616d69 || *((v24 as i64 + 7) as *mut i64) != 0x6c6c616d735f6f6f {
            /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
          }
        }
        else {
          a4 = 0xf;
        }
        /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
      }
      a4 = 0xf;
      v16 = 6;
      v13 = v18;
    }
    0x10 => {
      a4 = 0x10;
      if *v24 != 0x5f746e656d796170 || v24[1] != 0x6465726975716572 {
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      v16 = 7;
      v13 = v18;
    }
    0x11 => {
      if (*v24 != 0x697373696d726570 || v24[1] != 0x65696e65645f6e6f) || *(&mut v24[2] as *mut u8) != b'd' {
        a4 = 0x11;
        if (*v24 == 0x5f64616f6c796170 && v24[1] == 0x6772616c5f6f6f74) && *(&mut v24[2] as *mut u8) == b'e' {
          /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
        }
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      a4 = 0x11;
      v16 = 4;
      v13 = v18;
    }
    0x13 => {
      if (*v24 != 0x6d696c5f65746172 || v24[1] != 0x65656378655f7469) || *((v24 as i64 + 0xb) as *mut i64) != 0x6465646565637865 { // branch-flip
        if (*v24 != 0x72656469766f7270 || v24[1] != 0x616f6c7265766f5f) || *((v24 as i64 + 0xb) as *mut i64) != 0x646564616f6c7265 { // branch-flip
          if (*v24 == 0x656b6f745f78616d && v24[1] == 0x65656378655f736e) && *((v24 as i64 + 0xb) as *mut i64) == 0x6465646565637865 {
            a4 = 0x13;
            /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
          }
          v16 = 10;
          a4 = 0x13;
          if (*v24 != 0x69646e6f63657270 || v24[1] != 0x6961665f6e6f6974) || *((v24 as i64 + 0xb) as *mut i64) != 0x64656c6961665f6e {
            /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
          }
          v13 = v18;
        }
        else {
          a4 = 0x13;
          v16 = 9;
          v13 = v18;
        }
      }
      else {
        a4 = 0x13;
        v16 = 8;
        v13 = v18;
      }
    }
    0x14 => {
      if (*v24 != 0x72656469766f7270 || v24[1] != 0x6c696176616e755f) || *(&mut v24[2] as *mut i32) != 0x656c6261 {
        a4 = 0x14;
        if (*v24 == 0x696c5f6e656b6f74 && v24[1] == 0x656378655f74696d) && *(&mut v24[2] as *mut i32) == 0x64656465 {
          /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
        }
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      a4 = 0x14;
      v16 = 0xd;
      v13 = v18;
    }
    0x15 => {
      a4 = 0x15;
      if (*v24 != 0x6f645f6567616d69 || v24[1] != 0x665f64616f6c6e77) || *((v24 as i64 + 0xd) as *mut i64) != 0x64656c6961665f64 {
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
// label_102d8c468:
      v16 = 10;
      v13 = v18;
    }
    0x17 => {
      a4 = 0x17;
      if (*v24 != 0x5f747865746e6f63 || v24[1] != 0x655f6874676e656c) || *((v24 as i64 + 0xf) as *mut i64) != 0x6465646565637865 {
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      v16 = 0;
      v13 = v18;
    }
    0x18 => {
      if (*v24 != 0x5f746e65746e6f63 || v24[1] != 0x765f7963696c6f70) || v24[2] != 0x6e6f6974616c6f69 {
        a4 = 0x18;
        if (*v24 == 0x726f707075736e75 && v24[1] == 0x67616d695f646574) && v24[2] == 0x74616d726f665f65 {
          /* kuna: unstructured goto to label_102d8c468 */ panic!("kuna: unstructured goto to label_102d8c468");
        }
        /* kuna: unstructured goto to label_102d8c2e4 */ panic!("kuna: unstructured goto to label_102d8c2e4");
      }
      a4 = 0x18;
      v16 = 5;
      v13 = v18;
    }
    _ => {
      /* kuna: unstructured goto to label_102d8c2e8 */ panic!("kuna: unstructured goto to label_102d8c2e8");
    }
    
  }
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = 1;
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut u8;
    if v10 != core::ptr::null_mut__ {
      break;
    }
    loop {
      v18 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v21,a4);
      v24 = v14;
// label_102d8c350:
      v23 = __RNvMs_Cs275vtTs9oZI_19language_model_coreNtB4_21ProviderErrorCategory16from_http_status(v18,v9,v17);
      v13 = SUB168(v23,8);
      v16 = SUB168(v23,0);
      if v21 != 0 {
        /* kuna: unstructured goto to label_102d8c31c */ panic!("kuna: unstructured goto to label_102d8c31c");
      }
// label_102d8c33c:
      if 0 <= (a4 as i64) {
        break;
      }
      v21 = 0;
    }
    if a4 == 0 {
      v10 = 0x1 as *mut u8;
      /* kuna: unstructured goto to label_102d8c494 */ panic!("kuna: unstructured goto to label_102d8c494");
    }
  }
  memcpy(v10,v24,a4);
// label_102d8c494:
  if v19 == 0 {
    v20 = 1;
  }
  if !v20 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v19,1);
  }
  v26 = a4;
// label_102d8c4b8:
  v4 = dat_10966f4e8;
  a0[10] = dat_10966f4e0;
  a0[0xb] = v4;
  a0[0xc] = dat_10966f4f0;
  *(&mut a0[0xd] as *mut i16) = a2 as i16;
  a0[6] = v10 as u64;
  a0[7] = v26;
  a0[2] = v17;
  a0[3] = v9 as u64;
  a0[4] = v17;
  a0[5] = a4;
  a0[8] = a3;
  *(&mut a0[9] as *mut u32) = v22;
  *a0 = v16;
  a0[1] = v13;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8c514; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible24derive_opaque_session_id
// Demangled: delta_model_providers::open_ai_compatible::derive_opaque_session_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible24derive_opaque_session_id(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: u32; // w8
  let mut v2: *mut (); // x21 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98
  let mut v4: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1d0
  let mut v5: [u64; 8]; // d0 | d1 | d2 | q0 | q1 | stack - 0x118 | stack - 0x150 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x188
  let mut v6: [u8; 16]; // q0 | ram 0x107e5f148 | stack - 0x1b0
  let mut v7: [u8; 16]; // d0 | q0 | ram 0x107dc8e10 | stack - 0x118 | stack - 0x120 | stack - 0x188 | stack - 0x190 | x22 | x8
  let mut v8: [u8; 16]; // q1 | stack - 0x140 | stack - 0x1b0 | stack - 0x1c0
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | x0
  let mut v10: u8; // stack - 0xc1 | w8
  let mut v11: *mut u8; // stack - 0xc0 | x24
  let mut v12: u8; // stack - 0x61
  let mut v13: i64; // stack - 0xa8 | x0
  let mut v14: *mut u8; // x1 | x20
  let mut v15: u64; // x2
  let mut v16: u64; // stack - 0x78 | stack - 0xe0 | x21 | x22 | x23 | x8
  let mut v17: i64; // stack - 0x120 | x22
  let mut v18: u64; // x1 | x22 | x23 | x24 | x25
  let mut v19: [u8; 16]; // q1 | ram 0x107e5f158 | stack - 0x1a0
  let mut v20: u64; // d0 | stack - 0x120 | stack - 0x190 | x2 | x8
  let mut v21: u8; // stack - 0x148 | stack - 0xd8 | w22
  let mut v22: [u8; 7]; // stack - 0x147
  let mut v23: [u8; 16]; // q0 | stack - 0x130 | stack - 0x1a0 | stack - 0x1d0
  let mut v24: u64; // d1 | stack - 0x110 | stack - 0x180
  let mut v25: u64; // q1 | stack - 0x108 | stack - 0x178
  let mut v26: u64; // d0 | stack - 0x100 | stack - 0x170
  let mut v27: u64; // q0 | stack - 0x168 | stack - 0xf8
  let mut v28: u64; // d1 | stack - 0x160 | stack - 0xf0
  let mut v29: u64; // q1 | stack - 0x158 | stack - 0xe8
  let mut v30: u64; // d2 | stack - 0x150 | stack - 0x78 | stack - 0xe0 | x21
  let mut v31: u64; // q2 | stack - 0xd8
  let mut v32: *mut *const (); // stack - 0xb8
  let mut v33: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | x8
  let mut v34: [u8; 16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  let mut v35: u64; // stack - 0x80
  let mut v36: u64; // stack - 0x78 | stack - 0xe0 | x21
  
  v21 = 0;
  v5[6] = 0;
  v5[7] = 0;
  v5[4] = 0;
  v5[5] = 0;
  v5[2] = 0;
  v5[3] = 0;
  v5[0] = 0;
  v5[1] = 0;
  v6._0_16_ = dat_107e5f148;
  v19._0_16_ = dat_107e5f158;
  v20 = 0;
  if 0x40 <= a2 { // branch-flip
    v18 = a2 & 0x3f;
    v20 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a1);
    memcpy(v5,(a1 as i64 + (a2 & 0x7fffffffffffffc0)) as *mut (),v18);
    v21 = v18 as u8;
    if v18 == 0x3f {
      /* kuna: unstructured goto to label_102d8c634 */ panic!("kuna: unstructured goto to label_102d8c634");
    }
// label_102d8c5a0:
    *((v5 as i64 + v18) as *mut u8) = 0;
    v1 = v18 as i32 + 1;
    v21 = v1 as u8;
    v18 = v1 as u64 & 0xff;
    v15 = 0x40 - v18;
    v16 = a4 - v15;
    if v15 <= a4 {
      v2 = (a3 as i64 + v15) as *mut ();
      memcpy((v5 as i64 + v18) as *mut (),a3,v15);
      v20 += 1;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
      a3 = v2;
      a4 = v16;
      /* kuna: unstructured goto to label_102d8c67c */ panic!("kuna: unstructured goto to label_102d8c67c");
    }
// label_102d8c664:
    memcpy((v5 as i64 + v18) as *mut (),a3,a4);
    v18 += a4;
  }
  else {
    memcpy(v5,a1,a2);
    v21 = a2 as u8;
    v18 = a2;
    if a2 != 0x3f {
      /* kuna: unstructured goto to label_102d8c5a0 */ panic!("kuna: unstructured goto to label_102d8c5a0");
    }
// label_102d8c634:
    v5[7] &= 0xffffffffffffff;
    v20 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
    v21 = 0;
    if a4 <= 0x3f {
      v18 = 0;
      /* kuna: unstructured goto to label_102d8c664 */ panic!("kuna: unstructured goto to label_102d8c664");
    }
// label_102d8c67c:
    v18 = a4 & 0x3f;
    if a4 >> 6 != 0 {
      v20 += a4 >> 6;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a3);
    }
    memcpy(v5,(a3 as i64 + (a4 & 0x7fffffffffffffc0)) as *mut (),v18);
  }
  v21 = v18 as u8;
  v7._8_8_ = v5[0];
  v7._0_8_ = v20;
  v24 = v5[1];
  v25 = v5[2];
  v26 = v5[3];
  v27 = v5[4];
  v28 = v5[5];
  v29 = v5[6];
  v30 = v5[7];
  v8._0_16_ = v6._0_16_;
  v23._0_16_ = v19._0_16_;
  v14 = &mut v7[8];
  v18 &= 0xff;
  v16 = v20 << 9 | v18 << 3;
  v16 = (v16 & 0xff00ff00ff00ff00) >> 8 | (v16 & 0xff00ff00ff00ff) << 8;
  v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
  v16 = v16 >> 0x20 | v16 << 0x20;
  v14[v18] = 0x80;
  v31 = CONCAT71(v22,v21);
  if v21 != b'?' {
    bzero(&mut v7[v18 + 9],v18 ^ 0x3f);
    if 7 < v18 ^ 0x38 {
      v30 = v16;
      /* kuna: unstructured goto to label_102d8c758 */ panic!("kuna: unstructured goto to label_102d8c758");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  v9._0_16_ = ZEXT816(0);
  v35 = 0;
  v14 = v9;
  v33._0_16_ = v9._0_16_;
  v34._0_16_ = v9._0_16_;
  v36 = v16;
// label_102d8c758:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  v4 = v23._0_16_;
  v3._0_16_ = v8._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,1);
  if v13 != 0 {
    v17 = 0;
    v23._0_16_ = NEON_rev32(v4,1);
    v8._0_16_ = NEON_rev32(v3._0_16_,1);
    v9._8_8_ = v13;
    v9._0_8_ = 0x40;
    v3._8_8_ = 0;
    v3._0_8_ = v33._8_8_;
    v33._0_16_ = v3._0_16_ << 0x40;
    v7._0_16_ = dat_107dc8e10;
    loop {
      v10 = v8[v17];
      v17 += 1;
      v7._0_8_ = v17;
      v32 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      v11 = &mut v10;
      if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v9,0x109670ec8,0x107dbc870,&mut v11) != 0 {
        break;
      }
      if v17 == 0x20 {
        *a0 = v9._0_8_;
        a0[1] = v9._8_8_;
        a0[2] = v33._0_8_;
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_writing_to_a_String_cannot_failmodelsmodel_discovery_response_did_not_contain_a_model_listcontext_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0x1f,&mut v12,0x109670ca0,0x109670ef8);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8e284; symbol: __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery23ollama_thinking_options
// Demangled: delta_model_providers::custom::discovery::ollama_thinking_options
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery23ollama_thinking_options(mut a0: *mut u64, mut a1: u64) // return-dupe
{
  let mut v1: *mut u64; // x8 | x9
  let mut v2: *mut u64; // x12 | x9
  let mut v3: *mut u8; // x10 | x21 | x9
  let mut v4: i64; // stack - 0x188 | x8
  let mut v5: [u8; 16]; // d0 | q0 | stack - 0x188 | stack - 0x1a0 | x20 | x8
  let mut v6: *mut i64; // x0 | x21
  let mut v7: *mut i64; // stack - 0x180 | x0 | x24 | x8
  let mut v8: *mut u16; // x0
  let mut v9: *mut (); // stack - 0x1a8 | x0 | x10
  let mut v10: *mut (); // x0 | x27
  let mut v11: *mut u16; // x0 | x21 | x22
  let mut v12: *mut u64; // x0 | x22 | x8
  let mut v13: *mut (); // stack - 0x1b8 | x0 | x22
  let mut v14: *mut i64; // x25 | x8 | x9
  let mut v15: *mut i64; // stack - 0x180 | x24 | x25 | x8
  let mut v16: *mut u64; // stack - 0x1b0 | x0 | x12 | x20 | x28 | x8 | x9
  let mut v17: *mut i64; // x9
  let mut v18: u64; // x23 | x8 | x9
  let mut v19: u64; // x10
  let mut v20: i64; // stack - 0x190 | x10 | x19 | x21 | x22 | x28
  let mut v21: i64; // q0 | stack - 0x178 | stack - 0x1a8 | x19 | x24 | x27 | x8 | x9
  let mut v22: u64; // x22
  let mut v23: u64; // x23
  let mut v24: *mut i64; // x25 | x8
  let mut v25: u64; // x26
  let mut v26: u64; // q0
  let mut v27: *mut (); // stack - 0x1a8 | stack - 0x1c0 | x0 | x10
  let mut v28: i64; // stack - 0x178 | stack - 0x190 | x19 | x27 | x8
  let mut v29: *mut i64; // stack - 0x180 | x24 | x8
  let mut v30: i64; // stack - 0x178 | x27 | x8
  let mut v31: i64; // d0 | stack - 0x170
  let mut v32: i64; // q0 | stack - 0x168
  let mut v33: i64; // stack - 0x160 | x10 | x8 | x9
  
  v6 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(a1,0x107e5f4c0,0x10) as *mut i64;
  if (v6 != core::ptr::null_mut__ && (*v6 == -0x7ffffffffffffffc)) {
    v14 = v6[2] as *mut i64;
    v20 = v6[3];
    v7 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(a1,__thinking_default_,0x11) as *mut i64;
    if (v7 != core::ptr::null_mut__ && (*v7 == -0x7ffffffffffffffd)) {
      v13 = v7[2] as *mut ();
      v23 = v7[3];
    }
    else {
      v13 = core::ptr::null_mut__;
    }
    v30 = 0;
    v29 = 0x8 as *mut i64;
    v4 = 0;
    v21 = 0;
    if v20 != 0 {
      v30 = 0;
      v29 = 0x8 as *mut i64;
      v4 = 0;
      v21 = 0;
      v7 = &mut v14[v20 * 9];
      loop {
        loop {
          v24 = v14;
          while  {
            v15 = &mut v14[9];
            *v14 != -0x7ffffffffffffffd
          } {
            v14 = v15;
            v24 = v15;
            if v15 == v7 {
              /* kuna: unstructured goto to label_102d8e5d0 */ panic!("kuna: unstructured goto to label_102d8e5d0");
            }
          }
          v10 = v24[2] as *mut ();
          v25 = v24[3];
          if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(v10,v25),8) != 0 {
            break;
          }
// label_102d8e524:
          v14 = &mut v24[9];
          if v14 == v7 {
            /* kuna: unstructured goto to label_102d8e5d0 */ panic!("kuna: unstructured goto to label_102d8e5d0");
          }
        }
        v16 = a0;
        if v21 != 0 {
          v20 = v21 * 0x18;
          v12 = &mut v29[2] as *mut u64;
          loop {
            if (*v12 == v25 && (v9 = v12[-1] as *mut (), memcmp(v9,v10,v25) == 0)) {
              /* kuna: unstructured goto to label_102d8e524 */ panic!("kuna: unstructured goto to label_102d8e524");
            }
            v12 = &mut v12[3];
            v20 -= 0x18;
            v16 = core::ptr::null_mut__;
            if !(v20 != 0) {
              break;
            }
          }
        }
        if (v25 as i64) < 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v27);
          v14 = v17;
          /* kuna: unstructured goto to label_102d8e668 */ panic!("kuna: unstructured goto to label_102d8e668");
        }
        if v25 != 0 { // branch-flip
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v25,1) as *mut ();
          if v9 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v25); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memcpy(v9,v10,v25);
          v27 = v9;
          v21 = v30;
        }
        else {
          v9 = 0x1 as *mut ();
          v27 = 0x1 as *mut ();
        }
        if v21 == v4 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v4);
        }
        v12 = &mut v29[v21 * 3] as *mut u64;
        *v12 = v25;
        v12[1] = v9 as u64;
        v12[2] = v25;
        v21 += 1;
        v14 = &mut v24[9];
        v30 = v21;
        if !(v14 != v7) {
          break;
        }
      }
    }
// label_102d8e5d0:
    v7 = v29;
    if (v13 != core::ptr::null_mut__ && (v21 != 0)) {
      v24 = core::ptr::null_mut__;
      v20 = 0;
      v25 = v21 * 0x18;
      loop {
        if (*((v7 as i64 + v24 as i64 + 0x10) as *mut u64) == v23 && (v10 = *((v7 as i64 + v24 as i64 + 8) as *mut *mut ()), memcmp(v10,v13,v23) == 0)) {
          if v20 != 0 {
            v14 = (v7 as i64 + v24 as i64) as *mut i64;
            v15 = &mut v7[3];
            v16 = a0;
            if v20 != 1 { // branch-flip
// label_102d8e668:
              v15 = v7;
              v31 = *v14;
              v32 = v14[1];
              v33 = v14[2];
              memmove(&mut v15[3],v15,v24 as u64);
            }
            else {
              v31 = *v7;
              v32 = v7[1];
              v33 = v7[2];
              v20 = v14[2];
              v21 = v14[1];
              *v7 = *v14;
              v7[1] = v21;
              v7[2] = v20;
            }
            *v15 = v31;
            v15[1] = v32;
            v15[2] = v33;
            a0 = v16;
          }
          break;
        }
        v20 += 1;
        v24 = &mut v24[3];
        if !(v25 - v24 as i64 != 0) {
          break;
        }
      }
    }
    v5._8_8_ = v29 as u64;
    v5._0_8_ = v4;
    v28 = v30;
    v20 = v6[2] + -0x48;
    v21 = v6[3] * 0x48;
    loop {
      if v21 == 0 {
        /* kuna: unstructured goto to label_102d8e738 */ panic!("kuna: unstructured goto to label_102d8e738");
      }
      v20 += 0x48;
      v21 -= 0x48;
      if !(__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v20,0x107e5f240) & 1 == 0) {
        break;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,1) as *mut u16;
    v20 = v28;
    if v11 != core::ptr::null_mut__ {
      *v11 = 0x6e6f;
      if v28 == v5._0_8_ {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(v5);
      }
      v16 = (v5._8_8_ + v20 * 0x18) as *mut u64;
      *v16 = 2;
      v16[1] = v11 as u64;
      v16[2] = 2;
      v28 = v20 + 1;
// label_102d8e738:
      v20 = v6[2] + -0x48;
      v21 = v6[3] * 0x48;
      loop {
        if v21 == 0 {
          /* kuna: unstructured goto to label_102d8e7cc */ panic!("kuna: unstructured goto to label_102d8e7cc");
        }
        v20 += 0x48;
        v21 -= 0x48;
        if !(__RNvXs6_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5ValueNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v20,0x107e5f290) & 1 == 0) {
          break;
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
      v20 = v28;
      if v11 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d8e944 */ panic!("kuna: unstructured goto to label_102d8e944");
      }
      *(&mut v11[1] as *mut u8) = 0x66;
      *v11 = 0x666f;
      if v28 == v5._0_8_ {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(v5);
      }
      v16 = (v5._8_8_ + v20 * 0x18) as *mut u64;
      *v16 = 3;
      v16[1] = v11 as u64;
      v16[2] = 3;
      v28 = v20 + 1;
// label_102d8e7cc:
      v12 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5valueNtB5_5Value7pointer(a1,__thinking_default_,0x11) as *mut u64;
      if v12 != core::ptr::null_mut__ {
        v18 = *v12 ^ 0x8000000000000000;
        if 0 <= (*v12 as i64) {
          v18 = 5;
        }
        if v18 != 3 { // branch-flip
          if v18 != 1 {
            /* kuna: unstructured goto to label_102d8e8fc */ panic!("kuna: unstructured goto to label_102d8e8fc");
          }
          v3 = _on_;
          if *(&mut v12[1] as *mut u8) == b'\0' {
            v3 = _offsupports_thinking_thinking_supported_thinking_types_adaptive_supported_effort_supportedparametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_;
          }
          v18 = 2;
          if *(&mut v12[1] as *mut u8) == b'\0' {
            v18 = 3;
          }
        }
        else {
          v3 = v12[2] as *mut u8;
          v18 = v12[3];
        }
        if v28 != 0 {
          v22 = 0;
          v20 = 0;
          v16 = v5._8_8_ as *mut u64;
          v21 = v28 * 0x18;
          loop {
            if (*((v16 as i64 + v22 + 0x10) as *mut u64) == v18 && (v13 = *((v16 as i64 + v22 + 8) as *mut *mut ()), memcmp(v13,v3,v18) == 0)) {
              if v20 != 0 {
                v2 = (v16 as i64 + v22) as *mut u64;
                v1 = &mut (v16 as u64)[3] as *mut u64;
                if v20 != 1 { // branch-flip
                  v31 = *v2;
                  v32 = v2[1];
                  v33 = v2[2];
                  memmove(&mut (v16 as u64)[3] as *mut u64,v16,v22);
                }
                else {
                  v31 = *v16;
                  v32 = *(&mut (v16 as u64)[1] as *mut u64);
                  v33 = *(&mut (v16 as u64)[2] as *mut u64);
                  v19 = v2[2];
                  v26 = v2[1];
                  *v16 = *v2;
                  *(&mut (v16 as u64)[1] as *mut u64) = v26;
                  *(&mut (v16 as u64)[2] as *mut u64) = v19;
                  v16 = v1;
                }
                *v16 = v31;
                v16[1] = v32;
                v16[2] = v33;
              }
              /* kuna: unstructured goto to label_102d8e8fc */ panic!("kuna: unstructured goto to label_102d8e8fc");
            }
            v20 += 1;
            v22 += 0x18;
            if !(v21 - v22 != 0) {
              break;
            }
          }
        }
      }
// label_102d8e8fc:
      *a0 = v5._0_8_;
      a0[1] = v5._8_8_;
// label_102d8e908:
      a0[2] = v28;
      return;
    }
  }
  else {
    v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_supports_thinking_thinking_supported_thinking_types_adaptive_supported_effort_supportedparametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_,0x11,a1) as *mut i64;
    if (v6 == core::ptr::null_mut__ || ((*v6 != -0x7fffffffffffffff || (*(&mut v6[1] as *mut u8) & 1 == 0)))) {
      v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_capabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level_thinking_default_,0xc,a1) as *mut i64;
      if (v6 != core::ptr::null_mut__ && ((*v6 == -0x7ffffffffffffffc && (v6[3] != 0)))) {
        v16 = (v6[2] + 0x10) as *mut u64;
        loop {
          if (v16[-2] == -0x7ffffffffffffffd && v16[1] == 8 && (*(*v16 as *mut i64) == 0x676e696b6e696874)) {
            /* kuna: unstructured goto to label_102d8e3e4 */ panic!("kuna: unstructured goto to label_102d8e3e4");
          }
          v1 = &mut v16[9];
          v2 = &mut v16[7];
          v16 = v1;
          if !(v2 != (v6[2] + v6[3] * 0x48) as *mut u64) {
            break;
          }
        }
      }
      *a0 = 0;
      a0[1] = 8;
      a0[2] = 0;
      return;
    }
// label_102d8e3e4:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
    if v16 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,1) as *mut u16;
      if v11 != core::ptr::null_mut__ {
        *v11 = 0x6e6f;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
        if v8 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102d8e944 */ panic!("kuna: unstructured goto to label_102d8e944");
        }
        *(&mut v8[1] as *mut u8) = 0x66;
        *v8 = 0x666f;
        v28 = 2;
        *v16 = 2;
        v16[1] = v11 as u64;
        v16[2] = dat_107e5f460;
        v16[3] = dat_107e5f468;
        v16[4] = v8 as u64;
        v16[5] = 3;
        *a0 = 2;
        a0[1] = v16 as u64;
        /* kuna: unstructured goto to label_102d8e908 */ panic!("kuna: unstructured goto to label_102d8e908");
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,2);
// label_102d8e944:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v25);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102d8e960; symbol: __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery36ollama_saved_or_architecture_context
// Demangled: delta_model_providers::custom::discovery::ollama_saved_or_architecture_context
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCshdRJxU4jLHg_21delta_model_providers6custom9discovery36ollama_saved_or_architecture_context(mut a0: u64) -> u32 // early-return x4, return-dupe x2
{
  let mut v1: u8; // w8
  let mut v2: u32; // w11
  let mut v3: i64; // stack - 0x90 | stack - 0xe8 | x10 | x8
  let mut v4: u16; // stack - 0xa8
  let mut v5: *mut i64; // stack - 0xa0 | x8
  let mut v6: i64; // stack - 0xd8 | x10 | x25 | x8
  let mut v7: i64; // stack - 0x60 | x8
  let mut v8: i64; // stack - 0x90 | stack - 0xe8 | x1 | x10 | x8
  let mut v9: *mut i64; // x0 | x19
  let mut v10: *mut i32; // x0
  let mut v11: i64; // stack - 0x80 | stack - 0x90 | stack - 0xd8 | x0 | x1 | x10 | x11 | x19 | x25 | x8
  let mut v12: u64; // x1
  let mut v13: i64; // x1
  let mut v14: u32; // w8
  let mut v15: *mut u8; // x8
  let mut v16: *mut u8; // x0 | x8
  let mut v17: i64; // stack - 0x88 | stack - 0x98 | x10 | x9
  let mut v18: i64; // x9
  let mut v19: u64; // x9
  let mut v20: i64; // x10
  let mut v21: u64; // x10
  let mut v22: i64; // x11 | x8
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: i64; // stack - 0xc0 | stack - 0xd0 | stack - 0xe0 | x9
  let mut v25: i64; // stack - 0xc0 | stack - 0xd0 | stack - 0xe0 | x9
  let mut v26: u64; // stack - 0xc8
  let mut v27: i64; // stack - 0xc0 | stack - 0xd0 | stack - 0xe0 | x9
  let mut v28: u64; // stack - 0xb8
  let mut v29: u8; // stack - 0xb0
  let mut v30: u16; // stack - 0xa8 | w10
  let mut v31: *mut *const (); // stack - 0x98
  let mut v32: i64; // stack - 0x80 | stack - 0x90 | stack - 0xe8 | x10 | x11 | x8
  let mut v33: i64; // stack - 0x88 | stack - 0x98 | x10 | x9
  let mut v34: i64; // stack - 0x80 | stack - 0x90 | x11 | x8
  let mut v35: i64; // stack - 0x78 | x10
  let mut v36: u64; // stack - 0x70
  let mut v37: u16; // stack - 0x68
  let mut v38: i64; // stack - 0x58 | x9
  
  v9 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_parametersstruct_OpenRouterCatalogModelstruct_OpenRouterTopProviderstruct_OpenRouterReasoningstruct_ModelsResponsestruct_OpenRouterResponsestruct_OpenRouterResponseChoicestruct_OpenRouterResponseMessagestruct_OpenRouterArchitecturea_Display_implementation_returned_an_error_unexpectedlyError_,10,a0) as *mut i64;
  if (v9 != core::ptr::null_mut__ && (*v9 == -0x7ffffffffffffffd)) {
    v6 = v9[2];
    v24 = v9[3];
    v8 = 0;
    v26 = 0;
    v28 = 0xa0000000a;
    v29 = 1;
    v30 = 0;
    v25 = v24;
    v27 = v24;
    loop {
      v11 = v6;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v5,&mut v6);
      v4 = v30;
      if v5 != 0x1 as *mut i64 { // branch-flip
        if v30 & 0x100 != 0 {
          break;
        }
        v30 = CONCAT11(1,v30 as u8);
        if (v4 & 1 == 0 && (v24 == v8)) {
          break;
        }
        v17 = v24 - v8;
        v3 = v8;
        v11 = v6;
      }
      else {
        v17 = v32 - v8;
        v3 = v32;
      }
      v11 += v8;
      if (v17 != 0 && (v20 = v17 + -1, *((v11 + v20) as *mut u8) == b'\n')) {
        v18 = v17 + -2;
        if v20 != 0 { // branch-flip
          v22 = v11;
          if *((v11 + v18) as *mut u8) != b'\r' {
            v22 = 0;
          }
        }
        else {
          v22 = 0;
        }
        v17 = v20;
        if v22 != 0 {
          v11 = v22;
          v17 = v18;
        }
      }
      v8 = v3;
      if v11 == 0 {
        break;
      }
      v35 = v11 + v17;
      v5 = core::ptr::null_mut__;
      v36 = 0;
      v37 = 1;
      v31 = v17 as *mut *const ();
      v32 = v11;
      v33 = v17;
      v34 = v11;
      v23 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECshdRJxU4jLHg_21delta_model_providers(&mut v5);
      v10 = SUB168(v23,0);
      if ((v10 != core::ptr::null_mut__ && (SUB168(v23,8) == 7)) && (*v10 == 0x5f6d756e && *((v10 as i64 + 3) as *mut i32) == 0x7874635f)) {
        v23 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECshdRJxU4jLHg_21delta_model_providers(&mut v5);
        v11 = SUB168(v23,8);
        v16 = SUB168(v23,0);
        if (v16 != core::ptr::null_mut__ && (v11 != 0)) {
          if v11 != 1 { // branch-flip
            v1 = *v16;
            if v1 == 0x2b {
              v16 = &mut v16[1];
            }
            v19 = v11 - (v1 == 0x2b) as u64;
            if 0x11 <= v19 { // branch-flip
// label_102d8eb68:
              v12 = 0;
              loop {
                if v19 == 0 {
                  /* kuna: unstructured goto to label_102d8e9e8 */ panic!("kuna: unstructured goto to label_102d8e9e8");
                }
                if SUB168(ZEXT816(v12) * ZEXT816(10),8) != 0 {
                  break;
                }
                v21 = v12 * 10;
                v15 = &mut v16[1];
                v2 = *v16 as u32 - 0x30;
                v12 = v21 + v2;
                if 9 < v2 {
                  break;
                }
                v19 -= 1;
                v16 = v15;
                if !(!CARRY8(v21,v2 as u64)) {
                  break;
                }
              }
            }
            else {
// label_102d8eb20:
              if v19 != 0 {
                v12 = 0;
                loop {
                  v15 = &mut v16[1];
                  if 9 < *v16 as u32 - 0x30 {
                    /* kuna: unstructured goto to label_102d8e9ec */ panic!("kuna: unstructured goto to label_102d8e9ec");
                  }
                  v12 = v12 * 10 + (*v16 as u32 - 0x30) as u64;
                  v19 -= 1;
                  v16 = v15;
                  if !(v19 != 0) {
                    break;
                  }
                }
// label_102d8e9e8:
                if v12 != 0 {
                  return 1;
                }
              }
            }
          }
          else {
            v1 = *v16;
            if (v1 != 0x2b && (v1 != 0x2d)) {
              v19 = (v1 != 0x2b) as u64;
              if v1 == 0x2b {
                v16 = &mut v16[1];
              }
              if 0x11 > v19 {
                /* kuna: unstructured goto to label_102d8eb20 */ panic!("kuna: unstructured goto to label_102d8eb20");
              }
              /* kuna: unstructured goto to label_102d8eb68 */ panic!("kuna: unstructured goto to label_102d8eb68");
            }
          }
        }
      }
// label_102d8e9ec:
      if !(v30 & 0x100 == 0) {
        break;
      }
    }
  }
  v11 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_model_infogeneral_architecturegpt_5_6_lunaGPT_5_6_Luna_,10,a0);
  if v11 == 0 {
    return 0;
  }
  v9 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_general_architecturegpt_5_6_lunaGPT_5_6_Luna_,0x14,v11) as *mut i64;
  if v9 == core::ptr::null_mut__ {
    return 0;
  }
  if *v9 != -0x7ffffffffffffffd {
    return 0;
  }
  v7 = v9[2];
  v38 = v9[3];
  v5 = &mut v7;
  v31 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x10939f8d1,&mut v5);
  v9 = __RNvXs0_NtNtCsiplOEWqr4uH_10serde_json5value5indexNtNtCshxvaOLs88l5_5alloc6string6StringNtB5_5Index10index_into(&mut v8,v11) as *mut i64;
  v11 = 0;
  if v8 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v8,1);
    v11 = v13;
  }
  if v9 != core::ptr::null_mut__ {
    if (*v9 != -0x7ffffffffffffffe || (v9[1] != 0)) {
      v14 = 0;
    }
    else {
      v11 = v9[2];
      v14 = 1;
    }
    if v11 != 0 {
      return v14;
    }
    return 0;
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102daaae4; symbol: __RNvMNtNtCshdRJxU4jLHg_21delta_model_providers6custom8brandingNtB2_13KnownProvider8from_url
// Demangled: <delta_model_providers::custom::branding::KnownProvider>::from_url
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCshdRJxU4jLHg_21delta_model_providers6custom8brandingNtB2_13KnownProvider8from_url() -> u32 // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x108 | stack - 0x110 | stack - 0xaf | stack - 0xb0 | stack - 0xb7 | stack - 0xb8 | x1 | x19 | x20
  let mut v2: [u8; 16]; // stack - 0x108 | x1:x0 | x20
  let mut v3: [u8; 16]; // stack - 0xf8
  let mut v4: u64; // stack - 0x108 | stack - 0x110 | x19
  let mut v5: u64; // stack - 0x100 | x2
  let mut v6: u8; // stack - 0xb8 | w8
  let mut v7: i32; // w0
  let mut v8: u32; // w0 | w20
  let mut v9: *mut i64; // x0 | x22
  let mut v10: u64; // x1 | x20 | x3
  let mut v11: i64; // x8
  let mut v12: *mut u8; // sp | x20
  let mut v13: [u8; 16]; // q1 | stack - 0x100 | stack - 0xa0 | x1 | x2
  let mut v14: u64; // d0 | stack - 0x98 | stack - 0xf0
  let mut v15: u64; // q0 | stack - 0x90 | stack - 0xe8 | w3 | w8
  let mut v16: u64; // d1 | stack - 0x88 | stack - 0xe0
  let mut v17: u64; // q1 | stack - 0x80 | stack - 0xd8
  let mut v18: [u8; 16]; // q2 | stack - 0x78 | stack - 0xd0
  let mut v19: u64; // stack - 0x68 | stack - 0xc0 | x8
  let mut v20: [u8; 7]; // stack - 0xb7
  let mut v21: u8; // stack - 0x59 | stack - 0xb0
  let mut v22: [u8; 7]; // stack - 0x58 | stack - 0xaf
  let mut v23: u8; // stack - 0x51 | stack - 0xa8
  let mut v24: [u8; 7]; // stack - 0x50 | stack - 0xa7
  let mut v25: u64; // stack - 0xa0
  let mut v26: u64; // d0 | stack - 0x98
  let mut v27: u64; // q0 | stack - 0x90
  let mut v28: u64; // d1 | stack - 0x88
  let mut v29: u64; // q1 | stack - 0x80
  let mut v30: [u8; 16]; // q2 | stack - 0x78
  let mut v31: u64; // stack - 0x68 | x8
  let mut v32: u8; // stack - 0x60 | w8
  let mut v33: [u8; 6]; // stack - 0x5f
  let mut v34: u8; // stack - 0x59 | stack - 0xb0
  let mut v35: [u8; 7]; // stack - 0x58 | stack - 0xaf
  let mut v36: u8; // stack - 0x51 | stack - 0xa8
  let mut v37: [u8; 7]; // stack - 0x50 | stack - 0xa7
  
  v12 = v1;
  __RNvCse8sEpx4w0MC_14delta_settings34normalize_custom_provider_base_url(v1);
  v4 = v1._0_8_;
  if v1._0_8_ == -1 {
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12[8]); // return-dupe
    return 0xff;
  }
  v12 = v1._8_8_ as *mut u8;
  v5 = v13._0_8_;
  v14 = 0;
  v2._8_8_ = 0;
  v2._0_8_ = v1._8_8_;
  v1._0_16_ = v2._0_16_ << 0x40;
  v3._8_8_ = 0;
  v3._0_8_ = v13._8_8_;
  v13._0_16_ = v3._0_16_ << 0x40;
  __RNvMCs3N5aYKVk5GD_3urlNtB2_12ParseOptions5parse(&mut v6,v1,v12,v5);
  if CONCAT71(v20,v6) == -1 {
    if v4 == 0 {
      return 0xff;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4,1);
    return 0xff;
  }
  v14 = v26;
  v15 = v27;
  v16 = v28;
  v17 = v29;
  v18._0_16_ = v30._0_16_;
  v19 = v31;
  v1._1_7_ = v20;
  v1[0] = v6;
  v1[8] = v21;
  v1._9_7_ = v22;
  v13._0_8_ = CONCAT71(v24,v23);
  v13._8_8_ = v25;
  if v4 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4,1);
  }
  v10 = v15._4_4_ as u64;
  v4 = v1._8_8_;
  if v15._4_4_ == 0 {
    /* kuna: unstructured goto to label_102daad58 */ panic!("kuna: unstructured goto to label_102daad58");
  }
  if v13._0_8_ <= v10 { // branch-flip
    if v13._0_8_ == v10 {
      /* kuna: unstructured goto to label_102daabf8 */ panic!("kuna: unstructured goto to label_102daabf8");
    }
  }
  else if 0xc0 <= *((v1._8_8_ + v10) as *mut u8) {
// label_102daabf8:
    if v15._4_4_ != 4 { // branch-flip
      if v15._4_4_ == 5 {
        v7 = memcmp(v1._8_8_ as *mut (),_httpsollama_cominference_baseten_co_,5);
        if v7 == 0 {
          /* kuna: unstructured goto to label_102daac38 */ panic!("kuna: unstructured goto to label_102daac38");
        }
      }
    }
    else if *(v1._8_8_ as *mut i32) == 0x70747468 {
// label_102daac38:
      v2._0_16_ = __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url8host_str(v1);
      v10 = SUB168(v2._0_16_,8);
      v9 = SUB168(v2._0_16_,0);
      if v9 != core::ptr::null_mut__ {
        v11 = v10 - 8 >> 1 | v10 << 0x3f;
        if 4 <= v11 { // branch-flip
          if v11 != 4 { // branch-flip
            if v11 == 6 {
// label_102daad2c:
              v7 = memcmp(v9,_inference_baseten_co_,v10);
              if v7 == 0 {
                v8 = 6;
                /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
              }
            }
          }
          else {
// label_102daacb0:
            v7 = memcmp(v9,0x107e5ff70 as *mut (),v10);
            if v7 == 0 {
              v8 = 1;
              /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
            }
            if v10 == 0x14 {
              /* kuna: unstructured goto to label_102daad2c */ panic!("kuna: unstructured goto to label_102daad2c");
            }
            if v10 == 8 {
              /* kuna: unstructured goto to label_102daacdc */ panic!("kuna: unstructured goto to label_102daacdc");
            }
          }
        }
        else if v11 != 0 { // branch-flip
          if v11 == 1 {
            v7 = memcmp(v9,_ollama_cominference_baseten_co_,v10);
            v8 = 0;
            if v7 == 0 {
              /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
            }
            if v10 == 8 {
              /* kuna: unstructured goto to label_102daacdc */ panic!("kuna: unstructured goto to label_102daacdc");
            }
            if v10 == 0x14 {
              /* kuna: unstructured goto to label_102daad2c */ panic!("kuna: unstructured goto to label_102daad2c");
            }
            if v10 == 0x10 {
              /* kuna: unstructured goto to label_102daacb0 */ panic!("kuna: unstructured goto to label_102daacb0");
            }
          }
        }
        else {
// label_102daacdc:
          v7 = memcmp(v9,_api_z_aihas_moregrok_4_5grok_4_6grok_4_7API_moderoleZ_aihighBackName_,v10);
          if v7 == 0 {
            v8 = 4;
            /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
          }
          if v10 == 0x14 {
            /* kuna: unstructured goto to label_102daad2c */ panic!("kuna: unstructured goto to label_102daad2c");
          }
          if (v10 == 8 && (*v9 == 0x69612e782e697061)) {
            v8 = 5;
            /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
          }
        }
      }
      __RNvMs_Cs3N5aYKVk5GD_3urlNtB4_3Url4host(&mut v6,v1);
      if v6 != 0xff {
        v34 = v21;
        v33 = ((v20 as [u8; 7]) >> 8) as [u8; 6];
        v32 = v20 as u8;
        v35 = v22;
        v37 = v24;
        v36 = v23;
        if v6 != b'\0' { // branch-flip
          if v6 != 0x1 { // branch-flip
            if CONCAT17(v21,v20) == 0 && CONCAT17(v23,v22) == 0x100000000000000 {
              /* kuna: unstructured goto to label_102daae20 */ panic!("kuna: unstructured goto to label_102daae20");
            }
          }
          else if v32 == 0x7f {
// label_102daae20:
            if v15 as i16 == 1 {
              if v15._2_2_ == 0x4d2 {
                v8 = 2;
                /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
              }
              if v15._2_2_ == 4000 {
                v8 = 3;
                /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
              }
              if v15._2_2_ == 0x2caa {
                v8 = 0;
                /* kuna: unstructured goto to label_102daad5c */ panic!("kuna: unstructured goto to label_102daad5c");
              }
            }
          }
        }
        else if (CONCAT71(v24,v23) == 9 && (*(CONCAT71(v22,v21) as *mut i64) == 0x736f686c61636f6c && *(&mut (CONCAT71(v22,v21) as *mut i64)[1] as *mut u8) == b't')) {
          /* kuna: unstructured goto to label_102daae20 */ panic!("kuna: unstructured goto to label_102daae20");
        }
      }
    }
// label_102daad58:
    v8 = 0xff;
// label_102daad5c:
    if v1._0_8_ == 0 {
      return v8;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1._0_8_,1);
    return v8;
  }
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v1._8_8_,v13._0_8_,0,v10,0x109672590);
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12[8]);
  return 0xff;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102daae7c; symbol: __RNvMNtNtCshdRJxU4jLHg_21delta_model_providers6custom8brandingNtB2_13KnownProvider9from_name
// Demangled: <delta_model_providers::custom::branding::KnownProvider>::from_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCshdRJxU4jLHg_21delta_model_providers6custom8brandingNtB2_13KnownProvider9from_name(mut a0: u64, mut a1: u64) -> u32 // return-dupe x7
{
  let mut v1: *mut u8; // x0
  let mut v2: u8; // w8
  let mut v3: u8; // w10 | w8 | w9
  let mut v4: [u8; 16]; // x1:x0
  
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 6 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 0x6f {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x6c {
        v2 = 0x20;
        v3 = v2;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x6c {
          if 0x1a <= v1[3] as u32 - 0x41 {
            v2 = 0;
          }
          if v2 | v1[3] == 0x61 {
            v2 = 0x20;
            v3 = v2;
            if 0x1a <= v1[4] as u32 - 0x41 {
              v3 = 0;
            }
            if v3 | v1[4] == 0x6d {
              if 0x1a <= v1[5] as u32 - 0x41 {
                v2 = 0;
              }
              if v2 | v1[5] == 0x61 {
                return 0;
              }
            }
          }
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 8 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 100 {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x65 {
        v2 = 0x20;
        v3 = v2;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x65 {
          if 0x1a <= v1[3] as u32 - 0x41 {
            v2 = 0;
          }
          if v2 | v1[3] == 0x70 {
            v2 = 0x20;
            v3 = v2;
            if 0x1a <= v1[4] as u32 - 0x41 {
              v3 = 0;
            }
            if v3 | v1[4] == 0x73 {
              if 0x1a <= v1[5] as u32 - 0x41 {
                v2 = 0;
              }
              if v2 | v1[5] == 0x65 {
                v2 = 0x20;
                v3 = v2;
                if 0x1a <= v1[6] as u32 - 0x41 {
                  v3 = 0;
                }
                if v3 | v1[6] == 0x65 {
                  if 0x1a <= v1[7] as u32 - 0x41 {
                    v2 = 0;
                  }
                  if v2 | v1[7] == 0x6b {
                    return 1;
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 9 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 0x6c {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x6d {
        v2 = 0x20;
        v3 = v2;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x20 {
          if 0x1a <= v1[3] as u32 - 0x41 {
            v2 = 0;
          }
          if v2 | v1[3] == 0x73 {
            v2 = 0x20;
            v3 = v2;
            if 0x1a <= v1[4] as u32 - 0x41 {
              v3 = 0;
            }
            if v3 | v1[4] == 0x74 {
              if 0x1a <= v1[5] as u32 - 0x41 {
                v2 = 0;
              }
              if v2 | v1[5] == 0x75 {
                v2 = 0x20;
                v3 = v2;
                if 0x1a <= v1[6] as u32 - 0x41 {
                  v3 = 0;
                }
                if v3 | v1[6] == 100 {
                  if 0x1a <= v1[7] as u32 - 0x41 {
                    v2 = 0;
                  }
                  if v2 | v1[7] == 0x69 {
                    v3 = 0x20;
                    if 0x1a <= v1[8] as u32 - 0x41 {
                      v3 = 0;
                    }
                    if v3 | v1[8] == 0x6f {
                      return 2;
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 7 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 0x6c {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x69 {
        v2 = 0x20;
        v3 = v2;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x74 {
          if 0x1a <= v1[3] as u32 - 0x41 {
            v2 = 0;
          }
          if v2 | v1[3] == 0x65 {
            v2 = 0x20;
            v3 = v2;
            if 0x1a <= v1[4] as u32 - 0x41 {
              v3 = 0;
            }
            if v3 | v1[4] == 0x6c {
              if 0x1a <= v1[5] as u32 - 0x41 {
                v2 = 0;
              }
              if v2 | v1[5] == 0x6c {
                v3 = 0x20;
                if 0x1a <= v1[6] as u32 - 0x41 {
                  v3 = 0;
                }
                if v3 | v1[6] == 0x6d {
                  return 3;
                }
              }
            }
          }
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 4 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 0x7a {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x2e {
        v2 = 0x20;
        v3 = v2;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x61 {
          if 0x1a <= v1[3] as u32 - 0x41 {
            v2 = 0;
          }
          if v2 | v1[3] == 0x69 {
            return 4;
          }
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) == 3 {
    v2 = 0x20;
    v3 = v2;
    if 0x1a <= *v1 as u32 - 0x41 {
      v3 = 0;
    }
    if v3 | *v1 == 0x78 {
      if 0x1a <= v1[1] as u32 - 0x41 {
        v2 = 0;
      }
      if v2 | v1[1] == 0x61 {
        v3 = 0x20;
        if 0x1a <= v1[2] as u32 - 0x41 {
          v3 = 0;
        }
        if v3 | v1[2] == 0x69 {
          return 5;
        }
      }
    }
  }
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECshdRJxU4jLHg_21delta_model_providers(a0,a1);
  v1 = SUB168(v4,0);
  if SUB168(v4,8) != 7 {
    return 0xff;
  }
  v2 = 0x20;
  v3 = v2;
  if 0x1a <= *v1 as u32 - 0x41 {
    v3 = 0;
  }
  if v3 | *v1 != 0x62 {
    return 0xff;
  }
  if 0x1a <= v1[1] as u32 - 0x41 {
    v2 = 0;
  }
  if v2 | v1[1] != 0x61 {
    return 0xff;
  }
  v2 = 0x20;
  v3 = v2;
  if 0x1a <= v1[2] as u32 - 0x41 {
    v3 = 0;
  }
  if v3 | v1[2] != 0x73 {
    return 0xff;
  }
  if 0x1a <= v1[3] as u32 - 0x41 {
    v2 = 0;
  }
  if v2 | v1[3] != 0x65 {
    return 0xff;
  }
  v2 = 0x20;
  v3 = v2;
  if 0x1a <= v1[4] as u32 - 0x41 {
    v3 = 0;
  }
  if v3 | v1[4] != 0x74 {
    return 0xff;
  }
  if 0x1a <= v1[5] as u32 - 0x41 {
    v2 = 0;
  }
  if v2 | v1[5] != 0x65 {
    return 0xff;
  }
  v3 = 0x20;
  if 0x1a <= v1[6] as u32 - 0x41 {
    v3 = 0;
  }
  if v3 | v1[6] == 0x6e {
    return 6;
  }
  return 0xffffffff;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcef20; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models
// Demangled: <delta_model_providers::custom::CustomProvider>::rebuild_models
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models(mut a0: *mut ())
{
  let mut v1: [u8; 16]; // d1 | q1 | ram 0x109673bb0 | ram 0x109673bb8 | stack - 0x328 | stack - 0x330
  let mut v2: [u8; 16]; // q0 | ram 0x109673ba8 | stack - 0x318
  let mut v3: [u8; 16]; // q0 | stack - 0x300 | stack - 0x308 | x1:x0
  let mut v4: [u8; 16]; // q2 | stack - 0x288 | stack - 0x290
  let mut v5: [u8; 16]; // q4 | stack - 0x278 | stack - 0x280
  let mut v6: [u8; 16]; // q3 | stack - 0x238 | stack - 0x240
  let mut v7: u64; // d1 | ram 0x109673bb0 | stack - 0x330
  let mut v8: u64; // q1 | ram 0x109673bb8 | stack - 0x328
  let mut v9: u8; // stack - 0x190 | stack - 0x2c0 | w23 | w24 | w25 | w8
  let mut v10: u64; // d1 | stack - 0x308
  let mut v11: [*mut i64; 2]; // stack - 0xe0 | x8
  let mut v12: [*mut i64; 2]; // stack - 0xc8 | x8
  let mut v13: [*mut i64; 2]; // stack - 0xb0 | x8
  let mut v14: [*mut i64; 2]; // stack - 0x98 | x8
  let mut v15: u8; // stack - 0x190 | stack - 0x2c0 | w23 | w24 | w8
  let mut v16: u64; // q0 | ram 0x109673ba8 | stack - 0x190 | stack - 0x318 | tmp_ldxn | x1 | x8
  let mut v17: *mut u64; // x0 | x20
  let mut v18: *mut i64; // x0 | x20 | x8
  let mut v19: i64; // x8
  let mut v20: *mut u64; // x19
  let mut v21: *mut [u8; 16]; // d0 | ram 0x109673ba0 | stack - 0x178 | stack - 0x320 | x20
  let mut v22: u8; // stack - 0x190 | stack - 0x2c0 | w23 | w24 | w8
  let mut v23: u8; // stack - 0x190 | stack - 0x2c0 | w23 | w24 | w8
  let mut v24: u8; // stack - 0x190 | stack - 0x2c0 | w23 | w24 | w25 | w8
  let mut v25: i64; // q1 | stack - 0x300 | x8
  let mut v26: i64; // d0 | stack - 0x2f8 | x8
  let mut v27: u64; // q0 | stack - 0x2f0
  let mut v28: u64; // d0 | stack - 0x2e8
  let mut v29: u64; // q0 | stack - 0x2e0
  let mut v30: u64; // d1 | stack - 0x2d8
  let mut v31: u64; // q1 | stack - 0x2d0
  let mut v32: u64; // stack - 0x2c8 | x8
  let mut v33: [u8; 7]; // stack - 0x18f | stack - 0x2bf
  let mut v34: u8; // stack - 0x2b8
  let mut v35: [u8; 7]; // stack - 0x2b7
  let mut v36: u8; // stack - 0x180 | stack - 0x2b0
  let mut v37: [u8; 7]; // stack - 0x17f | stack - 0x2af
  let mut v38: u64; // d1 | stack - 0x2a0 | stack - 0x308
  let mut v39: i64; // q1 | stack - 0x298 | stack - 0x300
  let mut v40: i64; // d0 | stack - 0x290 | stack - 0x2f8
  let mut v41: u64; // q0 | stack - 0x288 | stack - 0x2f0
  let mut v42: u64; // d0 | stack - 0x280 | stack - 0x2e8
  let mut v43: u64; // q0 | stack - 0x278 | stack - 0x2e0
  let mut v44: u64; // d1 | d2 | stack - 0x270 | stack - 0x2d8
  let mut v45: u64; // q1 | q2 | stack - 0x268 | stack - 0x2d0
  let mut v46: u64; // d0 | stack - 0x260 | stack - 0x2c8 | x8
  let mut v47: u64; // q0 | stack - 0x258
  let mut v48: u64; // d1 | q0 | stack - 0x140 | stack - 0x250
  let mut v49: u64; // d0 | q1 | stack - 0x138 | stack - 0x248
  let mut v50: u64; // stack - 0x240
  let mut v51: u64; // stack - 0x238
  let mut v52: u64; // d2 | stack - 0x230
  let mut v53: [u8; 16]; // d0 | q1 | q2 | stack - 0x110 | stack - 0x228
  let mut v54: [u8; 16]; // d1 | q0 | q2 | stack - 0x108 | stack - 0x218
  let mut v55: [u8; 16]; // q1 | q3 | stack - 0x208 | stack - 0xf8 | x8
  let mut v56: u64; // d0 | d1 | stack - 0x1d0 | stack - 0x1f0
  let mut v57: [u8; 7]; // stack - 0x1e8 | stack - 0x2b7
  let mut v58: u8; // stack - 0x180 | stack - 0x1e1 | stack - 0x2b0
  let mut v59: [u8; 7]; // stack - 0x17f | stack - 0x1e0 | stack - 0x2af
  let mut v60: u64; // d0 | d1 | stack - 0x1d0 | stack - 0x1f0
  let mut v61: [u8; 7]; // stack - 0x1c8 | stack - 0x2b7
  let mut v62: u8; // stack - 0x180 | stack - 0x1c1 | stack - 0x2b0
  let mut v63: [u8; 7]; // stack - 0x17f | stack - 0x1c0 | stack - 0x2af
  let mut v64: u64; // d0 | stack - 0x1b0
  let mut v65: [u8; 7]; // stack - 0x1a8
  let mut v66: u8; // stack - 0x180 | stack - 0x1a1 | stack - 0x2b0
  let mut v67: [u8; 7]; // stack - 0x17f | stack - 0x1a0 | stack - 0x2af
  let mut v68: [u8; 7]; // stack - 0x18f | stack - 0x2bf
  let mut v69: i64; // q0 | stack - 0x188 | x20 | x9
  let mut v70: u8; // stack - 0x180 | stack - 0x2b0
  let mut v71: [u8; 7]; // stack - 0x17f | stack - 0x2af
  let mut v72: *mut [u8; 16]; // d0 | ram 0x109673ba0 | stack - 0x178 | stack - 0x320 | x20 | x9
  let mut v73: i64; // q0 | ram 0x109673ba8 | stack - 0x170 | stack - 0x318 | x9
  let mut v74: u64; // d1 | ram 0x109673bb0 | stack - 0x168 | stack - 0x330
  let mut v75: u64; // q1 | ram 0x109673bb8 | stack - 0x160 | stack - 0x328
  let mut v76: i64; // stack - 0x158 | x0
  let mut v77: i64; // stack - 0x150 | x1
  let mut v78: u64; // stack - 0x148
  let mut v79: u64; // q0 | stack - 0x140
  let mut v80: u64; // d0 | stack - 0x138
  let mut v81: u64; // stack - 0x130
  let mut v82: [u8; 16]; // q0 | stack - 0x128 | stack - 0x238
  let mut v83: u64; // stack - 0x118
  let mut v84: u64; // stack - 0x110
  let mut v85: u64; // stack - 0x108
  let mut v86: u64; // stack - 0x100
  let mut v87: [u8; 16]; // q3 | stack - 0xf8
  let mut v88: u8; // stack - 0xe8 | w8
  let mut v89: u8; // stack - 0xd0 | w8
  let mut v90: u8; // stack - 0xb8 | w8
  let mut v91: u8; // stack - 0xa0 | w8
  let mut v92: *mut [u8; 16]; // d0 | ram 0x109673ba0 | stack - 0x320 | stack - 0x88
  let mut v93: i64; // q0 | ram 0x109673ba8 | stack - 0x318 | stack - 0x80
  let mut v94: u64; // d1 | ram 0x109673bb0 | stack - 0x330 | stack - 0x78
  let mut v95: u64; // q1 | ram 0x109673bb8 | stack - 0x328 | stack - 0x70
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v10,v69,CONCAT71(v71,v70));
  if CONCAT71(v68,v9) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,CONCAT71(v68,v9),1);
  }
  v21 = (a0 as i64 + 0xb0) as *mut [u8; 16];
  if 0x19 <= ((*v21)[0] as u8) {
    v18 = *(((a0 as i64 + 0xb8) as *mut u64) as *mut *mut i64);
    v16 = *v18;
    *v18 = v16 + -1;
    LORelease();
    if v16 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a0 as i64 + 0xb8) as *mut u64);
    }
  }
  v3._8_8_ = v25;
  v3._0_8_ = v10;
  *v21 = v3._0_16_;
  *((a0 as i64 + 0xc0) as *mut i64) = v26;
  v16 = *((a0 as i64 + 0x50) as *mut i64);
  v69 = v16 + *((a0 as i64 + 0x58) as *mut i64) * 0x48;
  v68 = (v16 >> 8) as [u8; 7];
  v9 = v16 as u8;
  v71 = (((a0 as i64 + 0x98) as u64) >> 8) as [u8; 7];
  v70 = (a0 as i64 + 0x98) as u8;
  v72 = v21;
  __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2z_8adapters3map3MapINtNtNtB2B_5slice4iter4IterNtCse8sEpx4w0MC_14delta_settings19CustomModelSettingsENCNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB5C_14CustomProvider14rebuild_models0EEB5E_(&mut v10,&mut v9);
  if v26 == 0 {
    v15 = 0xff;
    loop {
      v23 = 0xff;
      v22 = 0xff;
      v24 = 0xff;
      loop {
        v18 = (*dat_1099fcff8)() as *mut i64;
        if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
          v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v77 = SUB168(v3._0_16_,8);
          v76 = SUB168(v3._0_16_,0);
          v18[1] = v77;
          *(&mut v18[2] as *mut u8) = 1;
        }
        else {
          v76 = *v18;
          v77 = v18[1];
        }
        *v18 = v76 + 1;
        v8 = dat_109673bb8;
        v7 = dat_109673bb0;
        v16 = dat_109673ba8;
        v21 = dat_109673ba0;
        v68 = 0;
        v9 = b'\0';
        v69 = 8;
        v72 = dat_109673ba0;
        v73 = dat_109673ba8;
        v74 = dat_109673bb0;
        v75 = dat_109673bb8;
        v71 = 0;
        v70 = 0;
        v88 = 0xff;
        v89 = 0xff;
        v90 = 0xff;
        v91 = 0xff;
        v78 = 0xffffffffffffffff;
        v81 = 0xffffffffffffffff;
        v83 = 0xffffffffffffffff;
        v86 = 0xffffffffffffffff;
        v92 = dat_109673ba0;
        v93 = dat_109673ba8;
        v94 = dat_109673bb0;
        v95 = dat_109673bb8;
        v42 = v28;
        v43 = v29;
        v44 = v30;
        v45 = v31;
        v46 = v32;
        v38 = v10;
        v39 = v25;
        v40 = v26;
        v41 = v27;
        v49 = v80;
        v50 = 0xffffffffffffffff;
        v47 = 0xffffffffffffffff;
        v48 = v79;
        v53._8_8_ = v84;
        v53._0_8_ = 0xffffffffffffffff;
        v54._8_8_ = 0xffffffffffffffff;
        v54._0_8_ = v85;
        v55._0_16_ = v87._0_16_;
        v52 = SUB168(v82,8);
        v51 = SUB168(v82,0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
        if v17 != core::ptr::null_mut__ {
          v6._8_8_ = v51;
          v6._0_8_ = v50;
          v17[0x10] = v52;
          v17[0x11] = v53._0_8_;
          v17[0x12] = v53._8_8_;
          v17[0x13] = v54._0_8_;
          v17[0x14] = v54._8_8_;
          v17[0x15] = v55._0_8_;
          v5._8_8_ = v43;
          v5._0_8_ = v42;
          v17[8] = v44;
          v17[9] = v45;
          v17[10] = v46;
          v17[0xb] = v47;
          v17[0xc] = v48;
          v17[0xd] = v49;
          *(&mut v17[0xe] as *mut [u8; 16]) = v6._0_16_;
          v4._8_8_ = v41;
          v4._0_8_ = v40;
          *v17 = 1;
          v17[1] = 1;
          v17[2] = v38;
          v17[3] = v39;
          v17[0x16] = v55._8_8_;
          *(&mut v17[4] as *mut [u8; 16]) = v4._0_16_;
          *(&mut v17[6] as *mut [u8; 16]) = v5._0_16_;
          *(&mut v17[0x17] as *mut u8) = v22;
          *((v17 as i64 + 0xb9) as *mut u64) = v56;
          *((v17 as i64 + 0xc1) as *mut u64) = CONCAT17(v58,v57);
          v17[0x19] = CONCAT71(v59,v58);
          *(&mut v17[0x1a] as *mut u8) = v23;
          *((v17 as i64 + 0xd1) as *mut u64) = v60;
          *((v17 as i64 + 0xd9) as *mut u64) = CONCAT17(v62,v61);
          v17[0x1c] = CONCAT71(v63,v62);
          *(&mut v17[0x1d] as *mut u8) = v24;
          *((v17 as i64 + 0xe9) as *mut u64) = v64;
          *((v17 as i64 + 0xf1) as *mut u64) = CONCAT17(v66,v65);
          v17[0x1f] = CONCAT71(v67,v66);
          v17[0x20] = CONCAT71(v33,v15);
          v17[0x21] = CONCAT71(v35,v34);
          v17[0x22] = CONCAT71(v37,v36);
          v1._8_8_ = v8;
          v1._0_8_ = v7;
          v2._8_8_ = v16;
          v2._0_8_ = v21 as u64;
          *(&mut v17[0x23] as *mut [u8; 16]) = v2._0_16_;
          *(&mut v17[0x25] as *mut [u8; 16]) = v1._0_16_;
          v20 = (a0 as i64 + 0xe8) as *mut u64;
          v16 = *(*v20 as *mut i64);
          *(*v20 as *mut i64) = v16 + -1;
          LORelease();
          if v16 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs5yj3heXl1W2_12delta_common14model_registry17ResolvedModelListE9drop_slowBK_(v20);
          }
          *v20 = v17 as u64;
          if v73 != 0 {
            v19 = v73 * 8 + 8;
            v16 = v73 + v19 + 9;
            if v16 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72 as i64 - v19,v16,8);
            }
          }
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v9);
          if CONCAT71(v68,v9) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,CONCAT71(v68,v9) * 0x158,8);
          }
          if (v88 != 0xff && (0x19 <= v88)) {
            v16 = *v11[0];
            *v11[0] = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v11);
            }
          }
          if (v89 != 0xff && (0x19 <= v89)) {
            v16 = *v12[0];
            *v12[0] = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v12);
            }
          }
          if (v90 != 0xff && (0x19 <= v90)) {
            v16 = *v13[0];
            *v13[0] = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v13);
            }
          }
          if (v91 != 0xff && (0x19 <= v91)) {
            v16 = *v14[0];
            *v14[0] = v16 + -1;
            LORelease();
            if v16 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14);
            }
          }
          return;
        }
        v17 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138) as *mut u64;
// label_102dcf3a8:
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,v17);
// label_102dcf008:
        v35 = ((v69 as u64) >> 8) as [u8; 7];
        v34 = v69 as u8;
        v33 = v68;
        v15 = v9;
        v37 = v71;
        v36 = v70;
        if v9 == 0xff {
          break;
        }
        if v9 != 0x19 { // branch-flip
          v56 = CONCAT17(v34,v68);
          v57 = v35;
          v59 = v71;
          v58 = v70;
          v63 = v71;
          v62 = v70;
          v61 = v35;
          v22 = v9;
          v23 = v9;
          v60 = v56;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,&mut v15);
          v22 = v9;
          v57 = ((v69 as u64) >> 8) as [u8; 7];
          v56 = CONCAT17(v69 as u8,v68);
          v59 = v71;
          v58 = v70;
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,&mut v15);
          v23 = v9;
          v61 = ((v69 as u64) >> 8) as [u8; 7];
          v60 = CONCAT17(v69 as u8,v68);
          v63 = v71;
          v62 = v70;
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v9,&mut v15);
        }
        v65 = ((v69 as u64) >> 8) as [u8; 7];
        v64 = CONCAT17(v69 as u8,v68);
        v67 = v71;
        v66 = v70;
        v24 = v9;
      }
    }
  }
  v17 = (v25 + 0x138) as *mut u64;
  if *((v25 + 0x138) as *mut u8) == 0x19 {
    /* kuna: unstructured goto to label_102dcf3a8 */ panic!("kuna: unstructured goto to label_102dcf3a8");
  }
  v69 = *((v25 + 0x140) as *mut i64);
  v68 = ((*v17 as u64) >> 8) as [u8; 7];
  v9 = *v17 as u8;
  v71 = ((*((v25 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
  v70 = *((v25 + 0x148) as *mut u64) as u8;
  /* kuna: unstructured goto to label_102dcf008 */ panic!("kuna: unstructured goto to label_102dcf008");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcf404; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider20refresh_settings_key
// Demangled: <delta_model_providers::custom::CustomProvider>::refresh_settings_key
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider20refresh_settings_key(mut a0: *mut (), mut a1: *mut u64, mut a2: u64)
{
  let mut v1: *mut (); // x1 | x24 | x28
  let mut v2: u8; // w26
  let mut v3: [u8; 8]; // stack - 0x80 | x24
  let mut v4: u32; // stack - 0xb0 | w8
  let mut v5: [u8; 8]; // q0 | stack - 0x80 | stack - 0xac | stack - 0xb0 | w8 | w9 | x24
  let mut v6: *mut (); // stack - 0x78 | x23
  let mut v7: *mut i64; // stack - 0x90 | x0 | x23 | x26
  let mut v8: bool; // tmpzr | w25 | zr
  let mut v9: i64; // tmp_ldxn | x0 | x8
  let mut v10: *mut (); // x1 | x28
  let mut v11: u64; // stack - 0x88 | x20 | x22 | x26 | x8
  let mut v12: *mut i64; // x8
  let mut v13: *mut i64; // x0 | x23 | x26 | x8
  let mut v14: i64; // tmp_ldxn | x0 | x1 | x25 | x27 | x8 | x9
  let mut v15: u64; // x20 | x8 | x9
  let mut v16: u64; // x9
  let mut v17: u32; // w19
  let mut v18: u64; // stack - 0xb8 | x0 | x19
  let mut v19: u64; // x19
  let mut v20: u64; // x22
  let mut v21: *mut (); // stack - 0x78 | x23
  let mut v22: *mut i64; // stack - 0x90 | x0 | x23 | x26
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: i32; // stack - 0xac | w9
  let mut v25: i64; // q0 | stack - 0x78 | stack - 0xa8 | x0
  let mut v26: u64; // d1 | stack - 0x70 | stack - 0xa0
  let mut v27: u64; // q1 | stack - 0x68 | stack - 0x98
  let mut v28: u64; // stack - 0x88 | x22
  let mut v29: [u8; 16]; // d1 | q1 | stack - 0x68 | stack - 0x70 | stack - 0x98 | stack - 0xa0 | x2
  
  v18 = *a1;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(&mut v4,v18);
  v9 = __RNvCse8sEpx4w0MC_14delta_settings7current(v18);
  v2 = *((a0 as i64 + 0x98) as *mut u8);
  v14 = v2 as u64 - 0x17;
  if v2 <= 0x17 {
    v14 = 0;
  }
  v1 = *((a0 as i64 + 0xa0) as *mut *mut ());
  v15 = *((a0 as i64 + 0xa8) as *mut u64);
  v19 = *((v9 + 0x1f0) as *mut i64) << 7;
  v11 = *((v9 + 0x1e8) as *mut u64);
  loop {
    v20 = v11;
    v11 = v20;
    if v19 == 0 {
      /* kuna: unstructured goto to label_102dcf590 */ panic!("kuna: unstructured goto to label_102dcf590");
    }
    __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings11provider_id(v5,v20);
    v3 = v5._0_8_;
    if v5._0_8_ != 0xffffffffffffffff { // branch-flip
      a2 = v29._0_8_;
      v21 = v6;
    }
    else {
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
    }
    v10 = (a0 as i64 + 0x99) as *mut ();
    v11 = v2 as u64;
    if (v14 != 0 && (v10 = v1, v11 = v15, v14 != 1)) {
      v10 = (v1 as i64 + 0x10) as *mut ();
    }
    v8 = 0;
    if (v3 != 0xffffffffffffffff && (a2 == v11)) {
      v8 = memcmp(v21,v10,a2) == 0;
    }
    if 1 <= (v3 as i64) {
      a2 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3);
    }
    v11 = v20 + 0x80;
    v19 -= 0x80;
    if !(!v8) {
      break;
    }
  }
  if *((v20 + 0x60) as *mut i64) != -1 { // branch-flip
    v1 = *((v20 + 0x68) as *mut *mut ());
    v11 = *((v20 + 0x70) as *mut u64);
    v23 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v11);
    v14 = SUB168(v23,8);
    v13 = SUB168(v23,0);
    v22 = v13;
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v22 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,v13) as *mut i64;
    }
    if v22 != core::ptr::null_mut__ {
      *v22 = 1;
      v22[1] = 1;
      memcpy(&mut v22[2],v1,v11);
      v17 = *((a0 as i64 + 0x100) as *mut u32);
      v7 = v22;
      v28 = v11;
      /* kuna: unstructured goto to label_102dcf5a0 */ panic!("kuna: unstructured goto to label_102dcf5a0");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v13,v14);
    v13 = v12;
    v15 = v16;
// label_102dcf660:
    v17 = v19 as u32;
    if (v15 == v11 && (memcmp(&mut v13[2],&mut v22[2],v11) == 0)) {
// label_102dcf5e0:
      v14 = *v22;
      *v22 = v14 + -1;
      LORelease();
      if v14 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v7);
      }
// label_102dcf610:
      if v4 == 0 {
        return;
      }
      if v25 == -1 {
        return;
      }
      v14 = *((v25 + 8) as *mut i64);
      *((v25 + 8) as *mut i64) = v14 + -1;
      LORelease();
      if v14 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,0x50,8);
      return;
    }
// label_102dcf67c:
    v5._4_4_ = v24;
    v5._0_4_ = v4;
    v6 = v25 as *mut ();
    v29._8_8_ = v27;
    v29._0_8_ = v26;
    if v17 == 0 {
      /* kuna: unstructured goto to label_102dcf6b8 */ panic!("kuna: unstructured goto to label_102dcf6b8");
    }
  }
  else {
// label_102dcf590:
    v22 = core::ptr::null_mut__;
    v7 = core::ptr::null_mut__;
    v17 = *((a0 as i64 + 0x100) as *mut u32);
// label_102dcf5a0:
    v19 = v17 as u64;
    if v17 == 0 {
      if v4 != 0 {
        v5._4_4_ = v24;
        v5._0_4_ = v4;
        v6 = v25 as *mut ();
        v29._8_8_ = v27;
        v29._0_8_ = v26;
        /* kuna: unstructured goto to label_102dcf6b8 */ panic!("kuna: unstructured goto to label_102dcf6b8");
      }
// label_102dcf5c0:
      v13 = *((a0 as i64 + 0xf0) as *mut *mut i64);
      if v13 != core::ptr::null_mut__ { // branch-flip
        if v22 != core::ptr::null_mut__ {
          v15 = *((a0 as i64 + 0xf8) as *mut u64);
          if (v13 != v22 || (v15 != v11)) {
            /* kuna: unstructured goto to label_102dcf660 */ panic!("kuna: unstructured goto to label_102dcf660");
          }
          /* kuna: unstructured goto to label_102dcf5e0 */ panic!("kuna: unstructured goto to label_102dcf5e0");
        }
      }
      else if v22 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102dcf610 */ panic!("kuna: unstructured goto to label_102dcf610");
      }
      /* kuna: unstructured goto to label_102dcf67c */ panic!("kuna: unstructured goto to label_102dcf67c");
    }
    if ((v4 != 0 && (v17 == v4)) && (*((a0 as i64 + 0x104) as *mut i32) == v24)) {
      /* kuna: unstructured goto to label_102dcf5c0 */ panic!("kuna: unstructured goto to label_102dcf5c0");
    }
    v5._4_4_ = v24;
    v5._0_4_ = v4;
    v6 = v25 as *mut ();
    v29._8_8_ = v27;
    v29._0_8_ = v26;
  }
  v14 = *((a0 as i64 + 0x108) as *mut i64);
  if v14 != -1 {
    v9 = *((v14 + 8) as *mut i64);
    *((v14 + 8) as *mut i64) = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x50,8);
    }
  }
// label_102dcf6b8:
  *((a0 as i64 + 0x100) as *mut [u8; 16]) = v5._0_16_;
  *((a0 as i64 + 0x110) as *mut [u8; 16]) = v29._0_16_;
  v13 = *(((a0 as i64 + 0xf0) as *mut u64) as *mut *mut i64);
  if v13 != core::ptr::null_mut__ {
    v14 = *v13;
    *v13 = v14 + -1;
    LORelease();
    if v14 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a0 as i64 + 0xf0) as *mut u64);
    }
  }
  *((a0 as i64 + 0xf0) as *mut *mut i64) = v22;
  *((a0 as i64 + 0xf8) as *mut u64) = v11;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v18,*(&mut a1[1] as *mut u32),*((a1 as i64 + 0xc) as *mut u32));
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcf714; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider6retire
// Demangled: <delta_model_providers::custom::CustomProvider>::retire
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider6retire(mut a0: *mut (), mut a1: *mut u64)
{
  let mut v1: i64; // x22
  let mut v2: i64; // tmp_ldxn | x21 | x8
  let mut v3: i64; // x23
  let mut v4: *mut i64; // x25 | x8
  let mut v5: i64; // x26
  let mut v6: *mut u64; // x27
  
  *((a0 as i64 + 0x158) as *mut u8) = 1;
  v2 = *((a0 as i64 + 0x50) as *mut i64);
  v1 = *((a0 as i64 + 0x58) as *mut i64);
  *((a0 as i64 + 0x58) as *mut u64) = 0;
  if v1 != 0 {
    v3 = 0;
    loop {
      v4 = (v2 + v3 * 0x48) as *mut i64;
      if *v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[1],*v4,1);
      }
      v5 = v4[5];
      if v5 != 0 {
        v6 = (v4[4] + 8) as *mut u64;
        loop {
          if v6[-1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v6,v6[-1],1);
          }
          v6 = &mut v6[3];
          v5 -= 1;
          if !(v5 != 0) {
            break;
          }
        }
      }
      if v4[3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[4],v4[3] * 0x18,8);
      }
      v3 += 1;
      if !(v3 != v1) {
        break;
      }
    }
  }
  v4 = *(((a0 as i64 + 0xf0) as *mut u64) as *mut *mut i64);
  if v4 != core::ptr::null_mut__ {
    v2 = *v4;
    *v4 = v2 + -1;
    LORelease();
    if v2 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a0 as i64 + 0xf0) as *mut u64);
    }
  }
  *((a0 as i64 + 0xf0) as *mut u64) = 0;
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers6customNtB2_14CustomProvider14rebuild_models(a0);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a1,*(&mut a1[1] as *mut u32),*((a1 as i64 + 0xc) as *mut u32)); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcf828; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider19fetch_model_catalog
// Demangled: <delta_model_providers::google::GoogleModelProvider>::fetch_model_catalog
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut ())
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut u64; // x0
  let mut v3: *mut i64; // x21
  let mut v4: u64; // x22
  let mut v5: [u8; 16]; // q0 | stack - 0x40
  let mut v6: [u8; 16]; // q0 | stack - 0x50
  let mut v7: u64; // d0 | stack - 0x50
  let mut v8: u64; // q0 | stack - 0x48
  let mut v9: u64; // d1 | stack - 0x40
  let mut v10: u64; // q1 | stack - 0x38
  
  v1 = **((a0 as i64 + 0xd8) as *mut *mut i64);
  **((a0 as i64 + 0xd8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v5 = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
    v3 = *((a3 as i64 + 0x278) as *mut *mut i64);
    v1 = *v3;
    *v3 = v1 + 1;
    if 0 <= v1 {
      v6 = *((a3 as i64 + 0x280) as *mut [u8; 16]);
      v1 = **((a3 as i64 + 0x288) as *mut *mut i64);
      **((a3 as i64 + 0x288) as *mut *mut i64) = v1 + 1;
      if 0 <= v1 {
        v4 = *((a3 as i64 + 0x290) as *mut u64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e0,8) as *mut u64;
        if v2 != core::ptr::null_mut__ {
          v7 = SUB168(v6,0);
          v8 = SUB168(v6,8);
          v9 = SUB168(v5,0);
          v10 = SUB168(v5,8);
          *v2 = v9;
          v2[1] = v10;
          v2[2] = a1;
          v2[3] = a2;
          v2[4] = v3 as u64;
          v2[5] = v7;
          v2[6] = v8;
          v2[7] = v4;
          *(&mut v2[0x5b] as *mut u8) = 0;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2e0);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102dcf8e4) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcf8e4; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider3new
// Demangled: <delta_model_providers::google::GoogleModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x158 | x24
  let mut v2: i64; // stack - 0x150 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x70 | stack - 0x77 | stack - 0xb7
  let mut v4: [u8; 15]; // stack - 0x60 | stack - 0x67 | stack - 0xa7
  let mut v5: u64; // stack - 0x1a8
  let mut v6: *mut i64; // x0
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u64; // stack - 0x1a0 | x0
  let mut v9: u64; // stack - 0x190
  let mut v10: u64; // stack - 0x188
  let mut v11: u64; // stack - 0x180
  let mut v12: u64; // d0 | ram 0x10966b5b8 | stack - 0x178
  let mut v13: u64; // q0 | ram 0x10966b5c0 | stack - 0x170
  let mut v14: u64; // d1 | ram 0x10966b5c8 | stack - 0x168
  let mut v15: u64; // q1 | ram 0x10966b5d0 | stack - 0x160
  let mut v16: i64; // stack - 0x158 | x24
  let mut v17: i64; // stack - 0x150 | x25
  let mut v18: *mut u8; // stack - 0x148
  let mut v19: u64; // stack - 0x140
  let mut v20: *mut u8; // stack - 0x138
  let mut v21: u64; // stack - 0x130
  let mut v22: *mut *const (); // stack - 0x128
  let mut v23: *mut *const (); // stack - 0x120
  let mut v24: *mut *const (); // stack - 0x118
  let mut v25: *mut *const (); // stack - 0x110
  let mut v26: u32; // stack - 0x108
  let mut v27: u64; // stack - 0xe8
  let mut v28: u64; // stack - 0xd8
  let mut v29: u64; // stack - 0xd0 | x0 | x22
  let mut v30: u64; // stack - 0xc8 | x1 | x21
  let mut v31: u64; // stack - 0xc0
  let mut v32: u8; // stack - 0xb8
  let mut v33: u8; // stack - 0x58 | stack - 0x98
  let mut v34: [u8; 7]; // stack - 0x57 | stack - 0x97
  let mut v35: u64; // stack - 0x90
  let mut v36: u64; // stack - 0x88 | x0
  let mut v37: u64; // stack - 0x80 | x1
  let mut v38: [u8; 7]; // stack - 0x77
  let mut v39: [u8; 9]; // stack - 0x70
  let mut v40: [u8; 7]; // stack - 0x67
  let mut v41: u64; // stack - 0x60
  let mut v42: u8; // stack - 0x58
  let mut v43: [u8; 7]; // stack - 0x57
  
  v6 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut i64;
  if v6 != core::ptr::null_mut__ {
    v1 = *v6;
    v2 = v6[1];
    *v6 = v1 + 1;
    v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v12 = dat_10966b5b8;
    v13 = dat_10966b5c0;
    v14 = dat_10966b5c8;
    v15 = dat_10966b5d0;
    v40 = SUB167(dat_109673ba0,9);
    v39 = SUB169(dat_109673ba0,0);
    v18 = _Google_model_cataloggoogleBaseten_model_catalogbasetenOpenAI_model_catalogassertion_failed__self_is_char_boundary_new_len__;
    v19 = 0x14;
    v20 = _googleBaseten_model_catalogbasetenOpenAI_model_catalogassertion_failed__self_is_char_boundary_new_len__;
    v21 = 6;
    v22 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB7_19GoogleModelProvider3new0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBR_EE9call_onceB9_;
    v23 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider19fetch_model_catalog;
    v24 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB7_19GoogleModelProvider3news_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtCsjE2xHDBRdFN_9google_ai5ModelEE9call_onceB9_;
    v25 = __RNvNtCshdRJxU4jLHg_21delta_model_providers6google17google_model_list;
    v26 = 0;
    v9 = 0;
    v10 = 8;
    v11 = 0;
    v5 = 0;
    v27 = 0;
    v28 = 0;
    v43 = SUB167(dat_109673bb0,9);
    v42 = SUB161(dat_109673bb0,8);
    v41 = SUB168(dat_109673bb0,0);
    v16 = v1;
    v17 = v2;
    v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers6google19GoogleModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news0_0EBX_(a3);
    v37 = SUB168(v7,8);
    v36 = SUB168(v7,0);
    v3._7_9_ = v39;
    v3._0_7_ = v38;
    v4._7_8_ = v41;
    v4._0_7_ = v40;
    v31 = 0;
    v32 = 0;
    v34 = v43;
    v33 = v42;
    v35 = 0x10;
    v29 = a1;
    v30 = a2;
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_6google19GoogleModelProviderNtCsjE2xHDBRdFN_9google_ai5ModelE20refresh_settings_keyB4_(&mut v5,a3);
    memcpy(a0,&mut v5,0x130);
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcfa3c; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers7basetenNtB2_20BasetenModelProvider3new
// Demangled: <delta_model_providers::baseten::BasetenModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers7basetenNtB2_20BasetenModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x158 | x24
  let mut v2: i64; // stack - 0x150 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x70 | stack - 0x77 | stack - 0xb7
  let mut v4: [u8; 15]; // stack - 0x60 | stack - 0x67 | stack - 0xa7
  let mut v5: u64; // stack - 0x1a8
  let mut v6: *mut i64; // x0
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u64; // stack - 0x1a0 | x0
  let mut v9: u64; // stack - 0x190
  let mut v10: u64; // stack - 0x188
  let mut v11: u64; // stack - 0x180
  let mut v12: u64; // d0 | ram 0x10966b5b8 | stack - 0x178
  let mut v13: u64; // q0 | ram 0x10966b5c0 | stack - 0x170
  let mut v14: u64; // d1 | ram 0x10966b5c8 | stack - 0x168
  let mut v15: u64; // q1 | ram 0x10966b5d0 | stack - 0x160
  let mut v16: i64; // stack - 0x158 | x24
  let mut v17: i64; // stack - 0x150 | x25
  let mut v18: *mut u8; // stack - 0x148
  let mut v19: u64; // stack - 0x140
  let mut v20: *mut u8; // stack - 0x138
  let mut v21: u64; // stack - 0x130
  let mut v22: *mut *const (); // stack - 0x128
  let mut v23: *mut *const (); // stack - 0x120
  let mut v24: *mut *const (); // stack - 0x118
  let mut v25: *mut *const (); // stack - 0x110
  let mut v26: u32; // stack - 0x108
  let mut v27: u64; // stack - 0xe8
  let mut v28: u64; // stack - 0xd8
  let mut v29: u64; // stack - 0xd0 | x0 | x22
  let mut v30: u64; // stack - 0xc8 | x1 | x21
  let mut v31: u64; // stack - 0xc0
  let mut v32: u8; // stack - 0xb8
  let mut v33: u8; // stack - 0x58 | stack - 0x98
  let mut v34: [u8; 7]; // stack - 0x57 | stack - 0x97
  let mut v35: u64; // stack - 0x90
  let mut v36: u64; // stack - 0x88 | x0
  let mut v37: u64; // stack - 0x80 | x1
  let mut v38: [u8; 7]; // stack - 0x77
  let mut v39: [u8; 9]; // stack - 0x70
  let mut v40: [u8; 7]; // stack - 0x67
  let mut v41: u64; // stack - 0x60
  let mut v42: u8; // stack - 0x58
  let mut v43: [u8; 7]; // stack - 0x57
  
  v6 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut i64;
  if v6 != core::ptr::null_mut__ {
    v1 = *v6;
    v2 = v6[1];
    *v6 = v1 + 1;
    v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v12 = dat_10966b5b8;
    v13 = dat_10966b5c0;
    v14 = dat_10966b5c8;
    v15 = dat_10966b5d0;
    v40 = SUB167(dat_109673ba0,9);
    v39 = SUB169(dat_109673ba0,0);
    v18 = _Baseten_model_catalogbasetenOpenAI_model_catalogassertion_failed__self_is_char_boundary_new_len__;
    v19 = 0x15;
    v20 = _basetenOpenAI_model_catalogassertion_failed__self_is_char_boundary_new_len__;
    v21 = 7;
    v22 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB7_19GoogleModelProvider3new0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBR_EE9call_onceB9_;
    v23 = __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers7basetenNtB4_20BasetenModelProvider19fetch_model_catalog;
    v24 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers7basetenNtB7_20BasetenModelProvider3news_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtB7_19BasetenCatalogModelEE9call_onceB9_;
    v25 = __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten18baseten_model_list;
    v26 = 0;
    v9 = 0;
    v10 = 8;
    v11 = 0;
    v5 = 0;
    v27 = 0;
    v28 = 0;
    v43 = SUB167(dat_109673bb0,9);
    v42 = SUB161(dat_109673bb0,8);
    v41 = SUB168(dat_109673bb0,0);
    v16 = v1;
    v17 = v2;
    v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers7baseten20BasetenModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news0_0EBX_(a3);
    v37 = SUB168(v7,8);
    v36 = SUB168(v7,0);
    v3._7_9_ = v39;
    v3._0_7_ = v38;
    v4._7_8_ = v41;
    v4._0_7_ = v40;
    v31 = 0;
    v32 = 0;
    v34 = v43;
    v33 = v42;
    v35 = 0x10;
    v29 = a1;
    v30 = a2;
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7baseten20BasetenModelProviderNtB1g_19BasetenCatalogModelE20refresh_settings_keyB4_(&mut v5,a3);
    memcpy(a0,&mut v5,0x130);
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcfb94; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider19fetch_model_catalog
// Demangled: <delta_model_providers::open_ai::OpenAiModelProvider>::fetch_model_catalog
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut ())
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut u64; // x0
  let mut v3: *mut i64; // x21
  let mut v4: u64; // x22
  let mut v5: [u8; 16]; // q0 | stack - 0x40
  let mut v6: [u8; 16]; // q0 | stack - 0x50
  let mut v7: u64; // d0 | stack - 0x50
  let mut v8: u64; // q0 | stack - 0x48
  let mut v9: u64; // d1 | stack - 0x40
  let mut v10: u64; // q1 | stack - 0x38
  
  v1 = **((a0 as i64 + 0xd8) as *mut *mut i64);
  **((a0 as i64 + 0xd8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v5 = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
    v3 = *((a3 as i64 + 0x278) as *mut *mut i64);
    v1 = *v3;
    *v3 = v1 + 1;
    if 0 <= v1 {
      v6 = *((a3 as i64 + 0x280) as *mut [u8; 16]);
      v1 = **((a3 as i64 + 0x288) as *mut *mut i64);
      **((a3 as i64 + 0x288) as *mut *mut i64) = v1 + 1;
      if 0 <= v1 {
        v4 = *((a3 as i64 + 0x290) as *mut u64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(600,8) as *mut u64;
        if v2 != core::ptr::null_mut__ {
          v7 = SUB168(v6,0);
          v8 = SUB168(v6,8);
          v9 = SUB168(v5,0);
          v10 = SUB168(v5,8);
          *v2 = v9;
          v2[1] = v10;
          v2[2] = a1;
          v2[3] = a2;
          v2[4] = v3 as u64;
          v2[5] = v7;
          v2[6] = v8;
          v2[7] = v4;
          *(&mut v2[0x4a] as *mut u8) = 0;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,600);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x102dcfc50) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcfc50; symbol: __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider3new
// Demangled: <delta_model_providers::open_ai::OpenAiModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: *mut i64)
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | q1 | ram 0x10966cdd0 | stack - 0x106 | stack - 0x2b0 | stack - 0x2b8 | stack - 0x70 | x1:x0
  let mut v4: [u8; 16]; // q0 | stack - 0x106 | stack - 0x10d
  let mut v5: [u8; 16]; // q1 | stack - 0xf6 | stack - 0xfd
  let mut v6: [u8; 16]; // q0 | stack - 0x157 | stack - 0xa7 | stack - 0xae
  let mut v7: [u8; 15]; // stack - 0x147 | stack - 0x97 | stack - 0x9e
  let mut v8: [u8; 16]; // q0 | stack - 0x68 | stack - 0x70 | stack - 0x77
  let mut v9: i64; // stack - 0x260 | x8
  let mut v10: u64; // stack - 0x2b8
  let mut v11: *mut u64; // x0 | x23
  let mut v12: *mut i64; // x0
  let mut v13: i64; // stack - 0x208 | x24 | x8
  let mut v14: u64; // x9
  let mut v15: i64; // stack - 0x210 | x10 | x23 | x26
  let mut v16: u64; // x11
  let mut v17: i64; // x13
  let mut v18: u64; // d2
  let mut v19: u64; // stack - 0x2b0
  let mut v20: [u8; 16]; // q1 | stack - 0x2a8 | stack - 0xf6
  let mut v21: u64; // d0 | stack - 0x298 | stack - 0xe6
  let mut v22: u64; // q0 | stack - 0x290 | stack - 0xde
  let mut v23: u64; // d1 | stack - 0x288 | stack - 0xd6
  let mut v24: u64; // q1 | stack - 0x280 | stack - 0xce
  let mut v25: u64; // d0 | stack - 0x278 | stack - 0xc6
  let mut v26: u64; // q0 | stack - 0x270 | stack - 0xbe
  let mut v27: u64; // stack - 0x268 | x8
  let mut v28: i64; // stack - 0x258 | x0 | x9
  let mut v29: u64; // stack - 0x248
  let mut v30: u64; // stack - 0x240
  let mut v31: u64; // stack - 0x238
  let mut v32: u64; // d0 | ram 0x10966b5b8 | stack - 0x230
  let mut v33: u64; // q0 | ram 0x10966b5c0 | stack - 0x228
  let mut v34: u64; // d1 | ram 0x10966b5c8 | stack - 0x220
  let mut v35: u64; // q1 | ram 0x10966b5d0 | stack - 0x218
  let mut v36: i64; // stack - 0x210 | x26
  let mut v37: i64; // stack - 0x208 | x24
  let mut v38: *mut u8; // stack - 0x200
  let mut v39: u64; // stack - 0x1f8
  let mut v40: *mut u8; // stack - 0x1f0
  let mut v41: u64; // stack - 0x1e8
  let mut v42: *mut *const (); // stack - 0x1e0
  let mut v43: *mut *const (); // stack - 0x1d8
  let mut v44: *mut *const (); // stack - 0x1d0
  let mut v45: *mut *const (); // stack - 0x1c8
  let mut v46: u32; // stack - 0x1c0
  let mut v47: u64; // stack - 0x1a0
  let mut v48: u64; // stack - 0x190
  let mut v49: u64; // stack - 0x188 | x0 | x22
  let mut v50: u64; // stack - 0x180 | x1 | x21
  let mut v51: *mut u64; // stack - 0x178 | x0 | x23
  let mut v52: u64; // stack - 0x170
  let mut v53: *mut u64; // stack - 0x168 | x0 | x24
  let mut v54: u64; // stack - 0x160
  let mut v55: u8; // stack - 0x158
  let mut v56: u8; // stack - 0x138 | stack - 0x8f
  let mut v57: [u8; 7]; // stack - 0x137 | stack - 0x8e
  let mut v58: u64; // stack - 0x130
  let mut v59: u64; // stack - 0x128 | x0
  let mut v60: u64; // stack - 0x120 | x1
  let mut v61: [u8; 7]; // stack - 0x10d
  let mut v62: [u8; 9]; // stack - 0x106
  let mut v63: [u8; 7]; // stack - 0xfd
  let mut v64: [u8; 9]; // stack - 0xf6
  let mut v65: [u8; 7]; // stack - 0xed
  let mut v66: u8; // stack - 0xe6
  let mut v67: [u8; 7]; // stack - 0xe5
  let mut v68: u8; // stack - 0xde
  let mut v69: [u8; 7]; // stack - 0xdd
  let mut v70: u8; // stack - 0xd6
  let mut v71: [u8; 7]; // stack - 0xd5
  let mut v72: u8; // stack - 0xce
  let mut v73: [u8; 7]; // stack - 0xcd
  let mut v74: u8; // stack - 0xc6
  let mut v75: [u8; 7]; // stack - 0xc5
  let mut v76: u8; // stack - 0xbe
  let mut v77: [u8; 7]; // stack - 0xbd
  let mut v78: u64; // q0 | stack - 0x268 | stack - 0xb6 | x8
  let mut v79: [u8; 7]; // stack - 0xae
  let mut v80: [u8; 9]; // stack - 0xa7
  let mut v81: [u8; 7]; // stack - 0x9e
  let mut v82: u64; // stack - 0x97
  let mut v83: u8; // stack - 0x8f
  let mut v84: [u8; 7]; // stack - 0x8e
  let mut v85: [u8; 7]; // stack - 0x87
  let mut v86: u8; // stack - 0x80
  let mut v87: [u8; 7]; // stack - 0x7f
  let mut v88: u8; // stack - 0x78
  let mut v89: [u8; 7]; // stack - 0x77
  let mut v90: u64; // stack - 0x70
  let mut v91: u8; // stack - 0x68
  let mut v92: [u8; 7]; // stack - 0x67
  
  v15 = *a3;
  if *((v15 + 0x408) as *mut i64) != 0 {
    v13 = 0;
    v14 = *((v15 + 0x3f8) as *mut u64);
    v15 = *((v15 + 0x3f0) as *mut i64);
    v3._0_16_ = ZEXT816(0x6363636363636363);
    v16 = v14 & 0xc71ac4e68ddd59f2;
    v18 = *((v15 + v16) as *mut u64);
    v1 = CONCAT17(-(((v18 as u64) >> 0x38) as u8 == SUB161(v3._0_16_,7)),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == SUB161(v3._0_16_,6)),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == SUB161(v3._0_16_,5)),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == SUB161(v3._0_16_,4)),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == SUB161(v3._0_16_,3)),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == SUB161(v3._0_16_,2)),CONCAT11(-(((v18 as u64) >> 8) as u8 == SUB161(v3._0_16_,1)),-(v18 as u8 == SUB161(v3._0_16_,0))))))))) & 0x8080808080808080;
// label_102dcfcd4:
    if v1 != 0 {
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v17 = v15 + (v16 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v14) * -0x20;
      if *((v17 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v17 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
        v15 = *((v17 + -0x10) as *mut i64);
        (**((*((v17 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v9,v15);
        if v28 != -0x38e53b197222a60e || v9 != -0x2d620ed814110a65 {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10966d0d8); // return-dupe
          __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvMsw_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings9proxy_url(&mut v10,v15 + 0x1e0);
        /* kuna: unstructured goto to label_102dcfd78 */ panic!("kuna: unstructured goto to label_102dcfd78");
      }
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_102dcfcd4 */ panic!("kuna: unstructured goto to label_102dcfcd4");
    }
    if NEON_umaxv(CONCAT17(-(((v18 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v18 as u64) >> 8) as u8 == 0xff),-(v18 as u8 == 0xff)))))))),1) & 1 == 0 {
      v13 += 8;
      v16 = v16 + v13 & v14;
      v18 = *((v15 + v16) as *mut u64);
      v1 = CONCAT17(-(((v18 as u64) >> 0x38) as u8 == SUB161(v3._0_16_,7)),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == SUB161(v3._0_16_,6)),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == SUB161(v3._0_16_,5)),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == SUB161(v3._0_16_,4)),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == SUB161(v3._0_16_,3)),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == SUB161(v3._0_16_,2)),CONCAT11(-(((v18 as u64) >> 8) as u8 == SUB161(v3._0_16_,1)),-(v18 as u8 == SUB161(v3._0_16_,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_102dcfcd4 */ panic!("kuna: unstructured goto to label_102dcfcd4");
    }
  }
  v10 = 0xffffffffffffffff;
// label_102dcfd78:
  v67 = ((v21 as u64) >> 8) as [u8; 7];
  v66 = v21 as u8;
  v69 = ((v22 as u64) >> 8) as [u8; 7];
  v68 = v22 as u8;
  v71 = ((v23 as u64) >> 8) as [u8; 7];
  v70 = v23 as u8;
  v73 = ((v24 as u64) >> 8) as [u8; 7];
  v72 = v24 as u8;
  v75 = ((v25 as u64) >> 8) as [u8; 7];
  v74 = v25 as u8;
  v77 = ((v26 as u64) >> 8) as [u8; 7];
  v76 = v26 as u8;
  v78 = v27;
  v3._8_8_ = v19;
  v3._0_8_ = v10;
  v63 = ((v19 as u64) >> 8) as [u8; 7];
  v62 = SUB169(v3._0_16_,0);
  v65 = SUB167(v20,9);
  v64 = SUB169(v20,0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
  if v11 != core::ptr::null_mut__ { // branch-flip
    *v11 = 1;
    v11[1] = 1;
    *((v11 as i64 + 0x31) as *mut u64) = CONCAT17(v66,v65);
    *((v11 as i64 + 0x39) as *mut u64) = CONCAT17(v68,v67);
    *((v11 as i64 + 0x41) as *mut u64) = CONCAT17(v70,v69);
    *((v11 as i64 + 0x49) as *mut u64) = CONCAT17(v72,v71);
    *((v11 as i64 + 0x51) as *mut u64) = CONCAT17(v74,v73);
    *((v11 as i64 + 0x59) as *mut u64) = CONCAT17(v76,v75);
    v11[0xc] = CONCAT71(v77,v76);
    v11[0xd] = v78;
    v4._7_9_ = v62;
    v4._0_7_ = v61;
    v5._7_9_ = v64;
    v5._0_7_ = v63;
    *((v11 as i64 + 0x11) as *mut [u8; 16]) = v4._0_16_;
    *(&mut v11[2] as *mut u8) = 0;
    *((v11 as i64 + 0x21) as *mut [u8; 16]) = v5._0_16_;
    v12 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut i64;
    if v12 == core::ptr::null_mut__ {
      __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758);
    }
    v15 = *v12;
    v13 = v12[1];
    *v12 = v15 + 1;
    v28 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v32 = dat_10966b5b8;
    v33 = dat_10966b5c0;
    v34 = dat_10966b5c8;
    v35 = dat_10966b5d0;
    v84 = SUB167(dat_109673bb0,9);
    v83 = SUB161(dat_109673bb0,8);
    v82 = SUB168(dat_109673bb0,0);
    v39 = 0x14;
    v40 = _openaigpt_6_astra_;
    v41 = 6;
    v42 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB7_19OpenAiModelProvider3news_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBS_EE9call_onceB9_;
    v43 = __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider19fetch_model_catalog;
    v44 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB7_19OpenAiModelProvider3news0_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelEE9call_onceB9_;
    v45 = __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai18open_ai_model_list;
    v46 = 0;
    v29 = 0;
    v30 = 8;
    v31 = 0;
    v38 = _OpenAI_model_catalogassertion_failed__self_is_char_boundary_new_len__;
    v9 = 0;
    v47 = 0;
    v48 = 0;
    v81 = SUB167(dat_109673ba0,9);
    v80 = SUB169(dat_109673ba0,0);
    v36 = v15;
    v37 = v13;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8) as *mut u64;
    v3._0_16_ = dat_10966cdd0;
    if v53 != core::ptr::null_mut__ {
      v87 = ((dat_10966cdc0 as u64) >> 8) as [u8; 7];
      v86 = dat_10966cdc0 as u8;
      v89 = ((dat_10966cdc8 as u64) >> 8) as [u8; 7];
      v88 = dat_10966cdc8 as u8;
      v92 = SUB167(dat_10966cdd0,9);
      v91 = SUB161(dat_10966cdd0,8);
      v90 = SUB168(dat_10966cdd0,0);
      *v53 = 1;
      v53[1] = 1;
      *(&mut v53[2] as *mut u8) = 0;
      *((v53 as i64 + 0x11) as *mut u64) = CONCAT17(v86,v85);
      *((v53 as i64 + 0x19) as *mut u64) = CONCAT17(v88,v87);
      v8._7_8_ = v90;
      v8._0_7_ = v89;
      v8[0xf] = v91;
      *((v53 as i64 + 0x21) as *mut [u8; 16]) = v8._0_16_;
      v53[6] = SUB168(v3._0_16_,8);
      v3._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers7open_ai19OpenAiModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_3news1_0EBX_(a3);
      v60 = SUB168(v3._0_16_,8);
      v59 = SUB168(v3._0_16_,0);
      v55 = 0;
      v6._7_9_ = v80;
      v6._0_7_ = v79;
      v7._7_8_ = v82;
      v7._0_7_ = v81;
      v57 = v84;
      v56 = v83;
      v58 = 0x10;
      v51 = v11;
      v52 = 0x109673ff8;
      v54 = 0;
      v49 = a1;
      v50 = a2;
      __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_7open_ai19OpenAiModelProviderNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelE20refresh_settings_keyB4_(&mut v9,a3);
      memcpy(a0,&mut v9,0x148);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10966d0d8);
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dcffb0; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider10model_list
// Demangled: <delta_model_providers::copilot_chat::CopilotChatModelProvider>::model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider10model_list(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u32)
{
  let mut v1: [u8; 16]; // d1 | q0 | q1 | ram 0x109673ba0 | ram 0x109673ba8 | stack - 0x198 | stack - 0x1a0 | x1:x0
  let mut v2: [u8; 16]; // d0 | q0 | q1 | ram 0x109673bb0 | ram 0x109673bb8 | stack - 0x1a8 | stack - 0x1b0
  let mut v3: u64; // d1 | q1 | ram 0x109673ba8 | ram 0x109673bb0 | stack - 0x198
  let mut v4: u64; // d0 | q1 | ram 0x109673bb0 | ram 0x109673bb8 | stack - 0x1b0
  let mut v5: u64; // q0 | ram 0x109673bb8 | stack - 0x1a8
  let mut v6: u8; // stack - 0x190 | w22
  let mut v7: u64; // d0 | stack - 0x130 | stack - 0xc0 | stack - 0xd0 | w23 | x21 | x8
  let mut v8: [[u8; 16]; 2]; // d0 | q0 | stack - 0x110
  let mut v9: u64; // d3 | stack - 0x178
  let mut v10: u8; // stack - 0x190 | w22
  let mut v11: [u8; 16]; // stack - 0x78 | w21
  let mut v12: u64; // d0 | stack - 0x90
  let mut v13: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x188 | stack - 0x88 | stack - 0x90 | w8
  let mut v14: *mut i64; // stack - 0xc8 | x0 | x21 | x22 | x8
  let mut v15: *mut u64; // x0
  let mut v16: *mut u32; // x0 | x20
  let mut v17: i64; // x0 | x20 | x26 | x8
  let mut v18: u8; // stack - 0x78 | w21
  let mut v19: i64; // stack - 0xc0 | stack - 0xd0 | x21
  let mut v20: i64; // x1 | x21
  let mut v21: *mut i64; // x22
  let mut v22: u8; // stack - 0xd0 | w23
  let mut v23: *mut (); // x0 | x11 | x21 | x23
  let mut v24: u64; // d1 | q0 | ram 0x109673ba0 | ram 0x109673ba8 | stack - 0x1a0 | x22 | x24
  let mut v25: *mut [u8; 16]; // x25
  let mut v26: [u8; 7]; // stack - 0x18f
  let mut v27: u64; // q0 | stack - 0x188
  let mut v28: u64; // stack - 0x180 | x8
  let mut v29: u64; // q3 | stack - 0x170
  let mut v30: u64; // d2 | stack - 0x168
  let mut v31: u64; // q2 | stack - 0x160
  let mut v32: u64; // d0 | stack - 0x158
  let mut v33: u64; // q0 | stack - 0x150
  let mut v34: u64; // d1 | stack - 0x148
  let mut v35: u64; // q1 | stack - 0x140
  let mut v36: u64; // stack - 0x138 | x8
  let mut v37: u64; // stack - 0x120 | stack - 0x180 | stack - 0x80 | x8
  let mut v38: [u8; 16]; // d0 | q0 | stack - 0xf0
  let mut v39: *mut i64; // q0 | stack - 0xc8 | x0 | x22 | x9
  let mut v40: u64; // d1 | stack - 0x120 | stack - 0x180 | stack - 0x80 | stack - 0xc0 | stack - 0xd0 | x21 | x8
  let mut v41: u64; // q1 | stack - 0xb8
  let mut v42: u64; // d0 | stack - 0xb0
  let mut v43: u64; // q0 | stack - 0xa8
  let mut v44: u64; // q0 | stack - 0x188 | stack - 0x88
  let mut v45: u64; // stack - 0x180 | stack - 0x80 | x8
  let mut v46: u64; // stack - 0x68 | x8
  
  v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut a2[10],*((a1 as i64 + 0xa0) as *mut u32),*((a1 as i64 + 0xa4) as *mut u32));
  if (SUB168(v1._0_16_,0) == core::ptr::null_mut__ || ((**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v7), v39 != 0x3cdc27253f4c02 as *mut i64 || v7 != 0xad2f5980f0fd0b2c)) {
// label_102dd04dc:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_copilot_chat::CopilotChatdelta_model_providers::custom::CustomProviderentity_releasedinternal_error__entered_unreachable_codename_,0x19,s_1096738d0);
    /* kuna: unstructured goto to label_102dd0500 */ panic!("kuna: unstructured goto to label_102dd0500");
  }
  v25 = v8;
  if *SUB168(v1._0_16_,0) != -1 {
    v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut a2[10],*((a1 as i64 + 0xa0) as *mut u32),*((a1 as i64 + 0xa4) as *mut u32));
    v23 = SUB168(v1._0_16_,0);
    if (v23 == core::ptr::null_mut__ || ((**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v7), a1 = v23, v39 != 0x3cdc27253f4c02 as *mut i64 || v7 != 0xad2f5980f0fd0b2c)) {
      /* kuna: unstructured goto to label_102dd04dc */ panic!("kuna: unstructured goto to label_102dd04dc");
    }
    if *((v23 as i64 + 0x48) as *mut i64) != -1 {
      a2 = *((v23 as i64 + 0x50) as *mut *mut u32);
      v17 = *((v23 as i64 + 0x58) as *mut i64);
      if v17 == 0 {
        v18 = 0xff;
        v10 = 0xff;
        __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2z_8adapters3map3MapINtNtNtB2B_5slice4iter4IterNtCs93yGRFB9diq_12copilot_chat5ModelENCNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5o_24CopilotChatModelProvider10model_lists_0EEB5q_(&mut v9,a2,a2);
        v13[0] = 0xff;
        v24 = 0xffffffffffffffff;
        /* kuna: unstructured goto to label_102dd0358 */ panic!("kuna: unstructured goto to label_102dd0358");
      }
      v19 = *(&mut a2[0x28] as *mut u64);
      if 0 <= v19 { // branch-flip
        if v19 == 0 {
          v14 = 0x1 as *mut i64;
// label_102dd01bc:
          v7 = v19;
          v39 = v14;
          v40 = v19;
          __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v10,&mut v7);
          v6 = v10;
          a1 = (v17 * 0x120) as *mut ();
          __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2z_8adapters3map3MapINtNtNtB2B_5slice4iter4IterNtCs93yGRFB9diq_12copilot_chat5ModelENCNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5o_24CopilotChatModelProvider10model_lists_0EEB5q_(&mut v9,a2,&mut a2[v17 * 0x48]);
          if v6 != 0x19 { // branch-flip
            if v6 == 0xff {
              /* kuna: unstructured goto to label_102dd0518 */ panic!("kuna: unstructured goto to label_102dd0518");
            }
            v12 = CONCAT71(v26,v10);
            v44 = v27;
            v45 = v28;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v12,&mut v10);
          }
          v13._8_8_ = v44;
          v13._0_8_ = v12;
          v37 = v45;
          loop {
            v14 = &mut a2[0x28] as *mut i64;
            v23 = a1;
            loop {
              if (*v14 == 0xb && (v21 = v14[-1] as *mut i64, *v21 == 0x73612d362d747067 && *((v21 as i64 + 3) as *mut i64) == 0x61727473612d362d)) {
                /* kuna: unstructured goto to label_102dd02d4 */ panic!("kuna: unstructured goto to label_102dd02d4");
              }
              v14 = &mut v14[0x24];
              v23 = (v23 as i64 + -0x120) as *mut ();
              if !(v23 != core::ptr::null_mut__) {
                break;
              }
            }
            v14 = &mut a2[0x28] as *mut i64;
            while  {
              (*v14 != 0xb || (v21 = v14[-1] as *mut i64, *v21 != 0x2d362e352d747067 || *((v21 as i64 + 3) as *mut i64) != 0x6c6f732d362e352d))
            } {
              v14 = &mut v14[0x24];
              a1 = (a1 as i64 + -0x120) as *mut ();
              if a1 == core::ptr::null_mut__ {
                v24 = 0xffffffffffffffff;
                v18 = 0xff;
                /* kuna: unstructured goto to label_102dd0448 */ panic!("kuna: unstructured goto to label_102dd0448");
              }
            }
// label_102dd02d4:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut i64;
            if v14 != core::ptr::null_mut__ { // branch-flip
              v17 = *v21;
              *((v14 as i64 + 7) as *mut u32) = *((v21 as i64 + 7) as *mut u32);
              *v14 = v17;
              v7 = 0xb;
              v39 = v14;
              v40 = 0xb;
              __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v11,&mut v7);
              v18 = v11[0];
              a1 = (v11[0] as u64) as *mut ();
              v8[0]._0_16_ = *(&mut v25[9][9] as *mut [u8; 16]);
              *(&mut (*v25)[0xf] as *mut u64) = v46;
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
              if v16 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_102dd0338 */ panic!("kuna: unstructured goto to label_102dd0338");
              }
            }
            else {
// label_102dd0500:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
            }
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
// label_102dd0518:
            v13[0] = 0xff;
          }
        }
        v23 = *(&mut a2[0x26] as *mut *mut ());
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v24 = 1;
        v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v19,1) as *mut i64;
        if v14 != core::ptr::null_mut__ {
          memcpy(v14,v23,v19);
          /* kuna: unstructured goto to label_102dd01bc */ panic!("kuna: unstructured goto to label_102dd01bc");
        }
      }
      else {
        v24 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,v19);
    }
  }
  v14 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v14[2] as *mut u8) != 0x1 {
    /* kuna: unstructured goto to label_102dd0498 */ panic!("kuna: unstructured goto to label_102dd0498");
  }
  v17 = *v14;
  v20 = v14[1];
  loop {
    *v14 = v17 + 1;
    v5 = dat_109673bb8;
    v4 = dat_109673bb0;
    v3 = dat_109673ba8;
    v24 = dat_109673ba0;
    v1._8_8_ = dat_109673ba8;
    v1._0_8_ = dat_109673ba0;
    v2._8_8_ = dat_109673bb8;
    v2._0_8_ = dat_109673bb0;
    *(&mut v25[5][7] as *mut [u8; 16]) = v1._0_16_;
    *(&mut v25[6][7] as *mut [u8; 16]) = v2._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
    if v15 != core::ptr::null_mut__ {
      break;
    }
// label_102dd048c:
    v14 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x138) as *mut i64;
// label_102dd0498:
    v1._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v20 = SUB168(v1._0_16_,8);
    v17 = SUB168(v1._0_16_,0);
    v14[1] = v20;
    *(&mut v14[2] as *mut u8) = 1;
  }
  *v15 = 1;
  v15[1] = 1;
  v15[2] = 0;
  v15[3] = 8;
  v15[4] = 0;
  v15[5] = v24;
  v15[6] = v3;
  v15[7] = v4;
  v15[8] = v5;
  v15[9] = v17;
  v15[10] = v20;
  v15[0xb] = 0xffffffffffffffff;
  v15[0xe] = 0xffffffffffffffff;
  v15[0x11] = 0xffffffffffffffff;
  v15[0x14] = 0xffffffffffffffff;
  *(&mut v15[0x17] as *mut u8) = 0xff;
  *(&mut v15[0x1a] as *mut u8) = 0xff;
  *(&mut v15[0x1d] as *mut u8) = 0xff;
  *(&mut v15[0x20] as *mut u8) = 0xff;
  *((v15 as i64 + 0x101) as *mut u64) = v7;
  *((v15 as i64 + 0x109) as *mut *mut i64) = v39;
  *((v15 as i64 + 0x111) as *mut u64) = v40;
  *((v15 as i64 + 0x119) as *mut u64) = v41;
  *((v15 as i64 + 0x121) as *mut u64) = v42;
  *((v15 as i64 + 0x129) as *mut u64) = v43;
  v15[0x26] = *(&mut v25[6][0xf] as *mut u64);
  /* kuna: unstructured goto to label_102dd0414 */ panic!("kuna: unstructured goto to label_102dd0414");
// label_102dd0338:
  *v16 = 0x68676968;
  v24 = 4;
  a2 = v16;
// label_102dd0448:
  if v13[0] != 0xff { // branch-flip
    if v13[0] != 0x19 { // branch-flip
      v7 = v13._0_8_;
      v39 = v13._8_8_ as *mut i64;
      v40 = v37;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v7,v13);
    }
    v22 = v7 as u8;
    v38._0_16_ = *(&mut v25[4][1] as *mut [u8; 16]);
    *(&mut v25[2][0xf] as *mut u64) = v40;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
  }
  else {
// label_102dd0358:
    v22 = 0xff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x138,8) as *mut u64;
  }
  if v15 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_102dd048c */ panic!("kuna: unstructured goto to label_102dd048c");
  }
  v15[4] = v30;
  v15[5] = v31;
  v15[6] = v32;
  v15[7] = v33;
  v15[8] = v34;
  v15[9] = v35;
  *v15 = 1;
  v15[1] = 1;
  v15[2] = v9;
  v15[3] = v29;
  v15[10] = v36;
  v15[0xb] = 0xffffffffffffffff;
  v15[0xe] = 0xffffffffffffffff;
  v15[0x11] = 0xffffffffffffffff;
  v15[0x14] = v24;
  v15[0x15] = a2 as u64;
  v15[0x16] = 4;
  v15[0x19] = v28;
  v15[0x17] = CONCAT71(v26,v10);
  v15[0x18] = v27;
  v15[0x1c] = v37;
  v15[0x1a] = v13._0_8_;
  v15[0x1b] = v13._8_8_;
  *(&mut v15[0x1d] as *mut u8) = v22;
  v15[0x1f] = *(&mut v25[2][0xf] as *mut u64);
  *((v15 as i64 + 0xe9) as *mut u64) = v38._0_8_;
  *((v15 as i64 + 0xf1) as *mut u64) = v38._8_8_;
  *(&mut v15[0x20] as *mut u8) = v18;
  *((v15 as i64 + 0x101) as *mut u64) = v8[0]._0_8_;
  *((v15 as i64 + 0x109) as *mut u64) = v8[0]._8_8_;
  v15[0x22] = *(&mut (*v25)[0xf] as *mut u64);
  v4 = dat_109673bb8;
  v3 = dat_109673bb0;
  v24 = dat_109673ba8;
  v15[0x23] = dat_109673ba0;
  v15[0x24] = v24;
  v15[0x25] = v3;
  v15[0x26] = v4;
// label_102dd0414:
  *a0 = 0;
  a0[1] = v15 as u64;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd0524; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider12load_account
// Demangled: <delta_model_providers::copilot_chat::CopilotChatModelProvider>::load_account
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider12load_account(mut a0: *mut (), mut a1: *mut i64) // return-dupe
{
  let mut v1: u64; // x24 | x26
  let mut v2: *mut i64; // x25
  let mut v3: [u8; 16]; // q0 | ram 0x107e60e38 | ram 0x107e60e39 | ram 0x107e60e3a | ram 0x107e60e3b | ram 0x107e60e3c | ram 0x107e60e3d | ram 0x107e60e3e | ram 0x107e60e3f | ram 0x107e60e40 | ram 0x107e60e41 | ram 0x107e60e42 | ram 0x107e60e43 | ram 0x107e60e44 | ram 0x107e60e45 | ram 0x107e60e46 | ram 0x107e60e47
  let mut v4: [u8; 16]; // q0 | stack - 0x9c | stack - 0xa0
  let mut v5: [u8; 16]; // q0 | stack - 0x150 | stack - 0x160 | stack - 0x88 | stack - 0x90
  let mut v6: u32; // stack - 0xa0
  let mut v7: u32; // stack - 0x9c
  let mut v8: i64; // stack - 0x1a8 | x1
  let mut v9: u64; // d0 | stack - 0x190
  let mut v10: u32; // stack - 0xa0 | w8
  let mut v11: u64; // stack - 0x178
  let mut v12: [u8; 16]; // q0 | stack - 0x108
  let mut v13: i64; // tmp_ldxn | x10 | x24 | x8
  let mut v14: i64; // tmp_ldxn | x21 | x9
  let mut v15: *mut u64; // x0 | x22
  let mut v16: *mut i64; // x10
  let mut v17: *mut [u8; 16]; // x19
  let mut v18: *mut *const (); // stack - 0x98 | x20
  let mut v19: *mut i64; // x0 | x23
  let mut v20: u64; // x28
  let mut v21: i64; // d8 | q0
  let mut v22: *mut i64; // stack - 0x1a0 | x8
  let mut v23: i64; // stack - 0x198 | x8
  let mut v24: u64; // q0 | stack - 0x188
  let mut v25: u64; // stack - 0x180 | x9
  let mut v26: *mut u8; // stack - 0x170 | x0
  let mut v27: u64; // stack - 0x168 | x10
  let mut v28: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0x160 | stack - 0x88 | stack - 0x90
  let mut v29: u64; // d0 | stack - 0x140 | stack - 0x190
  let mut v30: u64; // q0 | stack - 0x138 | stack - 0x188
  let mut v31: u64; // d1 | stack - 0x130 | stack - 0x180 | x9
  let mut v32: [u8; 16]; // d0 | q0 | q1 | stack - 0x128 | stack - 0x178
  let mut v33: u64; // q0 | stack - 0x118 | stack - 0x168 | x10
  let mut v34: [u8; 16]; // q2 | stack - 0xf8
  let mut v35: [u8; 16]; // q1 | stack - 0xe8
  let mut v36: u64; // d0 | stack - 0xd8
  let mut v37: u64; // q0 | stack - 0xd0
  let mut v38: u64; // d0 | stack - 0xc8
  let mut v39: u64; // q0 | stack - 0xc0
  let mut v40: u64; // d2 | stack - 0xb8
  let mut v41: u64; // q2 | stack - 0xb0
  let mut v42: u64; // stack - 0xa8 | x8
  let mut v43: u32; // stack - 0x9c
  let mut v44: *mut *const (); // stack - 0x98 | x20
  let mut v45: u64; // stack - 0x90
  let mut v46: u64; // stack - 0x88
  
  if *((a0 as i64 + 0x58) as *mut u8) != 0xfe {
    return;
  }
  if *((a0 as i64 + 0x40) as *mut u8) != 0xff {
    return;
  }
  v17 = (a0 as i64 + 0x30) as *mut [u8; 16];
  if (*v17)[0] != 0xff {
    return;
  }
  v19 = *((a0 as i64 + 0xc0) as *mut *mut i64);
  v13 = *v19;
  *v19 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102dd08e4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v1 = *((a0 as i64 + 200) as *mut u64);
  v2 = *((a0 as i64 + 0xd0) as *mut *mut i64);
  v13 = *v2;
  *v2 = v13 + 1;
  if v13 < 0 {
    (*(SoftwareBreakpoint(1,0x102dd08e4) as *mut *const ()))();
    return;
  }
  v20 = *((a0 as i64 + 0xd8) as *mut u64);
  __RNvMCs93yGRFB9diq_12copilot_chatNtB2_24CopilotChatConfiguration12oauth_domain(&mut v8);
  v43 = ((&mut v8 as u64) >> 0x20) as u32;
  v7 = v43;
  v10 = &mut v8 as u32;
  v6 = v10;
  v44 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v9,0x1093a0154,&mut v10);
  if (v23 != 10 || (*v22 != 0x632e627568746967 || *(&mut v22[1] as *mut i16) != 0x6d6f)) {
    v44 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v10 = v6;
    v43 = v7;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x1093a016e,&mut v10);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1b,1) as *mut u8;
    if v26 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(v26 as *mut u64) = s_107e60e2d._0_8_;
    *(&mut v26[8] as *mut u64) = CONCAT53(s_107e60e2d._11_5_,s_107e60e2d._8_3_);
    v3[5] = s_107e60e2d[0x10];
    v3[6] = s_107e60e2d[0x11];
    v3[7] = s_107e60e2d[0x12];
    v3[8] = s_107e60e2d[0x13];
    v3[9] = s_107e60e2d[0x14];
    v3[10] = s_107e60e2d[0x15];
    v3[0xb] = s_107e60e2d[0x16];
    v3[0xc] = s_107e60e2d[0x17];
    v3[0xd] = s_107e60e2d[0x18];
    v3[0xe] = s_107e60e2d[0x19];
    v3[0xf] = s_107e60e2d[0x1a];
    v3[0] = s_107e60e2d[0xb];
    v3[1] = s_107e60e2d[0xc];
    v3[2] = s_107e60e2d[0xd];
    v3[3] = s_107e60e2d[0xe];
    v3[4] = s_107e60e2d[0xf];
    *(&mut v26[0xb] as *mut [u8; 16]) = v3._0_16_;
    v11 = 0x1b;
    v27 = 0x1b;
  }
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v10,0x107e60740,0x10);
  if v10 & 1 != 0 { // branch-flip
    if (v44 != 0xffffffffffffffff as *mut *const () && (v44 != core::ptr::null_mut__)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v44,1);
    }
// label_102dd0680:
    __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&mut v10,_GITHUB_COPILOT_TOKEN_,0x14);
    v18 = v44; // branch-flip
    if v10 & 1 != 0 {
      if v44 != 0xffffffffffffffff as *mut *const () {
        if v44 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v44,1);
        }
        v18 = 0xffffffffffffffff as *mut *const ();
      }
    }
    else {
      v28._8_8_ = v46;
      v28._0_8_ = v45;
    }
  }
  else {
    v5._8_8_ = v46;
    v5._0_8_ = v45;
    if v44 == 0xffffffffffffffff as *mut *const () {
      /* kuna: unstructured goto to label_102dd0680 */ panic!("kuna: unstructured goto to label_102dd0680");
    }
    v18 = v44;
    v28._0_16_ = v5._0_16_;
  }
  if (*((a0 as i64 + 0x40) as *mut u8) != 0xff && (0x19 <= *((a0 as i64 + 0x40) as *mut u8))) {
    v16 = *(((a0 as i64 + 0x48) as *mut u64) as *mut *mut i64);
    v13 = *v16;
    *v16 = v13 + -1;
    LORelease();
    if v13 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata((a0 as i64 + 0x48) as *mut u64);
    }
  }
  *((a0 as i64 + 0x40) as *mut u8) = 0xff;
  v29 = v9;
  v30 = v24;
  v32._8_8_ = v26 as u64;
  v32._0_8_ = v11;
  v31 = v25;
  v33 = v27;
  v21 = a1[1];
  v13 = a1[2];
  if (v13 == -1 || (v14 = *((v13 + 8) as *mut i64), *((v13 + 8) as *mut i64) = v14 + 1, 0 <= v14)) {
    v14 = *a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v12,v14,0x109674020);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3e0,8) as *mut u64;
    if v15 != core::ptr::null_mut__ { // branch-flip
      *v15 = v29;
      v15[1] = v30;
      v15[2] = v31;
      v15[3] = v32._0_8_;
      v15[4] = v32._8_8_;
      v15[5] = v33;
      v15[7] = v28._0_8_;
      v15[8] = v28._8_8_;
      v15[0xd] = v21;
      v21 = a1[4];
      v15[0xf] = a1[3];
      v15[0x10] = v21;
      v15[0x17] = v36;
      v15[0x18] = v37;
      v15[0x19] = v38;
      v15[0x1a] = v39;
      v15[0x1b] = v40;
      v15[0x1c] = v41;
      *(&mut v15[0x11] as *mut [u8; 16]) = v12._0_16_;
      v15[6] = v18 as u64;
      v15[9] = v2 as u64;
      v15[10] = v20;
      v15[0xb] = v19 as u64;
      v15[0xc] = v1;
      v15[0xe] = v13;
      v15[0x1d] = v42;
      *(&mut v15[0x13] as *mut [u8; 16]) = v34._0_16_;
      *(&mut v15[0x15] as *mut [u8; 16]) = v35._0_16_;
      *(&mut v15[0x7b] as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
      if v19 != core::ptr::null_mut__ {
        *v19 = v15 as i64;
        v19[1] = 0x109673948;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECshdRJxU4jLHg_21delta_model_providers(&mut v10,v14 + 0x298,v19,0x109673968,0x109674020);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECshdRJxU4jLHg_21delta_model_providers(v17);
        v4._4_4_ = v43;
        v4._0_4_ = v10;
        v4._8_8_ = v44 as u64;
        *v17 = v4._0_16_;
        if v8 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v8,1);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x3e0);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x102dd08e4) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd08f0; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider3new
// Demangled: <delta_model_providers::copilot_chat::CopilotChatModelProvider>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider3new(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64, mut a3: *mut i64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x1c0
  let mut v2: [u8; 32]; // stack - 0x1e0
  let mut v3: u64; // d1 | stack - 0xa0
  let mut v4: [u8; 16]; // d1 | q0 | q1 | ram 0x107e5c7b0 | stack - 0xd8 | x0
  let mut v5: [u64; 4]; // stack - 0x80
  let mut v6: i64; // d0 | stack - 0xe0 | x25
  let mut v7: *mut [u8; 16]; // x0 | x22
  let mut v8: i64; // tmp_ldxn | x0 | x8
  let mut v9: *mut (); // x0
  let mut v10: i64; // x23
  let mut v11: i64; // stack - 0xe0 | x25
  let mut v12: *mut (); // x27
  let mut v13: u64; // q1 | ram 0x109673bb8 | stack - 0x1e8 | x28 | x8
  let mut v14: [u8; 16]; // d0 | q0 | x1:x0
  let mut v15: [u8; 16]; // x1:x0
  let mut v16: *mut (); // stack - 0x210 | x0 | x8
  let mut v17: [u8; 7]; // stack - 0x207
  let mut v18: u8; // stack - 0x200
  let mut v19: [u8; 7]; // stack - 0x1ff
  let mut v20: u8; // stack - 0x1f8
  let mut v21: [u8; 7]; // stack - 0x1f7
  let mut v22: u8; // stack - 0x1f0
  let mut v23: [u8; 7]; // stack - 0x1ef
  let mut v24: u8; // stack - 0x1e8
  let mut v25: [u8; 16]; // q2 | stack - 0x1b0
  let mut v26: u64; // d0 | q1 | stack - 0xc8
  let mut v27: u64; // d1 | stack - 0xa0 | stack - 0xc0
  let mut v28: u64; // q1 | stack - 0x98 | stack - 0xb8
  let mut v29: [u8; 16]; // q2 | stack - 0x90 | stack - 0xb0
  let mut v30: u64; // q1 | stack - 0x98
  let mut v31: [u8; 16]; // q2 | stack - 0x90
  
  v11 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(v1,v11);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
  if v7 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    (*(SoftwareBreakpoint(1,0x102dd0bb4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v14._8_8_ = 1;
  v14._0_8_ = 1;
  *v7 = v14._0_16_;
  v7[1] = v1._0_16_;
  v7[2] = v25._0_16_;
  v8 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(__RNvCse8sEpx4w0MC_14delta_settings7current(v11) + 0x1e0,_copilot_chatgpt_5_6_soloffBasetenOpenAI_returned_an_invalid_response_The_custom_provider_returned_an_invalid_response_chatgpt_comOpenAICustom_provider_is_not_configuredSettings_account_was_detachedCustom_provider_is_no_longer_configuredhttps___generativelanguage_googleapis_comGoogle_AIopenaigpt_6_astra_,0xc);
  if v8 != 0 { // branch-flip
    v10 = *((v8 + 0x10) as *mut u64);
    if v10 <= -1 {
      v13 = 0;
// label_102dd0988:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v10);
      /* kuna: unstructured goto to label_102dd0994 */ panic!("kuna: unstructured goto to label_102dd0994");
    }
    if v10 != 0 { // branch-flip
      v12 = *((v8 + 8) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut ();
      if v9 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102dd0988 */ panic!("kuna: unstructured goto to label_102dd0988");
      }
      v16 = v9;
      memcpy(v9,v12,v10);
    }
    else {
      v16 = 0x1 as *mut ();
    }
  }
  else {
// label_102dd0994:
    v10 = 0xffffffffffffffff;
  }
  *((v11 + 0x568) as *mut i64) = *((v11 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(v2,v11 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v2);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v4,v2);
  v8 = *a1;
  *a1 = v8 + 1;
  v6 = v11;
  if (0 <= v8 && (v8 = *(*v7 as *mut i64), *(*v7 as *mut i64) = v8 + 1, 0 <= v8)) {
    v5[0] = 0xffffffffffffffff;
    __RNvMs5_Cs93yGRFB9diq_12copilot_chatNtB5_11CopilotChat3new(v1,a1,a2,v7,0x109674038,v5,&mut v6);
    if v4._8_8_ != -1 {
      v8 = *((v4._8_8_ + 8) as *mut i64);
      *((v4._8_8_ + 8) as *mut i64) = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._8_8_,0x50,8);
      }
    }
    if *((v11 + 0x148) as *mut i64) != 0 { // branch-flip
      v26 = *((*((v11 + 0x140) as *mut i64) + *((v11 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v26 = 0;
    }
    v27 = v3;
    v28 = v30;
    v29._0_16_ = v31._0_16_;
    v4._0_16_ = dat_107e5c7b0;
    v6 = CONCAT44(v6._4_4_,5);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v11,&mut v6);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(&mut v6,v11 + 0x28,v2,v1);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v11);
    v14._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE7observeNtCs93yGRFB9diq_12copilot_chat11CopilotChatNCNvMs0_BV_BT_13observe_state0EBX_(a3,&mut v6);
    v15 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs0_BV_BT_3news0_0EBX_(a3);
    v13 = dat_109673bb8;
    v19 = ((dat_109673ba0 as u64) >> 8) as [u8; 7];
    v18 = dat_109673ba0 as u8;
    v21 = ((dat_109673ba8 as u64) >> 8) as [u8; 7];
    v20 = dat_109673ba8 as u8;
    v23 = ((dat_109673bb0 as u64) >> 8) as [u8; 7];
    v22 = dat_109673bb0 as u8;
    v24 = dat_109673bb8 as u8;
    a0[0x14] = v6;
    a0[0x15] = v4._0_8_;
    a0[0x16] = v4._8_8_;
    a0[0x17] = v26;
    a0[0x21] = v13;
    a0[0x22] = 0x10;
    *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v22,v21);
    *((a0 as i64 + 0x101) as *mut u64) = CONCAT17(v24,v23);
    *(&mut a0[0x27] as *mut u8) = 0;
    a0[0x18] = a1 as u64;
    a0[0x19] = a2;
    a0[0x1a] = v7 as u64;
    a0[0x1b] = 0x109674038;
    *a0 = 0xffffffffffffffff;
    *(&mut a0[0xb] as *mut u8) = 0xfe;
    *(&mut a0[8] as *mut u8) = 0xff;
    *(&mut a0[6] as *mut u8) = 0xff;
    a0[0x1c] = 0;
    *(&mut a0[0x1d] as *mut u8) = 0;
    *((a0 as i64 + 0xe9) as *mut u64) = CONCAT17(v18,v17);
    *((a0 as i64 + 0xf1) as *mut u64) = CONCAT17(v20,v19);
    a0[0x23] = SUB168(v14._0_16_,0);
    a0[0x24] = SUB168(v14._0_16_,8);
    a0[0x25] = SUB168(v15,0);
    a0[0x26] = SUB168(v15,8);
    a0[3] = v10;
    a0[4] = v16 as u64;
    a0[5] = v10;
    return;
  }
  (*(SoftwareBreakpoint(1,0x102dd0bb4) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd0bb4; symbol: __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers6customNtB5_14CustomProvider6config
// Demangled: <delta_model_providers::custom::CustomProvider>::config
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers6customNtB5_14CustomProvider6config(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut ())
{
  let mut v1: i64; // x0 | x28
  let mut v2: u64; // stack - 0x98 | x25
  let mut v3: u64; // x26
  let mut v4: u8; // w22
  let mut v5: u8; // w9
  let mut v6: u16; // w8
  let mut v7: u64; // d0 | stack - 0x90
  let mut v8: [u8; 16]; // q0 | stack - 0x78
  let mut v9: *mut (); // x0 | x22
  let mut v10: *mut (); // x0
  let mut v11: i64; // x0 | x22 | x8
  let mut v12: i64; // x20
  let mut v13: u64; // x23
  let mut v14: i64; // x23
  let mut v15: i64; // x0 | x24 | x28
  let mut v16: u64; // x23 | x24 | x27
  let mut v17: u64; // x24 | x27
  let mut v18: u64; // q0 | stack - 0x88
  let mut v19: u64; // stack - 0x80 | x10
  let mut v20: u64; // stack - 0x68 | x8
  
  if *((a1 as i64 + 0x58) as *mut i64) != 0 {
    v12 = *((a1 as i64 + 0x50) as *mut i64);
    v15 = *((a1 as i64 + 0x58) as *mut i64) * 0x48;
    v4 = *((a2 as i64 + 0x38) as *mut u8);
    v11 = v4 as u64 - 0x17;
    if v4 <= 0x17 {
      v11 = 0;
    }
    if v11 != 0 { // branch-flip
      v9 = *((a2 as i64 + 0x40) as *mut *mut ());
      v16 = *((a2 as i64 + 0x48) as *mut u64);
      if v11 != 1 { // branch-flip
        loop {
          if (*((v12 + 0x10) as *mut u64) == v16 && (v10 = *((v12 + 8) as *mut *mut ()), memcmp(v10,(v9 as i64 + 0x10) as *mut (),v16) == 0)) {
            /* kuna: unstructured goto to label_102dd0ca0 */ panic!("kuna: unstructured goto to label_102dd0ca0");
          }
          v12 += 0x48;
          v15 -= 0x48;
          if !(v15 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          if (*((v12 + 0x10) as *mut u64) == v16 && (v10 = *((v12 + 8) as *mut *mut ()), memcmp(v10,v9,v16) == 0)) {
            /* kuna: unstructured goto to label_102dd0ca0 */ panic!("kuna: unstructured goto to label_102dd0ca0");
          }
          v12 += 0x48;
          v15 -= 0x48;
          if !(v15 != 0) {
            break;
          }
        }
      }
    }
    else {
      loop {
        if (*((v12 + 0x10) as *mut u64) == v4 as u64 && (v9 = *((v12 + 8) as *mut *mut ()), memcmp(v9,(a2 as i64 + 0x39) as *mut (),v4 as u64) == 0)) {
          /* kuna: unstructured goto to label_102dd0ca0 */ panic!("kuna: unstructured goto to label_102dd0ca0");
        }
        v12 += 0x48;
        v15 -= 0x48;
        if !(v15 != 0) {
          break;
        }
      }
    }
  }
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2); // return-dupe, tail-call
  return;
// label_102dd0ca0:
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,v12);
  v16 = *((v12 + 0x28) as *mut u64);
  a2 = (v16 * 0x18) as *mut ();
  if 0x555555555555556 <= v16 { // branch-flip
    v13 = 0;
  }
  else {
    v2 = *((v12 + 0x30) as *mut u64);
    v3 = *((v12 + 0x38) as *mut u64);
    if a2 == core::ptr::null_mut__ {
      v11 = 8;
// label_102dd0d80:
      v6 = *((v12 + 0x40) as *mut u16);
      v5 = *((v12 + 0x42) as *mut u8);
      a0[1] = v7;
      a0[2] = v18;
      a0[3] = v19;
      a0[4] = v16;
      a0[5] = v11;
      a0[6] = v16;
      a0[7] = v2;
      a0[8] = v3;
      *(&mut a0[9] as *mut u16) = v6;
      *((a0 as i64 + 0x4a) as *mut u8) = v5;
      *a0 = 0xffffffffffffffff;
      return;
    }
    v15 = *((v12 + 0x20) as *mut i64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = 8;
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,8);
    if v11 != 0 {
      if v16 != 0 {
        v14 = 0;
        v17 = v16;
        loop {
          if a2 as i64 - v14 == 0 {
            break;
          }
          v17 -= 1;
          v1 = v15 + 0x18;
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v15);
          *((v11 + v14) as *mut [u8; 16]) = v8._0_16_;
          *(((v11 + v14) as *mut [u8; 16])[1] as *mut u64) = v20;
          v14 += 0x18;
          v15 = v1;
          if !(v17 != 0) {
            break;
          }
        }
      }
      /* kuna: unstructured goto to label_102dd0d80 */ panic!("kuna: unstructured goto to label_102dd0d80");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,a2);
  __RNvCseVDtDuS7p7U_14language_model17unavailable_error(a0,a2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd1700; symbol: __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers7basetenNtB4_20BasetenModelProvider19fetch_model_catalog
// Demangled: <delta_model_providers::baseten::BasetenModelProvider>::fetch_model_catalog
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers7basetenNtB4_20BasetenModelProvider19fetch_model_catalog(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut u64; // x0
  let mut v3: [u8; 16]; // q0 | stack - 0x30
  let mut v4: u64; // d0 | stack - 0x30
  let mut v5: u64; // q0 | stack - 0x28
  
  v1 = **((a0 as i64 + 0xd8) as *mut *mut i64);
  **((a0 as i64 + 0xd8) as *mut *mut i64) = v1 + 1;
  if 0 <= v1 {
    v3 = *((a0 as i64 + 0xd8) as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x248,8) as *mut u64;
    if v2 != core::ptr::null_mut__ {
      v4 = SUB168(v3,0);
      v5 = SUB168(v3,8);
      *v2 = v4;
      v2[1] = v5;
      v2[2] = a1;
      v2[3] = a2;
      *(&mut v2[0x48] as *mut u8) = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x248);
  }
  (*(SoftwareBreakpoint(1,0x102dd177c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd177c; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom14language_model
// Demangled: delta_model_providers::custom::language_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom14language_model(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64, mut a3: *mut u64) // return-dupe
{
  let mut v1: u16; // w14
  let mut v2: u32; // w14
  let mut v3: u64; // x27
  let mut v4: [u8; 16]; // q0 | stack - 0x1c0 | x1:x0
  let mut v5: *mut u64; // x0 | x22 | x24
  let mut v6: *mut (); // stack - 0x1f8 | x26
  let mut v7: i64; // stack - 0x200 | x23
  let mut v8: i64; // stack - 0x1e8 | x1 | x8
  let mut v9: u64; // d0 | stack - 0x1b0 | stack - 0xb0
  let mut v10: u64; // d0 | stack - 0x198 | stack - 0x98
  let mut v11: u64; // d0 | stack - 0x150 | stack - 0x80
  let mut v12: *mut *const (); // stack - 0xf0
  let mut v13: i64; // ram 0x1099fcbc0 | stack - 0x1e0 | stack - 0x200 | tmp_ldxn | tmp_stxn | x10 | x23 | x24 | x9
  let mut v14: u8; // stack - 0x204 | w0
  let mut v15: i32; // w0
  let mut v16: *mut u64; // x0 | x22 | x24
  let mut v17: i64; // stack - 0x1e8 | x1 | x28 | x8
  let mut v18: i64; // stack - 0x1f0 | stack - 0x210 | x10 | x9
  let mut v19: *mut i64; // x11
  let mut v20: u32; // w14
  let mut v21: u64; // stack - 0xc8 | stack - 0xd0 | x24
  let mut v22: u64; // x26
  let mut v23: u64; // q0
  let mut v24: u8; // stack - 0x208 | w0
  let mut v25: u8; // stack - 0x204 | w0
  let mut v26: *mut (); // stack - 0x1f8 | x26
  let mut v27: i64; // stack - 0x1f0 | stack - 0x210 | x10 | x9
  let mut v28: i64; // stack - 0x1e0 | x10 | x24
  let mut v29: u64; // stack - 0x1d8 | x1
  let mut v30: u64; // stack - 0x1c8
  let mut v31: u64; // stack - 0x1c0
  let mut v32: u64; // stack - 0x1b8 | x11
  let mut v33: u64; // d0 | stack - 0x1b0 | stack - 0xb0
  let mut v34: u64; // q0 | stack - 0x1a8 | stack - 0xa8
  let mut v35: u64; // stack - 0x1a0 | stack - 0xa0 | x10 | x9
  let mut v36: u64; // d0 | stack - 0x198 | stack - 0x98
  let mut v37: u64; // q0 | stack - 0x190 | stack - 0x90
  let mut v38: u64; // stack - 0x188 | stack - 0x88 | x10 | x9
  let mut v39: u64; // d0 | stack - 0x180
  let mut v40: u64; // q0 | stack - 0x178
  let mut v41: u64; // stack - 0x170 | x10
  let mut v42: u64; // d0 | stack - 0x168
  let mut v43: u64; // q0 | stack - 0x160
  let mut v44: u64; // stack - 0x158 | x9
  let mut v45: u64; // d0 | stack - 0x150 | stack - 0x80
  let mut v46: u64; // q0 | stack - 0x148 | stack - 0x78
  let mut v47: u64; // stack - 0x140 | stack - 0x70 | x11
  let mut v48: u8; // stack - 0x138
  let mut v49: [u8; 7]; // stack - 0x137
  let mut v50: u64; // q0 | stack - 0x130
  let mut v51: u64; // stack - 0x128 | x12
  let mut v52: u8; // stack - 0x120
  let mut v53: [u8; 7]; // stack - 0x11f
  let mut v54: u64; // q0 | stack - 0x118
  let mut v55: u64; // stack - 0x110 | x13
  let mut v56: u8; // stack - 0x108
  let mut v57: [u8; 7]; // stack - 0x107
  let mut v58: u64; // q0 | stack - 0x100
  let mut v59: u64; // stack - 0xf8 | x10
  let mut v60: u64; // stack - 0xe8
  let mut v61: u64; // stack - 0xe0
  let mut v62: u64; // stack - 0xc8 | stack - 0xd0 | x24
  let mut v63: u64; // stack - 0xc8 | stack - 0xd0 | x24
  let mut v64: u32; // stack - 0xc0
  let mut v65: u8; // stack - 0xbc
  let mut v66: u64; // stack - 0xbb
  let mut v67: u16; // stack - 0xb3
  let mut v68: u64; // q0 | stack - 0x1a8 | stack - 0xa8
  let mut v69: u64; // stack - 0x1a0 | stack - 0xa0 | x10 | x9
  let mut v70: u64; // q0 | stack - 0x190 | stack - 0x90
  let mut v71: u64; // stack - 0x188 | stack - 0x88 | x10 | x9
  let mut v72: u64; // q0 | stack - 0x148 | stack - 0x78
  let mut v73: u64; // stack - 0x70 | x11
  
  if *((a1 as i64 + 0x28) as *mut i64) != 0 {
    v18 = *((a1 as i64 + 0x28) as *mut i64) * 0x18;
    v17 = *((a1 as i64 + 0x20) as *mut i64);
    v13 = v17 + v18;
    v19 = (v17 + 0x10) as *mut i64;
    loop {
      if *v19 != 2 {
        if *v19 == 3 {
          v20 = *(v19[-1] as *mut [u8; 3]) as u32;
          v2 = v20 & 0xff00ff;
          v2 = v2 >> 8 | ((v20 & 0xff00ff00) >> 8 | v2 << 8) << 0x10;
          v20 = (0x6f666600 < v2) as u32;
          if v2 <= 0x6f6665ff {
            v20 = 0xffffffff;
          }
          if v20 == 0 {
            /* kuna: unstructured goto to label_102dd17e8 */ panic!("kuna: unstructured goto to label_102dd17e8");
          }
        }
// label_102dd1828:
        v29 = 0;
        v8 = v17;
        v28 = v13;
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2C_9enumerate9EnumerateINtNtB2C_6filter6FilterINtNtNtB2G_5slice4iter4IterNtNtB6_6string6StringENCNvNtCshdRJxU4jLHg_21delta_model_providers6custom14language_model0EENCB50_s_0EE9from_iterB54_(&mut v7,&mut v8);
        v14 = __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(a1);
        v15 = __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(a1);
        v25 = v14;
        /* kuna: unstructured goto to label_102dd187c */ panic!("kuna: unstructured goto to label_102dd187c");
      }
      v1 = *((v19[-1] as *mut [u8; 3]) as *mut u16);
      if (v1 >> 8 | v1 << 8) as u16 != 0x6f6e {
        /* kuna: unstructured goto to label_102dd1828 */ panic!("kuna: unstructured goto to label_102dd1828");
      }
// label_102dd17e8:
      v19 = &mut v19[3];
      v18 -= 0x18;
      if !(v18 != 0) {
        break;
      }
    }
  }
  v7 = 0;
  v26 = 0x8 as *mut ();
  v27 = 0;
  v14 = __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(a1);
  v15 = __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(a1);
  v25 = v14;
// label_102dd187c:
  if v15 != 0 { // branch-flip
    v24 = __RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings27supports_disabling_thinking(a1);
  }
  else {
    v24 = 0;
    v25 = v14;
  }
  v18 = v27;
  v6 = v26;
  v13 = v7;
  v3 = v27 * 0x38;
  v4._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v3);
  v17 = SUB168(v4._0_16_,8);
  v16 = SUB168(v4._0_16_,0);
  v5 = v16;
  if v17 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v17,v16) as *mut u64;
  }
  if v5 != core::ptr::null_mut__ { // branch-flip
    *v5 = 1;
    v5[1] = 1;
    memcpy(&mut v5[2],v6,v3);
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v13 * 0x38,8);
    }
    v22 = *((a1 as i64 + 0x38) as *mut u64);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,a1);
    v13 = v28;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v9,v28,v29);
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v8,1);
    }
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,a1);
    v13 = v28;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v10,v28,v29);
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v8,1);
    }
    v21 = *((a1 as i64 + 0x30) as *mut u64);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v11,0x107e60e7c,6);
    v13 = dat_1099fcbc0;
    dat_1099fcbc0 += 1;
    if 0 <= v13 {
      v35 = v69;
      v41 = a2[2];
      v38 = v71;
      v44 = a3[2];
      v48 = 0xff;
      v52 = 0xff;
      v47 = v73;
      v56 = 0xff;
      v30 = 2;
      v66 = 0;
      v67 = 0;
      a0[9] = v69;
      a0[0xc] = v71;
      v33 = v9;
      v34 = v68;
      v36 = v10;
      v37 = v70;
      v39 = *a2;
      v40 = a2[1];
      v42 = *a3;
      v43 = a3[1];
      v45 = v11;
      v46 = v72;
      v64 = 0x1000000;
      v65 = 0;
      v12 = STATIC_INNER_SLICE;
      v60 = 0;
      v61 = 0;
      v8 = 0;
      v29 = 0;
      a0[7] = v9;
      a0[8] = v68;
      a0[10] = v10;
      a0[0xb] = v70;
      v23 = a2[1];
      a0[0xd] = *a2;
      a0[0xe] = v23;
      a0[0xf] = a2[2];
      a0[0x12] = a3[2];
      v23 = a3[1];
      a0[0x10] = *a3;
      a0[0x11] = v23;
      a0[0x18] = v51;
      a0[0x16] = CONCAT71(v49,0xff);
      a0[0x17] = v50;
      a0[0x1b] = v55;
      a0[0x19] = CONCAT71(v53,0xff);
      a0[0x1a] = v54;
      a0[0x15] = v73;
      a0[0x13] = v11;
      a0[0x14] = v72;
      *(&mut a0[0x25] as *mut u16) = 0;
      a0[0x1c] = CONCAT71(v57,0xff);
      a0[0x1d] = v58;
      v4._8_8_ = v31;
      v4._0_8_ = 2;
      a0[6] = v32;
      *(&mut a0[4] as *mut [u8; 16]) = v4._0_16_;
      *((a0 as i64 + 0x12a) as *mut u8) = v25;
      *((a0 as i64 + 299) as *mut u8) = v24;
      a0[0x1e] = v59;
      a0[0x1f] = v5 as u64;
      a0[0x20] = v18;
      a0[0x21] = 0;
      *((a0 as i64 + 300) as *mut u32) = 0;
      *a0 = 0;
      *((a0 as i64 + 0x134) as *mut u16) = 0x101;
      *(&mut a0[0x26] as *mut u32) = 0x1010101;
      *((a0 as i64 + 0x136) as *mut u8) = 0;
      a0[0x23] = v21;
      a0[0x24] = v21;
      a0[2] = 1;
      a0[3] = v22;
      v13 = dat_1099fcbc0 + -1;
      LORelease();
      if dat_1099fcbc0 != 1 {
        dat_1099fcbc0 = v13;
        return;
      }
      DataMemoryBarrier(2,1);
      dat_1099fcbc0 = v13;
      v62 = v21;
      v63 = v21;
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&mut v12);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v16,v17);
  }
  (*(SoftwareBreakpoint(1,0x102dd1b50) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd1b50; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom15prepare_request
// Demangled: delta_model_providers::custom::prepare_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom15prepare_request(mut a0: *mut i64, mut a1: i64, mut a2: u8, mut a3: i64, mut a4: *mut [u8; 16]) // return-dupe x5
{
  let mut v1: u64; // x27 | x8 | x9
  let mut v2: u8; // stack - 0x4ef | w22
  let mut v3: u8; // stack - 0x4f0 | w8
  let mut v4: [u8; 16]; // q0 | stack - 0x230 | stack - 0x388 | stack - 0x390
  let mut v5: [u8; 240]; // stack - 0x4c0
  let mut v6: i64; // stack - 0x270 | stack - 0x3d0 | x0 | x23 | x9
  let mut v7: [u8; 16]; // q0 | stack - 0x268 | stack - 0x270 | stack - 0x3c8 | stack - 0x3d0 | x23 | x24
  let mut v8: [u8; 40]; // stack - 0x98
  let mut v9: [u8; 16]; // q0 | stack - 0x170
  let mut v10: i64; // q1 | stack - 0x238 | stack - 0x398 | x8
  let mut v11: i64; // d0 | d1 | stack - 0x220 | stack - 0x380 | x8
  let mut v12: i64; // q0 | q1 | stack - 0x208 | stack - 0x368 | x8
  let mut v13: u32; // w0 | w25 | w8
  let mut v14: *mut (); // x0
  let mut v15: i64; // q1 | x0
  let mut v16: i64; // d1 | stack - 0x268 | stack - 0x3c8 | stack - 0x4d8 | stack - 0x4e8 | x1 | x2 | x21 | x24
  let mut v17: u64; // x2
  let mut v18: u8; // stack - 0x17e | w12 | w8
  let mut v19: *mut i64; // x13 | x8
  let mut v20: *mut u64; // x8
  let mut v21: *mut i16; // x11
  let mut v22: i64; // d2 | q0 | stack - 0x270 | stack - 0x3d0 | x0 | x1 | x12 | x19 | x23 | x9
  let mut v23: u64; // x19
  let mut v24: u32; // stack - 0x1a8 | w21
  let mut v25: u32; // stack - 0x190 | w10 | w22 | w9
  let mut v26: *mut u64; // x24
  let mut v27: *mut i16; // x27 | x8
  let mut v28: u64; // x27
  let mut v29: *mut u8; // x28
  let mut v30: i64; // d2 | q2
  let mut v31: i64; // q2
  let mut v32: u32; // s8 | stack - 0x1a4
  let mut v33: u64; // stack - 0x4f0
  let mut v34: *mut i16; // stack - 0x4d0 | x0 | x12 | x27 | x8
  let mut v35: u32; // stack - 0x4c5 | stack - 0x4c8 | w9
  let mut v36: i64; // stack - 0x268 | stack - 0x3c8 | stack - 0x4d8 | stack - 0x4e8 | x2 | x24 | x8
  let mut v37: i64; // d0 | stack - 0x260 | stack - 0x3c0 | stack - 0x400
  let mut v38: i64; // q0 | stack - 0x258 | stack - 0x3b8 | stack - 0x3f8
  let mut v39: i64; // d1 | stack - 0x3b0 | stack - 0x3f0
  let mut v40: i64; // q1 | stack - 0x3a8 | stack - 0x3e8
  let mut v41: i64; // d0 | d1 | stack - 0x3a0 | stack - 0x3e0
  let mut v42: i64; // q0 | q1 | stack - 0x398 | stack - 0x3d8
  let mut v43: i64; // d1 | stack - 0x390 | x10
  let mut v44: i64; // q1 | stack - 0x388 | x11
  let mut v45: i64; // d0 | stack - 0x380 | stack - 0x4c0
  let mut v46: i64; // q0 | stack - 0x378 | stack - 0x4b8
  let mut v47: i64; // d1 | stack - 0x370 | stack - 0x4b0 | x10
  let mut v48: i64; // q1 | stack - 0x368 | stack - 0x4a8 | x11
  let mut v49: i64; // d0 | d1 | d2 | stack - 0x360 | stack - 0x4a0
  let mut v50: i64; // q0 | q1 | q2 | stack - 0x358 | stack - 0x498
  let mut v51: i64; // d0 | d1 | d3 | stack - 0x350 | stack - 0x490
  let mut v52: i64; // q0 | q1 | q3 | stack - 0x348 | stack - 0x488
  let mut v53: i64; // d0 | stack - 0x340 | stack - 0x480
  let mut v54: u64; // q0 | stack - 0x338 | stack - 0x478
  let mut v55: i64; // d1 | stack - 0x330 | stack - 0x470
  let mut v56: i64; // q1 | stack - 0x328 | stack - 0x468
  let mut v57: i64; // d0 | d1 | d2 | stack - 0x320 | stack - 0x460
  let mut v58: i64; // q0 | q1 | q2 | stack - 0x318 | stack - 0x458
  let mut v59: i64; // d0 | d1 | d3 | stack - 0x310 | stack - 0x450
  let mut v60: i64; // q0 | q1 | q3 | stack - 0x308 | stack - 0x448
  let mut v61: i64; // d0 | stack - 0x300 | stack - 0x440
  let mut v62: i64; // q0 | stack - 0x2f8 | stack - 0x438
  let mut v63: i64; // d1 | stack - 0x2f0 | stack - 0x430
  let mut v64: i64; // q1 | stack - 0x2e8 | stack - 0x428
  let mut v65: i64; // d0 | d2 | stack - 0x2e0 | stack - 0x420 | x8
  let mut v66: i64; // q0 | q2 | stack - 0x2d8 | stack - 0x418
  let mut v67: i64; // d1 | d3 | stack - 0x2d0 | stack - 0x410
  let mut v68: i64; // q1 | q3 | stack - 0x2c8 | stack - 0x408
  let mut v69: i64; // d0 | stack - 0x2c0
  let mut v70: u32; // stack - 0x2b8
  let mut v71: u32; // stack - 0x2b4 | stack - 0x4c5 | w12 | w8
  let mut v72: i64; // d1 | stack - 0x2b0
  let mut v73: i64; // q1 | stack - 0x2a8
  let mut v74: i64; // d2 | stack - 0x2a0
  let mut v75: i64; // q2 | stack - 0x298
  let mut v76: i64; // stack - 0x290 | x12
  let mut v77: i64; // stack - 0x280 | x13
  let mut v78: u32; // stack - 0x275 | w12
  let mut v79: u8; // stack - 0x271 | w12
  let mut v80: [u8; 16]; // d0 | q0 | q1 | stack - 0x258 | stack - 0x260 | stack - 0x3b8 | stack - 0x3c0 | x0
  let mut v81: i64; // d0 | d1 | stack - 0x250 | stack - 0x3b0 | x1
  let mut v82: i64; // q0 | q1 | stack - 0x248 | stack - 0x3a8
  let mut v83: i64; // d1 | stack - 0x240 | stack - 0x3a0
  let mut v84: i64; // q0 | q1 | stack - 0x218 | stack - 0x378
  let mut v85: i64; // d0 | d1 | stack - 0x210 | stack - 0x370
  let mut v86: i64; // d1 | stack - 0x200 | stack - 0x360
  let mut v87: i64; // q1 | stack - 0x1f8 | stack - 0x358
  let mut v88: i64; // d0 | stack - 0x1f0 | stack - 0x350 | x8
  let mut v89: i64; // q0 | stack - 0x1e8 | stack - 0x348
  let mut v90: i64; // d0 | d1 | stack - 0x1e0 | stack - 0x340
  let mut v91: u64; // q0 | q1 | stack - 0x1d8 | stack - 0x338 | x1
  let mut v92: i64; // d0 | d1 | stack - 0x1d0 | stack - 0x330
  let mut v93: i64; // q0 | q1 | stack - 0x1c8 | stack - 0x328
  let mut v94: i64; // d1 | stack - 0x1c0 | stack - 0x320 | x1
  let mut v95: i64; // q1 | stack - 0x1b8 | stack - 0x318
  let mut v96: i64; // d0 | stack - 0x1b0 | stack - 0x310
  let mut v97: i64; // q0 | stack - 0x1a8 | stack - 0x308
  let mut v98: i64; // d0 | stack - 0x1a0 | stack - 0x300 | x8
  let mut v99: i64; // q0 | stack - 0x198 | stack - 0x2f8
  let mut v100: i64; // q1 | stack - 0x188 | stack - 0x2e8
  let mut v101: i64; // stack - 0x180 | stack - 0x2e0 | x8
  let mut v102: [u8; 16]; // q1 | stack - 0x160
  let mut v103: u64; // d0 | stack - 0x150
  let mut v104: u64; // q0 | stack - 0x148
  let mut v105: u64; // d1 | stack - 0x140
  let mut v106: u64; // q1 | stack - 0x138
  let mut v107: u64; // d0 | stack - 0x130
  let mut v108: u64; // q0 | stack - 0x128
  let mut v109: u64; // d1 | stack - 0x120
  let mut v110: u64; // q1 | stack - 0x118
  let mut v111: u64; // d0 | stack - 0x110
  let mut v112: u64; // q0 | stack - 0x108
  let mut v113: u64; // d1 | stack - 0x100
  let mut v114: u64; // q1 | stack - 0xf8
  let mut v115: u64; // d0 | stack - 0xf0
  let mut v116: u64; // q0 | stack - 0xe8
  let mut v117: u64; // d1 | stack - 0xe0
  let mut v118: u64; // q1 | stack - 0xd8
  let mut v119: u64; // d0 | stack - 0xd0
  let mut v120: u64; // q0 | stack - 0xc8
  let mut v121: u64; // d1 | stack - 0xc0
  let mut v122: u64; // q1 | stack - 0xb8
  let mut v123: u64; // d0 | stack - 0xb0
  let mut v124: u64; // q0 | stack - 0xa8
  let mut v125: u64; // stack - 0xa0 | x8
  let mut v126: u64; // stack - 0x190
  
  v33 = 0;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE10retain_mutNCNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible26rewrite_compaction_content0EB2c_(&mut a4[2]);
  v22 = *((a1 + 0x28) as *mut i64);
  if v22 != 0 { // branch-flip
    if (__RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings17supports_thinking(a1) & 1 != 0 && ((a4[0xd][0] & 1 != 0 || (__RNvMsp_Cse8sEpx4w0MC_14delta_settingsNtB5_19CustomModelSettings27supports_disabling_thinking(a1) & 1 == 0)))) {
      v27 = *(&mut a4[0xb][8] as *mut *mut i16);
      v16 = *((a1 + 0x20) as *mut i64);
      v34 = core::ptr::null_mut__;
      if *(a4[0xb] as *mut i64) != -1 {
        v23 = *(a4[0xc] as *mut u64);
        v29 = (v22 * 0x18) as *mut u8;
        v34 = v27;
        if v23 != 3 { // branch-flip
          v26 = (v16 + 0x10) as *mut u64;
          loop {
            if (*v26 != 3 && *v26 == v23 && (v14 = v26[-1] as *mut (), memcmp(v14,v27,v23) == 0)) {
              /* kuna: unstructured goto to label_102dd1ce8 */ panic!("kuna: unstructured goto to label_102dd1ce8");
            }
            v26 = &mut v26[3];
            v29 = &mut v29[-0x18];
            if !(v29 != core::ptr::null_mut__) {
              break;
            }
          }
        }
        else {
          v19 = (v16 + 0x10) as *mut i64;
          loop {
            if ((*v19 == 3 && (v21 = v19[-1] as *mut i16, *v21 != 0x666f || *(&mut v21[1] as *mut u8) != b'f')) && (*v21 == *v27 && *(&mut v21[1] as *mut u8) == *(&mut v27[1] as *mut u8))) {
              /* kuna: unstructured goto to label_102dd21ec */ panic!("kuna: unstructured goto to label_102dd21ec");
            }
            v19 = &mut v19[3];
            v29 = &mut v29[-0x18];
            if !(v29 != core::ptr::null_mut__) {
              break;
            }
          }
        }
      }
      v20 = (v16 + 8) as *mut u64;
      v22 *= 0x18;
// label_102dd1ca8:
      if v22 != 0 {
        v23 = *((v16 + 0x10) as *mut u64);
        if v23 == 3 {
          /* kuna: unstructured goto to label_102dd1cb8 */ panic!("kuna: unstructured goto to label_102dd1cb8");
        }
        v27 = *v20 as *mut i16;
// label_102dd1ce8:
        if v27 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102dd1d18 */ panic!("kuna: unstructured goto to label_102dd1d18");
        }
        if v23 != 2 {
          /* kuna: unstructured goto to label_102dd21ec */ panic!("kuna: unstructured goto to label_102dd21ec");
        }
        if *v27 != 0x6e6f {
          if a2 == 0x2 {
            /* kuna: unstructured goto to label_102dd244c */ panic!("kuna: unstructured goto to label_102dd244c");
          }
          v23 = 2;
          /* kuna: unstructured goto to label_102dd237c */ panic!("kuna: unstructured goto to label_102dd237c");
        }
        v13 = 3;
        /* kuna: unstructured goto to label_102dd1d1c */ panic!("kuna: unstructured goto to label_102dd1d1c");
      }
      /* kuna: unstructured goto to label_102dd1d18 */ panic!("kuna: unstructured goto to label_102dd1d18");
    }
    v13 = 0;
  }
  else {
// label_102dd1d18:
    v13 = 0xff;
  }
// label_102dd1d1c:
  v23 = 0xffffffffffffffff;
// label_102dd1d20:
  a4[0xd][1] = 2;
  *(*a4 as *mut u64) = 0;
  v22 = *(a4[0xb] as *mut i64);
  if v22 != -1 && v22 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[0xb][8] as *mut u64),v22,1);
  }
  v29 = v5;
  *(a4[0xb] as *mut u64) = 0xffffffffffffffff;
  a4[0xd][0] = 0;
  v28 = *((a1 + 0x38) as *mut u64);
  v1 = v28;
  if *(&mut a4[1][8] as *mut u64) <= v28 {
    v1 = *(&mut a4[1][8] as *mut u64);
  }
  if *(a4[1] as *mut i32) == 0 {
    v1 = v28;
  }
  *(a4[1] as *mut u64) = 1;
  *(&mut a4[1][8] as *mut u64) = v1;
  v24 = *(&mut a4[0xc][8] as *mut u32);
  v32 = *(&mut a4[0xc][0xc] as *mut u32);
  v3 = v13 as u8;
  if a2 != b'\0' { // branch-flip
    if a2 != 0x1 {
      v119 = *(a4[10] as *mut u64);
      v120 = *(&mut a4[10][8] as *mut u64);
      v121 = *(a4[0xb] as *mut u64);
      v122 = *(&mut a4[0xb][8] as *mut u64);
      v123 = *(a4[0xc] as *mut u64);
      v124 = *(&mut a4[0xc][8] as *mut u64);
      v125 = *(a4[0xd] as *mut u64);
      v111 = *(a4[6] as *mut u64);
      v112 = *(&mut a4[6][8] as *mut u64);
      v113 = *(a4[7] as *mut u64);
      v114 = *(&mut a4[7][8] as *mut u64);
      v115 = *(a4[8] as *mut u64);
      v116 = *(&mut a4[8][8] as *mut u64);
      v117 = *(a4[9] as *mut u64);
      v118 = *(&mut a4[9][8] as *mut u64);
      v103 = *(a4[2] as *mut u64);
      v104 = *(&mut a4[2][8] as *mut u64);
      v105 = *(a4[3] as *mut u64);
      v106 = *(&mut a4[3][8] as *mut u64);
      v107 = *(a4[4] as *mut u64);
      v108 = *(&mut a4[4][8] as *mut u64);
      v109 = *(a4[5] as *mut u64);
      v110 = *(&mut a4[5][8] as *mut u64);
      v9._0_16_ = *a4;
      v102._0_16_ = a4[1];
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,a1);
      __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&mut v6,v9,v8,v28,2);
      if v6 != -1 {
        v98 = v61;
        v99 = v62;
        v100 = v64;
        v101 = v65;
        v90 = v53;
        v91 = v54;
        v92 = v55;
        v93 = v56;
        v94 = v57;
        v95 = v58;
        v96 = v59;
        v97 = v60;
        v11 = v45;
        v84 = v46;
        v85 = v47;
        v12 = v48;
        v86 = v49;
        v87 = v50;
        v88 = v51;
        v89 = v52;
        v80._8_8_ = v38;
        v80._0_8_ = v37;
        v81 = v39;
        v82 = v40;
        v4._8_8_ = v44;
        v4._0_8_ = v43;
        v83 = v41;
        v10 = v42;
        v7._8_8_ = v36;
        v7._0_8_ = v6;
        v25 = 2;
        if v13 & 0xff == 0 {
          v25 = 3;
        }
        if v13 & 0xff == 0xff {
          v25 = 0xffffffff;
        }
        v126 = CONCAT44(0x200,v25);
        if 0x1 <= v3 { // branch-flip
          v13 &= 0xff;
          if 4 <= v13 { // branch-flip
            if v13 != 4 { // branch-flip
              if v13 != 5 {
                v27 = 0x107e60d1b as *mut i16;
                /* kuna: unstructured goto to label_102dd226c */ panic!("kuna: unstructured goto to label_102dd226c");
              }
              v24 = 0;
              v18 = 3;
            }
            else {
              v24 = 0;
              v18 = 2;
            }
          }
          else {
            if v13 == 2 {
              /* kuna: unstructured goto to label_102dd224c */ panic!("kuna: unstructured goto to label_102dd224c");
            }
            v22 = v6;
            v16 = v36;
            if v13 != 3 {
              /* kuna: unstructured goto to label_102dd23a8 */ panic!("kuna: unstructured goto to label_102dd23a8");
            }
            v24 = 0;
            v18 = 1;
          }
        }
        else {
          v18 = 0xfe;
        }
        /* kuna: unstructured goto to label_102dd22b8 */ panic!("kuna: unstructured goto to label_102dd22b8");
      }
      *a0 = -1;
      a0[1] = v36;
      /* kuna: unstructured goto to label_102dd21dc */ panic!("kuna: unstructured goto to label_102dd21dc");
    }
    v92 = *(a4[10] as *mut i64);
    v93 = *(&mut a4[10][8] as *mut i64);
    v94 = *(a4[0xb] as *mut i64);
    v95 = *(&mut a4[0xb][8] as *mut i64);
    v96 = *(a4[0xc] as *mut i64);
    v97 = *(&mut a4[0xc][8] as *mut i64);
    v98 = *(a4[0xd] as *mut i64);
    v85 = *(a4[6] as *mut i64);
    v12 = *(&mut a4[6][8] as *mut i64);
    v86 = *(a4[7] as *mut i64);
    v87 = *(&mut a4[7][8] as *mut i64);
    v88 = *(a4[8] as *mut i64);
    v89 = *(&mut a4[8][8] as *mut i64);
    v90 = *(a4[9] as *mut i64);
    v91 = *(&mut a4[9][8] as *mut u64);
    v81 = *(a4[2] as *mut i64);
    v82 = *(&mut a4[2][8] as *mut i64);
    v83 = *(a4[3] as *mut i64);
    v10 = *(&mut a4[3][8] as *mut i64);
    v4._0_16_ = a4[4];
    v11 = *(a4[5] as *mut i64);
    v84 = *(&mut a4[5][8] as *mut i64);
    v7._0_16_ = *a4;
    v80._0_16_ = a4[1];
    __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&mut v6,v7,*((a1 + 8) as *mut u64),*((a1 + 0x10) as *mut u64),*((a1 + 0x40) as *mut u8),0,1,v28,0xff,v33 & 0xffffffffffffff00,a3);
    if v6 != 2 {
      a0[6] = v41;
      a0[7] = v42;
      a0[8] = v43;
      a0[9] = v44;
      a0[10] = v45;
      a0[0xb] = v46;
      a0[2] = v37;
      a0[3] = v38;
      a0[4] = v39;
      a0[5] = v40;
      a0[0xe] = v49;
      a0[0xf] = v50;
      a0[0x10] = v51;
      a0[0x11] = v52;
      a0[0x16] = v57;
      a0[0x17] = v58;
      a0[0x18] = v59;
      a0[0x19] = v60;
      a0[0x12] = v53;
      a0[0x13] = v54;
      a0[0x14] = v55;
      a0[0x15] = v56;
      a0[0x1e] = v65;
      a0[0x1f] = v66;
      a0[0x20] = v67;
      a0[0x21] = v68;
      a0[0x1a] = v61;
      a0[0x1b] = v62;
      a0[0x1c] = v63;
      a0[0x1d] = v64;
      *((a0 as i64 + 0x15b) as *mut u32) = v78;
      a0[0x28] = v76;
      a0[0x24] = v72;
      a0[0x25] = v73;
      a0[0x26] = v74;
      a0[0x27] = v75;
      a0[0x22] = v69;
      a0[0x23] = CONCAT44(v71,v70);
      *((a0 as i64 + 0x15f) as *mut u8) = v79;
      if v48 == 0 && v13 - 1 & 0xff <= 0xfd {
        v48 = 1;
      }
      v18 = 0xfe;
      if (v13 ^ 0xffffffff) & 0xff != 0 {
        v18 = 0xff;
      }
      *a0 = v6;
      a0[1] = v36;
      a0[0xc] = v47;
      a0[0xd] = v48;
      *(&mut a0[0x29] as *mut u32) = v24;
      *((a0 as i64 + 0x14c) as *mut u32) = v32;
      a0[0x2a] = v77;
      *(&mut a0[0x2b] as *mut u8) = v18;
      *((a0 as i64 + 0x159) as *mut u8) = v3;
      *((a0 as i64 + 0x15a) as *mut u8) = 1;
      a0[0x2c] = v23;
      a0[0x2d] = v34 as i64;
      a0[0x2e] = v23;
      return;
    }
  }
  else {
    v92 = *(a4[10] as *mut i64);
    v93 = *(&mut a4[10][8] as *mut i64);
    v94 = *(a4[0xb] as *mut i64);
    v95 = *(&mut a4[0xb][8] as *mut i64);
    v96 = *(a4[0xc] as *mut i64);
    v97 = *(&mut a4[0xc][8] as *mut i64);
    v98 = *(a4[0xd] as *mut i64);
    v85 = *(a4[6] as *mut i64);
    v12 = *(&mut a4[6][8] as *mut i64);
    v86 = *(a4[7] as *mut i64);
    v87 = *(&mut a4[7][8] as *mut i64);
    v88 = *(a4[8] as *mut i64);
    v89 = *(&mut a4[8][8] as *mut i64);
    v90 = *(a4[9] as *mut i64);
    v91 = *(&mut a4[9][8] as *mut u64);
    v81 = *(a4[2] as *mut i64);
    v82 = *(&mut a4[2][8] as *mut i64);
    v83 = *(a4[3] as *mut i64);
    v10 = *(&mut a4[3][8] as *mut i64);
    v4._0_16_ = a4[4];
    v11 = *(a4[5] as *mut i64);
    v84 = *(&mut a4[5][8] as *mut i64);
    v7._0_16_ = *a4;
    v80._0_16_ = a4[1];
    v2 = *((a1 + 0x41) as *mut u8);
    __RNvNtCs6bkl8SmslFi_7open_ai10completion12into_open_ai(&mut v6,v7,*((a1 + 8) as *mut u64),*((a1 + 0x10) as *mut u64),*((a1 + 0x40) as *mut u8),0,1,v28,0,CONCAT71(CONCAT61((v33 >> 0x10) as [u8; 6],v2),v3));
    if v6 != 2 {
      v35._0_3_ = ((v70 as u32) >> 8) as [u8; 3];
      v35._3_1_ = v71 as u8;
      if (v2 != b'\0' && (v44 != 0)) {
        v22 = v44 * 0x58;
        v19 = (v43 + 0x38) as *mut i64;
        loop {
          if ((v19[-7] as u64) <= 2 && (*v19 == -1)) {
            *v19 = 0;
            v19[1] = 1;
            v19[2] = 0;
          }
          v19 = &mut v19[0xb];
          v22 -= 0x58;
          if !(v22 != 0) {
            break;
          }
        }
      }
      a0[0x25] = v23;
      a0[0x26] = v34 as i64;
      a0[0x27] = v23;
      *a0 = 2;
      a0[1] = v6;
      a0[2] = v36;
      a0[3] = v37;
      a0[4] = v38;
      a0[5] = v39;
      a0[6] = v40;
      a0[7] = v41;
      a0[8] = v42;
      a0[9] = v43;
      a0[10] = v44;
      a0[0x11] = v51;
      a0[0x12] = v52;
      a0[0xf] = v49;
      a0[0x10] = v50;
      a0[0xd] = v47;
      a0[0xe] = v48;
      a0[0xb] = v45;
      a0[0xc] = v46;
      a0[0x19] = v59;
      a0[0x1a] = v60;
      a0[0x17] = v57;
      a0[0x18] = v58;
      a0[0x15] = v55;
      a0[0x16] = v56;
      a0[0x13] = v53;
      a0[0x14] = v54;
      a0[0x21] = v67;
      a0[0x22] = v68;
      a0[0x1f] = v65;
      a0[0x20] = v66;
      a0[0x1d] = v63;
      a0[0x1e] = v64;
      a0[0x1b] = v61;
      a0[0x1c] = v62;
      *(&mut a0[0x23] as *mut u32) = v24;
      *((a0 as i64 + 0x11c) as *mut u32) = v32;
      *(&mut a0[0x24] as *mut u8) = 1;
      *((a0 as i64 + 0x121) as *mut u32) = v35;
      *((a0 as i64 + 0x124) as *mut u32) = v71;
      return;
    }
  }
  *a0 = -1;
  a0[1] = v36;
// label_102dd21dc:
  if 0xfffffffffffffffe <= v23 - 1 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v23,1); // return-dupe
  return;
// label_102dd1cb8:
  v27 = *((v16 + 8) as *mut *mut i16);
  v16 += 0x18;
  v20 = &mut v20[3];
  v22 -= 0x18;
  if *v27 != 0x666f || *(&mut v27[1] as *mut u8) != b'f' {
    /* kuna: unstructured goto to label_102dd1cdc */ panic!("kuna: unstructured goto to label_102dd1cdc");
  }
  /* kuna: unstructured goto to label_102dd1ca8 */ panic!("kuna: unstructured goto to label_102dd1ca8");
// label_102dd1cdc:
  v23 = 3;
// label_102dd21ec:
  v13 = __RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(v27,v23);
  if (v13 ^ 0xffffffff) & 0xff != 0 {
    /* kuna: unstructured goto to label_102dd1d1c */ panic!("kuna: unstructured goto to label_102dd1d1c");
  }
  if a2 == 0x2 {
// label_102dd244c:
    v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslXTYJqEkfcn_5strum10ParseErrorE4fromCshdRJxU4jLHg_21delta_model_providers();
    *a0 = -1;
    a0[1] = v22;
    if 1 <= *(&mut a4[6][8] as *mut i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a4[7] as *mut u64),*(&mut a4[6][8] as *mut i64),1);
    }
    if 1 <= *(a4[8] as *mut i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[8][8] as *mut u64),*(a4[8] as *mut i64),1);
    }
    if 1 <= *(&mut a4[9][8] as *mut i64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a4[10] as *mut u64),*(&mut a4[9][8] as *mut i64),1);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a4[2]);
    if *(a4[2] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[2][8] as *mut u64),*(a4[2] as *mut i64) * 0x28,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a4[3][8]);
    if *(&mut a4[3][8] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a4[4] as *mut u64),*(&mut a4[3][8] as *mut i64) << 7,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut a4[5]);
    if *(a4[5] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[5][8] as *mut u64),*(a4[5] as *mut i64) * 0x18,8);
    }
    if *(a4[0xb] as *mut i64) > 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[0xb][8] as *mut u64),*(a4[0xb] as *mut i64),1); // tail-call
      return;
    }
    return;
  }
  if 0 <= (v23 as i64) {
    if v23 != 0 { // branch-flip
// label_102dd237c:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v23,1) as *mut i16;
      if v34 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v23); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy(v34,v27,v23);
      v13 = 3;
    }
    else {
      v13 = 3;
      v34 = 0x1 as *mut i16;
    }
    /* kuna: unstructured goto to label_102dd1d20 */ panic!("kuna: unstructured goto to label_102dd1d20");
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(0,v23);
  v6 = a1;
  v36 = a3;
// label_102dd224c:
  v27 = 0x107e60d15 as *mut i16;
// label_102dd226c:
  if *v27 != 0x6f6c || *(&mut v27[1] as *mut u8) != b'w' { // branch-flip
    v22 = v6;
    v16 = v36;
    if *v27 != 0x616d || *(&mut v27[1] as *mut u8) != b'x' {
// label_102dd23a8:
      v15 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslXTYJqEkfcn_5strum10ParseErrorE4fromCshdRJxU4jLHg_21delta_model_providers();
      *a0 = -1;
      a0[1] = v15;
      if v81 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v81,1);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs7j3tK6xlNDT_9anthropic7MessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v10);
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._0_8_,v10 << 5,8);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs7j3tK6xlNDT_9anthropic4ToolENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v11);
      if v11 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v11 << 7,8);
      }
      if ((v94 != -1 && (0 <= v94)) && (v94 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v94,1);
      }
      if v22 != 2 {
        if v22 != 0 { // branch-flip
          __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCs7j3tK6xlNDT_9anthropic14RequestContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v7[8]);
          if v16 != 0 {
            v16 <<= 7;
            v17 = 8;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80._0_8_,v16,v17); // crossjump-dupe
          }
        }
        else if v16 != 0 {
          v17 = 1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80._0_8_,v16,v17);
        }
      }
      if (v88 != -1 && (v88 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v88 * 0x18,8);
      }
      if (v91 <= 0xfffffffffffffffd && (v91 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v92,v91,1);
      }
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCshdRJxU4jLHg_21delta_model_providers(&mut v12);
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v86,v12 * 0x18,8);
      }
      /* kuna: unstructured goto to label_102dd21dc */ panic!("kuna: unstructured goto to label_102dd21dc");
    }
    v24 = 0;
    v18 = 4;
  }
  else {
    v24 = 0;
    v18 = 0;
  }
// label_102dd22b8:
  v97 = CONCAT44(v32,v24);
  v16 = *(&mut v29[0x310] as *mut i64);
  v15 = *(&mut v29[0x318] as *mut i64);
  v22 = *(&mut v29[0x328] as *mut i64);
  a0[0x1b] = *(&mut v29[800] as *mut i64);
  a0[0x1c] = v22;
  v22 = *(&mut v29[0x338] as *mut i64);
  a0[0x1d] = *(&mut v29[0x330] as *mut i64);
  a0[0x1e] = v22;
  v22 = *(&mut v29[0x2d8] as *mut i64);
  v30 = *(&mut v29[0x2e0] as *mut i64);
  v31 = *(&mut v29[0x2e8] as *mut i64);
  a0[0x11] = *(&mut v29[0x2d0] as *mut i64);
  a0[0x12] = v22;
  a0[0x13] = v30;
  a0[0x14] = v31;
  v22 = *(&mut v29[0x2f8] as *mut i64);
  v30 = *(&mut v29[0x300] as *mut i64);
  v31 = *(&mut v29[0x308] as *mut i64);
  a0[0x15] = *(&mut v29[0x2f0] as *mut i64);
  a0[0x16] = v22;
  a0[0x17] = v30;
  a0[0x18] = v31;
  v22 = *(&mut v29[0x298] as *mut i64);
  v30 = *(&mut v29[0x2a0] as *mut i64);
  v31 = *(&mut v29[0x2a8] as *mut i64);
  a0[9] = *(&mut v29[0x290] as *mut i64);
  a0[10] = v22;
  a0[0xb] = v30;
  a0[0xc] = v31;
  v22 = *(&mut v29[0x2b8] as *mut i64);
  v30 = *(&mut v29[0x2c0] as *mut i64);
  v31 = *(&mut v29[0x2c8] as *mut i64);
  a0[0xd] = *(&mut v29[0x2b0] as *mut i64);
  a0[0xe] = v22;
  a0[0xf] = v30;
  a0[0x10] = v31;
  v22 = *(&mut v29[600] as *mut i64);
  v30 = *(&mut v29[0x260] as *mut i64);
  v31 = *(&mut v29[0x268] as *mut i64);
  a0[1] = *(&mut v29[0x250] as *mut i64);
  a0[2] = v22;
  a0[3] = v30;
  a0[4] = v31;
  v22 = *(&mut v29[0x280] as *mut i64);
  v30 = *(&mut v29[0x288] as *mut i64);
  *(&mut a0[5] as *mut [u8; 16]) = *(&mut v29[0x270] as *mut [u8; 16]);
  a0[7] = v22;
  a0[8] = v30;
  v101._0_3_ = CONCAT12(v18,v101 as u16);
  a0[0x19] = v16;
  a0[0x1a] = v15;
  a0[0x1f] = v101;
  *a0 = 4;
  if 0xfffffffffffffffd < v23 - 1 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v23,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd25e8; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom23resolve_request_headers
// Demangled: delta_model_providers::custom::resolve_request_headers
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom23resolve_request_headers(mut a0: *mut u64, mut a1: *mut i64, mut a2: *mut (), mut a3: u64) // return-dupe x2
{
  let mut v1: *mut [u8; 3]; // tmp
  let mut v2: *mut u8; // tmp
  let mut v3: *mut i64; // stack - 0x178 | x8
  let mut v4: *mut u8; // x9
  let mut v5: i64; // stack - 0x1c0 | x0 | x10 | x8 | x9
  let mut v6: u8; // w12
  let mut v7: u8; // stack - 0xd8 | w19 | w20
  let mut v8: u8; // stack - 0xd8 | w22
  let mut v9: u8; // w10 | w8 | w9
  let mut v10: u32; // w11
  let mut v11: *mut i64; // x25 | x8
  let mut v12: [u8; 16]; // q0 | stack - 0x120 | stack - 0x141 | stack - 0x148 | stack - 0x150
  let mut v13: [u8; 16]; // d1 | q1 | stack - 0x110 | stack - 0x139 | stack - 0x140
  let mut v14: [u8; 16]; // q0 | stack - 0xd1 | stack - 0xd7 | stack - 0xd8 | stack - 0xe0 | x1:x0
  let mut v15: u64; // d0 | stack - 0x150 | stack - 0x168 | stack - 0xe0 | x19 | x20 | x8
  let mut v16: u64; // stack - 0x168 | x20 | x8
  let mut v17: u64; // d0 | stack - 0x100 | stack - 0x150 | stack - 0x1b0 | x19 | x24 | x8 | x9
  let mut v18: u64; // d0 | stack - 0x100 | stack - 0x150
  let mut v19: u64; // x0 | x26 | x9
  let mut v20: *mut (); // x0
  let mut v21: i64; // stack - 0xf0 | x1 | x19 | x20 | x22 | x28 | x8
  let mut v22: u64; // stack - 0x158 | stack - 0x170 | x13 | x14 | x19 | x2
  let mut v23: u32; // w11 | w8
  let mut v24: *mut i64; // x8
  let mut v25: *mut u64; // x8
  let mut v26: i64; // x8
  let mut v27: i64; // stack - 0x98 | x27 | x8
  let mut v28: i64; // x9
  let mut v29: i64; // stack - 0x1c0 | x0 | x10 | x8
  let mut v30: *mut u8; // x11
  let mut v31: *mut u8; // x11
  let mut v32: u64; // stack - 0x180 | stack - 0x1d0 | stack - 0x90 | x1 | x15 | x20 | x26 | x28 | x3
  let mut v33: i64; // x17
  let mut v34: u64; // x0 | x19
  let mut v35: u64; // stack - 0x100 | stack - 0x1b0 | stack - 0x1d0 | stack - 0xe0 | x15 | x19 | x24 | x26 | x3 | x8 | x9
  let mut v36: u64; // stack - 0x1a8 | stack - 0xa8 | x0 | x10 | x19 | x22 | x28 | x8 | x9
  let mut v37: u64; // stack - 0x168 | stack - 0x1b0 | stack - 0xe0 | x19 | x20 | x24 | x9
  let mut v38: u64; // stack - 0x190 | stack - 0x1b0 | stack - 0xc0 | stack - 0xf8 | x0 | x16 | x20
  let mut v39: u64; // stack - 0x100 | stack - 0x180 | stack - 0x1a8 | stack - 0x88 | stack - 0x90 | x1 | x15 | x20 | x24 | x28 | x8 | x9
  let mut v40: *mut i64; // x20 | x21
  let mut v41: i64; // stack - 0x160 | stack - 0x1a0 | x0 | x14 | x22 | x23 | x8 | x9
  let mut v42: u64; // stack - 0x1a8 | stack - 0xa8 | x22 | x28 | x9
  let mut v43: u64; // stack - 0x158 | stack - 0x80 | x23
  let mut v44: *mut i64; // x25
  let mut v45: u64; // stack - 0xb8 | x26 | x3 | x9
  let mut v46: u64; // stack - 0x1b8 | x9
  let mut v47: u64; // stack - 0x1b0 | stack - 0xf8 | x0 | x19 | x20 | x24 | x9
  let mut v48: u64; // stack - 0x180 | stack - 0x1a8 | stack - 0x88 | stack - 0x90 | x1 | x15 | x20 | x28 | x8 | x9
  let mut v49: i64; // stack - 0x160 | x0 | x8
  let mut v50: u64; // stack - 0x158 | stack - 0xd0 | x19 | x23 | x8
  let mut v51: [u8; 7]; // stack - 0x148 | stack - 0xf8
  let mut v52: u8; // stack - 0x141 | stack - 0xc8 | stack - 0xf1
  let mut v53: [u8; 7]; // stack - 0x140 | stack - 0xc7 | stack - 0xf0
  let mut v54: [u8; 9]; // stack - 0x139
  let mut v55: u32; // stack - 0x128 | stack - 0x12f | w8
  let mut v56: [u8; 3]; // stack - 0x12b
  let mut v57: u32; // stack - 0x128 | stack - 0x12f | w8 | w9
  let mut v58: [u8; 3]; // stack - 0x124 | stack - 0x12b
  let mut v59: [u8; 7]; // stack - 0x148 | stack - 0xf8
  let mut v60: u8; // stack - 0x141 | stack - 0xc8 | stack - 0xf1
  let mut v61: [u8; 7]; // stack - 0x140 | stack - 0xc7 | stack - 0xf0
  let mut v62: u8; // stack - 0xe9
  let mut v63: u8; // stack - 0xd8 | w20 | w22
  let mut v64: [u8; 6]; // stack - 0xd7
  let mut v65: u8; // stack - 0x141 | stack - 0xc8 | stack - 0xd1
  let mut v66: u8; // stack - 0xd0
  let mut v67: [u8; 6]; // stack - 0xcf
  let mut v68: u8; // stack - 0xc9
  let mut v69: u8; // stack - 0xc8
  let mut v70: [u8; 7]; // stack - 0xc7
  let mut v71: u64; // stack - 0x190 | stack - 0xc0 | x16
  let mut v72: u64; // stack - 0xb8 | x26
  let mut v73: u64; // stack - 0xa8 | x22
  let mut v74: i64; // stack - 0x98 | x27
  let mut v75: u64; // stack - 0x180 | stack - 0x90 | x1 | x15 | x28
  let mut v76: u64; // stack - 0x88 | x20
  let mut v77: u64; // stack - 0x80 | x23
  
  v37 = a1[1];
  v41 = v37 * 0x48;
  v22 = a3;
  if v37 <= 0x1c71c71c71c71c7 {
    /* kuna: unstructured goto to label_102dd2640 */ panic!("kuna: unstructured goto to label_102dd2640");
  }
  v34 = 0;
  loop {
    v14._0_16_ = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v34,v41);
    a2 = SUB168(v14._0_16_,8);
    a1 = SUB168(v14._0_16_,0);
    v22 = a3;
// label_102dd2640:
    if v41 == 0 {
      v16 = 0;
      v49 = 8;
      v41 = v49;
      /* kuna: unstructured goto to label_102dd269c */ panic!("kuna: unstructured goto to label_102dd269c");
    }
    a3 = v22;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(a1);
    v34 = 8;
    v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,8);
    if !(v49 == 0) {
      break;
    }
  }
  v16 = v37;
  v41 = v49;
// label_102dd269c:
  v50 = 0;
  if v37 != 0 {
    v50 = 0;
    v40 = (*a1 + 0x10) as *mut i64;
    v3 = &mut v40[v37 * 9];
    loop {
      v37 = v40[6];
      if 0xb <= v37 {
        v44 = v40[5] as *mut i64;
        if *(&mut v44[1] as *mut [u8; 3]) != 0x7d6469 || *v44 != 0x5f6461657268747b {
          v35 = v37;
          v11 = v44;
          loop {
            v24 = (v11 as i64 + 1) as *mut i64;
            if v35 <= 0xb {
              /* kuna: unstructured goto to label_102dd26d4 */ panic!("kuna: unstructured goto to label_102dd26d4");
            }
            v35 -= 1;
            v1 = (v11 as i64 + 9) as *mut [u8; 3];
            v11 = v24;
            if !(*v1 != 0x7d6469 || *v24 != 0x5f6461657268747b) {
              break;
            }
          }
        }
        if a2 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102dd2848 */ panic!("kuna: unstructured goto to label_102dd2848");
        }
        v35 = 0;
        loop {
          if (*((v44 as i64 + v35) as *mut u8) != 9 && (0x5f <= *((v44 as i64 + v35) as *mut u8) as u32 - 0x20)) {
            v34 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCsfEQ4U5E6tFz_4http6header5value10ToStrErrorE4fromCshdRJxU4jLHg_21delta_model_providers();
            *a0 = 0;
            a0[1] = v34;
            /* kuna: unstructured goto to label_102dd31a0 */ panic!("kuna: unstructured goto to label_102dd31a0");
          }
          v35 += 1;
          if !(v37 != v35) {
            break;
          }
        }
        v34 = 0;
        v35 = 0;
        if 0xb <= v22 {
          v35 = v37;
        }
        if (v35 as i64) < 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v34,v47); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        if v22 <= 10 {
          v47 = 1;
          v35 = 0;
// label_102dd289c:
          v60 = (v47 >> 0x38) as u8;
          v59 = v47 as [u8; 7];
          v62 = 0;
          v61 = 0;
          v17 = v35;
          __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&mut v15,v44,v37,0x107e60d1e,0xb);
          v32 = v75;
          v27 = v74;
          v48 = CONCAT17(v65,CONCAT61(v64,v63));
          v41 = CONCAT71(v70,v69);
          if v15 == 1 {
            v43 = v77;
            v39 = v76;
            v38 = v71;
            v21 = 0;
            v35 = 0;
            v46 = v48 - 1;
            v5 = 0;
            if v48 <= v77 {
              v5 = v77 - v48;
            }
            v42 = v73;
            v45 = v72;
            loop {
              v33 = v43 - 1;
              v36 = v45 + v33;
              if v42 != 0xffffffffffffffff {
                break;
              }
              if v36 >= v32 {
                /* kuna: unstructured goto to label_102dd2d54 */ panic!("kuna: unstructured goto to label_102dd2d54");
              }
              if v46 < v43 {
// label_102dd2bf4:
                if v38 >> (*((v27 + v36) as *mut u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
                  v26 = -v45;
                  v28 = v48 + v45;
                  v29 = v5;
                  v30 = (v39 + v48) as *mut u8;
                  loop {
                    if v29 == 0 {
                      v42 = v48;
                      /* kuna: unstructured goto to label_102dd2c44 */ panic!("kuna: unstructured goto to label_102dd2c44");
                    }
                    v31 = &mut v30[1];
                    v6 = *v30;
                    v2 = (v27 + v28) as *mut u8;
                    v26 -= 1;
                    v28 += 1;
                    v29 -= 1;
                    v30 = v31;
                    if !(v6 == *v2) {
                      break;
                    }
                  }
                  v45 = -v26;
                }
                else {
                  v45 += v43;
                }
                /* kuna: unstructured goto to label_102dd2be8 */ panic!("kuna: unstructured goto to label_102dd2be8");
              }
// label_102dd2c78:
              if v38 >> (*((v27 + v36) as *mut u8) as u64 & 0x3f) & 1 == 0 {
                v45 += v43;
                /* kuna: unstructured goto to label_102dd2cc0 */ panic!("kuna: unstructured goto to label_102dd2cc0");
              }
              v26 = -v45;
              v28 = v48 + v45;
              v29 = v5;
              v30 = (v39 + v48) as *mut u8;
              while v29 != 0 {
                v31 = &mut v30[1];
                v6 = *v30;
                v2 = (v27 + v28) as *mut u8;
                v26 -= 1;
                v28 += 1;
                v29 -= 1;
                v30 = v31;
                if v6 != *v2 {
                  /* kuna: unstructured goto to label_102dd2cb4 */ panic!("kuna: unstructured goto to label_102dd2cb4");
                }
              }
              if v48 != 0 {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v43,0x109673988); // return-dupe
                v34 = 1;
                v47 = v37;
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v34,v47);
              }
// label_102dd2ccc:
              v42 = 0xffffffffffffffff;
              v36 = v45 - v35;
              if v36 <= v17 - v21 { // branch-flip
// label_102dd2ba4:
                if v45 != v35 {
                  /* kuna: unstructured goto to label_102dd2d10 */ panic!("kuna: unstructured goto to label_102dd2d10");
                }
// label_102dd2bac:
                v21 += v36;
                v62 = ((v21 as u64) >> 0x38) as u8;
                v61 = v21 as [u8; 7];
                if v17 - v21 >= v22 {
                  /* kuna: unstructured goto to label_102dd2d4c */ panic!("kuna: unstructured goto to label_102dd2d4c");
                }
// label_102dd2a84:
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v22,1,1);
                v21 = CONCAT17(v62,v61);
// label_102dd2aa0:
                memcpy((CONCAT17(v60,v59) + v21) as *mut (),a2,v22);
              }
              else {
// label_102dd2ce4:
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v45 - v35,1,1);
                v21 = CONCAT17(v62,v61);
                if v45 == v35 {
                  /* kuna: unstructured goto to label_102dd2bac */ panic!("kuna: unstructured goto to label_102dd2bac");
                }
// label_102dd2d10:
                memcpy((CONCAT17(v60,v59) + v21) as *mut (),(v44 as i64 + v35) as *mut (),v36);
                v21 += v36;
                v62 = ((v21 as u64) >> 0x38) as u8;
                v61 = v21 as [u8; 7];
                if v22 > v17 - v21 {
                  /* kuna: unstructured goto to label_102dd2a84 */ panic!("kuna: unstructured goto to label_102dd2a84");
                }
// label_102dd2d4c:
                if v22 != 0 {
                  /* kuna: unstructured goto to label_102dd2aa0 */ panic!("kuna: unstructured goto to label_102dd2aa0");
                }
              }
              v35 = v45 + v43;
              v21 += v22;
              v62 = ((v21 as u64) >> 0x38) as u8;
              v61 = v21 as [u8; 7];
              v45 = v35;
            }
            if v36 < v32 {
// label_102dd2b04:
              if v38 >> (*((v27 + v36) as *mut u8) as u64 & 0x3f) & 1 != 0 { // branch-flip
                v36 = v42;
                if v42 <= v48 {
                  v36 = v48;
                }
                v19 = (v45 - v48) + v36;
                loop {
                  if v43 <= v36 {
                    v36 = v48;
                    /* kuna: unstructured goto to label_102dd2b54 */ panic!("kuna: unstructured goto to label_102dd2b54");
                  }
                  v30 = (v39 + v36) as *mut u8;
                  v31 = (v27 + v45 + v36) as *mut u8;
                  v36 += 1;
                  v19 += 1;
                  if !(*v30 == *v31) {
                    break;
                  }
                }
                v42 = 0;
              }
              else {
                v42 = 0;
                v19 = v45 + v43;
              }
              /* kuna: unstructured goto to label_102dd2af4 */ panic!("kuna: unstructured goto to label_102dd2af4");
            }
// label_102dd2d54:
            v32 = v35;
// label_102dd2d5c:
            v35 = v37 - v32;
            if v35 <= v17 - v21 { // branch-flip
              v41 = CONCAT17(v60,v59);
            }
            else {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v37 - v32,1,1);
              v41 = CONCAT17(v60,v59);
              v21 = CONCAT17(v62,v61);
            }
            v39 = v17;
            if v37 != v32 {
              memcpy((v41 + v21) as *mut (),(v44 as i64 + v32) as *mut (),v35);
              v39 = v17;
            }
            v21 += v35;
            v17 = v39;
            if v21 != 0 {
              v27 = 0;
              loop {
                v9 = *((v41 + v27) as *mut u8);
                if 0x20 <= v9 { // branch-flip
                  if v9 == 0x7f {
// label_102dd320c:
                    v34 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtCsfEQ4U5E6tFz_4http6header5value18InvalidHeaderValueE4fromCshdRJxU4jLHg_21delta_model_providers();
                    *a0 = 0;
                    a0[1] = v34;
                    if v39 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v39,1);
                    }
// label_102dd31a0:
                    if v50 != 0 {
                      v40 = (v49 + 0x20) as *mut i64;
                      v22 = v50;
                      loop {
                        if v40[-4] != 0 {
                          (**((v40[-4] + 0x20) as *mut *mut *const ()))(v40[-1],v40[-3],v40[-2]);
                        }
                        (**((*v40 + 0x20) as *mut *mut *const ()))(v40[3],v40[1],v40[2]);
                        v40 = &mut v40[9];
                        v22 -= 1;
                        if !(v22 != 0) {
                          break;
                        }
                      }
                    }
                    if v16 == 0 {
                      return;
                    }
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v16 * 0x48,8);
                    return;
                  }
                }
                else if v9 != 9 {
                  /* kuna: unstructured goto to label_102dd320c */ panic!("kuna: unstructured goto to label_102dd320c");
                }
                v27 += 1;
                if !(v21 != v27) {
                  break;
                }
              }
            }
            __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(&mut v18,v41,v21);
            v12._8_7_ = v51;
            v12._0_8_ = v18;
            v12[0xf] = v52;
            v13._7_9_ = v54;
            v13._0_7_ = v53;
            v58 = v56;
            v57 = v55;
            if v39 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v39,1);
            }
            v7 = *(&mut v40[8] as *mut u8);
            if *v40 as *mut u64 != core::ptr::null_mut__ { // branch-flip
              (**((*v40 as *mut u64) as *mut *mut *const ()))(&mut v15,&mut v40[3],v40[1],v40[2]);
              v18 = CONCAT17(v66,CONCAT16(v65,v64));
              v51 = CONCAT16(v68,v67);
              v53 = v70;
              v52 = v69;
              v37 = v15;
              v8 = v63;
            }
            else {
              v37 = 0;
              v8 = *(&mut v40[1] as *mut u8);
            }
            v43 = v50;
            v64 = ((v51 as [u8; 7]) >> 8) as [u8; 6];
            v63 = v51 as u8;
            v15 = v18;
            v67 = ((v53 as [u8; 7]) >> 8) as [u8; 6];
            v66 = v53 as u8;
            v65 = v52;
            if v50 == v16 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTNtNtNtCsfEQ4U5E6tFz_4http6header4name10HeaderNameNtNtBR_5value11HeaderValueEE8grow_oneCs3ndUjl8Zbi1_17openai_subscribed(&mut v16);
            }
            v25 = (v49 + v43 * 0x48) as *mut u64;
            *v25 = v37;
            *(&mut v25[1] as *mut u8) = v8;
            *((v25 as i64 + 9) as *mut u64) = v15;
            *((v25 as i64 + 0x11) as *mut u64) = CONCAT17(v65,CONCAT61(v64,v63));
            v25[3] = CONCAT62(v67,CONCAT11(v66,v65));
            *(&mut v25[4] as *mut [u8; 16]) = v12._0_16_;
            v25[6] = v13._0_8_;
            v25[7] = v13._8_8_;
            *(&mut v25[8] as *mut u8) = v7;
            *((v25 as i64 + 0x41) as *mut u32) = v57;
            *((v25 as i64 + 0x44) as *mut u32) = CONCAT31(v58,v57._3_1_);
            /* kuna: unstructured goto to label_102dd2840 */ panic!("kuna: unstructured goto to label_102dd2840");
          }
          if (v41 as u32) >> 0x10 & 1 != 0 {
// label_102dd2954:
            v21 = 0;
            v32 = 0;
            /* kuna: unstructured goto to label_102dd2d5c */ panic!("kuna: unstructured goto to label_102dd2d5c");
          }
          if v48 != 0 {
            if v75 <= v48 { // branch-flip
              if v48 == v75 {
                /* kuna: unstructured goto to label_102dd2948 */ panic!("kuna: unstructured goto to label_102dd2948");
              }
            }
            else if 0xc0 <= *((v74 + v48) as *mut u8) {
              /* kuna: unstructured goto to label_102dd2948 */ panic!("kuna: unstructured goto to label_102dd2948");
            }
            /* kuna: unstructured goto to label_102dd3248 */ panic!("kuna: unstructured goto to label_102dd3248");
          }
// label_102dd2948:
          v39 = v48;
          if v48 == v75 {
            if v69 & 1 == 0 {
              /* kuna: unstructured goto to label_102dd2954 */ panic!("kuna: unstructured goto to label_102dd2954");
            }
// label_102dd2a30:
            if v39 <= v35 { // branch-flip
              v21 = 0;
              v38 = v47;
              v41 = 0;
              if v39 == 0 {
                /* kuna: unstructured goto to label_102dd2a64 */ panic!("kuna: unstructured goto to label_102dd2a64");
              }
            }
            else {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,0,v39,1,1);
              v38 = CONCAT17(v60,v59);
              v35 = v17;
              v41 = CONCAT17(v62,v61);
            }
            v21 = v41;
            memcpy((v38 + v21) as *mut (),v44,v39);
// label_102dd2a64:
            v21 += v39;
            v62 = ((v21 as u64) >> 0x38) as u8;
            v61 = v21 as [u8; 7];
            if v22 <= v35 - v21 { // branch-flip
              if v22 == 0 {
                /* kuna: unstructured goto to label_102dd2f80 */ panic!("kuna: unstructured goto to label_102dd2f80");
              }
            }
            else {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v22,1,1);
              v38 = CONCAT17(v60,v59);
              v21 = CONCAT17(v62,v61);
            }
            v20 = (v38 + v21) as *mut ();
            loop {
              memcpy(v20,a2,v22);
// label_102dd2f80:
              loop {
                v21 += v22;
                v62 = ((v21 as u64) >> 0x38) as u8;
                v61 = v21 as [u8; 7];
                if v39 != 0 {
                  if v32 <= v39 { // branch-flip
                    if v39 != v32 {
                      /* kuna: unstructured goto to label_102dd323c */ panic!("kuna: unstructured goto to label_102dd323c");
                    }
                  }
                  else if *((v27 + v39) as *mut u8) <= 0xbf {
                    /* kuna: unstructured goto to label_102dd323c */ panic!("kuna: unstructured goto to label_102dd323c");
                  }
                }
                if v39 == v32 {
                  /* kuna: unstructured goto to label_102dd2d5c */ panic!("kuna: unstructured goto to label_102dd2d5c");
                }
                v4 = (v27 + v39) as *mut u8;
                v9 = *v4;
                if b'\0' <= (v9 as u8) { // branch-flip
// label_102dd2fbc:
                  v48 = v39 + 1;
                }
                else {
                  if 0xe0 <= v9 { // branch-flip
                    v23 = v4[2] & 0x3f | (v4[1] & 0x3f) << 6;
                    if 0xf0 <= v9 { // branch-flip
                      v23 = v4[3] & 0x3f | v23 << 6 | ((v9 & 7) as u32) << 0x12;
                    }
                    else {
                      v23 |= (v9 & 0x1f) << 0xc;
                    }
                  }
                  else {
                    v23 = v4[1] & 0x3f | (v9 & 0x1f) << 6;
                  }
                  if v23 <= 0x7f {
                    /* kuna: unstructured goto to label_102dd2fbc */ panic!("kuna: unstructured goto to label_102dd2fbc");
                  }
                  v41 = 3;
                  if 0x10000 <= v23 {
                    v41 = 4;
                  }
                  v5 = 2;
                  if 0x800 <= v23 {
                    v5 = v41;
                  }
                  v48 = v5 + v39;
                }
                if v48 != 0 {
                  if v32 <= v48 { // branch-flip
                    if v48 != v32 {
                      /* kuna: unstructured goto to label_102dd3248 */ panic!("kuna: unstructured goto to label_102dd3248");
                    }
                  }
                  else if *((v27 + v48) as *mut u8) <= 0xbf {
                    /* kuna: unstructured goto to label_102dd3248 */ panic!("kuna: unstructured goto to label_102dd3248");
                  }
                }
                if v48 != v32 { // branch-flip
                  v35 = v48 - v39;
                  if v17 - v21 >= v35 {
                    /* kuna: unstructured goto to label_102dd304c */ panic!("kuna: unstructured goto to label_102dd304c");
                  }
// label_102dd3088:
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v48 - v39,1,1);
                  v21 = CONCAT17(v62,v61);
                  if v48 == v39 {
                    /* kuna: unstructured goto to label_102dd3054 */ panic!("kuna: unstructured goto to label_102dd3054");
                  }
// label_102dd30b0:
                  memcpy((CONCAT17(v60,v59) + v21) as *mut (),(v44 as i64 + v39) as *mut (),v35);
                  v21 += v35;
                  v35 = v17 - v21;
                  v62 = ((v21 as u64) >> 0x38) as u8;
                  v61 = v21 as [u8; 7];
                  v39 = v48;
                }
                else {
                  v35 = v32 - v39;
                  v48 = v32;
                  if v35 > v17 - v21 {
                    /* kuna: unstructured goto to label_102dd3088 */ panic!("kuna: unstructured goto to label_102dd3088");
                  }
// label_102dd304c:
                  if v48 != v39 {
                    /* kuna: unstructured goto to label_102dd30b0 */ panic!("kuna: unstructured goto to label_102dd30b0");
                  }
// label_102dd3054:
                  v21 += v35;
                  v35 = v17 - v21;
                  v62 = ((v21 as u64) >> 0x38) as u8;
                  v61 = v21 as [u8; 7];
                  v39 = v48;
                }
                if v35 < v22 {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECshdRJxU4jLHg_21delta_model_providers(&mut v17,v21,v22,1,1);
                  v21 = CONCAT17(v62,v61);
                  break;
                }
                if !(v22 == 0) {
                  break;
                }
              }
              v20 = (CONCAT17(v60,v59) + v21) as *mut ();
            }
          }
          v4 = (v74 + v48) as *mut u8;
          v23 = *v4 as u32;
          if (*v4 as u8) <= 0xff {
            if 0xe0 <= v23 { // branch-flip
              v10 = v4[2] & 0x3f | (v4[1] & 0x3f) << 6;
              if 0xf0 <= v23 { // branch-flip
                v23 = v4[3] & 0x3f | v10 << 6 | (v23 & 7) << 0x12;
              }
              else {
                v23 = v10 | (v23 & 0x1f) << 0xc;
              }
            }
            else {
              v23 = v4[1] & 0x3f | (v23 & 0x1f) << 6;
            }
          }
          if v69 & 1 != 0 {
            /* kuna: unstructured goto to label_102dd2a30 */ panic!("kuna: unstructured goto to label_102dd2a30");
          }
          if 0x80 <= v23 { // branch-flip
            if 0x800 <= v23 { // branch-flip
              v41 = 3;
              if 0x10000 <= v23 {
                v41 = 4;
              }
            }
            else {
              v41 = 2;
            }
          }
          else {
            v41 = 1;
          }
          v48 = v41 + v48;
          if v48 == 0 {
// label_102dd2a10:
            v39 = v75;
            if v48 != v75 {
              v39 = v48;
            }
            /* kuna: unstructured goto to label_102dd2a30 */ panic!("kuna: unstructured goto to label_102dd2a30");
          }
          if v75 <= v48 { // branch-flip
            if v48 == v75 {
              /* kuna: unstructured goto to label_102dd2a10 */ panic!("kuna: unstructured goto to label_102dd2a10");
            }
          }
          else if 0xc0 <= *((v74 + v48) as *mut u8) {
            /* kuna: unstructured goto to label_102dd2a10 */ panic!("kuna: unstructured goto to label_102dd2a10");
          }
          /* kuna: unstructured goto to label_102dd3248 */ panic!("kuna: unstructured goto to label_102dd3248");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2(0);
        v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,1);
        if v47 != 0 {
          v35 = v37;
          /* kuna: unstructured goto to label_102dd289c */ panic!("kuna: unstructured goto to label_102dd289c");
        }
        /* kuna: unstructured goto to label_102dd3278 */ panic!("kuna: unstructured goto to label_102dd3278");
      }
// label_102dd26d4:
      if *v40 as *mut u64 != core::ptr::null_mut__ { // branch-flip
        (**((*v40 as *mut u64) as *mut *mut *const ()))(&mut v15,&mut v40[3],v40[1],v40[2]);
        v18 = CONCAT17(v66,CONCAT16(v65,v64));
        v51 = CONCAT16(v68,v67);
        v53 = v70;
        v52 = v69;
        v37 = v40[6];
        v35 = v15;
        v7 = v63;
      }
      else {
        v35 = 0;
        v7 = *(&mut v40[1] as *mut u8);
      }
      v59 = v51;
      v17 = v18;
      v61 = v53;
      v60 = v52;
      (**(v40[4] as *mut *mut *const ()))(&mut v15,&mut v40[7],v40[5],v37);
      v43 = v50;
      v8 = *(&mut v40[8] as *mut u8);
      v51 = v59;
      v18 = v17;
      v53 = v61;
      v52 = v60;
      if v50 == v16 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecTNtNtNtCsfEQ4U5E6tFz_4http6header4name10HeaderNameNtNtBR_5value11HeaderValueEE8grow_oneCs3ndUjl8Zbi1_17openai_subscribed(&mut v16);
      }
      v25 = (v49 + v43 * 0x48) as *mut u64;
      *v25 = v35;
      *(&mut v25[1] as *mut u8) = v7;
      *((v25 as i64 + 9) as *mut u64) = v18;
      *((v25 as i64 + 0x11) as *mut u64) = CONCAT17(v52,v51);
      v25[3] = CONCAT71(v53,v52);
      v14[8] = v63;
      v14._0_8_ = v15;
      v14._9_6_ = v64;
      v14[0xf] = v65;
      *(&mut v25[4] as *mut [u8; 16]) = v14._0_16_;
      v25[6] = CONCAT17(v68,CONCAT61(v67,v66));
      v25[7] = CONCAT71(v70,v69);
      *(&mut v25[8] as *mut u8) = v8;
// label_102dd2840:
      v50 = v43 + 1;
// label_102dd2848:
      v40 = &mut v40[9];
      v41 = v49;
      if !(v40 != v3) {
        break;
      }
    }
  }
  v49 = v41;
  v65 = ((v49 as u64) >> 0x38) as u8;
  v64 = ((v49 as u64) >> 8) as [u8; 6];
  v63 = v49 as u8;
  v15 = v16;
  v68 = (v50 >> 0x38) as u8;
  v67 = (v50 >> 8) as [u8; 6];
  v66 = v50 as u8;
  v14._0_16_ = __RNvMs_Cscl3pExGUeai_11http_clientNtB4_13CustomHeaders3new(&mut v15);
  *a0 = SUB168(v14._0_16_,0);
  a0[1] = SUB168(v14._0_16_,8);
  return;
  while  {
    v30 = ((v39 - 1) + v42) as *mut u8;
    v31 = (v27 + -1 + v45 + v42) as *mut u8;
    v42 -= 1;
    *v30 == *v31
  } {
// label_102dd2c44:
    if v42 == 0 {
      /* kuna: unstructured goto to label_102dd2ccc */ panic!("kuna: unstructured goto to label_102dd2ccc");
    }
  }
  v45 += v41;
// label_102dd2be8:
  v36 = v45 + v33;
  if v32 <= v36 {
    /* kuna: unstructured goto to label_102dd2d54 */ panic!("kuna: unstructured goto to label_102dd2d54");
  }
  /* kuna: unstructured goto to label_102dd2bf4 */ panic!("kuna: unstructured goto to label_102dd2bf4");
// label_102dd2cb4:
  v45 = -v26;
// label_102dd2cc0:
  v36 = v45 + v33;
  if v36 >= v32 {
    /* kuna: unstructured goto to label_102dd2d54 */ panic!("kuna: unstructured goto to label_102dd2d54");
  }
  /* kuna: unstructured goto to label_102dd2c78 */ panic!("kuna: unstructured goto to label_102dd2c78");
  while  {
    v36 = v19;
    *((v39 + v19) as *mut u8) == *((v27 + v45 + v19) as *mut u8)
  } {
// label_102dd2b54:
    v19 = v36 - 1;
    if v36 <= v42 {
      v42 = 0;
      v36 = v45 - v35;
      if v36 > v17 - v21 {
        /* kuna: unstructured goto to label_102dd2ce4 */ panic!("kuna: unstructured goto to label_102dd2ce4");
      }
      /* kuna: unstructured goto to label_102dd2ba4 */ panic!("kuna: unstructured goto to label_102dd2ba4");
    }
    if v43 <= v19 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v19,v43,0x109673988);
      /* kuna: unstructured goto to label_102dd323c */ panic!("kuna: unstructured goto to label_102dd323c");
    }
  }
  v19 = v45 + v41;
  v42 = v43 - v41;
// label_102dd2af4:
  v36 = v19 + v33;
  v45 = v19;
  if v32 <= v36 {
    /* kuna: unstructured goto to label_102dd2d54 */ panic!("kuna: unstructured goto to label_102dd2d54");
  }
  /* kuna: unstructured goto to label_102dd2b04 */ panic!("kuna: unstructured goto to label_102dd2b04");
// label_102dd323c:
  v48 = v39;
// label_102dd3248:
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v27,v32,v48,v32,0x109674358);
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v46,v43,0x109673988);
// label_102dd3278:
  v34 = 1;
  v47 = v37;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v34,v47);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd42a4; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6google17google_model_list
// Demangled: delta_model_providers::google::google_model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6google17google_model_list(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u8; // stack - 0x70 | stack - 0x90 | stack - 0xd0 | stack - 0xf0 | w22 | w8
  let mut v2: u8; // stack - 0x70 | stack - 0xd0 | w8
  let mut v3: [u8; 16]; // q0 | ram 0x107e60ec8 | ram 0x107e60ec9 | ram 0x107e60eca | ram 0x107e60ecb | ram 0x107e60ecc | ram 0x107e60ecd | ram 0x107e60ece | ram 0x107e60ecf | ram 0x107e60ed0 | ram 0x107e60ed1 | ram 0x107e60ed2 | ram 0x107e60ed3 | ram 0x107e60ed4 | ram 0x107e60ed5 | ram 0x107e60ed6 | ram 0x107e60ed7 | stack - 0x100
  let mut v4: [u8; 16]; // q0 | ram 0x107e60ede | ram 0x107e60edf | ram 0x107e60ee0 | ram 0x107e60ee1 | ram 0x107e60ee2 | ram 0x107e60ee3 | ram 0x107e60ee4 | ram 0x107e60ee5 | ram 0x107e60ee6 | ram 0x107e60ee7 | ram 0x107e60ee8 | ram 0x107e60ee9 | ram 0x107e60eea | ram 0x107e60eeb | ram 0x107e60eec | ram 0x107e60eed
  let mut v5: [u8; 16]; // q0 | stack - 0x6f | stack - 0x70 | stack - 0x81 | stack - 0x88 | stack - 0x8f | stack - 0x90 | w8
  let mut v6: [u8; 16]; // q0 | stack - 0x6f | stack - 0x70 | stack - 0x81 | stack - 0x88 | stack - 0x8f | stack - 0x90 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0x6f | stack - 0x70 | stack - 0x81 | stack - 0x88 | stack - 0x8f | stack - 0x90 | w22 | w8
  let mut v8: [u8; 16]; // q0 | stack - 0x67 | stack - 0x68 | stack - 0x6f | stack - 0x70 | stack - 0xf0
  let mut v9: [u8; 16]; // q0 | stack - 0x67 | stack - 0x68 | stack - 0x6f | stack - 0x70 | stack - 0xd0 | stack - 0xef | stack - 0xf0 | w8
  let mut v10: [u8; 7]; // stack - 0x6f | stack - 0x8f
  let mut v11: u8; // stack - 0x80 | stack - 0xa1
  let mut v12: [u8; 6]; // stack - 0x7f
  let mut v13: u8; // stack - 0x70 | stack - 0x90 | stack - 0xd0 | w22 | w8
  let mut v14: u8; // stack - 0x70 | stack - 0x90 | stack - 0xd0 | stack - 0xf0 | w22 | w8
  let mut v15: u8; // stack - 0x70 | stack - 0x90 | stack - 0xd0 | stack - 0xf0 | w8
  let mut v16: u8; // stack - 0x70 | stack - 0x90 | stack - 0xf0 | w22 | w8
  let mut v17: *mut [u8; 16]; // stack - 0x68 | x0
  let mut v18: i64; // tmp_ldxn | x0 | x21 | x8
  let mut v19: i64; // tmp_ldxn | x0 | x22 | x8
  let mut v20: *mut u8; // x0
  let mut v21: u32; // w8
  let mut v22: u32; // w8
  let mut v23: u64; // d0 | d1 | ram 0x109673bb0 | stack - 0xc0 | stack - 0xe0 | x8
  let mut v24: u64; // q0 | q1 | ram 0x109673ba8 | stack - 0xa1 | x25 | x8 | x9
  let mut v25: i64; // x24
  let mut v26: u64; // q0 | q1 | ram 0x109673bb8
  let mut v27: u64; // q1
  let mut v28: [u8; 7]; // stack - 0x6f | stack - 0xef
  let mut v29: u64; // q0 | stack - 0x68 | stack - 0xe8
  let mut v30: u8; // stack - 0xe0
  let mut v31: [u8; 7]; // stack - 0xdf
  let mut v32: [u8; 7]; // stack - 0x6f | stack - 0xcf | stack - 0xef
  let mut v33: [u8; 7]; // stack - 0x81 | stack - 0xc8
  let mut v34: u8; // stack - 0x80 | stack - 0xc1
  let mut v35: u8; // stack - 0x80 | stack - 0xc0
  let mut v36: [u8; 6]; // stack - 0xbf
  let mut v37: u8; // stack - 0xb9
  let mut v38: u64; // d0 | stack - 0x90 | stack - 0xb0
  let mut v39: [u8; 7]; // stack - 0x81 | stack - 0xa8 | stack - 0xc8
  let mut v40: u8; // stack - 0x60 | stack - 0x80 | stack - 0xa1 | stack - 0xc1
  let mut v41: [u8; 7]; // stack - 0x5f | stack - 0xa0
  let mut v42: [u8; 7]; // stack - 0x6f | stack - 0x8f
  let mut v43: [u8; 7]; // stack - 0x67 | stack - 0x88 | stack - 0xa8 | stack - 0xc8
  let mut v44: u8; // stack - 0x60 | stack - 0x80 | stack - 0x81 | stack - 0xa1 | stack - 0xc0 | stack - 0xc1
  let mut v45: u8; // stack - 0x80 | stack - 0xa1 | stack - 0xc0 | stack - 0xc1
  let mut v46: [u8; 6]; // stack - 0x7f | stack - 0xbf
  let mut v47: u8; // stack - 0x79
  let mut v48: [u8; 7]; // stack - 0x6f | stack - 0x8f | stack - 0xcf | stack - 0xef
  let mut v49: u8; // stack - 0x68
  let mut v50: [u8; 7]; // stack - 0x67
  let mut v51: u8; // stack - 0x60 | stack - 0x80 | stack - 0xa1 | stack - 0xc0 | stack - 0xc1 | stack - 0xe0
  let mut v52: [u8; 7]; // stack - 0x5f | stack - 0xdf
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
  if v17 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v3[0xe] = s_107e60eab[0x2b];
  v3[0xf] = s_107e60eab[0x2c];
  v3[0] = s_107e60eab[0x1d];
  v3[1] = s_107e60eab[0x1e];
  v3[2] = s_107e60eab[0x1f];
  v3[3] = s_107e60eab[0x20];
  v3[4] = s_107e60eab[0x21];
  v3[5] = s_107e60eab[0x22];
  v3[6] = s_107e60eab[0x23];
  v3[7] = s_107e60eab[0x24];
  v3[8] = s_107e60eab[0x25];
  v3[9] = s_107e60eab[0x26];
  v3[10] = s_107e60eab[0x27];
  v3[0xb] = s_107e60eab[0x28];
  v3[0xc] = s_107e60eab[0x29];
  v3[0xd] = s_107e60eab[0x2a];
  *v17 = v3._0_16_;
  v24 = CONCAT62(s_107e60eab._45_6_,s_107e60eab._43_2_);
  *(&mut (*v17)[0xe] as *mut u64) = v24;
  v48 = 0;
  v14 = 0x16;
  v50 = ((v17 as u64) >> 8) as [u8; 7];
  v49 = SUB81(v17,0);
  v52 = 0;
  v51 = 0x16;
  __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v13,&mut v14);
  v18 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v13);
  v5._1_7_ = v42;
  v5[0] = v13;
  v5._8_7_ = v43;
  v5[0xf] = v44;
  v50 = SUB167(v5._0_16_,9);
  v49 = v43 as u8;
  v48 = v42;
  v14 = v13;
  v52 = (CONCAT17(v47,CONCAT61(v46,v45)) >> 8) as [u8; 7];
  v51 = v45;
  if v18 != 1 { // branch-flip
    if 0x19 <= v13 {
      v18 = *(CONCAT71(v50,v49) as *mut i64);
      *(CONCAT71(v50,v49) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14 as u64 | 8);
      }
    }
    v18 = a1[1];
    v25 = a1[2];
// label_102dd43a0:
    v19 = v18 + v25 * 0x158;
    v20 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelENCNCNvNtB4_6google17google_model_lists_00EEB4_(v18,v19,0x109673e78,1) as *mut u8;
    if v20 != core::ptr::null_mut__ {
      if *v20 != 0x19 { // branch-flip
        v48 = ((*(v20 as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(v20 as *mut u64) as u8;
        v50 = ((*(&mut v20[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *(&mut v20[8] as *mut u64) as u8;
        v52 = ((*(&mut v20[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
        v51 = *(&mut v20[0x10] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,v20);
      }
      v43 = v50;
      v42 = (CONCAT17(v49,v48) >> 8) as [u8; 7];
      v13 = v48 as u8;
      v46 = ((v52 as [u8; 7]) >> 8) as [u8; 6];
      v45 = v52 as u8;
      v44 = v51;
      v16 = v14;
      if v14 != 0xff {
        /* kuna: unstructured goto to label_102dd4444 */ panic!("kuna: unstructured goto to label_102dd4444");
      }
    }
    v20 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(v18,v19,0x109673e78,1) as *mut u8;
    if v20 != core::ptr::null_mut__ {
      if *v20 != 0x19 { // branch-flip
        v48 = ((*(v20 as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(v20 as *mut u64) as u8;
        v50 = ((*(&mut v20[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *(&mut v20[8] as *mut u64) as u8;
        v52 = ((*(&mut v20[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
        v51 = *(&mut v20[0x10] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,v20);
      }
      v8._1_7_ = v48;
      v8[0] = v14;
      v8[8] = v49;
      v8._9_7_ = v50;
      v29 = SUB168(v8._0_16_,8);
      v28 = v48;
      v16 = v14;
      v23 = CONCAT71(v52,v51);
      /* kuna: unstructured goto to label_102dd4454 */ panic!("kuna: unstructured goto to label_102dd4454");
    }
    v16 = 0xff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
    if v17 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102dd4624 */ panic!("kuna: unstructured goto to label_102dd4624");
    }
// label_102dd446c:
    v4[0xd] = s_107e60eab[0x40];
    v4[0xe] = s_107e60eab[0x41];
    v4[0xf] = s_107e60eab[0x42];
    v4[0] = s_107e60eab[0x33];
    v4[1] = s_107e60eab[0x34];
    v4[2] = s_107e60eab[0x35];
    v4[3] = s_107e60eab[0x36];
    v4[4] = s_107e60eab[0x37];
    v4[5] = s_107e60eab[0x38];
    v4[6] = s_107e60eab[0x39];
    v4[7] = s_107e60eab[0x3a];
    v4[8] = s_107e60eab[0x3b];
    v4[9] = s_107e60eab[0x3c];
    v4[10] = s_107e60eab[0x3d];
    v4[0xb] = s_107e60eab[0x3e];
    v4[0xc] = s_107e60eab[0x3f];
    *v17 = v4._0_16_;
    *(&mut (*v17)[0xd] as *mut u64) = CONCAT53(s_107e60eab._67_5_,s_107e60eab._64_3_);
    v48 = 0;
    v14 = 0x15;
    v50 = ((v17 as u64) >> 8) as [u8; 7];
    v49 = SUB81(v17,0);
    v52 = 0;
    v51 = 0x15;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v13,&mut v14);
    v19 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v13);
    v6._1_7_ = v42;
    v6[0] = v13;
    v6._8_7_ = v43;
    v6[0xf] = v44;
    v50 = SUB167(v6._0_16_,9);
    v49 = v43 as u8;
    v48 = v42;
    v14 = v13;
    v52 = (CONCAT17(v47,CONCAT61(v46,v45)) >> 8) as [u8; 7];
    v51 = v45;
    if v19 == 1 {
      v33[6] = v44;
      v33._0_6_ = ((v43 as [u8; 7]) >> 8) as [u8; 6];
      v32 = CONCAT16(v49,((v42 as [u8; 7]) >> 8) as [u8; 6]);
      v15 = v42 as u8;
      v36 = (CONCAT17(v47,CONCAT61(v46,v45)) >> 0x10) as [u8; 6];
      v35 = v46 as u8;
      v34 = v45;
      if v13 == 0xff {
        /* kuna: unstructured goto to label_102dd4520 */ panic!("kuna: unstructured goto to label_102dd4520");
      }
      v38 = CONCAT17(v49,v42);
      v39._0_7_ = v33._0_7_;
      v41 = (CONCAT62(v36,CONCAT61(v46,v45) as i16) >> 8) as [u8; 7];
      v40 = v45;
      v1 = v13;
// label_102dd45e4:
      v42 = ((v38 as u64) >> 8) as [u8; 7];
      v13 = v38 as u8;
      v43 = v39._0_7_;
      v46 = ((v41 as [u8; 7]) >> 8) as [u8; 6];
      v45 = v41 as u8;
      v44 = v40;
// label_102dd45f4:
      v34 = ((v43 as [u8; 7]) >> 0x30) as u8;
      v33._1_6_ = v43 as [u8; 6];
      v33[0] = ((v42 as [u8; 7]) >> 0x30) as u8;
      v32 = CONCAT71(v42,v13) as [u8; 7];
      v23 = CONCAT62(v46,CONCAT11(v45,v44));
      v15 = v1;
      /* kuna: unstructured goto to label_102dd4654 */ panic!("kuna: unstructured goto to label_102dd4654");
    }
    if 0x19 <= v13 {
      v19 = *(CONCAT71(v50,v49) as *mut i64);
      *(CONCAT71(v50,v49) as *mut i64) = v19 + -1;
      LORelease();
      if v19 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14 as u64 | 8);
      }
    }
// label_102dd4520:
    v19 = v18 + v25 * 0x158;
    v20 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelENCNCNvNtB4_6google17google_model_lists1_00EEB4_(v18,v19,0x109673e78,1) as *mut u8;
    if v20 != core::ptr::null_mut__ {
      if *v20 != 0x19 { // branch-flip
        v48 = ((*(v20 as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(v20 as *mut u64) as u8;
        v50 = ((*(&mut v20[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *(&mut v20[8] as *mut u64) as u8;
        v52 = ((*(&mut v20[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
        v51 = *(&mut v20[0x10] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,v20);
      }
      v38 = CONCAT17(v49,v48);
      v39._0_7_ = v50 as [u8; 7];
      v41 = v52;
      v40 = v51;
      v1 = v14;
      if v14 != 0xff {
        /* kuna: unstructured goto to label_102dd45e4 */ panic!("kuna: unstructured goto to label_102dd45e4");
      }
    }
    v20 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelENCNCNvNtB4_6google17google_model_lists2_00EEB4_(v18,v19,0x109673e78,1) as *mut u8;
    if v20 != core::ptr::null_mut__ {
      if *v20 != 0x19 { // branch-flip
        v48 = ((*(v20 as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(v20 as *mut u64) as u8;
        v50 = ((*(&mut v20[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *(&mut v20[8] as *mut u64) as u8;
        v52 = ((*(&mut v20[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
        v51 = *(&mut v20[0x10] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,v20);
      }
      v43 = v50;
      v42 = (CONCAT17(v49,v48) >> 8) as [u8; 7];
      v13 = v48 as u8;
      v46 = ((v52 as [u8; 7]) >> 8) as [u8; 6];
      v45 = v52 as u8;
      v44 = v51;
      v1 = v14;
      if v14 != 0xff {
        /* kuna: unstructured goto to label_102dd45f4 */ panic!("kuna: unstructured goto to label_102dd45f4");
      }
    }
    v21 = v16 as u32;
    if v16 != 0xff {
      /* kuna: unstructured goto to label_102dd4630 */ panic!("kuna: unstructured goto to label_102dd4630");
    }
    v15 = v16;
  }
  else {
    v33[6] = v44;
    v33._0_6_ = ((v43 as [u8; 7]) >> 8) as [u8; 6];
    v32 = CONCAT16(v49,((v42 as [u8; 7]) >> 8) as [u8; 6]);
    v15 = v42 as u8;
    v36 = (CONCAT17(v47,CONCAT61(v46,v45)) >> 0x10) as [u8; 6];
    v35 = v46 as u8;
    v34 = v45;
    v18 = a1[1];
    v25 = a1[2];
    if v13 == 0xff {
      /* kuna: unstructured goto to label_102dd43a0 */ panic!("kuna: unstructured goto to label_102dd43a0");
    }
    v42 = (CONCAT17(v49,v42) >> 8) as [u8; 7];
    v43 = v33._0_7_;
    v46 = v36;
    v44 = v45;
    v16 = v13;
    v13 = v15;
    v45 = v35;
// label_102dd4444:
    v29 = CONCAT71(v43,((v42 as [u8; 7]) >> 0x30) as u8);
    v28 = CONCAT71(v42,v13) as [u8; 7];
    v23 = CONCAT62(v46,CONCAT11(v45,v44));
// label_102dd4454:
    v31 = ((v23 as u64) >> 8) as [u8; 7];
    v30 = v23 as u8;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
    if v17 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102dd446c */ panic!("kuna: unstructured goto to label_102dd446c");
    }
// label_102dd4624:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
    v21 = v22;
// label_102dd4630:
    if v21 != 0x19 { // branch-flip
      v48 = v28;
      v14 = v16;
      v50 = ((v29 as u64) >> 8) as [u8; 7];
      v49 = v29 as u8;
      v52 = v31;
      v51 = v30;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,&mut v16);
    }
    v9._1_7_ = v48;
    v9[0] = v14;
    v9[8] = v49;
    v9._9_7_ = v50;
    v34 = ((v50 as [u8; 7]) >> 0x30) as u8;
    v33._0_7_ = SUB167(v9._0_16_,8);
    v32 = v48;
    v15 = v14;
    v23 = CONCAT71(v52,v51);
// label_102dd4654:
    v37 = ((v23 as u64) >> 0x38) as u8;
    v36 = ((v23 as u64) >> 8) as [u8; 6];
    v35 = v23 as u8;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x16,1) as *mut [u8; 16];
  if v17 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x16);
  }
  *v17 = v3._0_16_;
  *(&mut (*v17)[0xe] as *mut u64) = v24;
  v48 = 0;
  v14 = 0x16;
  v50 = ((v17 as u64) >> 8) as [u8; 7];
  v49 = SUB81(v17,0);
  v52 = 0;
  v51 = 0x16;
  __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v13,&mut v14);
  v19 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v13);
  v12 = v46;
  v11 = v45;
  v10 = v42;
  v1 = v13;
  v7._1_7_ = v42;
  v7[0] = v13;
  v7._8_7_ = v43;
  v7[0xf] = v44;
  v50 = SUB167(v7._0_16_,9);
  v49 = v43 as u8;
  v48 = v42;
  v14 = v13;
  v52 = (CONCAT17(v47,CONCAT61(v46,v45)) >> 8) as [u8; 7];
  v51 = v45;
  if v19 != 1 { // branch-flip
    if 0x19 <= v13 {
      v19 = *(CONCAT71(v50,v49) as *mut i64);
      *(CONCAT71(v50,v49) as *mut i64) = v19 + -1;
      LORelease();
      if v19 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14 as u64 | 8);
      }
    }
// label_102dd4714:
    v20 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelENCNCNvNtB4_6google17google_model_lists_00EEB4_(v18,v18 + v25 * 0x158,0x109673e78,1) as *mut u8;
    if v20 != core::ptr::null_mut__ {
      if *v20 != 0x19 { // branch-flip
        v48 = ((*(v20 as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(v20 as *mut u64) as u8;
        v50 = ((*(&mut v20[8] as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *(&mut v20[8] as *mut u64) as u8;
        v52 = ((*(&mut v20[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
        v51 = *(&mut v20[0x10] as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,v20);
      }
      v43 = v50;
      v42 = (CONCAT17(v49,v48) >> 8) as [u8; 7];
      v13 = v48 as u8;
      v46 = ((v52 as [u8; 7]) >> 8) as [u8; 6];
      v45 = v52 as u8;
      v44 = v51;
      v1 = v14;
      if v14 != 0xff {
        /* kuna: unstructured goto to label_102dd47a4 */ panic!("kuna: unstructured goto to label_102dd47a4");
      }
    }
    v1 = v16;
    if v16 == 0xff {
      /* kuna: unstructured goto to label_102dd47b4 */ panic!("kuna: unstructured goto to label_102dd47b4");
    }
    if v16 != 0x19 { // branch-flip
      v48 = v28;
      v14 = v16;
      v50 = ((v29 as u64) >> 8) as [u8; 7];
      v49 = v29 as u8;
      v52 = v31;
      v51 = v30;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,&mut v16);
    }
    v38 = CONCAT17(v49,v48);
    v39._0_7_ = v50 as [u8; 7];
    v24 = CONCAT71(v52,v51);
    v1 = v14;
  }
  else {
    v39[6] = v44;
    v39._0_6_ = ((v43 as [u8; 7]) >> 8) as [u8; 6];
    v38 = CONCAT17(v49,v42);
    v24 = CONCAT17(v47,CONCAT61(v46,v45));
    v41 = ((v24 as u64) >> 8) as [u8; 7];
    v40 = v45;
    if v13 == 0xff {
      /* kuna: unstructured goto to label_102dd4714 */ panic!("kuna: unstructured goto to label_102dd4714");
    }
    v42 = ((v38 as u64) >> 8) as [u8; 7];
    v13 = v10 as u8;
    v43 = v39._0_7_;
    v46 = ((v24 as u64) >> 0x10) as [u8; 6];
    v45 = v12 as u8;
    v44 = v11;
// label_102dd47a4:
    v38 = CONCAT71(v42,v13);
    v39._0_7_ = v43 as [u8; 7];
    v24 = CONCAT62(v46,CONCAT11(v45,v44));
  }
  v41 = ((v24 as u64) >> 8) as [u8; 7];
  v40 = v24 as u8;
// label_102dd47b4:
  v2 = v15;
  if v15 != 0xff {
    if v15 != 0x19 { // branch-flip
      v48 = v32;
      v14 = v15;
      v50 = (CONCAT17(v34,v33._0_7_) >> 8) as [u8; 7];
      v49 = SUB71(v33._0_7_,0);
      v52 = (CONCAT17(v37,CONCAT61(v36,v35)) >> 8) as [u8; 7];
      v51 = v35;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v14,&mut v15);
    }
    v42 = (CONCAT17(v49,v48) >> 8) as [u8; 7];
    v13 = v48 as u8;
    v43 = v50;
    v46 = ((v52 as [u8; 7]) >> 8) as [u8; 6];
    v45 = v52 as u8;
    v44 = v51;
    v2 = v14;
  }
  v24 = a1[5];
  v23 = a1[6];
  v26 = a1[7];
  a0[4] = a1[4];
  a0[5] = v24;
  a0[6] = v23;
  a0[7] = v26;
  v24 = a1[8];
  v27 = a1[1];
  v23 = a1[2];
  v26 = a1[3];
  *a0 = *a1;
  a0[1] = v27;
  a0[2] = v23;
  a0[3] = v26;
  a0[0x15] = CONCAT71(v28,v16);
  a0[0x16] = v29;
  a0[0x17] = CONCAT71(v31,v30);
  a0[0x1a] = CONCAT17(v37,CONCAT61(v36,v35));
  a0[0x18] = CONCAT71(v32,v15);
  a0[0x19] = CONCAT17(v34,v33._0_7_);
  *(&mut a0[0x1b] as *mut u8) = v2;
  a0[0x1d] = CONCAT62(v46,CONCAT11(v45,v44));
  *((a0 as i64 + 0xd9) as *mut u64) = CONCAT71(v42,v13);
  *((a0 as i64 + 0xe1) as *mut u64) = CONCAT17(v44,v43);
  *(&mut a0[0x1e] as *mut u8) = v1;
  a0[0x20] = CONCAT71(v41,v40);
  *((a0 as i64 + 0xf1) as *mut u64) = v38;
  *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v40,v39._0_7_);
  a0[8] = v24;
  a0[9] = 0xffffffffffffffff;
  a0[0xc] = 0xffffffffffffffff;
  a0[0xf] = 0xffffffffffffffff;
  a0[0x12] = 0xffffffffffffffff;
  v26 = dat_109673bb8;
  v23 = dat_109673bb0;
  v24 = dat_109673ba8;
  a0[0x21] = dat_109673ba0;
  a0[0x22] = v24;
  a0[0x23] = v23;
  a0[0x24] = v26;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd4904; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers6google24generate_content_request
// Demangled: delta_model_providers::google::generate_content_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers6google24generate_content_request(mut a0: u64, mut a1: *mut u64, mut a2: *mut [u8; 16])
{
  let mut v1: u64; // x24
  let mut v2: u32; // w22
  let mut v3: u8; // w10
  let mut v4: [u8; 16]; // q0 | stack - 0x140
  let mut v5: [u8; 24]; // stack - 0x68
  let mut v6: u32; // w0
  let mut v7: *mut u32; // x0 | x24
  let mut v8: i64; // x8
  let mut v9: *mut u8; // x9
  let mut v10: *mut u8; // x9
  let mut v11: i64; // x23
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: [u8; 16]; // q1 | stack - 0x130
  let mut v14: u64; // d0 | stack - 0x120
  let mut v15: u64; // q0 | stack - 0x118
  let mut v16: u64; // d1 | stack - 0x110
  let mut v17: u64; // q1 | stack - 0x108
  let mut v18: u64; // d0 | stack - 0x100
  let mut v19: u64; // q0 | stack - 0xf8
  let mut v20: u64; // d1 | stack - 0xf0
  let mut v21: u64; // q1 | stack - 0xe8
  let mut v22: u64; // d0 | stack - 0xe0
  let mut v23: u64; // q0 | stack - 0xd8
  let mut v24: u64; // d1 | stack - 0xd0
  let mut v25: u64; // q1 | stack - 0xc8
  let mut v26: u64; // d0 | stack - 0xc0
  let mut v27: u64; // q0 | stack - 0xb8
  let mut v28: u64; // d1 | stack - 0xb0
  let mut v29: u64; // q1 | stack - 0xa8
  let mut v30: u64; // d0 | stack - 0xa0
  let mut v31: u64; // q0 | stack - 0x98
  let mut v32: u64; // d1 | stack - 0x90
  let mut v33: u64; // q1 | stack - 0x88
  let mut v34: u64; // d0 | stack - 0x80
  let mut v35: u64; // q0 | stack - 0x78
  let mut v36: u64; // stack - 0x70 | x8
  
  if *(a2[1] as *mut i64) != 0 {
    v12 = __RNvMsd_NtCs275vtTs9oZI_19language_model_core7requestNtB5_20LanguageModelRequest27effective_max_output_tokens(a2,*a1,a1[1]);
    *(a2[1] as *mut i64) = SUB168(v12,0);
    *(&mut a2[1][8] as *mut i64) = SUB168(v12,8);
  }
  v2 = *(&mut a1[0xb] as *mut u32);
  if (1 < v2 || (a2[0xd][0] & 1 == 0)) {
    /* kuna: unstructured goto to label_102dd4a14 */ panic!("kuna: unstructured goto to label_102dd4a14");
  }
  v11 = *(a2[0xb] as *mut i64);
  if v11 != -1 { // branch-flip
    v1 = *(&mut a2[0xb][8] as *mut u64);
    v6 = __RNvMCsjE2xHDBRdFN_9google_aiNtB2_13ThinkingLevel11from_effort(v1,*(a2[0xc] as *mut u64));
    v8 = a1[10];
    if v8 == 0 {
      if v11 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v11,1);
      }
// label_102dd4a0c:
      *(a2[0xb] as *mut u64) = 0xffffffffffffffff;
      /* kuna: unstructured goto to label_102dd4a14 */ panic!("kuna: unstructured goto to label_102dd4a14");
    }
    if (v6 ^ 0xffffffff) & 0xff != 0 {
      v9 = a1[9] as *mut u8;
      loop {
        if v8 == 0 {
          /* kuna: unstructured goto to label_102dd49a8 */ panic!("kuna: unstructured goto to label_102dd49a8");
        }
        v10 = &mut v9[1];
        v3 = *v9;
        v8 -= 1;
        v9 = v10;
        if !(v3 as u32 != v6 & 0xff) {
          break;
        }
      }
      /* kuna: unstructured goto to label_102dd4a14 */ panic!("kuna: unstructured goto to label_102dd4a14");
    }
  }
  else if a1[10] == 0 {
    /* kuna: unstructured goto to label_102dd4a0c */ panic!("kuna: unstructured goto to label_102dd4a0c");
  }
// label_102dd49a8:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
  if v7 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v7 = 0x68676968;
  if (v11 != -1 && (v11 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a2[0xb][8] as *mut u64),v11,1);
  }
  *(a2[0xb] as *mut u64) = 4;
  *(&mut a2[0xb][8] as *mut *mut u32) = v7;
  *(a2[0xc] as *mut u64) = 4;
// label_102dd4a14:
  v30 = *(a2[10] as *mut u64);
  v31 = *(&mut a2[10][8] as *mut u64);
  v32 = *(a2[0xb] as *mut u64);
  v33 = *(&mut a2[0xb][8] as *mut u64);
  v34 = *(a2[0xc] as *mut u64);
  v35 = *(&mut a2[0xc][8] as *mut u64);
  v36 = *(a2[0xd] as *mut u64);
  v22 = *(a2[6] as *mut u64);
  v23 = *(&mut a2[6][8] as *mut u64);
  v24 = *(a2[7] as *mut u64);
  v25 = *(&mut a2[7][8] as *mut u64);
  v26 = *(a2[8] as *mut u64);
  v27 = *(&mut a2[8][8] as *mut u64);
  v28 = *(a2[9] as *mut u64);
  v29 = *(&mut a2[9][8] as *mut u64);
  v14 = *(a2[2] as *mut u64);
  v15 = *(&mut a2[2][8] as *mut u64);
  v16 = *(a2[3] as *mut u64);
  v17 = *(&mut a2[3][8] as *mut u64);
  v18 = *(a2[4] as *mut u64);
  v19 = *(&mut a2[4][8] as *mut u64);
  v20 = *(a2[5] as *mut u64);
  v21 = *(&mut a2[5][8] as *mut u64);
  v4._0_16_ = *a2;
  v13._0_16_ = a2[1];
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,&mut a1[2]);
  __RNvNtCsjE2xHDBRdFN_9google_ai10completion11into_google(a0,v4,v5,v2,*((a1 as i64 + 0x5c) as *mut u32));
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd4aa0; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten17reasoning_profile
// Demangled: delta_model_providers::baseten::reasoning_profile
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten17reasoning_profile(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: u8; // w9
  
  match a2 {
    0xf => {
      if *a1 == 0x2f67726f2d69617a && *((a1 as i64 + 7) as *mut i64) == 0x322e352d4d4c472f {
// label_102dd4db8:
        *a0 = 0x107e60f22;
        a0[1] = 2;
        *(&mut a0[2] as *mut u8) = 4;
        *((a0 as i64 + 0x11) as *mut u8) = 1;
        *((a0 as i64 + 0x12) as *mut u8) = 1;
        return;
      }
    }
    0x12 => {
      if (*a1 != 0x746f68736e6f6f6d || a1[1] != 0x2d696d694b2f6961) || *(&mut a1[2] as *mut i16) != 0x334b {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
      v1 = 6;
      /* kuna: unstructured goto to label_102dd4e20 */ panic!("kuna: unstructured goto to label_102dd4e20");
    }
    0x13 => {
      if (*a1 != 0x672f69616e65706f || a1[1] != 0x312d73736f2d7470) || *((a1 as i64 + 0xb) as *mut i64) != 0x623032312d73736f {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
      v1 = 3;
      /* kuna: unstructured goto to label_102dd4df4 */ panic!("kuna: unstructured goto to label_102dd4df4");
    }
    0x14 => {
      if (*a1 == 0x2f67726f2d69617a && a1[1] == 0x2d322e352d4d4c47) && *(&mut a1[2] as *mut i32) == 0x74736146 {
        /* kuna: unstructured goto to label_102dd4db8 */ panic!("kuna: unstructured goto to label_102dd4db8");
      }
    }
    0x15 => {
      if (*a1 != 0x2f67726f2d69617a || a1[1] != 0x2d332e352d4d4c47) || *((a1 as i64 + 0xd) as *mut i64) != 0x6873616c462d332e {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
      /* kuna: unstructured goto to label_102dd4dac */ panic!("kuna: unstructured goto to label_102dd4dac");
    }
    0x18 => {
      if (*a1 != 0x676e696b6e696874 || a1[1] != 0x73656e696863616d) || a1[2] != 0x676e696c6b6e692f {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
      /* kuna: unstructured goto to label_102dd4de0 */ panic!("kuna: unstructured goto to label_102dd4de0");
    }
    0x20 => {
      if ((*a1 != 0x6b65657370656564 || a1[1] != 0x706565442f69612d) || a1[2] != 0x2d34562d6b656553) || a1[3] != 0x333138302d6f7250 {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
// label_102dd4dac:
      v1 = 4;
// label_102dd4e20:
      *a0 = 0x107e60f24;
      a0[1] = 3;
      *(&mut a0[2] as *mut u8) = v1;
      *((a0 as i64 + 0x11) as *mut u8) = 1;
      *((a0 as i64 + 0x12) as *mut u8) = 0;
      return;
    }
    0x22 => {
      if (((*a1 != 0x6b65657370656564 || a1[1] != 0x706565442f69612d) || a1[2] != 0x2d34562d6b656553) || a1[3] != 0x37302d6873616c46) || *(&mut a1[4] as *mut i16) != 0x3133 {
        *((a0 as i64 + 0x12) as *mut u8) = 2;
        return;
      }
// label_102dd4de0:
      v1 = 4;
// label_102dd4df4:
      *a0 = 0x107e60f27;
      a0[1] = 6;
      *(&mut a0[2] as *mut u8) = v1;
      *((a0 as i64 + 0x11) as *mut u8) = 1;
      *((a0 as i64 + 0x12) as *mut u8) = 0;
      return;
    }
    _ => {}
    
  }
  *((a0 as i64 + 0x12) as *mut u8) = 2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd4e44; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten18baseten_model_list
// Demangled: delta_model_providers::baseten::baseten_model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten18baseten_model_list(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: i64; // x24
  let mut v2: [u8; 16]; // q0 | ram 0x107e60f0a | ram 0x107e60f0b | ram 0x107e60f0c | ram 0x107e60f0d | ram 0x107e60f0e | ram 0x107e60f0f | ram 0x107e60f10 | ram 0x107e60f11 | ram 0x107e60f12 | ram 0x107e60f13 | ram 0x107e60f14 | ram 0x107e60f15 | ram 0x107e60f16 | ram 0x107e60f17 | ram 0x107e60f18 | ram 0x107e60f19
  let mut v3: [u8; 16]; // q0 | stack - 0x120 | stack - 0x67 | stack - 0x68 | stack - 0x6f | stack - 0x70
  let mut v4: [u8; 16]; // q0 | ram 0x107e60ef8 | stack - 0x180
  let mut v5: u8; // stack - 0x138 | stack - 0x70 | w21 | w8
  let mut v6: u8; // stack - 0x138 | stack - 0x70 | stack - 0xc8 | w21 | w23 | w8
  let mut v7: u8; // stack - 0x120 | stack - 0x138 | stack - 0x70 | w21 | w8
  let mut v8: [u8; 16]; // q0 | stack - 0x70 | stack - 0xf8
  let mut v9: u8; // stack - 0x70 | stack - 0xc8 | w21 | w8
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x70 | stack - 0xe0 | stack - 0xf8 | w8
  let mut v11: *mut u8; // x0
  let mut v12: *mut [u8; 16]; // stack - 0x68 | x0
  let mut v13: i64; // tmp_ldxn | x0 | x21 | x8
  let mut v14: u8; // stack - 0x70 | stack - 0xe0 | w8
  let mut v15: u64; // d0 | q0 | stack - 0x70 | x9
  let mut v16: u8; // stack - 0x70 | stack - 0xc8 | w21 | w8
  let mut v17: u8; // stack - 0x70 | w23
  let mut v18: u64; // d0 | d1
  let mut v19: u64; // q0 | q1
  let mut v20: u64; // q1
  let mut v21: u64; // d0 | stack - 0x150
  let mut v22: [u8; 7]; // stack - 0x148 | stack - 0x67
  let mut v23: u8; // stack - 0x141 | stack - 0x161 | stack - 0x60 | w8
  let mut v24: [u8; 7]; // stack - 0x140 | stack - 0x160 | stack - 0x5f | x8
  let mut v25: [u8; 15]; // stack - 0x137
  let mut v26: u8; // stack - 0x128
  let mut v27: [u8; 7]; // stack - 0x127
  let mut v28: [u8; 7]; // stack - 0x11f | stack - 0x6f
  let mut v29: u64; // q0 | stack - 0x118
  let mut v30: u8; // stack - 0x110 | stack - 0x128 | stack - 0x60
  let mut v31: [u8; 7]; // stack - 0x10f | stack - 0x127 | stack - 0x5f
  let mut v32: u64; // q1 | ram 0x109673bb8 | stack - 0x108 | stack - 0x58
  let mut v33: u64; // stack - 0x60 | stack - 0xe8 | x8
  let mut v34: u64; // stack - 0x60 | stack - 0xd0 | stack - 0xe8 | x8 | x9
  let mut v35: [u8; 15]; // stack - 0xc7
  let mut v36: u8; // stack - 0xb8
  let mut v37: [u8; 7]; // stack - 0xb7
  let mut v38: u64; // d0 | stack - 0xb0
  let mut v39: [u8; 7]; // stack - 0x67 | stack - 0xa8
  let mut v40: u8; // stack - 0xa1 | stack - 0xb8
  let mut v41: [u8; 7]; // stack - 0xa0 | stack - 0xb7
  let mut v42: u64; // d0 | stack - 0x90
  let mut v43: [u8; 7]; // stack - 0x67 | stack - 0x88
  let mut v44: u8; // stack - 0x60 | stack - 0x81
  let mut v45: [u8; 7]; // stack - 0x5f | stack - 0x80
  let mut v46: [u8; 7]; // stack - 0x6f
  let mut v47: u8; // stack - 0x68
  let mut v48: [u8; 7]; // stack - 0x148 | stack - 0x67 | stack - 0xa8
  let mut v49: u8; // stack - 0x128 | stack - 0x141 | stack - 0x161 | stack - 0x60 | stack - 0xb8 | w8
  let mut v50: [u8; 7]; // stack - 0x127 | stack - 0x160 | stack - 0x5f | stack - 0xb7 | x8
  let mut v51: u64; // q1 | ram 0x109673bb8 | stack - 0x58
  
  v13 = a1[1];
  v1 = a1[2];
  v11 = __RINvNtCshdRJxU4jLHg_21delta_model_providers13model_catalog20pick_preferred_modelINtNtNtCsdUSM20XaA0S_8indexmap3map4iter4KeysNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEEB4_(v13,v13 + v1 * 0x158,0x1096741a0,2) as *mut u8;
  if v11 != core::ptr::null_mut__ { // branch-flip
    if *v11 != 0x19 { // branch-flip
      v46 = ((*(v11 as *mut u64) as u64) >> 8) as [u8; 7];
      v6 = *(v11 as *mut u64) as u8;
      v48 = ((*(&mut v11[8] as *mut u64) as u64) >> 8) as [u8; 7];
      v47 = *(&mut v11[8] as *mut u64) as u8;
      v50 = ((*(&mut v11[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
      v49 = *(&mut v11[0x10] as *mut u64) as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v11);
    }
    if v6 == 0xff {
      /* kuna: unstructured goto to label_102dd4ed8 */ panic!("kuna: unstructured goto to label_102dd4ed8");
    }
    v21 = CONCAT17(v47,v46);
    v24 = v50;
// label_102dd4f0c:
    v23 = v49;
    v22 = v48;
    v17 = v6;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
    v4 = s_107e60ef8._0_16_;
  }
  else {
// label_102dd4ed8:
    if v1 != 0 {
      if *((v13 + 0x138) as *mut u8) != 0x19 { // branch-flip
        v15 = *((v13 + 0x138) as *mut u64);
        v46 = ((v15 as u64) >> 8) as [u8; 7];
        v6 = v15 as u8;
        v48 = ((*((v13 + 0x140) as *mut u64) as u64) >> 8) as [u8; 7];
        v47 = *((v13 + 0x140) as *mut u64) as u8;
        v50 = ((*((v13 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
        v49 = *((v13 + 0x148) as *mut u64) as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,(v13 + 0x138) as *mut u64);
      }
      v21 = CONCAT17(v47,v46);
      v24 = v50;
      /* kuna: unstructured goto to label_102dd4f0c */ panic!("kuna: unstructured goto to label_102dd4f0c");
    }
    v17 = 0xff;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
    v4 = s_107e60ef8._0_16_;
  }
  s_107e60ef8._0_16_ = v4;
  if v12 != core::ptr::null_mut__ {
    *(v12[1] as *mut u16) = 0x334b;
    *v12 = v4;
    v46 = 0;
    v6 = 0x12;
    v48 = ((v12 as u64) >> 8) as [u8; 7];
    v47 = SUB81(v12,0);
    v50 = 0;
    v49 = 0x12;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v5,&mut v6);
    v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v5);
    v48 = SUB157(v25._0_15_,8);
    v47 = SUB151(v25._0_15_,7);
    v46 = SUB157(v25._0_15_,0);
    v6 = v5;
    v50 = v27;
    v49 = v26;
    if v13 != 1 { // branch-flip
      if 0x19 <= v5 {
        v13 = *SUB158(v25._0_15_,7);
        *SUB158(v25._0_15_,7) = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v6 as u64 | 8);
        }
      }
      v46 = ((dat_109673ba0 as u64) >> 8) as [u8; 7];
      v6 = dat_109673ba0 as u8;
      v48 = ((dat_109673ba8 as u64) >> 8) as [u8; 7];
      v47 = dat_109673ba8 as u8;
      v50 = ((dat_109673bb0 as u64) >> 8) as [u8; 7];
      v49 = dat_109673bb0 as u8;
      v51 = dat_109673bb8;
    }
    else {
      v48 = ((dat_109673ba8 as u64) >> 8) as [u8; 7];
      v47 = dat_109673ba8 as u8;
      v46 = ((dat_109673ba0 as u64) >> 8) as [u8; 7];
      v6 = dat_109673ba0 as u8;
      v51 = dat_109673bb8;
      v50 = ((dat_109673bb0 as u64) >> 8) as [u8; 7];
      v49 = dat_109673bb0 as u8;
      if v5 != 0xff {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs275vtTs9oZI_19language_model_core15LanguageModelIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs5yj3heXl1W2_12delta_common(&mut v6,1,&mut Stackffffffffffffffb0,1);
        v29 = SUB158(v25._0_15_,7);
        v28 = SUB157(v25._0_15_,0);
        v31 = v27;
        v30 = v26;
        v7 = v5;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCshdRJxU4jLHg_21delta_model_providers(&mut v6,&mut v7);
      }
    }
    v3._1_7_ = v46;
    v3[0] = v6;
    v3[8] = v47;
    v3._9_7_ = v48;
    v29 = SUB168(v3._0_16_,8);
    v28 = v46;
    v7 = v6;
    v32 = v51;
    v31 = v50;
    v30 = v49;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut [u8; 16];
    if v12 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2[0xd] = s_107e60ef8[0x1f];
    v2[0xe] = s_107e60ef8[0x20];
    v2[0xf] = s_107e60ef8[0x21];
    v2[0] = s_107e60ef8[0x12];
    v2[1] = s_107e60ef8[0x13];
    v2[2] = s_107e60ef8[0x14];
    v2[3] = s_107e60ef8[0x15];
    v2[4] = s_107e60ef8[0x16];
    v2[5] = s_107e60ef8[0x17];
    v2[6] = s_107e60ef8[0x18];
    v2[7] = s_107e60ef8[0x19];
    v2[8] = s_107e60ef8[0x1a];
    v2[9] = s_107e60ef8[0x1b];
    v2[10] = s_107e60ef8[0x1c];
    v2[0xb] = s_107e60ef8[0x1d];
    v2[0xc] = s_107e60ef8[0x1e];
    *v12 = v2._0_16_;
    *(&mut (*v12)[0xd] as *mut u64) = CONCAT53(s_107e60ef8._34_5_,s_107e60ef8._31_3_);
    v46 = 0;
    v6 = 0x15;
    v48 = ((v12 as u64) >> 8) as [u8; 7];
    v47 = SUB81(v12,0);
    v50 = 0;
    v49 = 0x15;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v8,&mut v6);
    v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,v8);
    v48 = SUB167(v8._0_16_,9);
    v47 = SUB161(v8._0_16_,8);
    v46 = SUB167(v8._0_16_,1);
    v6 = SUB161(v8._0_16_,0);
    v50 = ((v33 as u64) >> 8) as [u8; 7];
    v49 = v33 as u8;
    if v13 != 1 { // branch-flip
      v10[0] = 0xff;
      if 0x19 <= v6 {
        v13 = *SUB168(v8._0_16_,8);
        *SUB168(v8._0_16_,8) = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v6 as u64 | 8);
        }
      }
    }
    else {
      v10._0_16_ = v8._0_16_;
      v34 = v33;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut [u8; 16];
    if v12 != core::ptr::null_mut__ {
      *(v12[1] as *mut u16) = 0x334b;
      *v12 = v4;
      v46 = 0;
      v6 = 0x12;
      v48 = ((v12 as u64) >> 8) as [u8; 7];
      v47 = SUB81(v12,0);
      v50 = 0;
      v49 = 0x12;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v9,&mut v6);
      v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v9);
      v48 = SUB157(v35._0_15_,8);
      v47 = SUB151(v35._0_15_,7);
      v46 = SUB157(v35._0_15_,0);
      v6 = v9;
      v50 = v37;
      v49 = v36;
      if v13 != 1 { // branch-flip
        if 0x19 <= v9 {
          v13 = *SUB158(v35._0_15_,7);
          *SUB158(v35._0_15_,7) = v13 + -1;
          LORelease();
          if v13 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v6 as u64 | 8);
          }
        }
        v16 = 0xff;
        v14 = v10[0];
        if v10[0] == 0xff {
          /* kuna: unstructured goto to label_102dd51dc */ panic!("kuna: unstructured goto to label_102dd51dc");
        }
      }
      else {
        v38 = SUB158(v35._0_15_,0);
        v41 = v37;
        v40 = v36;
        v16 = v9;
        v39 = v48;
        if v10[0] == 0xff {
          v14 = 0xff;
          /* kuna: unstructured goto to label_102dd51dc */ panic!("kuna: unstructured goto to label_102dd51dc");
        }
      }
      if v10[0] != 0x19 { // branch-flip
        v46 = SUB167(v10._0_16_,1);
        v6 = SUB161(v10._0_16_,0);
        v48 = SUB167(v10._0_16_,9);
        v47 = SUB161(v10._0_16_,8);
        v50 = ((v34 as u64) >> 8) as [u8; 7];
        v49 = v34 as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v10);
      }
      v42 = CONCAT17(v47,v46);
      v43 = v48;
      v45 = v50;
      v44 = v49;
      v14 = v6;
// label_102dd51dc:
      a0[0x18] = v10._0_8_;
      a0[0x19] = v10._8_8_;
      a0[0x1a] = v34;
      v15 = a1[5];
      v18 = a1[6];
      v19 = a1[7];
      a0[4] = a1[4];
      a0[5] = v15;
      a0[6] = v18;
      a0[7] = v19;
      v15 = a1[8];
      v20 = a1[1];
      v18 = a1[2];
      v19 = a1[3];
      *a0 = *a1;
      a0[1] = v20;
      a0[2] = v18;
      a0[3] = v19;
      *(&mut a0[0x15] as *mut u8) = v17;
      a0[0x17] = CONCAT71(v24,v23);
      *((a0 as i64 + 0xa9) as *mut u64) = v21;
      *((a0 as i64 + 0xb1) as *mut u64) = CONCAT17(v23,v22);
      *(&mut a0[0x1b] as *mut u8) = v14;
      a0[0x1d] = CONCAT71(v45,v44);
      *((a0 as i64 + 0xd9) as *mut u64) = v42;
      *((a0 as i64 + 0xe1) as *mut u64) = CONCAT17(v44,v43);
      *(&mut a0[0x1e] as *mut u8) = v16;
      a0[0x20] = CONCAT71(v41,v40);
      *((a0 as i64 + 0xf1) as *mut u64) = v38;
      *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v40,v39);
      a0[8] = v15;
      a0[9] = 0xffffffffffffffff;
      a0[0xc] = 0xffffffffffffffff;
      a0[0xf] = 0xffffffffffffffff;
      a0[0x12] = 0xffffffffffffffff;
      a0[0x21] = CONCAT71(v28,v7);
      a0[0x22] = v29;
      a0[0x23] = CONCAT71(v31,v30);
      a0[0x24] = v32;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd52b8; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten20into_baseten_request
// Demangled: delta_model_providers::baseten::into_baseten_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten20into_baseten_request(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut [u8; 16]) // return-dupe x2
{
  let mut v1: u64; // x24
  let mut v2: u64; // x25
  let mut v3: i64; // stack - 0x270 | x8 | x9
  let mut v4: *mut u8; // stack - 0x288 | x28
  let mut v5: [u8; 16]; // q0 | stack - 0x150
  let mut v6: u32; // w0
  let mut v7: *mut u8; // stack - 0x148 | x0
  let mut v8: u8; // w8
  let mut v9: u64; // x11 | x12 | x6
  let mut v10: u64; // stack - 0x260 | x26
  let mut v11: u8; // w10 | w28 | w8 | w9
  let mut v12: *mut u8; // x28
  let mut v13: i64; // stack - 0x268 | stack - 0x298 | x0 | x10 | x8
  let mut v14: i64; // stack - 0x270 | stack - 0x290 | x1 | x9
  let mut v15: i64; // stack - 0x280 | x20
  let mut v16: u8; // stack - 0x278 | stack - 0x2a0 | w0 | w8
  let mut v17: u8; // stack - 0x277 | w8
  let mut v18: u8; // stack - 0x276 | w21
  let mut v19: i64; // stack - 0x138 | stack - 0x268 | x20 | x8 | x9
  let mut v20: u64; // stack - 0x260 | x10 | x26
  let mut v21: u64; // d0 | stack - 0x258
  let mut v22: u64; // q0 | stack - 0x250
  let mut v23: u64; // d0 | stack - 0x248
  let mut v24: u64; // q0 | stack - 0x240
  let mut v25: u64; // d0 | stack - 0x238
  let mut v26: u64; // q0 | stack - 0x230
  let mut v27: u64; // d0 | stack - 0x228
  let mut v28: u64; // q0 | stack - 0x220
  let mut v29: u64; // d0 | stack - 0x218
  let mut v30: u64; // q0 | stack - 0x210
  let mut v31: u64; // d0 | stack - 0x208
  let mut v32: u64; // q0 | stack - 0x200
  let mut v33: u64; // d0 | stack - 0x1f8
  let mut v34: u64; // q0 | stack - 0x1f0
  let mut v35: u64; // d1 | stack - 0x1e8
  let mut v36: u64; // q1 | stack - 0x1e0
  let mut v37: u64; // d2 | stack - 0x1d8
  let mut v38: u64; // q2 | stack - 0x1d0
  let mut v39: u64; // d0 | stack - 0x1c8
  let mut v40: u64; // q0 | stack - 0x1c0
  let mut v41: u64; // d1 | stack - 0x1b8
  let mut v42: u64; // q1 | stack - 0x1b0
  let mut v43: u64; // d2 | stack - 0x1a8
  let mut v44: u64; // q2 | stack - 0x1a0
  let mut v45: u64; // d3 | stack - 0x198
  let mut v46: u64; // q3 | stack - 0x190
  let mut v47: u64; // d1 | stack - 0x188
  let mut v48: u64; // q1 | stack - 0x180
  let mut v49: u64; // d2 | stack - 0x178
  let mut v50: u64; // q2 | stack - 0x170
  let mut v51: u64; // d0 | stack - 0x168
  let mut v52: u64; // q0 | stack - 0x160
  let mut v53: u64; // stack - 0x158 | x11
  let mut v54: [u8; 16]; // q1 | stack - 0x138 | stack - 0x140 | stack - 0x268 | x20 | x9
  let mut v55: u64; // d0 | stack - 0x130
  let mut v56: u64; // q0 | stack - 0x128
  let mut v57: u64; // d1 | stack - 0x120
  let mut v58: u64; // q1 | stack - 0x118
  let mut v59: u64; // d0 | stack - 0x110
  let mut v60: u64; // q0 | stack - 0x108
  let mut v61: u64; // d1 | stack - 0x100
  let mut v62: u64; // q1 | stack - 0xf8
  let mut v63: u64; // d0 | stack - 0xf0
  let mut v64: u64; // q0 | stack - 0xe8
  let mut v65: u64; // d1 | stack - 0xe0
  let mut v66: u64; // q1 | stack - 0xd8
  let mut v67: u64; // d0 | stack - 0xd0
  let mut v68: u64; // q0 | stack - 0xc8
  let mut v69: u64; // d1 | stack - 0xc0
  let mut v70: u64; // q1 | stack - 0xb8
  let mut v71: u64; // d0 | stack - 0xb0
  let mut v72: u64; // q0 | stack - 0xa8
  let mut v73: u64; // d1 | stack - 0xa0
  let mut v74: u64; // q1 | stack - 0x98
  let mut v75: u64; // d0 | stack - 0x90
  let mut v76: u64; // q0 | stack - 0x88
  let mut v77: u64; // stack - 0x80 | x10
  
  a2[0xd][1] = 2;
  if *(&mut a2[6][8] as *mut i64) != -1 { // branch-flip
    __RNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible24derive_opaque_session_id(&mut v3,_delta_baseten_session_v1x_session_affinitya_hexadecimal_session_affinity_is_a_valid_HTTP_header_valuegpt_6_1_solgpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_,0x18,*(a2[7] as *mut u64),*(&mut a2[7][8] as *mut u64));
    v10 = v20;
    if 0x20 <= v20 {
      if (v20 != 0x20 && (*((v19 + 0x20) as *mut u8) <= 0xbf)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__self_is_char_boundary_new_len__,0x30,0x1096741c0);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x30); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v10 = 0x20;
    }
    v13 = v19;
    v14 = v3;
  }
  else {
    v14 = -1;
  }
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE10retain_mutNCNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible26rewrite_compaction_content0EB2c_(&mut a2[2]);
  v1 = *((a1 as i64 + 0x28) as *mut u64);
  v2 = *((a1 as i64 + 0x30) as *mut u64);
  __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten17reasoning_profile(&mut v4,v1,v2);
  if v18 != 2 { // branch-flip
    if *(a2[0xb] as *mut i64) != -1 { // branch-flip
      v6 = __RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(*(&mut a2[0xb][8] as *mut u64),*(a2[0xc] as *mut u64));
      if (v6 ^ 0xffffffff) & 0xff == 0 {
        /* kuna: unstructured goto to label_102dd53c8 */ panic!("kuna: unstructured goto to label_102dd53c8");
      }
      loop {
        if v15 == 0 {
          /* kuna: unstructured goto to label_102dd53c8 */ panic!("kuna: unstructured goto to label_102dd53c8");
        }
        v12 = &mut v4[1];
        v11 = *v4;
        v15 -= 1;
        v4 = v12;
        if !(v11 as u32 != v6 & 0xff) {
          break;
        }
      }
      v11 = a2[0xd][0];
      v8 = v11 | v17 ^ 1;
      v16 = v6 as u8;
    }
    else {
// label_102dd53c8:
      v11 = a2[0xd][0];
      v8 = v11 | v17 ^ 1;
    }
    if v8 & 1 == 0 {
      v16 = 0;
    }
    if v18 & 1 == 0 {
      v11 = 2;
    }
  }
  else {
    v11 = 2;
    v16 = 0xff;
  }
  v71 = *(a2[10] as *mut u64);
  v72 = *(&mut a2[10][8] as *mut u64);
  v73 = *(a2[0xb] as *mut u64);
  v74 = *(&mut a2[0xb][8] as *mut u64);
  v75 = *(a2[0xc] as *mut u64);
  v76 = *(&mut a2[0xc][8] as *mut u64);
  v77 = *(a2[0xd] as *mut u64);
  v63 = *(a2[6] as *mut u64);
  v64 = *(&mut a2[6][8] as *mut u64);
  v65 = *(a2[7] as *mut u64);
  v66 = *(&mut a2[7][8] as *mut u64);
  v67 = *(a2[8] as *mut u64);
  v68 = *(&mut a2[8][8] as *mut u64);
  v69 = *(a2[9] as *mut u64);
  v70 = *(&mut a2[9][8] as *mut u64);
  v55 = *(a2[2] as *mut u64);
  v56 = *(&mut a2[2][8] as *mut u64);
  v57 = *(a2[3] as *mut u64);
  v58 = *(&mut a2[3][8] as *mut u64);
  v59 = *(a2[4] as *mut u64);
  v60 = *(&mut a2[4][8] as *mut u64);
  v61 = *(a2[5] as *mut u64);
  v62 = *(&mut a2[5][8] as *mut u64);
  v5._0_16_ = *a2;
  v54._0_16_ = a2[1];
  v9 = *((a1 as i64 + 0x18) as *mut u64);
  if 0x40000 <= v9 {
    v9 = 0x40000;
  }
  if *((a1 as i64 + 0x10) as *mut i32) == 0 {
    v9 = 0x1000;
  }
  __RNvNtCs6bkl8SmslFi_7open_ai10completion12into_open_ai(&mut v3,v5,v1,v2,1,0,1,v9,1,v16);
  if v3 != 2 {
    *(&mut a0[3][8] as *mut u64) = v25;
    *(a0[4] as *mut u64) = v26;
    *(&mut a0[4][8] as *mut u64) = v27;
    *(a0[5] as *mut u64) = v28;
    *(&mut a0[5][8] as *mut u64) = v29;
    *(a0[6] as *mut u64) = v30;
    *(&mut a0[6][8] as *mut u64) = v31;
    *(a0[7] as *mut u64) = v32;
    *(&mut a0[1][8] as *mut u64) = v21;
    *(a0[2] as *mut u64) = v22;
    *(&mut a0[2][8] as *mut u64) = v23;
    *(a0[3] as *mut u64) = v24;
    *(&mut a0[9][8] as *mut u64) = v37;
    *(a0[10] as *mut u64) = v38;
    *(&mut a0[8][8] as *mut u64) = v35;
    *(a0[9] as *mut u64) = v36;
    *(&mut a0[7][8] as *mut u64) = v33;
    *(a0[8] as *mut u64) = v34;
    *(&mut a0[0xd][8] as *mut u64) = v45;
    *(a0[0xe] as *mut u64) = v46;
    *(&mut a0[0xc][8] as *mut u64) = v43;
    *(a0[0xd] as *mut u64) = v44;
    *(&mut a0[0xb][8] as *mut u64) = v41;
    *(a0[0xc] as *mut u64) = v42;
    *(&mut a0[10][8] as *mut u64) = v39;
    *(a0[0xb] as *mut u64) = v40;
    *(&mut a0[0x10][8] as *mut u64) = v51;
    *(a0[0x11] as *mut u64) = v52;
    *(&mut a0[0xf][8] as *mut u64) = v49;
    *(a0[0x10] as *mut u64) = v50;
    *(&mut a0[0xe][8] as *mut u64) = v47;
    *(a0[0xf] as *mut u64) = v48;
    *(&mut (*a0)[8] as *mut i64) = v19;
    *(a0[1] as *mut u64) = v20;
    *(&mut a0[0x11][8] as *mut u64) = v53;
    *(a0[0x12] as *mut i64) = v14;
    *(&mut a0[0x12][8] as *mut i64) = v13;
    *(a0[0x13] as *mut u64) = v10;
    *(*a0 as *mut i64) = v3;
    a0[0x13][8] = v11;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,1) as *mut u8;
  if v7 != core::ptr::null_mut__ {
    *(v7 as *mut u64) = s_107e60f2d._11_8_;
    *(&mut v7[8] as *mut u64) = s_107e60f2d._19_8_;
    *(&mut v7[0x10] as *mut [u8; 16]) = s_107e60f2d._27_16_;
    *(&mut v7[0x20] as *mut [u8; 16]) = s_107e60f2d._43_16_;
    v5._8_8_ = v7 as u64;
    v5._0_8_ = 0x30;
    v54._8_8_ = v19;
    v54._0_8_ = 0x30;
    *(a0[1] as *mut u64) = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCshdRJxU4jLHg_21delta_model_providers(v5);
    *a0 = dat_107e2ff90;
    if 0xfffffffffffffffe <= ((v14 - 1) as u64) {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v14,1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x30);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd55f0; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten24session_affinity_headers
// Demangled: delta_model_providers::baseten::session_affinity_headers
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7baseten24session_affinity_headers(mut a0: *mut u8, mut a1: i64)
{
  let mut v1: u8; // w10
  let mut v2: [u8; 16]; // stack - 0xd0
  let mut v3: [u8; 16]; // q3 | stack - 0x80 | stack - 0xd0
  let mut v4: u8; // stack - 0x31
  let mut v5: [u8; 16]; // q1 | stack - 0x60
  let mut v6: *mut [u8; 16]; // stack - 0xc8 | x0 | x19
  let mut v7: i64; // ram 0x1099fcbc0 | tmp_ldxn | x1 | x20 | x8
  let mut v8: *mut u8; // x9
  let mut v9: *mut u8; // x0 | x21 | x9
  let mut v10: u64; // stack - 0xb8
  let mut v11: [u8; 16]; // q1 | stack - 0x60 | stack - 0xb0
  let mut v12: [u8; 16]; // q0 | stack - 0x50 | stack - 0xa0
  let mut v13: i64; // stack - 0x90 | x8
  let mut v14: [u8; 16]; // q2 | stack - 0x70 | stack - 0xc0
  let mut v15: [u8; 16]; // q0 | stack - 0x50
  let mut v16: u8; // stack - 0x40
  let mut v17: [u8; 7]; // stack - 0x3f
  let mut v19: [u8; 16]; // stack - 0xc0
  
  v7 = dat_1099fcbc0;
  if a0 != core::ptr::null_mut__ { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v6 != core::ptr::null_mut__ {
      __RNvMs_NtNtCsfEQ4U5E6tFz_4http6header4nameNtB4_10HeaderName11from_static(v3,_x_session_affinitya_hexadecimal_session_affinity_is_a_valid_HTTP_header_valuegpt_6_1_solgpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_,0x12);
      if a1 != 0 {
        v7 = a1;
        v9 = a0;
        loop {
          v8 = &mut v9[1];
          v1 = *v9;
          if 0x1f < v1 {
            if v1 != 0x7f {
              /* kuna: unstructured goto to label_102dd5654 */ panic!("kuna: unstructured goto to label_102dd5654");
            }
// label_102dd5670:
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_hexadecimal_session_affinity_is_a_valid_HTTP_header_valuegpt_6_1_solgpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_,0x3b,&mut v4,0x109673f78,0x1096741d8);
            break;
          }
          if v1 != 9 {
            /* kuna: unstructured goto to label_102dd5670 */ panic!("kuna: unstructured goto to label_102dd5670");
          }
// label_102dd5654:
          v7 -= 1;
          v9 = v8;
          if !(v7 != 0) {
            break;
          }
        }
      }
      __RNvMNtCs4z3ic4TTpvl_5bytes5bytesNtB2_5Bytes15copy_from_slice(v5,a0,a1);
      v16 = 0;
      v11._0_16_ = v5._0_16_;
      v12._0_16_ = v15._0_16_;
      v13 = (v17 as u64) << 8;
      v6[2] = v5._0_16_;
      v6[3] = v15._0_16_;
      *(v6[4] as *mut i64) = v13;
      *v6 = v3._0_16_;
      v6[1] = v14._0_16_;
      v2 = CONCAT88(v6,1);
      v10 = SUB168(v14._0_16_,8);
      v19 = CONCAT88(v10,1);
      __RNvMs_Cscl3pExGUeai_11http_clientNtB4_13CustomHeaders3new(&mut v2);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  else {
    dat_1099fcbc0 += 1;
    if 0 <= v7 {
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x102dd5730) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd5730; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai18open_ai_model_list
// Demangled: delta_model_providers::open_ai::open_ai_model_list
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai18open_ai_model_list(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x81 | stack - 0x87 | stack - 0x88 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | w8
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x81 | stack - 0x87 | stack - 0x88 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | w8
  let mut v3: [u8; 16]; // q0 | stack - 0x81 | stack - 0x87 | stack - 0x88 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | w8
  let mut v4: [u8; 16]; // q0 | stack - 0x81 | stack - 0x87 | stack - 0x88 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | stack - 0xd0 | w8
  let mut v5: [u8; 16]; // q0 | stack - 0x81 | stack - 0x87 | stack - 0x88 | stack - 0x8f | stack - 0x90 | stack - 0xaf | stack - 0xb0 | w26
  let mut v6: *mut i64; // x8
  let mut v7: u8; // stack - 0x150 | stack - 0xb0 | w25 | w8
  let mut v8: u8; // stack - 0x110 | stack - 0x150 | stack - 0x90 | stack - 0xb0 | w25 | w26 | w27 | w8
  let mut v9: *mut u64; // stack - 0x178 | x0 | x20 | x21
  let mut v10: u8; // stack - 0x150 | stack - 0x90 | stack - 0xb0 | w25 | w26 | w8
  let mut v11: u8; // stack - 0x90 | stack - 0xb0 | stack - 0xd0 | w26 | w8
  let mut v12: *mut u8; // stack - 0xa8 | x0
  let mut v13: i64; // tmp_ldxn | x0 | x8
  let mut v14: *mut u32; // x0 | x21
  let mut v15: *mut u32; // x0 | x22
  let mut v16: *mut u16; // x0 | x23
  let mut v17: *mut u32; // x0
  let mut v18: u64; // d0 | q0 | stack - 0xb0 | x8
  let mut v19: *mut u64; // stack - 0x178 | x21
  let mut v20: u8; // stack - 0x150 | stack - 0x90 | stack - 0xb0 | w25 | w8
  let mut v21: u8; // stack - 0x150 | stack - 0x90 | stack - 0xb0 | stack - 0xd0 | w25 | w26 | w8
  let mut v22: u8; // stack - 0x110 | stack - 0x90 | stack - 0xb0 | w26 | w27 | w8
  let mut v23: u64; // d0 | d1
  let mut v24: u64; // q0 | q1
  let mut v25: u64; // q1
  let mut v26: u64; // d0 | stack - 0x170
  let mut v27: [u8; 7]; // stack - 0x168
  let mut v28: u8; // stack - 0x140 | stack - 0x161 | stack - 0x80 | stack - 0xa0 | w8
  let mut v29: [u8; 7]; // stack - 0x13f | stack - 0x160 | stack - 0x9f | x8
  let mut v30: [u8; 7]; // stack - 0x14f | stack - 0xaf
  let mut v31: *mut i64; // q0 | stack - 0x148 | stack - 0xa8 | x8
  let mut v32: u8; // stack - 0x140 | stack - 0x161 | stack - 0xa0
  let mut v33: [u8; 7]; // stack - 0x13f | stack - 0x160 | stack - 0x9f
  let mut v34: u64; // q1 | stack - 0x138 | stack - 0x98
  let mut v35: u64; // d0 | stack - 0x130 | stack - 0x170
  let mut v36: [u8; 7]; // stack - 0x128 | stack - 0x168
  let mut v37: u8; // stack - 0x121 | stack - 0x161 | stack - 0xa0 | w8
  let mut v38: [u8; 7]; // stack - 0x120 | stack - 0x160 | stack - 0x9f | x8
  let mut v39: u64; // stack - 0x100 | stack - 0xa0 | x8 | x9
  let mut v40: u64; // d0 | stack - 0xf0
  let mut v41: [u8; 7]; // stack - 0x81 | stack - 0x87 | stack - 0xe8
  let mut v42: u8; // stack - 0x80 | stack - 0xa0 | stack - 0xc0 | stack - 0xe1
  let mut v43: [u8; 7]; // stack - 0xbf | stack - 0xe0
  let mut v44: [u8; 7]; // stack - 0x8f | stack - 0xaf | stack - 0xcf
  let mut v45: *mut i64; // stack - 0xc8 | x8
  let mut v46: u8; // stack - 0x80 | stack - 0xc0
  let mut v47: [u8; 7]; // stack - 0xbf
  let mut v48: [u8; 7]; // stack - 0x14f | stack - 0x8f | stack - 0xaf
  let mut v49: *mut i64; // q0 | stack - 0x148 | stack - 0xa8 | x8
  let mut v50: u8; // stack - 0x140 | stack - 0x161 | stack - 0x80 | stack - 0xa0 | stack - 0xe1 | w8
  let mut v51: [u8; 7]; // stack - 0x13f | stack - 0x160 | stack - 0x9f | x8
  let mut v52: u64; // stack - 0x98
  let mut v53: [u8; 7]; // stack - 0x8f | stack - 0xaf
  let mut v54: u8; // stack - 0x88
  let mut v55: [u8; 6]; // stack - 0x87
  let mut v56: u8; // stack - 0x81 | stack - 0xa0
  let mut v57: u8; // stack - 0x140 | stack - 0x80 | stack - 0xa0 | stack - 0xe1
  let mut v58: [u8; 6]; // stack - 0x7f
  let mut v59: u8; // stack - 0x79
  
  v9 = a1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
  if v12 != core::ptr::null_mut__ { // branch-flip
    v12[7] = b'-';
    v12[8] = b's';
    v12[9] = b'o';
    v12[10] = b'l';
    *(v12 as *mut u64) = s_107e60f2d._160_8_;
    v48 = 0;
    v8 = 0xb;
    v49 = v12 as *mut i64;
    v51 = 0;
    v50 = 0xb;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v7,&mut v8);
    v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(a1,&mut v7);
    v49 = v31;
    v48 = v30;
    v8 = v7;
    v51 = v33;
    v50 = v32;
    if v13 != 1 { // branch-flip
      v10 = 0xff;
      if 0x19 <= v7 {
        v13 = *v31;
        *v31 = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v8 as u64 | 8);
        }
      }
    }
    else {
      v56 = ((v31 as u64) >> 0x38) as u8;
      v55 = ((v31 as u64) >> 8) as [u8; 6];
      v54 = SUB81(v31,0);
      v53._0_7_ = v30 as [u8; 7];
      v10 = v7;
      v59 = ((v33 as [u8; 7]) >> 0x30) as u8;
      v58 = v33 as [u8; 6];
      v57 = v32;
    }
    v19 = v9;
    if v10 != 0xff { // branch-flip
      v26 = CONCAT17(v54,v53._0_7_);
      v27 = CONCAT16(v56,v55);
      v29 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
      v28 = v57;
      v20 = v10;
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
      if v12 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102dd5e44 */ panic!("kuna: unstructured goto to label_102dd5e44");
      }
      v12[7] = b'-';
      v12[8] = b's';
      v12[9] = b'o';
      v12[10] = b'l';
      *(v12 as *mut u64) = s_107e60b3d._12_8_;
      v48 = 0;
      v8 = 0xb;
      v49 = v12 as *mut i64;
      v51 = 0;
      v50 = 0xb;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v7,&mut v8);
      v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(v19,&mut v7);
      v49 = v31;
      v48 = v30;
      v8 = v7;
      v51 = v33;
      v50 = v32;
      if v13 != 1 { // branch-flip
        if 0x19 <= v7 {
          v13 = *v31;
          *v31 = v13 + -1;
          LORelease();
          if v13 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v8 as u64 | 8);
          }
        }
        v20 = 0xff;
      }
      else {
        v27 = ((v31 as u64) >> 8) as [u8; 7];
        v26 = CONCAT17(v31 as u8,v30);
        v28 = v32;
        v29 = v33;
        v20 = v7;
      }
      if v10 != 0xff {
        if 0x19 <= v10 {
          v6 = CONCAT17(v56,CONCAT61(v55,v54)) as *mut i64;
          v13 = *v6;
          *v6 = v13 + -1;
          LORelease();
          if v13 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v10 as u64 | 8);
          }
        }
      }
    }
    v49 = SUB168(dat_109673ba0,8);
    v48 = SUB167(dat_109673ba0,1);
    v8 = SUB161(dat_109673ba0,0);
    v52 = SUB168(dat_109673bb0,8);
    v51 = SUB167(dat_109673bb0,1);
    v50 = SUB161(dat_109673bb0,0);
    v30 = 0x1096741;
    v7 = 0xf0;
    v31 = 0x109674200 as *mut i64;
    v33 = ((&mut v9 as u64) >> 8) as [u8; 7];
    v32 = SUB81(&mut v9,0);
    __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB1N_4iter6traits7collect6ExtendTBP_uEE6extendINtNtNtB3a_8adapters3map3MapINtNtB40_10filter_map9FilterMapINtNtNtB1N_5slice4iter4IterReENCNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai18open_ai_model_lists0_0ENCINvXs8_NtB9_3setINtB6J_7HashSetBP_B1I_EIB34_BP_E6extendB4n_E0EEB5s_(&mut v8,&mut v7);
    v31 = v49;
    v30 = v48;
    v7 = v8;
    v34 = v52;
    v33 = v51;
    v32 = v50;
    if v20 == 0xff {
      v19 = v9;
      if a1[2] != 0 {
        v13 = a1[1];
        if *((v13 + 0x138) as *mut u8) != 0x19 { // branch-flip
          v18 = *((v13 + 0x138) as *mut u64);
          v49 = *((v13 + 0x140) as *mut *mut i64);
          v48 = ((v18 as u64) >> 8) as [u8; 7];
          v8 = v18 as u8;
          v51 = ((*((v13 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
          v50 = *((v13 + 0x148) as *mut u64) as u8;
        }
        else {
          __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,(v13 + 0x138) as *mut u64);
        }
        v36 = ((v49 as u64) >> 8) as [u8; 7];
        v35 = CONCAT17(v49 as u8,v48);
        v37 = v50;
        v38 = v51;
        v20 = v8;
        /* kuna: unstructured goto to label_102dd5958 */ panic!("kuna: unstructured goto to label_102dd5958");
      }
      v20 = 0xff;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
      v21 = 0xff;
      if v12 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102dd5c14 */ panic!("kuna: unstructured goto to label_102dd5c14");
      }
// label_102dd5974:
      v12[8] = b'l';
      v12[9] = b'u';
      v12[10] = b'n';
      v12[0xb] = b'a';
      *(v12 as *mut u64) = s_107e60f2d._171_8_;
      v48 = 0;
      v8 = 0xc;
      v51 = 0;
      v50 = 0xc;
      v49 = v12 as *mut i64;
      __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v10,&mut v8);
      v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(v19,&mut v10);
      v1._1_7_ = v53._0_7_;
      v1[0] = v10;
      v1[8] = v54;
      v1._9_6_ = v55;
      v1[0xf] = v56;
      v49 = SUB168(v1._0_16_,8);
      v48 = v53._0_7_;
      v8 = v10;
      v51 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
      v50 = v57;
      if v13 != 1 { // branch-flip
        v2[0] = 0xff;
        if 0x19 <= v10 {
          v13 = *v49;
          *v49 = v13 + -1;
          LORelease();
          if v13 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v8 as u64 | 8);
          }
        }
      }
      else {
        v2._1_7_ = v53._0_7_;
        v2[0] = v10;
        v2[8] = v54;
        v2._9_6_ = v55;
        v2[0xf] = v56;
        v39 = CONCAT17(v59,CONCAT61(v58,v57));
      }
      v19 = v9;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
      if v12 != core::ptr::null_mut__ {
        v12[7] = b's';
        v12[8] = b't';
        v12[9] = b'r';
        v12[10] = b'a';
        *(v12 as *mut u64) = s_107e60b3d._292_8_;
        v48 = 0;
        v8 = 0xb;
        v49 = v12 as *mut i64;
        v51 = 0;
        v50 = 0xb;
        __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v10,&mut v8);
        v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(v19,&mut v10);
        v3._1_7_ = v53._0_7_;
        v3[0] = v10;
        v3[8] = v54;
        v3._9_6_ = v55;
        v3[0xf] = v56;
        v49 = SUB168(v3._0_16_,8);
        v48 = v53._0_7_;
        v8 = v10;
        v51 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
        v50 = v57;
        if v13 != 1 { // branch-flip
          v11 = 0xff;
          if 0x19 <= v10 {
            v13 = *v49;
            *v49 = v13 + -1;
            LORelease();
            if v13 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v8 as u64 | 8);
            }
          }
        }
        else {
          v4._1_7_ = v53._0_7_;
          v4[0] = v10;
          v4[8] = v54;
          v4._9_6_ = v55;
          v4[0xf] = v56;
          v45 = SUB168(v4._0_16_,8);
          v44 = v53._0_7_;
          v11 = v10;
          v47 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
          v46 = v57;
        }
        v19 = v9;
        if v11 != 0xff {
          v41._0_7_ = ((v45 as u64) >> 8) as [u8; 7];
          v40 = CONCAT17(v45 as u8,v44);
          v43 = v47;
          v42 = v46;
          v21 = v11;
          /* kuna: unstructured goto to label_102dd5c8c */ panic!("kuna: unstructured goto to label_102dd5c8c");
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u8;
        if v12 != core::ptr::null_mut__ {
          v12[7] = b'-';
          v12[8] = b's';
          v12[9] = b'o';
          v12[10] = b'l';
          *(v12 as *mut u64) = s_107e60b3d._12_8_;
          v48 = 0;
          v8 = 0xb;
          v49 = v12 as *mut i64;
          v51 = 0;
          v50 = 0xb;
          __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v10,&mut v8);
          v13 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE12get_index_ofBO_ECshdRJxU4jLHg_21delta_model_providers(v19,&mut v10);
          v5._1_7_ = v53._0_7_;
          v5[0] = v10;
          v5[8] = v54;
          v5._9_6_ = v55;
          v5[0xf] = v56;
          v49 = SUB168(v5._0_16_,8);
          v48 = v53._0_7_;
          v8 = v10;
          v51 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
          v50 = v57;
          if v13 != 1 {
            /* kuna: unstructured goto to label_102dd5c20 */ panic!("kuna: unstructured goto to label_102dd5c20");
          }
          v40 = CONCAT17(v54,v53._0_7_);
          v41[6] = v56;
          v41._0_6_ = v55;
          v43 = (CONCAT17(v59,CONCAT61(v58,v57)) >> 8) as [u8; 7];
          v42 = v57;
          v21 = v10;
          v22 = v10;
          /* kuna: unstructured goto to label_102dd5c5c */ panic!("kuna: unstructured goto to label_102dd5c5c");
        }
      }
      /* kuna: unstructured goto to label_102dd5e44 */ panic!("kuna: unstructured goto to label_102dd5e44");
    }
    v36 = v27;
    v35 = v26;
    v37 = v28;
    v38 = v29;
// label_102dd5958:
    v19 = v9;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u8;
    v21 = v20;
    if v12 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102dd5974 */ panic!("kuna: unstructured goto to label_102dd5974");
    }
// label_102dd5c14:
    v20 = v21;
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc);
// label_102dd5c20:
    if 0x19 <= v8 {
      v13 = *v49;
      *v49 = v13 + -1;
      LORelease();
      if v13 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v8 as u64 | 8);
      }
    }
    v21 = 0xff;
    v22 = 0xff;
// label_102dd5c5c:
    if v11 != 0xff {
      v21 = v22;
      if 0x19 <= v11 {
        v13 = *v45;
        *v45 = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v11 as u64 | 8);
        }
      }
    }
// label_102dd5c8c:
    if v2[0] != 0xff { // branch-flip
      if v2[0] != 0x19 { // branch-flip
        v48 = SUB167(v2._0_16_,1);
        v49 = v2._8_8_ as *mut i64;
        v51 = ((v39 as u64) >> 8) as [u8; 7];
        v50 = v39 as u8;
        v8 = v2[0];
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v8,v2);
      }
      v55 = ((v49 as u64) >> 0x10) as [u8; 6];
      v54 = ((v49 as u64) >> 8) as u8;
      v53[6] = v49 as u8;
      v53._0_6_ = ((v48 as [u8; 7]) >> 8) as [u8; 6];
      v10 = v48 as u8;
      v58 = ((v51 as [u8; 7]) >> 8) as [u8; 6];
      v57 = v51 as u8;
      v56 = v50;
      v22 = v8;
    }
    else {
      v22 = 0xff;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v14 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102dd5e50 */ panic!("kuna: unstructured goto to label_102dd5e50");
    }
    *(&mut v14[1] as *mut u16) = 0x6d75;
    *v14 = 0x6964656d;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v15 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102dd5e50 */ panic!("kuna: unstructured goto to label_102dd5e50");
    }
    *(&mut v15[1] as *mut u16) = 0x6d75;
    *v15 = 0x6964656d;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
    if v16 != core::ptr::null_mut__ {
      *(&mut v16[1] as *mut u8) = 0x77;
      *v16 = 0x6f6c;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
      if v17 != core::ptr::null_mut__ {
        *v17 = 0x68676968;
        v18 = a1[5];
        v23 = a1[6];
        v24 = a1[7];
        a0[4] = a1[4];
        a0[5] = v18;
        a0[6] = v23;
        a0[7] = v24;
        v18 = a1[8];
        v25 = a1[1];
        v23 = a1[2];
        v24 = a1[3];
        *a0 = *a1;
        a0[1] = v25;
        a0[2] = v23;
        a0[3] = v24;
        *(&mut a0[0x15] as *mut u8) = v20;
        *((a0 as i64 + 0xa9) as *mut u64) = v35;
        *((a0 as i64 + 0xb1) as *mut u64) = CONCAT17(v37,v36);
        a0[0x17] = CONCAT71(v38,v37);
        a0[0x1a] = v39;
        a0[0x18] = v2._0_8_;
        a0[0x19] = v2._8_8_;
        *(&mut a0[0x1b] as *mut u8) = v22;
        a0[0x1d] = CONCAT62(v58,CONCAT11(v57,v56));
        *((a0 as i64 + 0xd9) as *mut u64) = CONCAT71(v53._0_7_,v10);
        *((a0 as i64 + 0xe1) as *mut u64) = CONCAT17(v56,CONCAT61(v55,v54));
        *(&mut a0[0x1e] as *mut u8) = v21;
        a0[0x20] = CONCAT71(v43,v42);
        *((a0 as i64 + 0xf1) as *mut u64) = v40;
        *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v42,v41._0_7_);
        a0[8] = v18;
        a0[9] = 6;
        a0[10] = v14 as u64;
        a0[0xb] = 6;
        a0[0xc] = 6;
        a0[0xd] = v15 as u64;
        a0[0xe] = dat_107e60710;
        a0[0xf] = dat_107e60718;
        a0[0x10] = v16 as u64;
        a0[0x11] = dat_107e60720;
        a0[0x12] = dat_107e60728;
        a0[0x13] = v17 as u64;
        a0[0x14] = 4;
        a0[0x21] = CONCAT71(v30,v7);
        a0[0x22] = v31 as u64;
        a0[0x23] = CONCAT71(v33,v32);
        a0[0x24] = v34;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
// label_102dd5e44:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
// label_102dd5e50:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd5e74; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai21into_response_request
// Demangled: delta_model_providers::open_ai::into_response_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai21into_response_request(mut a0: *mut [u8; 16], mut a1: *mut u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64) // return-dupe x2, ternary
{
  let mut v1: u8; // w12
  let mut v2: [u8; 16]; // q1 | ram 0x107e6101b | ram 0x107e6101c | ram 0x107e6101d | ram 0x107e6101e | ram 0x107e6101f | ram 0x107e61020 | ram 0x107e61021 | ram 0x107e61022 | ram 0x107e61023 | ram 0x107e61024 | ram 0x107e61025 | ram 0x107e61026 | ram 0x107e61027 | ram 0x107e61028 | ram 0x107e61029 | ram 0x107e6102a
  let mut v3: [u8; 16]; // q0 | ram 0x107e6102a | ram 0x107e6102b | ram 0x107e6102c | ram 0x107e6102d | ram 0x107e6102e | ram 0x107e6102f | ram 0x107e61030 | ram 0x107e61031 | ram 0x107e61032 | ram 0x107e61033 | ram 0x107e61034 | ram 0x107e61035 | ram 0x107e61036 | ram 0x107e61037 | ram 0x107e61038 | ram 0x107e61039
  let mut v4: [u8; 16]; // q0 | ram 0x109673e30 | stack - 0x70 | w8 | x8
  let mut v5: i64; // stack - 0x1d0 | x8
  let mut v6: u64; // stack - 0x50
  let mut v7: i64; // tmp_ldxn | x10 | x12 | x13 | x8
  let mut v8: *mut u8; // x1 | x10 | x12
  let mut v9: u64; // x2
  let mut v10: u8; // w15 | w7
  let mut v11: u64; // x8
  let mut v12: *mut u8; // x11 | x14 | x8
  let mut v13: *mut u8; // x11 | x14 | x8
  let mut v14: u64; // x10
  let mut v15: i64; // x10 | x11 | x12 | x13
  let mut v16: u64; // stack - 0x1c8 | x20
  let mut v17: u64; // ram 0x109673e40 | stack - 0x60 | x10
  let mut v18: *mut u8; // stack - 0x48 | x0
  let mut v19: u64; // stack - 0x40
  let mut v20: u64; // stack - 0x1c8 | stack - 0x38 | x20
  
  v11 = *a1;
  if (v11 as i64) <= 2 {
    if v11 == 0 {
      v12 = __x02_x03_x04_x05_x06_x02_x03_x04_x05_;
      v10 = 0x2;
      v9 = 0xb;
      v8 = _gpt_5_6_soloffBasetenOpenAI_returned_an_invalid_response_The_custom_provider_returned_an_invalid_response_chatgpt_comOpenAICustom_provider_is_not_configuredSettings_account_was_detachedCustom_provider_is_no_longer_configuredhttps___generativelanguage_googleapis_comGoogle_AIopenaigpt_6_astra_;
      v7 = 5;
      /* kuna: unstructured goto to label_102dd5fa4 */ panic!("kuna: unstructured goto to label_102dd5fa4");
    }
    v9 = 0xd;
    v8 = _gpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_;
    if v11 != 1 {
      v9 = 0xc;
      v8 = _gpt_5_6_lunagpt_5_6_terragpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_;
    }
// label_102dd5f28:
    v14 = a1[1];
    v10 = 0x3;
    /* kuna: unstructured goto to label_102dd5f30 */ panic!("kuna: unstructured goto to label_102dd5f30");
  }
  if (v11 as i64) <= 4 {
    v8 = if v11 != 3 { _gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_ } else { _gpt_5_5gpt_5_4gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_ }; // branch-flip
    v9 = 7;
    /* kuna: unstructured goto to label_102dd5f28 */ panic!("kuna: unstructured goto to label_102dd5f28");
  }
  if v11 == 5 {
    v8 = _gpt_5_4_miniDelta_couldn_t_prepare_this_request_for_OpenAI_unknowndelta_model_providers::open_aiapi_openai_com_;
    v9 = 0xc;
    /* kuna: unstructured goto to label_102dd5f28 */ panic!("kuna: unstructured goto to label_102dd5f28");
  }
  v14 = a1[1];
  v8 = *((v14 + 8) as *mut *mut u8);
  v9 = *((v14 + 0x10) as *mut u64);
  v10 = *((v14 + 0x52) as *mut u8);
  if 0xfe <= ((v10 - 1) as u8) {
    v7 = *((v14 + 0x40) as *mut i64);
    v15 = v7;
    v12 = *((v14 + 0x38) as *mut *mut u8);
    loop {
      v13 = *((v14 + 0x38) as *mut *mut u8);
      if v15 == 0 {
        /* kuna: unstructured goto to label_102dd6038 */ panic!("kuna: unstructured goto to label_102dd6038");
      }
      v13 = &mut v12[1];
      v10 = *v12;
      v15 -= 1;
      v12 = v13;
      if !(v10 != 0x3) {
        break;
      }
    }
    v10 = 0x3;
  }
  /* kuna: unstructured goto to label_102dd5fa0 */ panic!("kuna: unstructured goto to label_102dd5fa0");
  loop {
    v12 = &mut v13[1];
    v10 = *v13;
    v7 -= 1;
    v13 = v12;
    if v10 != b'\0' {
      break;
    }
// label_102dd6038:
    if v7 == 0 {
      v10 = 0xff;
      break;
    }
  }
// label_102dd5f30:
  if v11 <= 2 {
    v12 = __x02_x03_x04_x05_x06_x02_x03_x04_x05_;
    v7 = 5;
    /* kuna: unstructured goto to label_102dd5fa4 */ panic!("kuna: unstructured goto to label_102dd5fa4");
  }
  if v11 - 3 <= 2 {
    v12 = __x02_x03_x04_x05_;
    v7 = 4;
    /* kuna: unstructured goto to label_102dd5fa4 */ panic!("kuna: unstructured goto to label_102dd5fa4");
  }
// label_102dd5fa0:
  v12 = *((v14 + 0x38) as *mut *mut u8);
  v7 = *((v14 + 0x40) as *mut i64);
// label_102dd5fa4:
  loop {
    v15 = v7;
    if v15 == 0 {
      break;
    }
    v13 = &mut v12[1];
    v1 = *v12;
    v12 = v13;
    v7 = v15 + -1;
    if !(v1 != b'\0') {
      break;
    }
  }
  v4._0_16_ = dat_109673e30;
  v17 = dat_109673e40;
  __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&mut v5,a2,v8,v9,1,1,0,a7,v10,v15 != 0,v4);
  if v5 != 2 {
    memcpy(a0,&mut v5,0x160);
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2f,1) as *mut u8;
  if v18 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v2[0xf] = s_107e60f2d[0xfd];
  v2[0] = s_107e60f2d[0xee];
  v2[1] = s_107e60f2d[0xef];
  v2[2] = s_107e60f2d[0xf0];
  v2[3] = s_107e60f2d[0xf1];
  v2[4] = s_107e60f2d[0xf2];
  v2[5] = s_107e60f2d[0xf3];
  v2[6] = s_107e60f2d[0xf4];
  v2[7] = s_107e60f2d[0xf5];
  v2[8] = s_107e60f2d[0xf6];
  v2[9] = s_107e60f2d[0xf7];
  v2[10] = s_107e60f2d[0xf8];
  v2[0xb] = s_107e60f2d[0xf9];
  v2[0xc] = s_107e60f2d[0xfa];
  v2[0xd] = s_107e60f2d[0xfb];
  v2[0xe] = s_107e60f2d[0xfc];
  *(v18 as *mut u64) = s_107e60f2d._222_8_;
  *(&mut v18[8] as *mut u64) = s_107e60f2d._230_8_;
  *(&mut v18[0x10] as *mut [u8; 16]) = v2._0_16_;
  v3[1] = s_107e60f2d[0xfe];
  v3[2] = s_107e60f2d[0xff];
  v3[3] = s_107e60f2d[0x100];
  v3[4] = s_107e60f2d[0x101];
  v3[5] = s_107e60f2d[0x102];
  v3[6] = s_107e60f2d[0x103];
  v3[7] = s_107e60f2d[0x104];
  v3[8] = s_107e60f2d[0x105];
  v3[9] = s_107e60f2d[0x106];
  v3[10] = s_107e60f2d[0x107];
  v3[0xb] = s_107e60f2d[0x108];
  v3[0xc] = s_107e60f2d[0x109];
  v3[0xd] = s_107e60f2d[0x10a];
  v3[0xe] = s_107e60f2d[0x10b];
  v3[0xf] = s_107e60f2d[0x10c];
  v3[0] = s_107e60f2d[0xfd];
  *(&mut v18[0x1f] as *mut [u8; 16]) = v3._0_16_;
  v6 = 0x2f;
  v19 = 0x2f;
  v20 = v16;
  *(a0[1] as *mut u64) = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCshdRJxU4jLHg_21delta_model_providers(&mut v6);
  *a0 = dat_107e2ff90;
  if v4[0] <= 0x18 {
    return;
  }
  v7 = *(v4._8_8_ as *mut i64);
  *(v4._8_8_ as *mut i64) = v7 + -1;
  LORelease();
  if v7 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v4 as u64 | 8);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102dd60e8; symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai31open_ai_websocket_connect_error
// Demangled: delta_model_providers::open_ai::open_ai_websocket_connect_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers7open_ai31open_ai_websocket_connect_error(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: u64) // return-dupe x10
{
  let mut v1: *mut i64; // x27
  let mut v2: u64; // x20
  let mut v3: *mut (); // x23
  let mut v4: i64; // x21
  let mut v5: i64; // stack - 0x180 | stack - 0xc0 | stack - 0xe0 | x24
  let mut v6: *mut i64; // stack - 0x178 | x9
  let mut v7: [u8; 16]; // q0 | ram 0x109673db8 | ram 0x109673dc0
  let mut v8: [u8; 16]; // q0 | ram 0x109673db8 | ram 0x109673dc0
  let mut v9: u64; // q0 | ram 0x109673dc0 | ram 0x109673dc8 | x8
  let mut v10: *mut *mut i64; // stack - 0x138 | x8 | x9
  let mut v11: [u8; 16]; // q1 | stack - 0x180 | stack - 0xb8 | stack - 0xc0 | stack - 0xd8 | stack - 0xe0 | x24 | x8
  let mut v12: *mut i64; // stack - 0x170 | x27 | x8 | x9
  let mut v13: *mut i64; // stack - 0x160 | stack - 0x178 | x8 | x9
  let mut v14: [u64; 2]; // stack - 0xf0
  let mut v15: [u8; 9]; // stack - 0x69
  let mut v16: u64; // d0 | stack - 0x150
  let mut v17: *mut *mut i64; // stack - 0x128 | x0 | x24
  let mut v18: i64; // x0
  let mut v19: *mut i64; // x0
  let mut v20: i64; // q0 | x0 | x22 | x9
  let mut v21: *mut u8; // x0
  let mut v22: u64; // x0
  let mut v23: *mut [u8; 16]; // x2 | x20
  let mut v24: u64; // x8
  let mut v25: i64; // stack - 0x188 | x9
  let mut v26: *mut *const (); // stack - 0x130 | x0 | x23 | x25
  let mut v27: u64; // x1 | x10 | x26 | x9
  let mut v28: i64; // x28
  let mut v29: i64; // stack - 0x168 | x11 | x21
  let mut v30: i64; // stack - 0x158 | stack - 0x188 | x9
  let mut v31: *mut u64; // q0 | stack - 0x148 | x0
  let mut v32: u64; // stack - 0x140 | x9
  let mut v33: *mut *const (); // stack - 0x130 | x0 | x23 | x25
  let mut v34: *mut *mut i64; // stack - 0x128 | x24 | x9
  let mut v35: *mut *const (); // stack - 0x120
  let mut v36: u64; // d0 | stack - 0x118 | stack - 0xc0
  let mut v37: u64; // q0 | stack - 0x110 | stack - 0xb8
  let mut v38: i64; // d1 | stack - 0x108
  let mut v39: *mut u8; // q1 | stack - 0x100
  let mut v40: u64; // stack - 0xf8 | x8
  let mut v41: [u8; 16]; // d0 | q0 | q1 | ram 0x1073976c0 | ram 0x1073976c8 | stack - 0xc8 | stack - 0xd0
  let mut v42: [u8; 16]; // d0 | q0 | ram 0x106fe70b0 | stack - 0x110 | stack - 0x118 | stack - 0x180 | stack - 0xb8 | stack - 0xc0 | stack - 0xd8 | stack - 0xe0 | x24 | x8
  let mut v43: i64; // d1 | q0 | ram 0x106fe70b8 | stack - 0x108 | stack - 0xb0 | x9
  let mut v44: *mut u8; // q1 | stack - 0x100 | stack - 0xa8
  let mut v45: u64; // stack - 0xa0 | stack - 0xf8 | x8
  let mut v46: u64; // d0 | ram 0x107e60750 | stack - 0x98
  let mut v47: u64; // stack - 0x90
  let mut v48: *mut *mut *mut i64; // stack - 0x88 | x10
  let mut v49: *mut u64; // stack - 0x80 | x8
  let mut v50: u64; // stack - 0x78
  
  v23 = &mut a1[1] as *mut [u8; 16];
  v28 = *a1;
  v20 = v28 + -0x7fffffffffffffff;
  if -0x7ffffffffffffffd <= v28 {
    v20 = 0;
  }
  if v20 > 1 {
    if v20 != 2 { // branch-flip
      v20 = a1[2];
      a0[1] = *(*v23 as *mut u64);
      a0[2] = v20;
      a0[3] = a1[3];
      v20 = a1[4];
      v7._8_8_ = dat_109673dc0;
      v7._0_8_ = dat_109673db8;
      *(&mut a0[4] as *mut [u8; 16]) = v7._0_16_;
      a0[6] = dat_109673dc8;
      a0[7] = v20;
      *a0 = 0x15;
      if v28 != -0x7fffffffffffffff {
        return;
      }
    }
    else {
      if *(*v23 as *mut i64) < 0 {
        v11._0_16_ = *v23;
        v41._0_16_ = *(&mut a1[3] as *mut [u8; 16]);
        v42._0_16_ = *(&mut a1[5] as *mut [u8; 16]);
        v43 = a1[7];
        v27 = *(*v23 as *mut u64) ^ 0x8000000000000000;
        if 0 <= (*(*v23 as *mut u64) as i64) {
          v27 = 3;
        }
        v21 = v11;
        if v27 != 2 { // branch-flip
          if v27 != 3 {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
            if v31 != core::ptr::null_mut__ {
              *v31 = CONCAT26(s_107e60f2d._312_2_,s_107e60f2d._306_6_);
              *((v31 as i64 + 6) as *mut u64) = CONCAT62(s_107e60f2d._314_6_,s_107e60f2d._312_2_);
              v16 = 0xe;
              v32 = 0xe;
              /* kuna: unstructured goto to label_102dd6844 */ panic!("kuna: unstructured goto to label_102dd6844");
            }
            /* kuna: unstructured goto to label_102dd68e0 */ panic!("kuna: unstructured goto to label_102dd68e0");
          }
        }
        else {
          v21 = (v21 as u64 | 8) as *mut u8;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,v21);
// label_102dd6844:
        v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorE4fromCshdRJxU4jLHg_21delta_model_providers(v23);
        v9 = dat_109673dc0;
        a0[4] = dat_109673db8;
        a0[5] = v9;
        v9 = dat_109673dc8;
        a0[1] = v16;
        a0[2] = v31 as u64;
        a0[3] = v32;
        a0[6] = v9;
        a0[7] = v22;
        *a0 = 0x15;
        return;
      }
      __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(0x109673db8,*(&mut a1[7] as *mut u16),&mut a1[4],a4,0xffffffff);
      if v28 != -0x7fffffffffffffff {
        return;
      }
    }
// label_102dd67b4:
    v27 = a1[1];
    if 0 <= (v27 as i64) {
      if v27 == 0 {
        return;
      }
      v20 = a1[2];
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v27,1); // return-dupe
      return;
    }
    v24 = v27 & 0x7fffffffffffffff;
    if 3 <= v24 { // branch-flip
      if v24 == 3 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[2],v27,1);
        v27 = a1[4];
        if v27 == 0 {
          return;
        }
        v20 = a1[5];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v27,1);
        return;
      }
    }
    else {
      if v24 <= 1 {
        return;
      }
      if v24 == 2 {
        if a1[2] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[3],a1[2],1);
        }
        a1 = &mut a1[5];
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a1); // return-dupe
        return;
      }
    }
    a1 = &mut a1[2];
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a1);
    return;
  }
  if v20 != 0 {
    __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(0x109673db8,0x196,v23,a4,0xffffffff);
    if v28 != -0x7fffffffffffffff {
      return;
    }
    /* kuna: unstructured goto to label_102dd67b4 */ panic!("kuna: unstructured goto to label_102dd67b4");
  }
  v1 = a1[1] as *mut i64;
  v4 = a1[2];
  v20 = a1[3];
  v5 = a1[4];
  v2 = a1[6];
  v6 = a1[7] as *mut i64;
  v25 = a1[8];
  if v28 != -1 { // branch-flip
    if 0x1b < v4 {
      if v4 != 0x1c {
        if (v4 == 0x20 && (((*v1 == 0x617a696e6167726f && v1[1] == 0x6d656d5f6e6f6974) && v1[2] == 0x5f70696873726562) && v1[3] == 0x6465726975716572)) {
          /* kuna: unstructured goto to label_102dd64f0 */ panic!("kuna: unstructured goto to label_102dd64f0");
        }
// label_102dd64a8:
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21,1) as *mut *mut i64;
        if v17 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102dd68d4 */ panic!("kuna: unstructured goto to label_102dd68d4");
        }
        *(&mut v17[4] as *mut u8) = b'.';
        *v17 = s_107e60d59._0_8_ as *mut i64;
        v17[1] = s_107e60d59._8_8_ as *mut i64;
        v17[2] = s_107e60d59._16_8_ as *mut i64;
        v17[3] = s_107e60d59._24_8_ as *mut i64;
        v26 = 0x21 as *mut *const ();
        v27 = 0x21;
        /* kuna: unstructured goto to label_102dd6670 */ panic!("kuna: unstructured goto to label_102dd6670");
      }
      if ((*v1 != 0x617a696e6167726f || v1[1] != 0x6363615f6e6f6974) || v1[2] != 0x757165725f737365) || *(&mut v1[3] as *mut i32) != 0x64657269 {
        /* kuna: unstructured goto to label_102dd64a8 */ panic!("kuna: unstructured goto to label_102dd64a8");
      }
// label_102dd64f0:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3c,1) as *mut *mut i64;
      if v17 != core::ptr::null_mut__ {
        *v17 = s_107e61071._0_8_ as *mut i64;
        v17[1] = s_107e61071._8_8_ as *mut i64;
        v17[2] = s_107e61071._16_8_ as *mut i64;
        v17[3] = s_107e61071._24_8_ as *mut i64;
        v17[4] = s_107e61071._32_8_ as *mut i64;
        v17[5] = CONCAT44(s_107e61071._44_4_,s_107e61071._40_4_) as *mut i64;
        *((v17 as i64 + 0x2c) as *mut u64) = CONCAT44(s_107e61071._48_4_,s_107e61071._44_4_);
        *((v17 as i64 + 0x34) as *mut u64) = s_107e61071._52_8_;
        v26 = 0x3c as *mut *const ();
        v27 = 0x3c;
        /* kuna: unstructured goto to label_102dd6670 */ panic!("kuna: unstructured goto to label_102dd6670");
      }
      /* kuna: unstructured goto to label_102dd68ec */ panic!("kuna: unstructured goto to label_102dd68ec");
    }
    if v4 == 0xf {
      if *v1 != 0x5f64696c61766e69 || *((v1 as i64 + 7) as *mut i64) != 0x79656b5f6970615f {
        /* kuna: unstructured goto to label_102dd64a8 */ panic!("kuna: unstructured goto to label_102dd64a8");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1d,1) as *mut *mut i64;
      if v17 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1d); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v17 = s_107e61071._109_8_ as *mut i64;
      v17[1] = CONCAT35(s_107e61071._122_3_,s_107e61071._117_5_) as *mut i64;
      *((v17 as i64 + 0xd) as *mut u64) = CONCAT53(s_107e61071._125_5_,s_107e61071._122_3_);
      *((v17 as i64 + 0x15) as *mut u64) = s_107e61071._130_8_;
      v26 = 0x1d as *mut *const ();
      v27 = 0x1d;
// label_102dd6670:
      if 2 <= dat_109a3e0f8 {
        v12 = 0x107e6103a as *mut i64;
        if v28 != -1 {
          v12 = v1;
        }
        v29 = 7;
        if v28 != -1 {
          v29 = v4;
        }
        v13 = 0x107e6103a as *mut i64;
        if v2 != -1 {
          v13 = v6;
        }
        v30 = 7;
        if v2 != -1 {
          v30 = v25;
        }
        v10 = &mut v12;
        v33 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
        v34 = &mut v13;
        v35 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCshdRJxU4jLHg_21delta_model_providers;
        v14[0] = 0;
        v44 = _delta_model_providers::open_aiapi_openai_com_;
        v45 = 0x1e;
        v48 = &mut v10;
        v47 = 0x1093a01fe;
        v11._0_16_ = ZEXT816(0x107e61041) << 0x40;
        v41._8_8_ = dat_1073976c8;
        v41._0_8_ = dat_1073976c0;
        v42._8_8_ = dat_106fe70b0;
        v42._0_8_ = _crates_delta_model_providers_src_open_ai_rs_ as u64;
        v43 = dat_106fe70b8;
        v46 = dat_107e60750;
        v49 = v14;
        v50 = 0x1096743e0;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v15,v11);
      }
      a0[6] = v1 as u64;
      a0[7] = v4;
      v8._8_8_ = dat_109673dc0;
      v8._0_8_ = dat_109673db8;
      *(&mut a0[10] as *mut [u8; 16]) = v8._0_16_;
      a0[0xc] = dat_109673dc8;
      *(&mut a0[0xd] as *mut u16) = 0x191;
      a0[2] = v26 as u64;
      a0[3] = v17 as u64;
      a0[4] = v27;
      a0[5] = v28;
      *(&mut a0[9] as *mut u32) = 0xffffffff;
      *a0 = 3;
      if ((v20 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v20,1);
      }
      if 0xfffffffffffffffe <= ((v2 - 1) as u64) { // branch-flip
        if v28 != -0x7fffffffffffffff {
          return;
        }
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
        if v28 != -0x7fffffffffffffff {
          return;
        }
      }
      /* kuna: unstructured goto to label_102dd67b4 */ panic!("kuna: unstructured goto to label_102dd67b4");
    }
    if (v4 != 0x11 || ((*v1 != 0x615f746f6e5f7069 || v1[1] != 0x657a69726f687475) || *(&mut v1[2] as *mut u8) != b'd')) {
      /* kuna: unstructured goto to label_102dd64a8 */ panic!("kuna: unstructured goto to label_102dd64a8");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x31,1) as *mut *mut i64;
    if v17 != core::ptr::null_mut__ {
      *(&mut v17[6] as *mut u8) = b'.';
      *v17 = s_107e61071._60_8_ as *mut i64;
      v17[1] = s_107e61071._68_8_ as *mut i64;
      v17[2] = s_107e61071._76_8_ as *mut i64;
      v17[3] = s_107e61071._84_8_ as *mut i64;
      v17[4] = s_107e61071._92_8_ as *mut i64;
      v17[5] = s_107e61071._100_8_ as *mut i64;
      v26 = 0x31 as *mut *const ();
      v27 = 0x31;
      /* kuna: unstructured goto to label_102dd6670 */ panic!("kuna: unstructured goto to label_102dd6670");
    }
  }
  else {
    if v20 != -1 { // branch-flip
      v11._8_8_ = a1[5];
      v11._0_8_ = v5;
      v41._0_16_ = ZEXT816(0);
      v42._8_8_ = a1[5];
      v42._0_8_ = v5;
      __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECshdRJxU4jLHg_21delta_model_providers(&mut v10,v11);
      if v10 == 0xffffffffffffffff as *mut *mut i64 {
        v26 = v33;
        if *(v33 as *mut i64) != 1 { // branch-flip
          if (*(v33 as *mut i64) == 0 && (*(&mut v33[0x10] as *mut i64) != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut v33[8] as *mut i64),*(&mut v33[0x10] as *mut i64),1);
          }
        }
        else {
          v27 = *(&mut v33[8] as *mut u64) & 3;
          if 2 <= v27 - 2 && v27 != 0 {
            v11._8_8_ = *(&mut v33[8] as *mut u64) - 1;
            v11[0] = 3;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v11[8]);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,0x28,8);
        /* kuna: unstructured goto to label_102dd6634 */ panic!("kuna: unstructured goto to label_102dd6634");
      }
      v42._8_8_ = v37;
      v42._0_8_ = v36;
      v43 = v38;
      v44 = v39;
      v45 = v40;
      v41._8_8_ = v35 as u64;
      v41._0_8_ = v34 as u64;
      v11._8_8_ = v33 as u64;
      v11._0_8_ = v10 as u64;
      v18 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_errorchat_template_argsenable_thinking_,5,v11);
      if ((v18 == 0 || (v19 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_message_,7,v18) as *mut i64, v19 == core::ptr::null_mut__)) || (*v19 != -0x7ffffffffffffffd)) {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(v11);
        /* kuna: unstructured goto to label_102dd6634 */ panic!("kuna: unstructured goto to label_102dd6634");
      }
      v3 = v19[2] as *mut ();
      v27 = v19[3];
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCshdRJxU4jLHg_21delta_model_providers(&mut v10,v27,0,1,1);
      v26 = v33;
      if v10 != 0x1 as *mut *mut i64 {
        v17 = v34;
        if v27 != 0 {
          memcpy(v34,v3,v27);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECshdRJxU4jLHg_21delta_model_providers(v11);
        /* kuna: unstructured goto to label_102dd6670 */ panic!("kuna: unstructured goto to label_102dd6670");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v33,v34);
    }
    else {
// label_102dd6634:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x21,1) as *mut *mut i64;
      if v17 != core::ptr::null_mut__ {
        *(&mut v17[4] as *mut u8) = b'.';
        *v17 = s_107e60d59._0_8_ as *mut i64;
        v17[1] = s_107e60d59._8_8_ as *mut i64;
        v17[2] = s_107e60d59._16_8_ as *mut i64;
        v17[3] = s_107e60d59._24_8_ as *mut i64;
        v26 = 0x21 as *mut *const ();
        v27 = 0x21;
        /* kuna: unstructured goto to label_102dd6670 */ panic!("kuna: unstructured goto to label_102dd6670");
      }
    }
// label_102dd68d4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x21);
// label_102dd68e0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
// label_102dd68ec:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3c);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x31);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1d);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x106df7c14; symbol: __RINvNtCshdRJxU4jLHg_21delta_model_providers11open_router37open_router_request_preparation_errorNtCs6SvTSpOxgPN_6anyhow5ErrorEB4_
// Demangled: delta_model_providers::open_router::open_router_request_preparation_error::<anyhow::Error>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCshdRJxU4jLHg_21delta_model_providers11open_router37open_router_request_preparation_errorNtCs6SvTSpOxgPN_6anyhow5ErrorEB4_(mut a0: *mut u64, mut a1: u64)
{
  let mut v1: u64; // stack - 0x40
  let mut v2: u64; // x0
  let mut v3: *mut u8; // stack - 0x38 | x0
  let mut v4: u64; // stack - 0x30
  let mut v5: u64; // stack - 0x28 | x0 | x20
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x33,1) as *mut u8;
  if v3 != core::ptr::null_mut__ {
    v3[0x2f] = b't';
    v3[0x30] = b'e';
    v3[0x31] = b'r';
    v3[0x32] = b'.';
    *(v3 as *mut u64) = s_107e5e6f0._0_8_;
    *(&mut v3[8] as *mut u64) = s_107e5e6f0._8_8_;
    *(&mut v3[0x10] as *mut [u8; 16]) = s_107e5e6f0._16_16_;
    *(&mut v3[0x20] as *mut [u8; 16]) = s_107e5e6f0._32_16_;
    v1 = 0x33;
    v4 = 0x33;
    v5 = a1;
    v2 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCshdRJxU4jLHg_21delta_model_providers(&mut v1);
    *a0 = 0x19;
    a0[1] = v2;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x33); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

