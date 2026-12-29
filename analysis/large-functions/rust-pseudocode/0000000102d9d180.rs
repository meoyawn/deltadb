// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102d9d180
// Symbol: __RNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providers
// Demangled: delta_model_providers::registration::register_settings_providers

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providers(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut i64, mut a3: *mut (), mut a4: *mut (), mut a5: *mut u64, mut a6: *mut i64) // return-dupe x4
{
  let mut v1: *mut u8; // x1
  let mut v2: u8; // w27 | w28
  let mut v3: [u8; 16]; // q0 | stack - 0x2b0 | stack - 0x2b8
  let mut v4: [u8; 16]; // q0 | stack - 0x2b0 | stack - 0x2b8 | x1:x0
  let mut v5: [u8; 16]; // q2 | stack - 0x78 | stack - 0x80 | stack - 0xa0 | stack - 0xe0
  let mut v6: [u8; 8]; // stack - 0x240 | x25
  let mut v7: [u8; 16]; // q0 | ram 0x109671130 | ram 0x109671148 | stack - 0x280 | w8
  let mut v8: *mut i64; // d1 | stack - 0x240 | stack - 0x2c8 | stack - 0xf0 | x23
  let mut v9: [u8; 16]; // d1 | q0 | q1 | stack - 0x240 | stack - 0x280 | stack - 0x90 | x8
  let mut v10: u64; // stack - 0xc8
  let mut v11: [u8; 8]; // q0 | ram 0x109671030 | ram 0x109671048 | ram 0x109671060 | ram 0x109671078 | ram 0x109671090 | ram 0x1096710a8 | stack - 0x240 | stack - 0x260 | stack - 0x280 | x25
  let mut v12: u32; // stack - 0xd0
  let mut v13: [u8; 16]; // q0 | stack - 0x260
  let mut v14: [u8; 16]; // d0 | q0 | ram 0x109671118 | ram 0x109671120 | stack - 0x280 | stack - 0x298 | stack - 0x2a0 | w8 | x8
  let mut v15: i64; // stack - 0x2b8 | x8
  let mut v16: *mut (); // stack - 0x238 | stack - 0x2c0 | x24 | x26
  let mut v17: *mut i64; // stack - 0x240 | stack - 0x2c8 | x1 | x23 | x24 | x25 | x26 | x8
  let mut v18: i64; // stack - 0x2a8 | stack - 0x80 | tmp_ldxn | x0 | x19 | x24 | x26 | x8
  let mut v19: i32; // w0 | w27
  let mut v20: *mut [u8; 16]; // x8
  let mut v21: u64; // x8
  let mut v22: i64; // x9
  let mut v23: *mut u64; // x21
  let mut v24: *mut u8; // x23
  let mut v25: i64; // stack - 0xd0 | tmp_ldxn | x24 | x26 | x8
  let mut v26: *mut i64; // stack - 0x240 | stack - 0x2c8 | x23 | x24 | x25
  let mut v27: *mut (); // stack - 0x238 | stack - 0x2c0 | x24 | x25 | x26
  let mut v28: *mut (); // stack - 0x238 | stack - 0x2c0 | x2 | x24 | x25 | x26
  let mut v29: i64; // stack - 0x2b0 | x8
  let mut v30: i64; // stack - 0x2a8 | x19 | x24 | x26 | x8
  let mut v31: u64; // ram 0x109671128 | stack - 0x230 | stack - 0x270 | stack - 0x290 | x8
  let mut v32: u64; // ram 0x109671140 | ram 0x109671158 | stack - 0x230 | stack - 0x270 | x8
  let mut v33: [u8; 16]; // q1 | stack - 0x250
  let mut v34: [u8; 16]; // d0 | q0 | q1 | ram 0x109671040 | ram 0x109671058 | ram 0x109671070 | ram 0x109671088 | ram 0x1096710a0 | ram 0x1096710b8 | stack - 0x228 | stack - 0x230 | stack - 0x250 | stack - 0x270 | stack - 0xc8 | x2 | x8
  let mut v35: u64; // stack - 0x220 | stack - 0xc0 | x8
  let mut v36: *mut (); // q1 | stack - 0x238 | stack - 0x2c0 | stack - 0xe8 | x24
  let mut v37: [u8; 16]; // q2 | stack - 0xe0
  let mut v38: u32; // stack - 0xcc
  let mut v39: i64; // stack - 0xc0 | x0 | x8
  let mut v40: u64; // d0 | stack - 0xb8
  let mut v41: *mut i64; // d1 | stack - 0xb0 | stack - 0xf0
  let mut v42: u64; // q1 | stack - 0x88 | stack - 0xa8
  let mut v43: i64; // stack - 0x230 | stack - 0x80 | x19 | x8 | x9
  let mut v44: u64; // stack - 0x78
  
  v24 = *a5 as *mut u8;
  v2 = *(&mut a5[1] as *mut u8);
  v15 = 0;
  v29 = 8;
  v30 = 0;
  v14._8_8_ = dat_109671120;
  v14._0_8_ = dat_109671118;
  v31 = dat_109671128;
  v32 = dat_109671140;
  v7._0_16_ = dat_109671130;
  v17 = a2;
  v28 = a3;
  if (v24 == core::ptr::null_mut__ || (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v7) != 0)) {
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers8opencode21OpenCodeModelProviderEB1a_(&mut v8,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *a2;
    *a2 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider3new(v11,0,a2,a3,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v5._8_8_ = v44;
    v5._0_8_ = v43;
    v41 = v9._0_8_ as *mut i64;
    v42 = v9._8_8_;
    v39 = SUB168(dat_107e5f540,8);
    v10 = SUB168(dat_107e5f540,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers8opencode21OpenCodeModelProviderEB19_(v13,v25 + 0x28,&mut v8,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    v11._0_16_ = v13._0_16_;
    v34._0_16_ = v33._0_16_;
    v35 &= 0xffffffffffffff00;
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry23register_provider_afterNtNtCshdRJxU4jLHg_21delta_model_providers8opencode27OpenCodeModelProviderHandleEB1L_(a1,v11,v14,a6);
    if v7[0] != 0x19 { // branch-flip
      v11._0_16_ = v7._0_16_;
      v34._0_8_ = v32;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v11,v7);
    }
    v18 = v30;
    v9._0_16_ = v11._0_16_;
    v43 = v34._0_8_;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = v9._0_16_;
    *(v20[1] as *mut i64) = v43;
    v30 = v18 + 1;
  }
  if 0x19 <= v14[0] {
    v18 = *(v14._8_8_ as *mut i64);
    *(v14._8_8_ as *mut i64) = v18 + -1;
    LORelease();
    if v18 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14 as u64 | 8);
    }
  }
  v14._0_16_ = v7._0_16_;
  v31 = v32;
  v7._0_16_ = dat_109671148;
  v32 = dat_109671158;
  if (v24 == core::ptr::null_mut__ || (__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v7) != 0)) {
    v27 = v28;
    v26 = v17;
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers8opencode21OpenCodeModelProviderEB1a_(&mut v8,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *v26;
    *v26 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
      return;
    }
    __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers8opencodeNtB5_21OpenCodeModelProvider3new(v11,1,v26,v27,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v5._8_8_ = v44;
    v5._0_8_ = v43;
    v41 = v9._0_8_ as *mut i64;
    v42 = v9._8_8_;
    v39 = SUB168(dat_107e5f540,8);
    v10 = SUB168(dat_107e5f540,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers8opencode21OpenCodeModelProviderEB19_(v13,v25 + 0x28,&mut v8,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    v11._0_16_ = v13._0_16_;
    v34._0_16_ = v33._0_16_;
    v35 = CONCAT71(v35._1_7_,1);
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry23register_provider_afterNtNtCshdRJxU4jLHg_21delta_model_providers8opencode27OpenCodeModelProviderHandleEB1L_(a1,v11,v14,a6);
    if v7[0] != 0x19 { // branch-flip
      v11._0_16_ = v7._0_16_;
      v34._0_8_ = v32;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(v11,v7);
    }
    v18 = v30;
    v9._0_16_ = v11._0_16_;
    v43 = v34._0_8_;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = v9._0_16_;
    *(v20[1] as *mut i64) = v43;
    v30 = v18 + 1;
  }
  if 0x19 <= v14[0] {
    v18 = *(v14._8_8_ as *mut i64);
    *(v14._8_8_ as *mut i64) = v18 + -1;
    LORelease();
    if v18 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14 as u64 | 8);
    }
  }
  v14._0_16_ = v7._0_16_;
  v31 = v32;
  if v24 != core::ptr::null_mut__ { // branch-flip
    v11._0_16_ = dat_109671030;
    v34._0_8_ = dat_109671040;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) != 0 {
      /* kuna: unstructured goto to label_102d9d5f8 */ panic!("kuna: unstructured goto to label_102d9d5f8");
    }
// label_102d9d748:
    v11._0_16_ = dat_109671048;
    v34._0_8_ = dat_109671058;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) != 0 {
      v26 = v17;
      v27 = v28;
      /* kuna: unstructured goto to label_102d9d76c */ panic!("kuna: unstructured goto to label_102d9d76c");
    }
    if v2 & 1 != 0 {
// label_102d9d8e4:
      v11._0_16_ = dat_109671060;
      v34._0_8_ = dat_109671070;
      if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) != 0 {
        v26 = v17;
        v27 = v28;
        /* kuna: unstructured goto to label_102d9d910 */ panic!("kuna: unstructured goto to label_102d9d910");
      }
    }
