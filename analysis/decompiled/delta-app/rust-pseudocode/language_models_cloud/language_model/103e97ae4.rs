// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::language_model
// Address: 0x103e97ae4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud14language_model(mut a0: *mut struct_81, mut a1: *mut ()) // return-dupe
{
  let mut v1: u8; // w27
  let mut v2: u8; // w26 | w9
  let mut v3: u8; // stack - 0x274 | w14 | w8
  let mut v4: u8; // stack - 0x28c | w9
  let mut v5: u8; // stack - 0x290 | w11 | w8
  let mut v6: u8; // stack - 0x298 | w14 | w9
  let mut v7: u8; // stack - 0x29c | w15 | w8
  let mut v8: u8; // stack - 0x2a0 | w14 | w8
  let mut v9: u8; // w28
  let mut v10: u8; // w11
  let mut v11: u8; // stack - 0x210 | stack - 0x278 | w13 | w8
  let mut v12: u64; // d0 | d2 | stack - 0x178 | stack - 0x90 | x1
  let mut v13: u8; // stack - 0x210 | stack - 0x278 | w8
  let mut v14: u64; // d2 | stack - 0x1d8 | stack - 0xd8
  let mut v15: [u8; 16]; // d2 | q0 | q2 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x88 | stack - 0x90 | stack - 0xc0
  let mut v16: i64; // stack - 0xa8 | x1
  let mut v17: *mut *const (); // stack - 0x118 | x8
  let mut v18: [u8; 17]; // stack - 0x71
  let mut v19: bool; // stack - 0x2b4 | tmpzr | w8 | w9 | zr
  let mut v20: bool; // stack - 0x294 | tmpzr | w13 | w8 | zr
  let mut v21: i32; // w8
  let mut v22: i32; // w8
  let mut v23: *mut [u8; 16]; // x8
  let mut v24: u64; // stack - 0x240 | x13 | x8
  let mut v25: u64; // x8
  let mut v26: u64; // stack - 0xf0 | stack - 0xf8 | x21 | x23
  let mut v27: i64; // ram 0x1099fcbc0 | tmp_ldxn | x24 | x8 | x9
  let mut v28: u64; // x25 | x9
  let mut v29: [u8; 16]; // q0 | stack - 0x250
  let mut v30: [u8; 16]; // x1:x0
  let mut v31: *mut u8; // stack - 0x288 | x14 | x8
  let mut v32: u64; // d0 | ram 0x109781308 | ram 0x109781320 | ram 0x109781338 | ram 0x109781350 | stack - 0x270
  let mut v33: u64; // q0 | ram 0x109781310 | ram 0x109781328 | ram 0x109781340 | ram 0x109781358 | stack - 0x268
  let mut v34: u64; // ram 0x109781318 | ram 0x109781330 | ram 0x109781348 | ram 0x109781360 | stack - 0x260 | x13 | x8
  let mut v35: u64; // d0 | stack - 0x250
  let mut v36: u64; // q0 | stack - 0x248
  let mut v37: u64; // d0 | stack - 0x230
  let mut v38: [u8; 7]; // stack - 0x228
  let mut v39: u8; // stack - 0x200 | stack - 0x221
  let mut v40: [u8; 7]; // stack - 0x1ff | stack - 0x220
  let mut v41: [u8; 7]; // stack - 0x20f
  let mut v42: *mut *const (); // stack - 0x208
  let mut v43: u8; // stack - 0x200
  let mut v44: [u8; 7]; // stack - 0x1ff
  let mut v45: u64; // stack - 0x1f0
  let mut v46: u64; // q0 | stack - 0x1e8
  let mut v47: u64; // stack - 0x1e0 | x17
  let mut v48: u64; // d2 | stack - 0x1c0 | stack - 0xc0
  let mut v49: u64; // q2 | stack - 0x1b8 | stack - 0xb8
  let mut v50: u64; // stack - 0x1b0 | stack - 0xb0 | x15 | x16
  let mut v51: u64; // d0 | ram 0x1097813c8 | stack - 0x1a8
  let mut v52: u64; // q0 | ram 0x1097813d0 | stack - 0x1a0
  let mut v53: u64; // ram 0x1097813d8 | stack - 0x198 | x14
  let mut v54: [u8; 16]; // q1 | ram 0x1097813e0 | stack - 0x190
  let mut v55: u64; // ram 0x1097813f0 | stack - 0x180 | x15
  let mut v56: u64; // d0 | d2 | stack - 0x178 | stack - 0x90
  let mut v57: u64; // q0 | q2 | stack - 0x170 | stack - 0x88
  let mut v58: u64; // stack - 0x168 | stack - 0x80 | x0
  let mut v59: u8; // stack - 0x160
  let mut v60: u8; // stack - 0x148
  let mut v61: u8; // stack - 0x130
  let mut v62: u64; // stack - 0x110
  let mut v63: u64; // stack - 0x108
  let mut v64: u64; // stack - 0xf0 | stack - 0xf8 | x21
  let mut v65: u64; // stack - 0xf0 | stack - 0xf8 | x21
  let mut v66: u32; // stack - 0xe8
  let mut v67: u8; // stack - 0xe4
  let mut v68: u64; // stack - 0xe3
  let mut v69: u16; // stack - 0xdb
  let mut v70: u64; // q2 | stack - 0x1d0 | stack - 0xd0
  let mut v71: u64; // stack - 0x1c8 | stack - 0xc8 | x16
  let mut v72: u64; // stack - 0x1b0 | stack - 0x80 | stack - 0xb0 | x15 | x16 | x8
  let mut v73: u64; // stack - 0xa0 | x20
  let mut v74: u64; // stack - 0x98 | x1
  let mut v75: u64; // q0 | q2 | stack - 0x170 | stack - 0x88 | x21
  let mut v76: u64; // stack - 0x168 | stack - 0x80 | x0 | x1 | x8
  
  v1 = *((a1 as i64 + 0x82) as *mut u8);
  if 2 <= v1 { // branch-flip
    if v1 != 2 { // branch-flip
      v32 = dat_109781350;
      v33 = dat_109781358;
      v34 = dat_109781360;
      v23 = 0x1097813b0 as *mut [u8; 16];
    }
    else {
      v32 = dat_109781338;
      v33 = dat_109781340;
      v34 = dat_109781348;
      v23 = 0x109781398 as *mut [u8; 16];
    }
  }
  else if v1 != 0 { // branch-flip
    v32 = dat_109781320;
    v33 = dat_109781328;
    v34 = dat_109781330;
    v23 = 0x109781380 as *mut [u8; 16];
  }
  else {
    v32 = dat_109781308;
    v33 = dat_109781310;
    v34 = dat_109781318;
    v23 = 0x109781368 as *mut [u8; 16];
  }
  v29 = *v23;
  v24 = *(v23[1] as *mut u64);
  v2 = *((a1 as i64 + 0x7e) as *mut u8);
  v3 = *((a1 as i64 + 0x78) as *mut u8);
  if (*((a1 as i64 + 0x81) as *mut u8) != 0x1 || (*((a1 as i64 + 0x40) as *mut i64) == -1)) {
    v13 = 0xff;
    v27 = *((a1 as i64 + 0x58) as *mut i64);
    v26 = *((a1 as i64 + 0x60) as *mut u64);
    if v26 > 0xd {
      /* kuna: unstructured goto to label_103e97c6c */ panic!("kuna: unstructured goto to label_103e97c6c");
    }
// label_103e97c48:
    v20 = 0;
    v31 = core::ptr::null_mut__;
    v11 = v13;
  }
  else {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,(a1 as i64 + 0x40) as *mut i64);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v13,v75,v76);
    v38 = ((v42 as u64) >> 8) as [u8; 7];
    v37 = CONCAT17(v42 as u8,v41);
    v40 = v44;
    v39 = v43;
    if v12 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v12,1);
    }
    v27 = *((a1 as i64 + 0x58) as *mut i64);
    v26 = *((a1 as i64 + 0x60) as *mut u64);
    if 0xe > v26 {
      /* kuna: unstructured goto to label_103e97c48 */ panic!("kuna: unstructured goto to label_103e97c48");
    }
