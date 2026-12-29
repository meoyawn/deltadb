// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::feedback_modal::FeedbackModal>::new
// Address: 0x10079d478; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal3new(mut a0: *mut struct_25, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: *mut struct_26, mut a7: *mut i64, mut a8: *mut u64, mut a9: u64, mut a10: u64, mut a11: *mut u64) // return-dupe
{
  let mut v1: u32; // w10 | w12
  let mut v2: *mut u8; // x21 | x9
  let mut v3: *mut *const (); // pc | x9
  let mut v4: u32; // w12
  let mut v5: [u8; 16]; // q0 | q1 | q8 | stack - 0x3f2c | stack - 0x3f30
  let mut v6: [u8; 16]; // q1 | stack - 0x3f18
  let mut v7: [u8; 16]; // q0 | stack - 0x1dc | stack - 0x1e0 | stack - 0x3ee0 | x1
  let mut v8: u64; // stack + 0x0 | x22
  let mut v9: u64; // stack + 0x8 | x21
  let mut v10: *mut u64; // stack - 0x3f28
  let mut v11: *mut u64; // stack - 0x3f20
  let mut v12: u32; // stack - 0x1e0
  let mut v13: u32; // stack - 0x1dc
  let mut v14: *mut u8; // x11 | x9
  let mut v15: u64; // d0 | stack - 0x1e0 | stack - 0x4018
  let mut v16: u64; // d1 | stack - 0x200
  let mut v17: u64; // d0 | d1 | stack - 0x1c0 | stack - 0xa0
  let mut v18: u32; // stack - 0xc0 | w1
  let mut v19: u32; // stack - 0x3f30
  let mut v20: u32; // stack - 0x1e0
  let mut v21: u64; // d0 | stack - 0xc8 | w8 | x27
  let mut v22: u64; // d0 | stack - 0x3fb0
  let mut v23: *mut i64; // q0 | stack - 0x1d8 | stack - 0x3ea0 | x8
  let mut v24: u64; // d0 | stack - 0x3f90
  let mut v25: u64; // d0 | stack - 0x3f70
  let mut v26: u64; // d0 | stack - 0x3f50
  let mut v27: *mut i64; // stack - 0x4020 | x0 | x27 | x8
  let mut v28: u64; // stack - 0x3f48 | x0 | x8
  let mut v29: u64; // x0 | x20
  let mut v30: *mut u8; // x11 | x21 | x9
  let mut v31: i64; // tmp_ldxn | x20 | x8 | x9
  let mut v32: *mut u64; // stack + 0x10 | stack - 0x1e0 | stack - 0x3f28 | stack - 0x4058 | x23 | x7
  let mut v33: u64; // stack - 0xc8 | x22 | x27
  let mut v34: *mut u64; // x28
  let mut v35: u64; // d0 | stack - 0x3f50
  let mut v36: u64; // q0
  let mut v37: u64; // d1
  let mut v38: u64; // q1
  let mut v39: u64; // q0 | stack - 0x4010
  let mut v40: u64; // d1 | stack - 0x4008
  let mut v41: u64; // q1 | stack - 0x4000
  let mut v42: [u8; 16]; // q1 | stack - 0x3ff8
  let mut v43: u64; // d0 | stack - 0x3fd8
  let mut v44: u64; // q0 | stack - 0x3fd0
  let mut v45: u64; // d1 | stack - 0x3fc8
  let mut v46: u64; // q1 | stack - 0x3fc0
  let mut v47: u64; // stack - 0x3fb8 | x8
  let mut v48: u64; // q0 | stack - 0x3fa8
  let mut v49: u64; // d1 | stack - 0x3fa0
  let mut v50: u64; // q1 | stack - 0x3f98
  let mut v51: u64; // q0 | stack - 0x3f88
  let mut v52: u64; // d1 | stack - 0x3f80
  let mut v53: u64; // q1 | stack - 0x3f78
  let mut v54: u64; // q0 | stack - 0x3f68
  let mut v55: u64; // d1 | stack - 0x3f60
  let mut v56: u64; // q1 | stack - 0x3f58
  let mut v57: u64; // stack - 0x3f48 | x0 | x8
  let mut v58: [u8; 16]; // q1 | stack - 0x3f40
  let mut v59: u32; // stack - 0x3f2c
  let mut v60: *mut u64; // q0 | stack - 0x3f28 | stack - 0x4058 | x21 | x23 | x7 | x9
  let mut v61: *mut u64; // stack - 0x3f20 | x21
  let mut v62: u64; // d0 | stack - 0x3f18
  let mut v63: u64; // d1 | stack - 0x3f10 | stack - 0xa0
  let mut v64: u64; // q1 | stack - 0x3f08 | stack - 0x98
  let mut v65: u64; // stack - 0x1d0 | stack - 0x3ed0 | x8
  let mut v66: u64; // d0 | stack - 0x3ea8 | w8
  let mut v67: u64; // stack - 0x1d0 | stack - 0x3e98 | x8
  let mut v68: u64; // stack - 0x1d0 | stack - 0x3e90 | stack - 0x3ed0 | x8
  let mut v69: u64; // stack - 0x3070
  let mut v70: u64; // stack - 0x2070
  let mut v71: u64; // stack - 0x1070
  let mut v72: u32; // stack - 0x210
  let mut v73: u64; // q1 | stack - 0x1f8
  let mut v74: u64; // d0 | stack - 0x1f0
  let mut v75: u64; // q0 | stack - 0x1e8
  let mut v76: u32; // stack - 0x1dc
  let mut v77: *mut i64; // q0 | stack - 0x1d8
  let mut v78: u64; // d1 | stack - 0x1d0 | stack - 0x3ed0 | stack - 0x4008 | x8
  let mut v79: u64; // d0 | q1 | stack - 0x1c8 | stack - 0x4000
  let mut v80: [u8; 16]; // q1 | stack - 0x1c0 | stack - 0x3ff8
  let mut v81: u64; // d0 | stack - 0x1a0 | stack - 0x3fd8
  let mut v82: u64; // q0 | stack - 0x198 | stack - 0x3fd0
  let mut v83: u64; // d1 | stack - 0x190 | stack - 0x3fc8
  let mut v84: u64; // q1 | stack - 0x188 | stack - 0x3fc0
  let mut v85: u64; // stack - 0x180 | stack - 0x3fb8 | x8
  let mut v86: u32; // stack - 0xbc | w2
  let mut v87: i64; // d1 | stack - 0xb8 | x0
  let mut v88: u64; // q1 | stack - 0xb0
  let mut v89: u64; // q0 | q1 | stack - 0x1b8 | stack - 0x98
  let mut v90: u64; // d1 | stack - 0x90
  let mut v91: u64; // q1 | stack - 0x88
  
  v32 = a11;
  v71 = 0;
  v70 = 0;
  v69 = 0;
  v34 = &mut (*a6).field_0x60;
  v31 = *v34;
  v27 = a1;
  if v31 != -1 {
    v2 = *((*a6).field_0x68 as *mut *mut u8);
    v33 = (*a6).field_0x70;
    if 0x20 <= v33 { // branch-flip
      v28 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v2,v33);
    }
    else {
      v28 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case();
    }
    if v28 < 0x81 {
      v30 = v2;
      loop {
        if v30 == &mut v2[v33] {
          v60 = (*a6).field_0x70 as u64;
          v59 = ((*((*a6).field_0x68 as *mut u64) as u64) >> 0x20) as u32;
          v19 = *((*a6).field_0x68 as *mut u64) as u32;
          /* kuna: unstructured goto to label_10079d5f4 */ panic!("kuna: unstructured goto to label_10079d5f4");
        }
        v1 = *v30 as u32;
        v14 = &mut v30[1];
        if (*v30 as u8) <= 0xff {
          if 0xe0 <= v1 { // branch-flip
            v4 = v30[2] & 0x3f | (v30[1] & 0x3f) << 6;
            if 0xf0 <= v1 { // branch-flip
              v1 = v30[3] & 0x3f | v4 << 6 | (v1 & 7) << 0x12;
              v14 = &mut v30[4];
            }
            else {
              v1 = v4 | (v1 & 0x1f) << 0xc;
              v14 = &mut v30[3];
            }
          }
          else {
            v1 = v30[1] & 0x3f | (v1 & 0x1f) << 6;
            v14 = &mut v30[2];
          }
        }
        v30 = v14;
        if !((0x20 <= v1 && (0x21 <= v1 - 0x7f))) {
          break;
        }
      }
    }
    if v31 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v31,1);
    }
    v31 = -1;
  }
