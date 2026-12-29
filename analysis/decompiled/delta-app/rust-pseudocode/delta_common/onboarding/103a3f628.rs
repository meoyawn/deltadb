// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::onboarding::LlmProviderOnboarding>::new_with_zed_organizations
// Address: 0x103a3f628; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_NtCs5yj3heXl1W2_12delta_common10onboardingNtB5_21LlmProviderOnboarding26new_with_zed_organizations(mut a0: *mut struct_167, mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: *mut i64, mut a4: *mut struct_124, mut a5: *mut struct_168)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0 | stack - 0x200 | stack - 0x398 | stack - 0x3a0 | x22
  let mut v2: [u8; 16]; // d1 | q0 | q1 | stack - 0x1a8 | stack - 0x1ac | stack - 0x1b0 | stack - 0x380
  let mut v3: [u8; 16]; // q1 | stack - 0x198 | stack - 0x370
  let mut v4: [u8; 16]; // q2 | stack - 0x168 | stack - 0x170
  let mut v5: [u8; 16]; // q3 | stack - 0x158 | stack - 0x160
  let mut v6: [u8; 16]; // q0 | ram 0x10975e9d0 | ram 0x10975f898 | stack - 0x3a0 | stack - 0x460 | x1:x0
  let mut v7: *mut u64; // x0 | x21 | x24
  let mut v8: *mut u8; // stack - 0x1a0 | stack - 0x428
  let mut v9: u32; // stack - 0x1b0
  let mut v10: i64; // stack - 0x418 | x19
  let mut v11: [u8; 8]; // stack - 0x1d0 | w8
  let mut v12: *mut u8; // d0 | d1 | stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | x19 | x22 | x25
  let mut v13: [u8; 16]; // d0 | q0 | ram 0x10975f898 | stack - 0x320 | stack - 0x3a0 | stack - 0x418 | stack - 0x460 | w8 | x0 | x19 | x25
  let mut v14: *mut i64; // q0 | stack - 0x120 | stack - 0x88 | x8
  let mut v15: u64; // d1 | stack - 0x400
  let mut v16: u64; // d0 | stack - 0x3e0
  let mut v17: [u8; 32]; // stack - 0x340
  let mut v18: *mut u64; // q0 | q1 | stack - 0x1f8 | x8
  let mut v19: u64; // d0 | stack - 0x90
  let mut v20: *mut u8; // d0 | d1 | stack - 0x190 | stack - 0x200
  let mut v21: u64; // d1 | stack - 0x170
  let mut v22: [u8; 17]; // stack - 0x71
  let mut v23: bool; // cy | tmpcy | w19
  let mut v24: i64; // stack - 0x440 | tmp_ldxn | x10 | x13 | x19 | x21 | x24 | x8 | x9
  let mut v25: i32; // w0
  let mut v26: *mut u64; // x0 | x1 | x23
  let mut v27: *mut u64; // stack - 0x468 | x0 | x23
  let mut v28: *mut u64; // x0 | x24
  let mut v29: u64; // ram 0x10975f8a8 | stack - 0x310 | x0 | x22 | x27
  let mut v30: u64; // x0 | x27
  let mut v31: u64; // x0
  let mut v32: *mut u8; // x8
  let mut v33: *mut u8; // x15 | x8
  let mut v34: *mut i64; // x8 | x9
  let mut v35: i64; // ram 0x1099fcbc0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x320 | stack - 0x418 | tmp_ldxn | tmp_stxn | x12 | x19 | x21 | x8 | x9
  let mut v36: u64; // x10
  let mut v37: u64; // x1 | x16 | x28
  let mut v38: *mut u8; // stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | x22
  let mut v39: i64; // ram 0x1099fcbc0 | stack - 0x460 | tmp_ldxn | tmp_stxn | x14 | x21 | x23 | x8
  let mut v40: *mut *mut u8; // stack - 0x320 | x25
  let mut v41: i64; // tmp_ldxn | x0 | x11 | x19 | x26 | x8
  let mut v42: *mut (); // stack - 0x318 | stack - 0x410 | x27
  let mut v43: *mut *mut u8; // x28
  let mut v44: u64; // q0
  let mut v45: u64; // d1
  let mut v46: [u8; 16]; // d1 | q1 | q2 | stack - 0x198 | stack - 0x1a0 | stack - 0x390 | x0
  let mut v47: u64; // q1
  let mut v48: [u8; 16]; // x1:x0
  let mut v49: u64; // stack - 0x408 | stack - 0x470 | x10 | x9
  let mut v50: *mut u64; // stack - 0x468 | x0 | x11 | x23
  let mut v51: i64; // stack - 0x460 | x10 | x21
  let mut v52: u64; // stack - 0x430 | x10
  let mut v53: *mut (); // stack - 0x410 | x27 | x8
  let mut v54: u64; // stack - 0x408 | stack - 0x470 | x9
  let mut v55: u64; // q1 | stack - 0x3f8
  let mut v56: u64; // d0 | stack - 0x3f0
  let mut v57: u64; // q0 | stack - 0x3e8
  let mut v58: u64; // q0 | stack - 0x3d8
  let mut v59: u64; // d1 | stack - 0x3d0
  let mut v60: u64; // q1 | stack - 0x3c8
  let mut v61: [u8; 16]; // d0 | q0 | stack - 0x3c0
  let mut v62: u64; // stack - 0x3b0 | x8 | x9
  let mut v63: u64; // stack - 0x350
  let mut v64: u64; // q0 | stack - 0x198 | stack - 0x348
  let mut v65: [u8; 16]; // d1 | q1 | ram 0x10975f8a8 | stack - 0x310 | stack - 0x390 | x27 | x8
  let mut v66: *mut u8; // stack - 0x1f0 | x0 | x8
  let mut v67: u64; // q1 | stack - 0x1c8
  let mut v68: [u8; 16]; // q2 | stack - 0x1c0
  let mut v69: u32; // stack - 0x1ac
  let mut v70: i64; // q0 | q1 | stack - 0x1a8 | stack - 0x398 | x9
  let mut v71: *mut u8; // d0 | d1 | stack - 0x1a0 | stack - 0x200 | stack - 0x3a0 | stack - 0x428 | x22
  let mut v72: u64; // d0 | q0 | q1 | stack - 0x198
  let mut v73: *mut u64; // q0 | q1 | stack - 0x188 | stack - 0x1f8
  let mut v74: [u8; 16]; // d1 | q1 | q2 | stack - 0x180 | stack - 0x1c0 | stack - 0x370
  let mut v75: u64; // q1 | stack - 0x168 | stack - 0x1a8
  let mut v76: u64; // stack - 0x160
  let mut v77: u64; // q0 | stack - 0x158 | stack - 0x198
  let mut v78: u64; // d0 | stack - 0x128 | stack - 0x320 | stack - 0x90 | w8
  let mut v79: u64; // stack - 0x118 | stack - 0x310 | stack - 0x80 | x8
  let mut v80: *mut i64; // q0 | stack - 0x88
  let mut v81: u64; // stack - 0x80 | x8
  
  v49 = 0;
  v38 = (*a5).field_0x0;
  v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(&mut v38[0x28],*(a1 as *mut u32),*((a1 as i64 + 4) as *mut u32));
  v41 = SUB168(v6._0_16_,0);
  if (v41 == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v9), v70 != -0x4bf75b26fbd50ca1 || CONCAT44(v69,v9) != 0x7e7e69e1564a67fc)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x33,s_10975c6d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v35 = *((v41 + 8) as *mut i64);
  v70 = v35 + *((v41 + 0x10) as *mut i64) * 0x40;
  v69 = ((v35 as u64) >> 0x20) as u32;
  v9 = v35 as u32;
  v71 = v38;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs5yj3heXl1W2_12delta_common10onboarding14ApiKeyProviderEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB2z_3map3MapINtNtNtCsdUSM20XaA0S_8indexmap3map4iter6ValuesNtCs275vtTs9oZI_19language_model_core23LanguageModelProviderIdNtNtB15_14model_registry18RegisteredProviderENCNvMs6_B5z_NtB5z_21LanguageModelRegistry9providers0ENCNvMs7_B13_NtB13_21LlmProviderOnboarding17api_key_providers0EE9from_iterB15_(&mut v10,&mut v9);
  if v54 != 0 { // branch-flip
    if 4 <= v54 { // branch-flip
      v41 = 0;
      v35 = 0;
      v24 = 0;
      v39 = 0;
      v36 = v54 & 0xfffffffffffffffc;
      v33 = (v53 as i64 + 0x148) as *mut u8;
      v37 = v54 & 0xfffffffffffffffc;
      loop {
        v41 += v33[-0xe0] as u64;
        v35 += v33[-0x70] as u64;
        v24 += *v33 as u64;
        v39 += v33[0x70] as u64;
        v33 = &mut v33[0x1c0];
        v37 -= 4;
        if !(v37 != 0) {
          break;
        }
      }
      v41 = v39 + v24 + v35 + v41;
      if v54 == v36 {
        /* kuna: unstructured goto to label_103a3f784 */ panic!("kuna: unstructured goto to label_103a3f784");
      }
    }
    else {
      v36 = 0;
      v41 = 0;
    }
    v35 = v54 - v36;
    v33 = (v53 as i64 + v36 * 0x70 + 0x68) as *mut u8;
    loop {
      v32 = &mut v33[0x70];
      v41 += *v33 as u64;
      v35 -= 1;
      v33 = v32;
      if !(v35 != 0) {
        break;
      }
    }
  }
  else {
    v41 = 0;
  }
