// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <language_models_cloud::LlmRequestError>::into_completion_error
// Address: 0x103e987c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsdzX1M7stki_21language_models_cloudNtB2_15LlmRequestError21into_completion_error(mut a0: *mut struct_77, mut a1: *mut struct_78, mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64)
{
  let mut v1: *mut u8; // x0
  let mut v2: *mut struct_16; // x0
  let mut v3: u64; // q0 | ram 0x1097813e8 | x0
  let mut v4: i64; // x1 | x8
  let mut v5: u64; // x8
  let mut v6: u64; // x0 | x22 | x8
  let mut v7: bool; // w23
  let mut v8: [u8; 16]; // q0 | ram 0x1082c3200 | ram 0x1082c3210
  
  v6 = (*a1).field_0x0;
  v4 = 0;
  if 0x8000000000000005 <= v6 {
    v4 = v6 + 0x7ffffffffffffffb;
  }
  if v4 != 0 { // branch-flip
    if v4 != 2 {
// label_103e98a64:
      v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdzX1M7stki_21language_models_cloud15LlmRequestErrorE4fromB1l_(a1);
      (*a0).field_0x0 = 0x19;
      *((*a0).field_0x8 as *mut u64) = v3;
      if *(*a2 as *mut i64) == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),*(*a2 as *mut i64),1); // tail-call
      return;
    }
    v6 = (*a1).field_0x8;
    v3 = *((*a2 as i64 + 8) as *mut u64);
    *((*a0).field_0x8 as *mut u64) = *(*a2 as *mut u64);
    (*a0).field_0x10 = v3;
    (*a0).field_0x18 = *(a2[1] as *mut u64);
    v3 = dat_1097813e8;
    *((*a0).field_0x20 as *mut u64) = dat_1097813e0;
    (*a0).field_0x28 = v3;
    (*a0).field_0x30 = dat_1097813f0;
    (*a0).field_0x38 = v6;
// label_103e98830:
    (*a0).field_0x0 = 0x15;
  }
  else {
    v5 = v6 ^ 0x8000000000000000;
    if 0 <= (v6 as i64) {
      v5 = 3;
    }
    if 2 <= (v5 as i64) { // branch-flip
      if v5 != 3 {
        if v5 - 4 <= 1 {
          /* kuna: unstructured goto to label_103e98a64 */ panic!("kuna: unstructured goto to label_103e98a64");
        }
        *((*a0).field_0x8 as *mut [u8; 16]) = *a2;
        (*a0).field_0x18 = *(a2[1] as *mut u64);
        v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorE4fromCsdzX1M7stki_21language_models_cloud(a1);
        v3 = dat_1097813e8;
        *((*a0).field_0x20 as *mut u64) = dat_1097813e0;
        (*a0).field_0x28 = v3;
        (*a0).field_0x30 = dat_1097813f0;
        (*a0).field_0x38 = v6;
        /* kuna: unstructured goto to label_103e98830 */ panic!("kuna: unstructured goto to label_103e98830");
      }
      if (*a1).field_0x30 != 0x192 { // branch-flip
        __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError16from_http_status(a0,0x1097813e0,(*a1).field_0x30,&mut (*a1).field_0x18,a4,0xffffffff);
        v7 = 0;
        v4 = *(*a2 as *mut i64);
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,1) as *mut u8;
        if v1 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *(&mut v1[0x20] as *mut u64) = s_1082c3220._105_8_;
        *(&mut v1[0x28] as *mut u64) = s_1082c3220._113_8_;
        *(&mut v1[0x30] as *mut u64) = s_1082c3220._121_8_;
        *(&mut v1[0x38] as *mut u64) = s_1082c3220._129_8_;
        *(&mut v1[0x40] as *mut u64) = s_1082c3220._137_8_;
        *(v1 as *mut u64) = s_1082c3220._73_8_;
        *(&mut v1[8] as *mut u64) = s_1082c3220._81_8_;
        *(&mut v1[0x10] as *mut u64) = s_1082c3220._89_8_;
        *(&mut v1[0x18] as *mut u64) = s_1082c3220._97_8_;
        v3 = dat_1097813e8;
        (*a0).field_0x50 = dat_1097813e0;
        (*a0).field_0x58 = v3;
        (*a0).field_0x60 = dat_1097813f0;
        (*a0).field_0x68 = 0x192;
        (*a0).field_0x10 = 0x48;
        (*a0).field_0x18 = v1 as u64;
        (*a0).field_0x20[0] = dat_1082c31f0;
        (*a0).field_0x20[1] = dat_1082c31f1;
        (*a0).field_0x20[2] = dat_1082c31f2;
        (*a0).field_0x20[3] = dat_1082c31f3;
        (*a0).field_0x20[4] = dat_1082c31f4;
        (*a0).field_0x20[5] = dat_1082c31f5;
        (*a0).field_0x20[6] = dat_1082c31f6;
        (*a0).field_0x20[7] = dat_1082c31f7;
        (*a0).field_0x28 = dat_1082c31f8;
        (*a0).field_0x48 = 0xffffffff;
        v7 = 1;
        (*a0).field_0x0 = 7;
        v4 = *(*a2 as *mut i64);
      }
    }
    else {
      if v5 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut struct_16;
        if v2 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103e98aec */ panic!("kuna: unstructured goto to label_103e98aec");
        }
        (*v2).field_0x0 = s_1082c3220._230_8_;
        (*v2).field_0x8 = CONCAT35(s_1082c3220._243_3_,s_1082c3220._238_5_);
        *((&mut (*v2).field_0x8 as i64 + 5) as *mut u64) = CONCAT53(s_1082c3220._246_5_,s_1082c3220._243_3_);
        v3 = dat_1097813e8;
        (*a0).field_0x50 = dat_1097813e0;
        (*a0).field_0x58 = v3;
        (*a0).field_0x60 = dat_1097813f0;
        (*a0).field_0x68 = 0;
        (*a0).field_0x10 = 0x15;
        (*a0).field_0x18 = v2 as u64;
        v8 = dat_1082c3200;
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1) as *mut u8;
        if v1 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e);