// label_103e97c6c:
    v25 = 0x636c617564652d66;
    v28 = (*((v27 + 0x10) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 + 0x10) as *mut u64) & 0xff00ff00ff00ff) << 8;
    v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
    v28 = v28 >> 0x20 | v28 << 0x20;
    if v28 != 0x636c617564652d66 { // branch-flip
// label_103e97cb4:
      v21 = -1;
      v22 = 1;
      if v25 < v28 {
        v22 = v21;
      }
    }
    else {
      v25 = 0x2d6661626c652d35;
      v28 = (*((v27 + 0x16) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 + 0x16) as *mut u64) & 0xff00ff00ff00ff) << 8;
      v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
      v28 = v28 >> 0x20 | v28 << 0x20;
      if v28 != 0x2d6661626c652d35 {
        /* kuna: unstructured goto to label_103e97cb4 */ panic!("kuna: unstructured goto to label_103e97cb4");
      }
      v22 = 0;
    }
    v20 = v22 == 0;
    v31 = _claude_opus_4_8zed_devZedpayment_required_to_use_this_language_model__please_upgrade_your_accountx_zed_expired_tokenx_zed_outdated_tokenZed_rejected_the_credentials_for_this_request_Not_signed_in_to_Zed_struct_CloudApiErrorstruct_CountResponseUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedfailed_to_acquire_an_LLM_tokenfailed_to_build_the_LLM_requestfailed_to_send_the_LLM_requesta_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_;
    if !v20 {
      v31 = core::ptr::null_mut__;
    }
    v11 = v13;
  }
  v4 = *((a1 as i64 + 0x79) as *mut u8);
  v5 = *((a1 as i64 + 0x7a) as *mut u8);
  v6 = *((a1 as i64 + 0x7b) as *mut u8);
  v7 = *((a1 as i64 + 0x7c) as *mut u8);
  v8 = *((a1 as i64 + 0x7d) as *mut u8);
  v30 = __RINvMsq_NtCshxvaOLs88l5_5alloc4syncINtB6_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE15from_iter_exactINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB2a_5slice4iter4IterNtCs6RTsA9wDec9_16cloud_llm_client20SupportedEffortLevelENCNvCsdzX1M7stki_21language_models_cloud14language_model0EEB4f_(*((a1 as i64 + 0x30) as *mut i64),*((a1 as i64 + 0x30) as *mut i64) + *((a1 as i64 + 0x38) as *mut i64) * 0x28,*((a1 as i64 + 0x38) as *mut i64));
  if v1 != 0 { // branch-flip
// label_103e97d1c:
    v19 = 1;
  }
  else {
    if v26 != 0x11 { // branch-flip
      if v26 != 0x10 { // branch-flip
        if v26 != 0xf {
          /* kuna: unstructured goto to label_103e97d1c */ panic!("kuna: unstructured goto to label_103e97d1c");
        }
        v19 = *((v27 + 0x10) as *mut i64) == 0x6f2d656475616c63 && *((v27 + 0x17) as *mut i64) == 0x352d352d7375706f;
      }
      else {
        v19 = *((v27 + 0x10) as *mut i64) == 0x662d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x312d352d656c6261;
      }
    }
    else {
      if (*((v27 + 0x10) as *mut i64) == 0x6d2d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x2d352d736f687479) && *((v27 + 0x20) as *mut u8) == b'1' {
        v19 = 0;
        /* kuna: unstructured goto to label_103e97e1c */ panic!("kuna: unstructured goto to label_103e97e1c");
      }
      v19 = 0;
      if *((v27 + 0x10) as *mut i64) == 0x732d656475616c63 && *((v27 + 0x18) as *mut i64) == 0x2d352d74656e6e6f {
        v19 = *((v27 + 0x20) as *mut u8) == b'5';
      }
    }
    v19 = !v19;
  }