// label_103a3f784:
  *(&mut v38[0x568] as *mut i64) = *(&mut v38[0x568] as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v11,&mut v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v1[8],v11);
  v1._0_8_ = v38 as u64;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v9,v1);
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput10set_masked(&mut v9,1,v1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v13,0x10829a734,0xb);
  if 0x19 <= (v78 as u8) {
    v35 = *v14;
    *v14 = v35 + -1;
    LORelease();
    if v35 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
    }
  }
  v78 = v13._0_8_;
  v14 = v13._8_8_ as *mut i64;
  v79 = v65._0_8_;
  memcpy(v13,&mut v9,0x118);
  if v46._0_8_ != -1 {
    v35 = *((v46._0_8_ + 8) as *mut i64);
    *((v46._0_8_ + 8) as *mut i64) = v35 + -1;
    LORelease();
    if v35 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46._0_8_,0x50,8);
    }
  }
  if *(&mut v38[0x148] as *mut i64) != 0 { // branch-flip
    v72 = *((*(&mut v38[0x140] as *mut i64) + *(&mut v38[0x148] as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v72 = 0;
  }
  v20 = v12;
  v73 = v18;
  v71 = SUB168(dat_106fed610,8);
  v8 = v71;
  v70 = SUB168(dat_106fed610,0);
  v35 = v70;
  v9 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v15,&mut v38[0x28],v11,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(&mut v38[0x568] as *mut i64) = *(&mut v38[0x568] as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v11,&mut v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v1[8],v11);
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v9,v1);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v13,0x10829a71c,0x11);
  if 0x19 <= (v78 as u8) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
    }
  }
  v78 = v13._0_8_;
  v14 = v13._8_8_ as *mut i64;
  v79 = v65._0_8_;
  memcpy(v13,&mut v9,0x118);
  if v46._0_8_ != -1 {
    v24 = *((v46._0_8_ + 8) as *mut i64);
    *((v46._0_8_ + 8) as *mut i64) = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46._0_8_,0x50,8);
    }
  }
  if *(&mut v38[0x148] as *mut i64) != 0 { // branch-flip
    v72 = *((*(&mut v38[0x140] as *mut i64) + *(&mut v38[0x148] as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v72 = 0;
  }
  v20 = v12;
  v73 = v18;
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v16,&mut v38[0x28],v11,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  *(&mut v38[0x568] as *mut i64) = *(&mut v38[0x568] as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&mut v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v9,&mut v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v19,0x10829a67b,0xd);
  if 0x19 <= (v78 as u8) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&mut v9,0x118);
  if v66 != 0xffffffffffffffff as *mut u8 {
    v24 = *(&mut v66[8] as *mut i64);
    *(&mut v66[8] as *mut i64) = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if *(&mut v38[0x148] as *mut i64) != 0 { // branch-flip
    v72 = *((*(&mut v38[0x140] as *mut i64) + *(&mut v38[0x148] as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v72 = 0;
  }
  v73 = v67 as *mut u64;
  v74._0_16_ = v68._0_16_;
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v9,&mut v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  v1._4_4_ = v69;
  v1._0_4_ = v9;
  v1._8_8_ = v70;
  v46._8_8_ = v72;
  v46._0_8_ = v71 as u64;
  *(&mut v38[0x568] as *mut i64) = *(&mut v38[0x568] as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&mut v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v9,&mut v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v19,0x10829a67b,0xd);
  if 0x19 <= (v78 as u8) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&mut v9,0x118);
  if v66 != 0xffffffffffffffff as *mut u8 {
    v24 = *(&mut v66[8] as *mut i64);
    *(&mut v66[8] as *mut i64) = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if *(&mut v38[0x148] as *mut i64) != 0 { // branch-flip
    v72 = *((*(&mut v38[0x140] as *mut i64) + *(&mut v38[0x148] as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v72 = 0;
  }
  v73 = v67 as *mut u64;
  v74._0_16_ = v68._0_16_;
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v9,&mut v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  v2._4_4_ = v69;
  v2._0_4_ = v9;
  v2._8_8_ = v70;
  v3._8_8_ = v72;
  v3._0_8_ = v71 as u64;
  *(&mut v38[0x568] as *mut i64) = *(&mut v38[0x568] as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(v17,&mut v38[0x28]);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,v17);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,v17);
  v12 = v38;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v9,&mut v12);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v19,0x10829a67b,0xd);
  if 0x19 <= (v78 as u8) {
    v24 = *v14;
    *v14 = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v14);
    }
  }
  v78 = v19;
  v14 = v80;
  v79 = v81;
  memcpy(v13,&mut v9,0x118);
  if v66 != 0xffffffffffffffff as *mut u8 {
    v24 = *(&mut v66[8] as *mut i64);
    *(&mut v66[8] as *mut i64) = v24 + -1;
    LORelease();
    if v24 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,0x50,8);
    }
  }
  if *(&mut v38[0x148] as *mut i64) != 0 { // branch-flip
    v72 = *((*(&mut v38[0x140] as *mut i64) + *(&mut v38[0x148] as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v72 = 0;
  }
  v73 = v67 as *mut u64;
  v74._0_16_ = v68._0_16_;
  v9 = 5;
  v70 = v35;
  v71 = v8;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v38,&mut v9);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs5yj3heXl1W2_12delta_common(&mut v9,&mut v38[0x28],v17,v13);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v38);
  v20 = v2._0_8_ as *mut u8;
  v73 = v2._8_8_ as *mut u64;
  v74._0_16_ = v3._0_16_;
  v21 = CONCAT44(v69,v9);
  v63 = v71 as u64;
  v64 = v72;
  v75 = v70;
  v76 = v71 as u64;
  v77 = v72;
  v69 = SUB164(v1._0_16_,4);
  v9 = SUB164(v1._0_16_,0);
  v70 = v1._8_8_;
  v72 = SUB168(v46._0_16_,8);
  v71 = SUB168(v46._0_16_,0);
  v6[0] = (*a5).field_0x8[0];
  v6[1] = (*a5).field_0x8[1];
  v6[2] = (*a5).field_0x8[2];
  v6[3] = (*a5).field_0x8[3];
  v6[4] = (*a5).field_0x8[4];
  v6[5] = (*a5).field_0x8[5];
  v6[6] = (*a5).field_0x8[6];
  v6[7] = (*a5).field_0x8[7];
  v6._8_8_ = (*a5).field_0x10;
  if (*a5).field_0x10 != -1 {
    v34 = ((*a5).field_0x10 + 8) as *mut i64;
    v24 = *v34;
    *v34 = v24 + 1;
    v35 = dat_1099fcbc0;
    if v24 < 0 {
      dat_1099fcbc0 = v35;
      (*(SoftwareBreakpoint(1,0x103a40440) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v46._0_8_ = a5[1].field_0x0 as u64;
  v46[8] = a5[1].field_0x8[0];
  v46[9] = a5[1].field_0x8[1];
  v46[10] = a5[1].field_0x8[2];
  v46[0xb] = a5[1].field_0x8[3];
  v46[0xc] = a5[1].field_0x8[4];
  v46[0xd] = a5[1].field_0x8[5];
  v46[0xe] = a5[1].field_0x8[6];
  v46[0xf] = a5[1].field_0x8[7];
  v11[0] = 0;
  v13._8_8_ = &mut v16 as u64;
  v13._0_8_ = &mut v12 as u64;
  v65._0_8_ = v11 as u64;
  v1._0_16_ = v6._0_16_;
  v12 = v1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&mut v16,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x15,v13,0x10975ece0);
  if v11[0] & 1 != 0 {
    v11[0] = 0;
    v13._8_8_ = &mut v9 as u64;
    v12 = v1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&mut v9,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x15,v13,0x10975ed08);
    if v11[0] & 1 != 0 {
      v11[0] = 0;
      v40 = &mut v12;
      v13._8_8_ = &mut v20 as u64;
      v13._0_8_ = v40 as u64;
      v65._0_8_ = v11 as u64;
      v12 = v1;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&mut v20,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x15,v13,0x10975ed08);
      if v11[0] == 1 {
        v11[0] = 0;
        v13._8_8_ = &mut v21 as u64;
        v12 = v1;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&mut v21,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x15,v13,0x10975ed08);
        if v11[0] == 1 {
          v13._0_16_ = v1._0_16_;
          v65._0_16_ = v46._0_16_;
          v11[0] = 0;
          v18 = &mut v15;
          v66 = v11;
          v12 = v13;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v38,&mut v15,_text_input::TextInputdelta_common::notifications::Notificationsdelta_common::model_registry::LanguageModelRegistrydelta_common::inbox::InboxPopoverdelta_common::inbox::Inboxui::components::context_menu::ContextMenu_,0x15,&mut v12,0x10975ed30);
          if v11[0] & 1 != 0 {
            if (v13._0_4_ != 0 && (v13._8_8_ != -1)) {
              v35 = *((v13._8_8_ + 8) as *mut i64);
              *((v13._8_8_ + 8) as *mut i64) = v35 + -1;
              LORelease();
              if v35 == 1 {
                DataMemoryBarrier(2,1);
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13._8_8_,0x50,8);
              }
            }
            v48 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCs5yj3heXl1W2_12delta_common10onboarding21LlmProviderOnboardingE7observeNtNtBX_14model_registry21LanguageModelRegistryNCNvMs7_BV_BT_26new_with_zed_organizationss5_0EBX_(a5,a1);
            v29 = dat_10975f8a8;
            v6._0_16_ = dat_10975f898;
            if (*a2)[0] != 0xff { // branch-flip
              v51 = SUB168(dat_10975f898,0);
              v13._0_16_ = dat_10975f898;
              v65._0_8_ = dat_10975f8a8;
              v25 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a2,v13);
              v52 = 0;
              v23 = 0;
              v35 = a3[1];
              if (v25 != 0 && ((*a4).field_0x0 != 0xff)) {
                v43 = a3[2] as *mut *mut u8;
                if v43 != core::ptr::null_mut__ { // branch-flip
                  v40 = core::ptr::null_mut__;
                  v39 = v43 as i64 * 0x50;
                  v52 = 1;
                  v24 = v35;
                  loop {
                    if __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v24,a4) & 1 != 0 {
                      /* kuna: unstructured goto to label_103a40074 */ panic!("kuna: unstructured goto to label_103a40074");
                    }
                    v24 += 0x50;
                    v40 = (v40 as i64 + 1) as *mut *mut u8;
                    v39 -= 0x50;
                    if !(v39 != 0) {
                      break;
                    }
                  }
                  v52 = 0;
// label_103a40074:
                  v23 = v40 < v43;
                }
                else {
                  v23 = 0;
                  v52 = 0;
                }
              }
              v12 = *(*a2 as *mut *mut u8);
              v18 = *((*a2 as i64 + 8) as *mut *mut u64);
              v66 = *(a2[1] as *mut *mut u8);
              v13._0_16_ = v6._0_16_;
              v65._0_8_ = v29;
              if ((__RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v12,v13) == 0 || (v52 as i32 == 0)) || (!v23)) {
                v61._0_16_ = *a2;
                v62 = *(a2[1] as *mut u64);
                v24 = 2;
              }
              else {
                v61._0_16_ = *a2;
                v62 = *(a2[1] as *mut u64);
                v24 = 2;
                if *((v35 + v40 as i64 * 0x50 + 0x49) as *mut u8) == b'\0' {
                  v24 = 3;
                }
              }
            }
            else {
              v52 = 0;
              v24 = 0;
            }
            v39 = dat_1099fcbc0 + 1;
            v35 = v39;
            if dat_1099fcbc0 < 0 {
              dat_1099fcbc0 = v35;
              (*(SoftwareBreakpoint(1,0x103a40440) as *mut *const ()))();
              return;
            }
            dat_1099fcbc0 += 2;
            v35 = dat_1099fcbc0;
            if v39 < 0 {
              dat_1099fcbc0 = v35;
              (*(SoftwareBreakpoint(1,0x103a40440) as *mut *const ()))();
              return;
            }
            v35 = *a3;
            v28 = a3[1] as *mut u64;
            v39 = a3[2];
            v42 = (v39 * 0x50) as *mut ();
            v6._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v42);
            v37 = SUB168(v6._0_16_,8);
            v26 = SUB168(v6._0_16_,0);
            if v37 != 0 { // branch-flip
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,v26) as *mut u64;
              if v27 != core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_103a40190 */ panic!("kuna: unstructured goto to label_103a40190");
              }
// label_103a40410:
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v26,v37);
              v7 = v28;
            }
            else {
              v27 = v26;
              if v26 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_103a40410 */ panic!("kuna: unstructured goto to label_103a40410");
              }