// label_103e98aec:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x48);
        }
        *(v1 as *mut u64) = s_1082c3220._184_8_;
        *(&mut v1[8] as *mut u64) = s_1082c3220._192_8_;
        *(&mut v1[0x10] as *mut u64) = s_1082c3220._200_8_;
        *(&mut v1[0x18] as *mut u64) = CONCAT26(s_1082c3220._214_2_,s_1082c3220._208_6_);
        *(&mut v1[0x1e] as *mut u64) = CONCAT62(s_1082c3220._216_6_,s_1082c3220._214_2_);
        *(&mut v1[0x26] as *mut u64) = s_1082c3220._222_8_;
        v3 = dat_1097813e8;
        (*a0).field_0x50 = dat_1097813e0;
        (*a0).field_0x58 = v3;
        (*a0).field_0x60 = dat_1097813f0;
        (*a0).field_0x68 = 0x191;
        (*a0).field_0x10 = 0x2e;
        (*a0).field_0x18 = v1 as u64;
        v8 = dat_1082c3210;
      }
      (*a0).field_0x20[0] = SUB161(v8,0);
      (*a0).field_0x20[1] = SUB161(v8,1);
      (*a0).field_0x20[2] = SUB161(v8,2);
      (*a0).field_0x20[3] = SUB161(v8,3);
      (*a0).field_0x20[4] = SUB161(v8,4);
      (*a0).field_0x20[5] = SUB161(v8,5);
      (*a0).field_0x20[6] = SUB161(v8,6);
      (*a0).field_0x20[7] = SUB161(v8,7);
      (*a0).field_0x28 = SUB168(v8,8);
      (*a0).field_0x48 = 0xffffffff;
      v7 = 1;
      (*a0).field_0x0 = 3;
      v4 = *(*a2 as *mut i64);
    }
    if v4 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),v4,1);
    }
    if (v6 as i64) < 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs6yS0ENs1wZ3_16cloud_api_client14ClientApiErrorECsdzX1M7stki_21language_models_cloud(a1); // tail-call
      return;
    }
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x8,v6,1);
    }
    if (v7 && ((*a1).field_0x18 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc((*a1).field_0x20,(*a1).field_0x18,1); // tail-call
      return;
    }
  }
  return;
}
