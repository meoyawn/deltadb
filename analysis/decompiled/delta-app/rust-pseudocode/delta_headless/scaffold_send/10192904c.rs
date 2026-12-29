// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::scaffold_send
// Address: 0x10192904c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless13scaffold_send(mut a0: *mut struct_63, mut a1: i64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x208 | stack - 0x20f | stack - 0x217 | stack - 0x2a1 | stack - 0x2a8 | stack - 0x2b0
  let mut v2: u8; // stack - 0x298 | w21
  let mut v3: i64; // stack - 0x298 | x23
  let mut v4: i64; // stack - 0x290 | x26
  let mut v5: i64; // stack - 0x298 | stack - 0xe0 | x23 | x8
  let mut v6: i64; // stack - 0x188 | stack - 0x297 | stack - 0x298 | w21 | w8 | w9 | x0 | x23
  let mut v7: u64; // x0 | x1 | x21
  let mut v8: *mut u8; // x0
  let mut v9: i64; // d0 | stack - 0x290 | x0 | x26
  let mut v10: *mut u8; // d0 | q0 | stack - 0x200 | stack - 0x288
  let mut v11: u64; // d1 | q0 | stack - 0x1f8 | stack - 0x280
  let mut v12: u64; // d1 | q1 | stack - 0x1f0 | stack - 0x278
  let mut v13: u64; // d0 | q1 | stack - 0x1e8 | stack - 0x270
  let mut v14: u64; // d1 | q0 | stack - 0x1e0 | stack - 0x268
  let mut v15: u64; // q1 | stack - 0x1d8 | stack - 0x260
  let mut v16: u64; // d0 | stack - 0x1d0 | stack - 0x258
  let mut v17: u64; // d0 | q0 | stack - 0x1c8 | stack - 0x250
  let mut v18: u64; // d0 | q0 | stack - 0x1c0 | stack - 0x248
  let mut v19: u64; // d1 | q0 | stack - 0x1b8 | stack - 0x240
  let mut v20: u64; // d1 | q1 | stack - 0x1b0 | stack - 0x238
  let mut v21: u64; // d0 | q1 | stack - 0x1a8 | stack - 0x230
  let mut v22: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x228
  let mut v23: u64; // q0 | stack - 0x198 | stack - 0x220 | x8
  let mut v24: u8; // stack - 0x218 | w22
  let mut v25: u64; // d0 | stack - 0x217 | stack - 0x2b0
  let mut v26: [u8; 7]; // stack - 0x20f | stack - 0x2a8
  let mut v27: u8; // stack - 0x208 | stack - 0x2a1
  let mut v28: u32; // stack - 0x207 | stack - 0x2a0 | w8
  let mut v29: *mut u8; // d0 | stack - 0x200 | stack - 0x288
  let mut v30: u64; // q0 | stack - 0x1f8 | stack - 0x280
  let mut v31: u64; // d1 | stack - 0x1f0 | stack - 0x278
  let mut v32: u64; // q1 | stack - 0x1e8 | stack - 0x270
  let mut v33: u64; // d0 | d1 | stack - 0x1e0 | stack - 0x268
  let mut v34: u64; // q0 | q1 | stack - 0x1d8 | stack - 0x260
  let mut v35: u64; // d0 | d1 | stack - 0x1d0 | stack - 0x258
  let mut v36: u64; // q0 | q1 | stack - 0x1c8 | stack - 0x250
  let mut v37: u64; // d0 | d2 | stack - 0x1c0 | stack - 0x248
  let mut v38: u64; // q0 | q2 | stack - 0x1b8 | stack - 0x240
  let mut v39: u64; // d1 | d3 | stack - 0x1b0 | stack - 0x238
  let mut v40: u64; // q1 | q3 | stack - 0x1a8 | stack - 0x230
  let mut v41: u64; // d0 | d2 | stack - 0x1a0 | stack - 0x228
  let mut v42: u64; // q0 | q2 | stack - 0x198 | stack - 0x220
  let mut v43: u32; // stack - 0x188 | stack - 0x297 | w8 | w9
  let mut v44: [u8; 3]; // stack - 0x184
  let mut v45: i64; // d0 | stack - 0x180 | stack - 0x290
  let mut v46: *mut u8; // q0 | stack - 0x178 | stack - 0x288
  let mut v47: u64; // d1 | stack - 0x170 | stack - 0x280
  let mut v48: u64; // q1 | stack - 0x168 | stack - 0x278
  let mut v49: u64; // d0 | stack - 0x160 | stack - 0x270
  let mut v50: u64; // q0 | stack - 0x158 | stack - 0x268
  let mut v51: [u8; 16]; // d1 | q1 | stack - 0x150 | stack - 0x258 | stack - 0x260
  let mut v52: u64; // d0 | stack - 0x140 | stack - 0x250
  let mut v53: u64; // q0 | stack - 0x138 | stack - 0x248
  let mut v54: u64; // d1 | stack - 0x130 | stack - 0x240
  let mut v55: u64; // q1 | stack - 0x128 | stack - 0x238
  let mut v56: u64; // d0 | stack - 0x120 | stack - 0x230
  let mut v57: u64; // q0 | stack - 0x118 | stack - 0x228
  let mut v58: u64; // stack - 0x110 | stack - 0x220 | x8 | x9
  let mut v59: u32; // stack - 0x207 | stack - 0x2a0 | stack - 0xf0 | w8
  let mut v60: i64; // d0 | stack - 0x180 | stack - 0xd8
  let mut v61: *mut u8; // q0 | stack - 0x178 | stack - 0xd0
  let mut v62: u64; // d1 | stack - 0x170 | stack - 0xc8
  let mut v63: u64; // q1 | stack - 0x168 | stack - 0xc0
  let mut v64: u64; // d0 | stack - 0x160 | stack - 0xb8
  let mut v65: u64; // q0 | stack - 0x158 | stack - 0xb0
  let mut v66: u64; // d1 | stack - 0x150 | stack - 0xa8
  let mut v67: u64; // q1 | stack - 0x148 | stack - 0xa0
  let mut v68: u64; // d0 | stack - 0x140 | stack - 0x98
  let mut v69: u64; // q0 | stack - 0x138 | stack - 0x90
  let mut v70: u64; // d1 | stack - 0x130 | stack - 0x88
  let mut v71: u64; // q1 | stack - 0x128 | stack - 0x80
  let mut v72: u64; // d0 | stack - 0x120 | stack - 0x78
  let mut v73: u64; // q0 | stack - 0x118 | stack - 0x70
  let mut v74: u64; // stack - 0x110 | stack - 0x68 | x9
  
  v6 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
  v9 = v6;
  v10 = __n_nfailed_to_begin_assistant_message__no_model_actor_failed_to_create_insert_anchor___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
  v11 = 2;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0ECsltTK35yF6pL_14delta_headless(&mut v5,a1 + 0x10,&mut v6);
  if v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v5 << 4,8);
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23begin_assistant_message(&mut v6,a1);
  if v24 != 0x2 { // branch-flip
    v3 = v6;
    v58 = v23;
    v52 = v17;
    v53 = v18;
    v54 = v19;
    v55 = v20;
    v56 = v21;
    v57 = v22;
    v45 = v9;
    v46 = v10;
    v47 = v11;
    v48 = v12;
    v51._8_8_ = v16;
    v51._0_8_ = v15;
    v49 = v13;
    v50 = v14;
    v59 = v28;
    v1._8_7_ = v26;
    v1._0_8_ = v25;
    v1[0xf] = v27;
    v7 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v6 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v9 = v6;
    v10 = __n_nfailed_to_begin_assistant_message__no_model_actor_failed_to_create_insert_anchor___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
    v11 = 2;
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEENCINvMsF_BR_NtBR_6Thread4editReATB23_B3f_Ej1_E0ECsltTK35yF6pL_14delta_headless(&mut v5,a1 + 0x10,&mut v6);
    if v5 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v5 << 4,8);
    }
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&mut v6,a1,v7,1);
    v2 = v6 as u8;
    if v6 as u8 != 0xff {
      v4 = v9;
      v44 = ((v6 as u64) >> 0x28) as [u8; 3];
      v37 = v18;
      v38 = v19;
      v39 = v20;
      v40 = v21;
      v41 = v22;
      v42 = v23;
      v29 = v10;
      v30 = v11;
      v31 = v12;
      v32 = v13;
      v33 = v14;
      v34 = v15;
      v35 = v16;
      v36 = v17;
      v68 = v52;
      v69 = v53;
      v70 = v54;
      v71 = v55;
      v72 = v56;
      v73 = v57;
      v5 = v3;
      v74 = v58;
      v60 = v45;
      v61 = v46;
      v62 = v47;
      v63 = v48;
      v64 = v49;
      v65 = v50;
      v66 = v51._0_8_;
      v67 = v51._8_8_;
      v43 = v6._1_4_;
      v7 = __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread20begin_own_generation(a1,&mut v5,&mut v6);
      (*a0).field_0xe0 = v52;
      (*a0).field_0xe8 = v53;
      (*a0).field_0xf0 = v54;
      (*a0).field_0xf8 = v55;
      (*a0).field_0x100 = v56;
      (*a0).field_0x108 = v57;
      *(&mut (*a0).field_0x81[0x10] as *mut u32) = v59;
      (*a0).field_0xa0 = v45;
      (*a0).field_0xa8 = v46;
      (*a0).field_0xb0 = v47;
      (*a0).field_0xb8 = v48;
      (*a0).field_0xc0 = v49;
      (*a0).field_0xc8 = v50;
      (*a0).field_0xd0 = v51._0_8_;
      (*a0).field_0xd8 = v51._8_8_;
      *((*a0).field_0x81 as *mut u64) = v1._0_8_;
      *(&mut (*a0).field_0x81[8] as *mut u64) = v1._8_8_;
      *(&mut (*a0).field_0x0 as *mut u8) = v2;
      *((&mut (*a0).field_0x0 as i64 + 4) as *mut u32) = CONCAT31(v44,v43._3_1_);
      *((&mut (*a0).field_0x0 as i64 + 1) as *mut u32) = v43;
      (*a0).field_0x8 = v4;
      (*a0).field_0x10 = v29;
      (*a0).field_0x18 = v30;
      (*a0).field_0x20 = v31;
      (*a0).field_0x28 = v32;
      (*a0).field_0x60 = v39;
      (*a0).field_0x68 = v40;
      (*a0).field_0x70 = v41;
      (*a0).field_0x78 = v42;
      (*a0).field_0x40 = v35;
      (*a0).field_0x48 = v36;
      (*a0).field_0x50 = v37;
      (*a0).field_0x58 = v38;
      (*a0).field_0x30 = v33;
      (*a0).field_0x38 = v34;
      (*a0).field_0x80 = v24;
      (*a0).field_0x98 = v3;
      (*a0).field_0x110 = v58;
      (*a0).field_0x118 = v7;
      return;
    }
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v5);
    v8 = _failed_to_create_insert_anchor___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
    v7 = 0x1e;
  }
  else {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v5);
    v8 = _failed_to_begin_assistant_message__no_model_actor_failed_to_create_insert_anchor___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
    v7 = 0x32;
  }
  (*a0).field_0x0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsltTK35yF6pL_14delta_headless(v8,v7,&mut v5);
  (*a0).field_0x80 = 0x2;
  return;
}