// label_10079d5f4:
  *v34 = v31;
  (*a6).field_0x68[0] = v19 as u8;
  (*a6).field_0x68[1] = ((v19 as u32) >> 8) as u8;
  (*a6).field_0x68[2] = ((v19 as u32) >> 0x10) as u8;
  (*a6).field_0x68[3] = ((v19 as u32) >> 0x18) as u8;
  (*a6).field_0x68[4] = v59 as u8;
  (*a6).field_0x68[5] = ((v59 as u32) >> 8) as u8;
  (*a6).field_0x68[6] = ((v59 as u32) >> 0x10) as u8;
  (*a6).field_0x68[7] = ((v59 as u32) >> 0x18) as u8;
  (*a6).field_0x70 = v60 as u64;
  __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient16create_ephemeralNtB7_6BufferNCNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB1v_13FeedbackModal3news_0EB1x_(&mut v15,&mut a1[2]);
  v33 = *v32;
  v5._0_16_ = __RNvMs_NtNtCsEUXNfmgVVH_2ui6styles10typographyNtB4_8TextSize4rems(2,v33);
  *((v33 + 0x568) as *mut i64) = *((v33 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(&mut v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,&mut v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,&mut v16);
  v81 = v43;
  v82 = v44;
  v83 = v45;
  v84 = v46;
  v85 = v47;
  v76 = ((v15 as u64) >> 0x20) as u32;
  v20 = v15 as u32;
  v77 = v39 as *mut i64;
  v78 = v40;
  v79 = v41;
  v80._0_16_ = v42._0_16_;
  v21 = v33;
  __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor30new_file_editor_with_font_size(&mut v19,v5._0_16_,&mut v20,1,&mut v21);
  v72 = 0;
  if v87 != -1 {
    v31 = *((v87 + 8) as *mut i64);
    *((v87 + 8) as *mut i64) = v31 + -1;
    LORelease();
    if v31 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if *((v33 + 0x148) as *mut i64) != 0 { // branch-flip
    v79 = *((*((v33 + 0x140) as *mut i64) + *((v33 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v79 = 0;
  }
  v78 = SUB168(dat_107397880,8);
  v77 = SUB168(dat_107397880,0);
  v20 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&mut v20);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCsjU9zNRQX3kr_7editor66EditorECs8hsSsqM5tuH_9delta_app(&mut v22,v33 + 0x28,&mut v16,&mut v19);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  *((v33 + 0x568) as *mut i64) = *((v33 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,&mut v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,&mut v16);
  v21 = v33;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v19,&mut v21);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v20,0x10776f163,0x23);
  if 0x19 <= (v66 as u8) {
    v31 = *v23;
    *v23 = v31 + -1;
    LORelease();
    if v31 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v23);
    }
  }
  v66 = CONCAT44(v76,v20);
  v23 = v77;
  v67 = v78;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput13set_font_size(v5._0_16_,&mut v19,&mut v21);
  memcpy(&mut v20,&mut v19,0x118);
  if v87 != -1 {
    v31 = *((v87 + 8) as *mut i64);
    *((v87 + 8) as *mut i64) = v31 + -1;
    LORelease();
    if v31 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if *((v33 + 0x148) as *mut i64) != 0 { // branch-flip
    v62 = *((*((v33 + 0x140) as *mut i64) + *((v33 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v62 = 0;
  }
  v63 = v17;
  v64 = v89;
  v61 = SUB168(dat_106fed610,8);
  v11 = v61;
  v60 = SUB168(dat_106fed610,0);
  v10 = v60;
  v19 = 5;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&mut v19);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v24,v33 + 0x28,&mut v16,&mut v20);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  *((v33 + 0x568) as *mut i64) = *((v33 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v16,v33 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v17,&mut v16);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v18,&mut v16);
  v21 = v33;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput3new(&mut v19,&mut v21);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v20,0x10776f186,0x16);
  if 0x19 <= (v66 as u8) {
    v31 = *v23;
    *v23 = v31 + -1;
    LORelease();
    if v31 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v23);
    }
  }
  v66 = CONCAT44(v76,v20);
  v23 = v77;
  v67 = v78;
  __RNvMs2_Cs6PNnNduvsdy_10text_inputNtB5_9TextInput13set_font_size(v5._0_16_,&mut v19,&mut v21);
  if *v34 != -1 {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v34);
    if v7._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
    }
    v65 = v78;
    v7._4_4_ = v76;
    v7._0_4_ = v20;
    v7._8_8_ = v77 as u64;
    v59 = 0;
    v19 = 0;
    v61 = core::ptr::null_mut__;
    v68 = v78;
    v63 = 0;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v21,v18,v86);
  }
  memcpy(&mut v20,&mut v19,0x118);
  if v87 != -1 {
    v31 = *((v87 + 8) as *mut i64);
    *((v87 + 8) as *mut i64) = v31 + -1;
    LORelease();
    if v31 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,0x50,8);
    }
  }
  if *((v33 + 0x148) as *mut i64) != 0 { // branch-flip
    v62 = *((*((v33 + 0x140) as *mut i64) + *((v33 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v62 = 0;
  }
  v63 = v17;
  v64 = v89;
  v19 = 5;
  v60 = v10;
  v61 = v11;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v33,&mut v19);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs6PNnNduvsdy_10text_input9TextInputECs8hsSsqM5tuH_9delta_app(&mut v25,v33 + 0x28,&mut v16,&mut v20);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v33);
  v35 = v32[1];
  v28 = v32[2];
  if (v28 == 0xffffffffffffffff || (v31 = *((v28 + 8) as *mut i64), *((v28 + 8) as *mut i64) = v31 + 1, 0 <= v31)) {
    v58._0_16_ = *(&mut v32[3] as *mut [u8; 16]);
    v76 = ((&mut v26 as u64) >> 0x20) as u32;
    v13 = v76;
    v20 = SUB84(&mut v26,0);
    v12 = v20;
    v21 &= 0xffffffffffffff00;
    v59 = ((&mut v20 as u64) >> 0x20) as u32;
    v19 = SUB84(&mut v20,0);
    v26 = v35;
    v57 = v28;
    v60 = &mut v25;
    v61 = &mut v21;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v33,&mut v25,0x10776be01,0x15,&mut v19,0x10952f810);
    if v21 & 1 != 0 {
      v21 &= 0xffffffffffffff00;
      v60 = &mut v24;
      v59 = ((&mut v20 as u64) >> 0x20) as u32;
      v19 = SUB84(&mut v20,0);
      v61 = &mut v21;
      v20 = v12;
      v76 = v13;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v33,&mut v24,0x10776be01,0x15,&mut v19,0x10952f810);
      if v21 as u8 == 0x1 {
        v9 = a10;
        v8 = a9;
        v32 = &mut v26;
        if a7 != core::ptr::null_mut__ {
          v59 = ((a7 as u64) >> 0x20) as u32;
          v19 = SUB84(a7,0);
          v28 = a8[2];
          v3 = a8[3] as *mut *const ();
          v60 = a8;
          v32 = a8;
          if (*v3)(a7 as i64 + (v28 - 1 & 0xfffffffffffffff0) + 0x10) & 1 == 0 {
            v31 = *a7;
            *a7 = v31 + -1;
            if v31 + -1 == 0 {
              __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTQL1_NtNtCsknDSj2gI8Pz_4gpui6window6WindowQL0_NtNtB1w_3app3AppEEp6OutputINtNtBO_6option6OptionINtNtB29_10entity_map6EntityNtNtCs8IpwkmZUuEM_11thread_view12model_picker11ModelPickerEEEL_E9drop_slowB3p_(&mut v19);
            }
            a7 = core::ptr::null_mut__;
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut (*a0).field_0xb8[0x148],v33,0x109534130);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v16,v33,0x109534148);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v17,v33,0x109534160);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v21,v33,0x109534178);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v20,v33,0x109534190);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App12focus_handle(&mut v19,v33,0x1095341a8);
        v29 = __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle3new();
        v36 = (*a6).field_0x48;
        v37 = (*a6).field_0x50;
        v38 = (*a6).field_0x58;
        (*a0).field_0x40 = (*a6).field_0x40;
        (*a0).field_0x48 = v36;
        (*a0).field_0x50 = v37;
        (*a0).field_0x58 = v38;
        v36 = *((*a6).field_0x68 as *mut u64);
        (*a0).field_0x60 = (*a6).field_0x60;
        (*a0).field_0x68 = v36;
        (*a0).field_0x70 = (*a6).field_0x70;
        v36 = (*a6).field_0x8;
        v37 = (*a6).field_0x10;
        v38 = (*a6).field_0x18;
        (*a0).field_0x0 = (*a6).field_0x0;
        (*a0).field_0x8 = v36;
        (*a0).field_0x10 = v37;
        (*a0).field_0x18 = v38;
        v5._0_16_ = *(&mut (*a6).field_0x20[0x10] as *mut [u8; 16]);
        *((*a0).field_0x20 as *mut [u8; 16]) = *((*a6).field_0x20 as *mut [u8; 16]);
        *(&mut (*a0).field_0x20[0x10] as *mut [u8; 16]) = v5._0_16_;
        __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&mut (*a0).field_0x3d8[0x18]);
        (*a0).field_0x300 = v22;
        (*a0).field_0x308 = v48;
        (*a0).field_0x310 = v49;
        (*a0).field_0x318 = v50;
        (*a0).field_0x320 = v25;
        (*a0).field_0x328 = v54;
        (*a0).field_0x330 = v55;
        (*a0).field_0x338 = v56;
        (*a0).field_0x340 = v24;
        (*a0).field_0x348 = v51;
        (*a0).field_0x350 = v52;
        (*a0).field_0x358 = v53;
        (*a0).field_0x220 = v16;
        (*a0).field_0x228 = v73;
        (*a0).field_0x230 = v74;
        (*a0).field_0x238 = v75;
        (*a0).field_0x240 = v17;
        (*a0).field_0x248 = v89;
        (*a0).field_0x250 = v90;
        (*a0).field_0x258 = v91;
        (*a0).field_0x260 = v21;
        (*a0).field_0x268 = CONCAT44(v86,v18);
        (*a0).field_0x270 = v87;
        (*a0).field_0x278 = v88;
        (*a0).field_0x280 = CONCAT44(v76,v20);
        (*a0).field_0x288 = v77;
        (*a0).field_0x290 = v78;
        (*a0).field_0x298 = v79;
        v5._4_4_ = v59;
        v5._0_4_ = v19;
        v5._8_8_ = v60 as u64;
        v6._8_8_ = v62;
        v6._0_8_ = v61 as u64;
        *((*a0).field_0x2a0 as *mut [u8; 16]) = v5._0_16_;
        *(&mut (*a0).field_0x2a0[0x10] as *mut [u8; 16]) = v6._0_16_;
        (*a0).field_0x360 = v29;
        (*a0).field_0x368 = a2;
        (*a0).field_0x370 = a3;
        (*a0).field_0x378 = a4;
        (*a0).field_0x380 = a5;
        (*a0).field_0x78 = 0xffffffffffffffff;
        (*a0).field_0x398 = 0;
        (*a0).field_0x3b8 = 0;
        (*a0).field_0x3c0 = a7;
        (*a0).field_0x3c8 = v32;
        (*a0).field_0x3d0 = 0;
        (*a0).field_0xb0 = 0xffffffffffffffff;
        (*a0).field_0x388 = v8;
        (*a0).field_0x390 = v9;
        (*a0).field_0x2c0 = 0xff;
        (*a0).field_0x2d0 = 0xff;
        (*a0).field_0x2e0 = 0xff;
        (*a0).field_0x2f0 = 0xff;
        (*a0).field_0x400 = 0;
        (*a0).field_0x420 = 0;
        if v57 != 0xffffffffffffffff {
          v31 = *((v57 + 8) as *mut i64);
          *((v57 + 8) as *mut i64) = v31 + -1;
          LORelease();
          if v31 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,0x50,8);
          }
        }
        v31 = *v27;
        *v27 = v31 + -1;
        if v31 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCs3D23YHuNlAj_7deltadb6client11LocalClientE9drop_slowCs53szLVEzziU_11licenses_ui(&mut v27);
          return;
        }
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10952f838);
  }
  (*(SoftwareBreakpoint(1,0x10079dd98) as *mut *const ()))(); // jump-as-call
  return;
}