// label_103a40190:
              *v27 = 1;
              v27[1] = 1;
              memcpy(&mut v27[2],v28,v42 as u64);
              if v35 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v35 * 0x50,8);
              }
              v37 = v54 * 0x70;
              v6._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(8,v37);
              v26 = SUB168(v6._0_16_,8);
              v28 = SUB168(v6._0_16_,0);
              v35 = v10;
              v7 = v28;
              v42 = v53;
              v49 = v54;
              v50 = v27;
              v51 = v39;
              if v26 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,v28) as *mut u64;
              }
            }
            if v7 != core::ptr::null_mut__ {
              *v7 = 1;
              v7[1] = 1;
              memcpy(&mut v7[2],v42,v37);
              v13._8_8_ = v42 as u64;
              v13._0_8_ = v35;
              v65._8_8_ = 0;
              v65._0_8_ = v22 as u64;
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs5yj3heXl1W2_12delta_common10onboarding14ApiKeyProviderRNtNtB7_5alloc6GlobalENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(v13);
              if v35 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,v35 * 0x70,8);
              }
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle((*a0).field_0x40,v38,0x10975ff68);
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(v13,v38,0x10975ff80);
              v29 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v30 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v31 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
              v44 = a1[1];
              v45 = a1[2];
              v47 = a1[3];
              (*a0).field_0x118 = *a1;
              (*a0).field_0x120 = v44;
              (*a0).field_0x128 = v45;
              (*a0).field_0x130 = v47;
              (*a0).field_0x20 = v24;
              (*a0).field_0x28 = v61._0_8_;
              (*a0).field_0x30 = v61._8_8_;
              (*a0).field_0x38 = v62;
              (*a0).field_0x292 = 0x101;
              (*a0).field_0x138 = v16;
              (*a0).field_0x140 = v58;
              (*a0).field_0x148 = v59;
              (*a0).field_0x150 = v60;
              (*a0).field_0x158 = CONCAT44(v69,v9);
              (*a0).field_0x160 = v70;
              (*a0).field_0x168 = v71 as u64;
              (*a0).field_0x170 = v72;
              v4._8_8_ = v75;
              v4._0_8_ = v21;
              v5._8_8_ = v77;
              v5._0_8_ = v76;
              *((*a0).field_0x198 as *mut [u8; 16]) = v4._0_16_;
              *(&mut (*a0).field_0x198[0x10] as *mut [u8; 16]) = v5._0_16_;
              (*a0).field_0x178 = v20;
              (*a0).field_0x180 = v73 as u64;
              (*a0).field_0x188 = v74._0_8_;
              (*a0).field_0x190 = v74._8_8_;
              (*a0).field_0x90 = 0xff;
              (*a0).field_0x294 = 0;
              (*a0).field_0x295 = v24 == 2;
              (*a0).field_0x296 = v24 == 3;
              (*a0).field_0x1b8 = STATIC_INNER_SLICE;
              (*a0).field_0x1c0 = 0;
              (*a0).field_0x1c8 = STATIC_INNER_SLICE;
              (*a0).field_0x1d0 = 0;
              (*a0).field_0xf0 = 0x1a;
              (*a0).field_0x29b = 0;
              (*a0).field_0x290 = 0;
              (*a0).field_0x1d8 = v50;
              (*a0).field_0x1e0 = v51;
              (*a0).field_0x0 = v52;
              (*a0).field_0x8 = v40;
              (*a0).field_0x1e8 = v7;
              (*a0).field_0x1f0 = v49;
              (*a0).field_0x250 = v41;
              (*a0).field_0x10 = 0;
              (*a0).field_0x1f8 = v15;
              (*a0).field_0x200 = v55;
              (*a0).field_0x208 = v56;
              (*a0).field_0x210 = v57;
              (*a0).field_0x60 = v13._0_8_;
              (*a0).field_0x68 = v13._8_8_;
              (*a0).field_0x70 = v65._0_8_;
              (*a0).field_0x78 = v65._8_8_;
              (*a0).field_0x218 = v29;
              (*a0).field_0x220 = v30;
              (*a0).field_0x228 = v31;
              (*a0).field_0xc0 = 0xff;
              v6._0_16_ = dat_10975e9d0;
              *((*a0).field_0x230 as *mut [u8; 16]) = dat_10975e9c0;
              *(&mut (*a0).field_0x230[0x10] as *mut [u8; 16]) = v6._0_16_;
              *((*a0).field_0x297 as *mut u32) = 0;
              (*a0).field_0x258 = 0;
              (*a0).field_0x260 = 0;
              (*a0).field_0x80 = 0xff;
              (*a0).field_0x280 = SUB168(v48,0);
              (*a0).field_0x288 = SUB168(v48,8);
              if ((*a4).field_0x0 != 0xff && (0x19 <= (*a4).field_0x0)) {
                v34 = (*a4).field_0x8;
                v41 = *v34;
                *v34 = v41 + -1;
                LORelease();
                if v41 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut (*a4).field_0x8);
                }
              }
              return;
            }
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v28,v26);
          }
        }
      }
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10975ea98);
  v35 = dat_1099fcbc0;
  dat_1099fcbc0 = v35;
  (*(SoftwareBreakpoint(1,0x103a40440) as *mut *const ()))();
  return;
}