// label_102d9da64:
    v11._0_16_ = dat_109671078;
    v34._0_8_ = dat_109671088;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) != 0 {
      /* kuna: unstructured goto to label_102d9da8c */ panic!("kuna: unstructured goto to label_102d9da8c");
    }
// label_102d9dbdc:
    v11._0_16_ = dat_109671090;
    v34._0_8_ = dat_1096710a0;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) != 0 {
      v26 = v17;
      v27 = v28;
      /* kuna: unstructured goto to label_102d9dc0c */ panic!("kuna: unstructured goto to label_102d9dc0c");
    }
// label_102d9dd5c:
    v11._0_16_ = dat_1096710a8;
    v34._0_8_ = dat_1096710b8;
    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,v11) == 0 {
      /* kuna: unstructured goto to label_102d9decc */ panic!("kuna: unstructured goto to label_102d9decc");
    }
    v26 = v17;
    v27 = v28;
  }
  else {
// label_102d9d5f8:
    v27 = v28;
    v26 = v17;
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderEB1a_(&mut v8,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *v26;
    *v26 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
      return;
    }
    __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider3new(v11,v26,v27,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v5._8_8_ = v44;
    v5._0_8_ = v43;
    v41 = v9._0_8_ as *mut i64;
    v42 = v9._8_8_;
    v39 = SUB168(dat_107e5f500,8);
    v10 = SUB168(dat_107e5f500,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderEB19_(&mut v12,v25 + 0x28,&mut v8,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_12copilot_chat24CopilotChatModelProviderEEB1E_(a1,&mut v12,a6);
    v18 = v30;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = dat_109671030;
    *(v20[1] as *mut u64) = dat_109671040;
    v30 = v18 + 1;
    if v24 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d9d748 */ panic!("kuna: unstructured goto to label_102d9d748");
    }
// label_102d9d76c:
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers11open_router23OpenRouterModelProviderEB1a_(v13,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,v13);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,v13);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *v26;
    *v26 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
      return;
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,a4);
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers11open_routerNtB2_23OpenRouterModelProvider3new(v11,v26,v27,v9,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v41 = v8;
    v42 = v36 as u64;
    v5._0_16_ = v37._0_16_;
    v39 = SUB168(dat_107e5f4f0,8);
    v10 = SUB168(dat_107e5f4f0,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers11open_router23OpenRouterModelProviderEB19_(&mut v12,v25 + 0x28,v13,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_11open_router23OpenRouterModelProviderEEB1E_(a1,&mut v12,a6);
    v18 = v30;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = dat_109671048;
    *(v20[1] as *mut u64) = dat_109671058;
    v30 = v18 + 1;
    if v2 & 1 != 0 {
      if v24 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102d9d8e4 */ panic!("kuna: unstructured goto to label_102d9d8e4");
      }
// label_102d9d910:
      v25 = *a6;
      *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers7baseten20BasetenModelProviderEB1a_(&mut v8,v25 + 0x28);
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
      v38 = ((v25 as u64) >> 0x20) as u32;
      v12 = v25 as u32;
      v18 = *v26;
      *v26 = v18 + 1;
      if v18 < 0 {
        (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
        return;
      }
      __RNvMNtCshdRJxU4jLHg_21delta_model_providers7basetenNtB2_20BasetenModelProvider3new(v11,v26,v27,&mut v12);
      if v39 != -1 {
        v18 = *((v39 + 8) as *mut i64);
        *((v39 + 8) as *mut i64) = v18 + -1;
        LORelease();
        if v18 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
        }
      }
      if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
        v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v40 = 0;
      }
      v5._8_8_ = v44;
      v5._0_8_ = v43;
      v41 = v9._0_8_ as *mut i64;
      v42 = v9._8_8_;
      v39 = SUB168(dat_107e5f520,8);
      v10 = SUB168(dat_107e5f520,0);
      v12 = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers7baseten20BasetenModelProviderEB19_(&mut v12,v25 + 0x28,&mut v8,v11);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
      __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_7baseten20BasetenModelProviderEEB1E_(a1,&mut v12,a6);
      v18 = v30;
      if v30 == v15 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
      }
      v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
      *v20 = dat_109671060;
      *(v20[1] as *mut u64) = dat_109671070;
      v30 = v18 + 1;
    }
    if v24 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d9da64 */ panic!("kuna: unstructured goto to label_102d9da64");
    }