// label_103e97e1c:
  v9 = *((a1 as i64 + 0x7f) as *mut u8);
  v28 = *((a1 as i64 + 0x70) as *mut u64);
  v12 = 0;
  v75 = 1;
  v76 = 0;
  v44 = 0x600000;
  v43 = 0x20;
  v41 = ((&mut v12 as u64) >> 8) as [u8; 7];
  v13 = SUB81(&mut v12,0);
  v42 = 0x109781510 as *mut *const ();
  if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v27 + 0x10,v26,&mut v13) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,v18,0x1097813f8,0x109781540);
  }
  else {
    v15._8_8_ = v75;
    v15._0_8_ = v12;
    v72 = v76;
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(&mut v14,v15);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,a1 as i64 + 0x10);
    __RNvXsd_Cs275vtTs9oZI_19language_model_coreNtB5_15LanguageModelIdINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCshxvaOLs88l5_5alloc6string6StringE4from(v15,&mut v13);
    v41 = (((a1 as i64 + 0x58) as u64) >> 8) as [u8; 7];
    v13 = (a1 as i64 + 0x58) as u8;
    v42 = __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v16,0x1093bf39a,&mut v13);
    v26 = *((a1 as i64 + 0x68) as *mut u64);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,v73,v74);
    if v16 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v73,v16,1);
    }
    v27 = dat_1099fcbc0;
    v55 = dat_1097813f0;
    v54._0_16_ = dat_1097813e0;
    v53 = dat_1097813d8;
    v52 = dat_1097813d0;
    v51 = dat_1097813c8;
    dat_1099fcbc0 += 1;
    if 0 <= v27 {
      v10 = (v1 == 0) & v2;
      (*a0).field_0x48 = v71;
      (*a0).field_0x60 = v72;
      (*a0).field_0x38 = v14;
      (*a0).field_0x40 = v70;
      *&mut (*a0).field_0x50 = v15._0_16_;
      (*a0).field_0x68 = v51;
      (*a0).field_0x70 = v52;
      (*a0).field_0x78 = v53;
      *&mut (*a0).field_0x80 = v54._0_16_;
      (*a0).field_0x90 = v55;
      (*a0).field_0xc0 = v34;
      (*a0).field_0xb0 = v32;
      (*a0).field_0xb8 = v33;
      v35 = SUB168(v29,0);
      v36 = SUB168(v29,8);
      (*a0).field_0xd8 = v24;
      (*a0).field_0xc8 = v35;
      (*a0).field_0xd0 = v36;
      (*a0).field_0xa8 = v76;
      (*a0).field_0x98 = v12;
      (*a0).field_0xa0 = v75;
      (*a0).field_0x128 = v3;
      (*a0).field_0xe0 = v11;
      (*a0).field_0xf0 = CONCAT71(v40,v39);
      *((*a0).field_0xe1 as *mut u64) = v37;
      *(&mut (*a0).field_0xe1[8] as *mut u64) = CONCAT17(v39,v38);
      (*a0).field_0x129 = v20;
      (*a0).field_0x30 = v47;
      (*a0).field_0x20 = 2;
      (*a0).field_0x28 = v46;
      (*a0).field_0x12a = v6;
      (*a0).field_0x12b = v7;
      (*a0).field_0x12c = v8;
      (*a0).field_0x108 = v31;
      (*a0).field_0x110 = 0xf;
      (*a0).field_0xf8 = SUB168(v30,0);
      (*a0).field_0x100 = SUB168(v30,8);
      (*a0).field_0x12d = v2;
      (*a0).field_0x12e = (v1 <= 1) & v2;
      (*a0).field_0x12f = v10;
      (*a0).field_0x0 = v10 as u64;
      (*a0).field_0x130 = v5;
      (*a0).field_0x131 = v4;
      (*a0).field_0x132 = 1;
      (*a0).field_0x133 = v19;
      (*a0).field_0x134 = 1;
      (*a0).field_0x135 = v9;
      (*a0).field_0x136 = v1 & 1;
      (*a0).field_0x118 = v26;
      (*a0).field_0x120 = v26;
      *&mut (*a0).field_0x8 = dat_107e5d560;
      (*a0).field_0x18 = v28;
      v27 = dat_1099fcbc0;
      v69 = 0;
      v68 = 0;
      v67 = 0;
      v66 = 0x1000000;
      v63 = 0;
      v62 = 0;
      v17 = STATIC_INNER_SLICE;
      v61 = 0xff;
      v60 = 0xff;
      v59 = 0xff;
      v58 = v76;
      v57 = v75;
      v56 = v12;
      v50 = v72;
      v49 = v15._8_8_;
      v48 = v15._0_8_;
      v45 = 2;
      v44 = 0;
      v43 = 0;
      v41 = 0;
      v13 = 0;
      dat_1099fcbc0 -= 1;
      LORelease();
      if v27 == 1 {
        DataMemoryBarrier(2,1);
        v64 = v26;
        v65 = v26;
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&mut v17);
        return;
      }
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x103e9818c) as *mut *const ()))(); // jump-as-call
  return;
}