// label_102d9da8c:
    v27 = v28;
    v26 = v17;
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers7open_ai19OpenAiModelProviderEB1a_(&mut v8,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *v26;
    *v26 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
      return;
    }
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers7open_aiNtB2_19OpenAiModelProvider3new(v11,v26,v27,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v5._8_8_ = v44;
    v5._0_8_ = v43;
    v41 = v9._0_8_ as *mut i64;
    v42 = v9._8_8_;
    v39 = SUB168(dat_107e5f530,8);
    v10 = SUB168(dat_107e5f530,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers7open_ai19OpenAiModelProviderEB19_(&mut v12,v25 + 0x28,&mut v8,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_7open_ai19OpenAiModelProviderEEB1E_(a1,&mut v12,a6);
    v18 = v30;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = dat_109671078;
    *(v20[1] as *mut u64) = dat_109671088;
    v30 = v18 + 1;
    if v24 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d9dbdc */ panic!("kuna: unstructured goto to label_102d9dbdc");
    }
// label_102d9dc0c:
    v25 = *a6;
    *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers9anthropic22AnthropicModelProviderEB1a_(&mut v8,v25 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
    v38 = ((v25 as u64) >> 0x20) as u32;
    v12 = v25 as u32;
    v18 = *v26;
    *v26 = v18 + 1;
    if v18 < 0 {
      (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
      return;
    }
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB2_22AnthropicModelProvider3new(v11,v26,v27,&mut v12);
    if v39 != -1 {
      v18 = *((v39 + 8) as *mut i64);
      *((v39 + 8) as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
      }
    }
    if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
      v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v40 = 0;
    }
    v5._8_8_ = v44;
    v5._0_8_ = v43;
    v41 = v9._0_8_ as *mut i64;
    v42 = v9._8_8_;
    v39 = SUB168(dat_107e5f550,8);
    v10 = SUB168(dat_107e5f550,0);
    v12 = 5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers9anthropic22AnthropicModelProviderEB19_(&mut v12,v25 + 0x28,&mut v8,v11);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
    __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_9anthropic22AnthropicModelProviderEEB1E_(a1,&mut v12,a6);
    v18 = v30;
    if v30 == v15 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
    }
    v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
    *v20 = dat_109671090;
    *(v20[1] as *mut u64) = dat_1096710a0;
    v30 = v18 + 1;
    if v24 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_102d9dd5c */ panic!("kuna: unstructured goto to label_102d9dd5c");
    }
  }
  v25 = *a6;
  *((v25 + 0x568) as *mut i64) = *((v25 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCshdRJxU4jLHg_21delta_model_providers6google19GoogleModelProviderEB1a_(&mut v8,v25 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,&mut v8);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v10,&mut v8);
  v38 = ((v25 as u64) >> 0x20) as u32;
  v12 = v25 as u32;
  v18 = *v26;
  *v26 = v18 + 1;
  if v18 < 0 {
    (*(SoftwareBreakpoint(1,0x102d9e1ec) as *mut *const ()))();
    return;
  }
  __RNvMNtCshdRJxU4jLHg_21delta_model_providers6googleNtB2_19GoogleModelProvider3new(v11,v26,v27,&mut v12);
  if v39 != -1 {
    v18 = *((v39 + 8) as *mut i64);
    *((v39 + 8) as *mut i64) = v18 + -1;
    LORelease();
    if v18 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x50,8);
    }
  }
  if *((v25 + 0x148) as *mut i64) != 0 { // branch-flip
    v40 = *((*((v25 + 0x140) as *mut i64) + *((v25 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v40 = 0;
  }
  v5._8_8_ = v44;
  v5._0_8_ = v43;
  v41 = v9._0_8_ as *mut i64;
  v42 = v9._8_8_;
  v39 = SUB168(dat_107e5f510,8);
  v10 = SUB168(dat_107e5f510,0);
  v12 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v25,&mut v12);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCshdRJxU4jLHg_21delta_model_providers6google19GoogleModelProviderEB19_(&mut v12,v25 + 0x28,&mut v8,v11);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v25);
  __RINvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB6_21LanguageModelRegistry17register_providerINtCshdRJxU4jLHg_21delta_model_providers19ModelProviderHandleNtNtB1E_6google19GoogleModelProviderEEB1E_(a1,&mut v12,a6);
  v18 = v30;
  if v30 == v15 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE8grow_oneCshdRJxU4jLHg_21delta_model_providers(&mut v15);
  }
  v20 = (v29 + v18 * 0x18) as *mut [u8; 16];
  *v20 = dat_1096710a8;
  *(v20[1] as *mut u64) = dat_1096710b8;
  v30 = v18 + 1;
  if v24 == core::ptr::null_mut__ {
// label_102d9e040:
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapIB2x_INtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesB11_NtNtCs5yj3heXl1W2_12delta_common14model_registry18RegisteredProviderENCNvMs6_B4f_NtB4f_21LanguageModelRegistry9providers0ENCNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providerss1_0EE9from_iterB6h_(v9,*((a1 as i64 + 8) as *mut i64),*((a1 as i64 + 8) as *mut i64) + *((a1 as i64 + 0x10) as *mut i64) * 0x40);
    v27 = v28;
    v26 = v17;
    v8 = v17;
    v36 = v28;
    v38 = 0;
    v12 = 0;
    v39 = 0;
    __RNvNtCshdRJxU4jLHg_21delta_model_providers6custom9reconcile(a1,&mut v12,&mut v8,a6);
    v34._0_8_ = CONCAT44(v38,v12);
    v34._8_8_ = v10;
    v35 = v39;
    v11._0_8_ = v26 as [u8; 8];
    v16 = v27;
    v4._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvNtCshdRJxU4jLHg_21delta_model_providers6custom8register0EB34_(a6,v11);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v4._0_16_,0),SUB168(v4._0_16_,8));
    v16 = (*((a1 as i64 + 8) as *mut i64) + *((a1 as i64 + 0x10) as *mut i64) * 0x40) as *mut ();
    v11._0_8_ = *((a1 as i64 + 8) as *mut i64) as [u8; 8];
    v34._0_8_ = v9 as u64;
    __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdE16extend_desugaredINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB24_3map3MapIB2U_INtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesBG_NtNtCs5yj3heXl1W2_12delta_common14model_registry18RegisteredProviderENCNvMs6_B44_NtB44_21LanguageModelRegistry9providers0ENCNvNtCshdRJxU4jLHg_21delta_model_providers12registration27register_settings_providerss2_0ENCB62_s3_0EEB66_(&mut v15,v11);
    if v43 != 0 {
      v23 = (v9._8_8_ + 8) as *mut u64;
      v18 = v43;
      loop {
        if 0x19 <= *(&mut v23[-1] as *mut u8) {
          v25 = *(*v23 as *mut i64);
          *(*v23 as *mut i64) = v25 + -1;
          LORelease();
          if v25 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v23);
          }
        }
        v23 = &mut v23[3];
        v18 -= 1;
        if !(v18 != 0) {
          break;
        }
      }
    }
    if v9._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_ * 0x18,8);
    }
    v4._8_8_ = v29;
    v4._0_8_ = v15;
    *a0 = v4._0_16_;
    *(a0[1] as *mut i64) = v30;
    if 0x19 <= v14[0] {
      v18 = *(v14._8_8_ as *mut i64);
      *(v14._8_8_ as *mut i64) = v18 + -1;
      LORelease();
      if v18 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14 as u64 | 8);
      }
    }
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a4);
    v18 = *((a4 as i64 + 8) as *mut i64);
    if v18 == -1 {
      return;
    }
    v25 = *((v18 + 8) as *mut i64);
    *((v18 + 8) as *mut i64) = v25 + -1;
    LORelease();
    if v25 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
    return;
  }
// label_102d9decc:
  v18 = __RNvCse8sEpx4w0MC_14delta_settings7current(*a6);
  if *((v18 + 0x1f0) as *mut i64) != 0 {
    v25 = *((v18 + 0x1e8) as *mut i64);
    v18 = *((v18 + 0x1f0) as *mut i64) << 7;
    loop {
      __RNvMsq_Cse8sEpx4w0MC_14delta_settingsNtB5_22CustomProviderSettings11provider_id(v11,v25);
      v6 = v11._0_8_;
      if v11._0_8_ != 0xffffffffffffffff { // branch-flip
        v21 = *v24 as u64;
        v22 = v21 - 0x17;
        if *v24 <= 0x17 {
          v22 = 0;
        }
        v1 = &mut v24[1];
        v27 = v16;
        if v22 != 0 {
          if v22 != 1 { // branch-flip
            v21 = *(&mut v24[0x10] as *mut u64);
            v1 = (*(&mut v24[8] as *mut i64) + 0x10) as *mut u8;
          }
          else {
            v1 = *(&mut v24[8] as *mut *mut u8);
            v21 = *(&mut v24[0x10] as *mut u64);
          }
        }
        if v34._0_8_ != v21 { // branch-flip
          if v11._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v11._0_8_,1);
          }
        }
        else {
          v19 = memcmp(v16,v1,v34._0_8_);
          if v6 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v6,1);
          }
          if v19 == 0 {
            /* kuna: unstructured goto to label_102d9e040 */ panic!("kuna: unstructured goto to label_102d9e040");
          }
        }
      }
      else {
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
      }
      v25 += 0x80;
      v18 -= 0x80;
      if !(v18 != 0) {
        break;
      }
    }
  }
  v3._8_8_ = v29;
  v3._0_8_ = v15;
  *a0 = v3._0_16_;
  *(a0[1] as *mut i64) = v30;
  if 0x19 <= v14[0] {
    v18 = *(v14._8_8_ as *mut i64);
    *(v14._8_8_ as *mut i64) = v18 + -1;
    LORelease();
    if v18 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v14 as u64 | 8);
    }
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a4);
  v18 = *((a4 as i64 + 8) as *mut i64);
  if v18 != -1 {
    v25 = *((v18 + 8) as *mut i64);
    *((v18 + 8) as *mut i64) = v25 + -1;
    LORelease();
    if v25 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
    }
  }
  v18 = *v17;
  *v17 = v18 + -1;
  LORelease();
  if v18 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDNtCscl3pExGUeai_11http_client10HttpClientEL_E9drop_slowBJ_(&mut v17);
  return;
}