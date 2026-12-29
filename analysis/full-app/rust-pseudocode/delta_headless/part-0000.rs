// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1019262b8; symbol: __RNvCsltTK35yF6pL_14delta_headless11seed_prompt
// Demangled: delta_headless::seed_prompt
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless11seed_prompt(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 403]; // stack - 0x1f0 | w8
  let mut v2: [u8; 21]; // stack - 0x5d
  let mut v3: [u64; 3]; // stack - 0x48
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v2);
  v3[0] = 0xffffffffffffffff;
  __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread26insert_trailing_draft_textINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECsltTK35yF6pL_14delta_headless(v1,a0,v2,v3,a1,a2);
  if v1[0] != 0xff {
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107dbb142,0x37,0x1095c8e28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10192633c; symbol: __RNvCsltTK35yF6pL_14delta_headless11thread_name
// Demangled: delta_headless::thread_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless11thread_name(mut a0: *mut u64, mut a1: i64, mut a2: *mut i64) // return-dupe
{
  let mut v1: *mut i64; // stack - 0xa0 | x0 | x20 | x21 | x8 | x9
  let mut v2: i64; // stack - 0x58 | x1 | x8
  let mut v3: i64; // stack - 0x90 | x0 | x10 | x20
  let mut v4: *mut i64; // stack - 0xa0 | x0 | x21
  let mut v5: u64; // x0
  let mut v6: *mut u64; // x0
  let mut v7: *mut (); // x0 | x23
  let mut v8: i64; // x1
  let mut v9: i64; // x1 | x10 | x8
  let mut v10: u64; // x1 | x20
  let mut v11: u64; // x22
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: *mut *const (); // stack - 0x98 | x8 | x9
  let mut v14: *mut i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v15: u64; // stack - 0x80
  let mut v16: *mut i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v17: u64; // stack - 0x70
  let mut v18: u8; // stack - 0x68
  let mut v19: u16; // stack - 0x60
  let mut v20: u64; // stack - 0x50
  let mut v21: i64; // stack - 0x48 | x8
  
  v1 = core::ptr::null_mut__;
  v15 = 0;
  v17 = 0xa0000000a;
  v18 = 1;
  v19 = 0;
  v13 = a2 as *mut *const ();
  v3 = a1;
  v14 = a2;
  v16 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v2,&mut v3);
  if v2 != 1 { // branch-flip
    if (v19 & 0x100 != 0 || ((v19 & 1 == 0 && (v13 == v1 as *mut *const ())))) {
      v9 = 0;
      a1 = 1;
      /* kuna: unstructured goto to label_101926400 */ panic!("kuna: unstructured goto to label_101926400");
    }
    v8 = v13 as i64 - v1 as i64;
    a1 = v3;
  }
  else {
    v8 = v21 - v1 as i64;
  }
  a1 += v1 as i64;
  v9 = v8;
  if ((v8 != 0 && (*((a1 + v8 + -1) as *mut u8) == b'\n')) && (v9 = v8 + -1, v9 != 0)) {
    if *((a1 + v8 + -2) as *mut u8) == b'\r' {
      v9 = v8 + -2;
    }
  }
// label_101926400:
  v12 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsltTK35yF6pL_14delta_headless(a1,v9);
  v10 = SUB168(v12,8);
  v4 = SUB168(v12,0);
  if v10 != 0 {
    if 0x20 <= v10 { // branch-flip
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars();
    }
    else {
      v5 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v4,v10);
    }
    if 0x3d <= v5 {
      v13 = (v4 as i64 + v10) as i64;
      v3 = 0x3c;
      v1 = v4;
      __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtNtBS_8adapters4take4TakeNtNtNtBU_3str4iter5CharsEECsltTK35yF6pL_14delta_headless(&mut v2,&mut v1);
      v13 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v1 = &mut v2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10935a952,&mut v1);
      if v2 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v2,1);
      return;
    }
    if 0 <= (v10 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut ();
      if v7 != core::ptr::null_mut__ {
        memcpy(v7,v4,v10);
        *a0 = v10;
        a0[1] = v7 as u64;
        a0[2] = v10;
        return;
      }
    }
    else {
      v11 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v10);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc,1) as *mut u64;
  if v6 != core::ptr::null_mut__ {
    *(&mut v6[1] as *mut u32) = 0x6e757220;
    *v6 = dat_107dbb179;
    *a0 = 0xc;
    a0[1] = v6 as u64;
    a0[2] = 0xc;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xc); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101926574; symbol: __RNvCsltTK35yF6pL_14delta_headless13absolute_path
// Demangled: delta_headless::absolute_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless13absolute_path(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe x3
{
  let mut v1: *mut *mut (); // stack - 0x70 | x23
  let mut v2: *mut *const (); // stack - 0x68 | x22
  let mut v3: [u8; 16]; // q0 | stack - 0xc0 | x1 | x20
  let mut v4: *mut *mut (); // stack - 0x70 | x23 | x8
  let mut v5: *mut (); // stack - 0xa0
  let mut v6: [u8; 32]; // stack - 0x90
  let mut v7: *mut (); // x0 | x22
  let mut v8: u64; // stack - 0xb0 | x0 | x21 | x8
  let mut v9: *mut (); // x20
  let mut v10: i64; // stack - 0xc0 | x1 | x21
  let mut v11: u64; // x23 | x24
  let mut v12: u64; // stack - 0xb0 | x21 | x8
  let mut v13: u64; // stack - 0x98 | stack - 0xb0 | x21 | x8
  let mut v14: *mut *const (); // stack - 0x68 | stack - 0x78 | x22 | x23
  let mut v15: u64; // stack - 0x60
  
  v9 = *((*a1 as i64 + 8) as *mut *mut ());
  v11 = *(a1[1] as *mut u64);
  if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(v9,v11) & 1 != 0 { // branch-flip
    v3._0_16_ = *a1;
    v12 = *(a1[1] as *mut u64);
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&mut v4);
    v2 = v14;
    v1 = v4;
    if v4 == 0xffffffffffffffff as *mut *mut () {
      v8 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v14,0x107dbb185,0x25);
      *a0 = 0xffffffffffffffff;
      a0[1] = v8;
      v10 = *(*a1 as *mut i64);
      if v10 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1); // return-dupe
      return;
    }
    v10 = *(*a1 as *mut i64);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v3,v14,v15,v9,v11);
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
    }
    if v1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
  }
  v8 = v12;
  if 0 <= (v12 as i64) {
    /* kuna: unstructured goto to label_10192662c */ panic!("kuna: unstructured goto to label_10192662c");
  }
  v11 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v8);
// label_10192662c:
    v9 = v3._8_8_ as *mut ();
    if v8 == 0 {
      v7 = 0x1 as *mut ();
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,1,0);
      /* kuna: unstructured goto to label_1019266c0 */ panic!("kuna: unstructured goto to label_1019266c0");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = 1;
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
    if !(v7 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v7,v9,v8);
  __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v4,v7,v8);
// label_1019266c0:
  if v4 != core::ptr::null_mut__ { // branch-flip
    *a0 = v8;
    a0[1] = v7 as u64;
    a0[2] = v8;
    v10 = v3._0_8_;
    if v3._0_8_ == 0 {
      return;
    }
  }
  else {
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1);
    }
    v5 = v9;
    v13 = v8;
    v4 = &mut v5;
    v14 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x1093799dd,&mut v4);
    v4 = 0xffffffffffffffff as *mut *mut ();
    v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECsltTK35yF6pL_14delta_headless(v6,&mut v4);
    *a0 = 0xffffffffffffffff;
    a0[1] = v8;
    v10 = v3._0_8_;
    if v3._0_8_ == 0 {
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v10,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10192904c; symbol: __RNvCsltTK35yF6pL_14delta_headless13scaffold_send
// Demangled: delta_headless::scaffold_send
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless13scaffold_send(mut a0: *mut u8, mut a1: i64)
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
      *(&mut a0[0xe0] as *mut u64) = v52;
      *(&mut a0[0xe8] as *mut u64) = v53;
      *(&mut a0[0xf0] as *mut u64) = v54;
      *(&mut a0[0xf8] as *mut u64) = v55;
      *(&mut a0[0x100] as *mut u64) = v56;
      *(&mut a0[0x108] as *mut u64) = v57;
      *(&mut a0[0x91] as *mut u32) = v59;
      *(&mut a0[0xa0] as *mut i64) = v45;
      *(&mut a0[0xa8] as *mut *mut u8) = v46;
      *(&mut a0[0xb0] as *mut u64) = v47;
      *(&mut a0[0xb8] as *mut u64) = v48;
      *(&mut a0[0xc0] as *mut u64) = v49;
      *(&mut a0[200] as *mut u64) = v50;
      *(&mut a0[0xd0] as *mut u64) = v51._0_8_;
      *(&mut a0[0xd8] as *mut u64) = v51._8_8_;
      *(&mut a0[0x81] as *mut u64) = v1._0_8_;
      *(&mut a0[0x89] as *mut u64) = v1._8_8_;
      *a0 = v2;
      *(&mut a0[4] as *mut u32) = CONCAT31(v44,v43._3_1_);
      *(&mut a0[1] as *mut u32) = v43;
      *(&mut a0[8] as *mut i64) = v4;
      *(&mut a0[0x10] as *mut *mut u8) = v29;
      *(&mut a0[0x18] as *mut u64) = v30;
      *(&mut a0[0x20] as *mut u64) = v31;
      *(&mut a0[0x28] as *mut u64) = v32;
      *(&mut a0[0x60] as *mut u64) = v39;
      *(&mut a0[0x68] as *mut u64) = v40;
      *(&mut a0[0x70] as *mut u64) = v41;
      *(&mut a0[0x78] as *mut u64) = v42;
      *(&mut a0[0x40] as *mut u64) = v35;
      *(&mut a0[0x48] as *mut u64) = v36;
      *(&mut a0[0x50] as *mut u64) = v37;
      *(&mut a0[0x58] as *mut u64) = v38;
      *(&mut a0[0x30] as *mut u64) = v33;
      *(&mut a0[0x38] as *mut u64) = v34;
      a0[0x80] = v24;
      *(&mut a0[0x98] as *mut i64) = v3;
      *(&mut a0[0x110] as *mut u64) = v58;
      *(&mut a0[0x118] as *mut u64) = v7;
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
  *(a0 as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsltTK35yF6pL_14delta_headless(v8,v7,&mut v5);
  a0[0x80] = 0x2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101929334; symbol: __RNvCsltTK35yF6pL_14delta_headless17parse_repo_source
// Demangled: delta_headless::parse_repo_source
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless17parse_repo_source(mut a0: *mut u64, mut a1: *mut i64) // return-dupe x3
{
  let mut v1: *mut u8; // x8
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: *mut i16; // stack - 0x90 | x11 | x21
  let mut v4: u64; // stack - 0x78 | stack - 0x88 | x25
  let mut v5: u8; // b1 | b4 | ram 0x10774e810 | stack - 0xd0
  let mut v6: u8; // h1 | h4 | ram 0x10774e811 | stack - 0xcf
  let mut v7: u8; // ram 0x10774e812 | s1 | s4 | stack - 0xce
  let mut v8: u8; // ram 0x10774e813 | s1 | s4 | stack - 0xcd
  let mut v9: u8; // d1 | d4 | ram 0x10774e814 | stack - 0xcc
  let mut v10: u8; // d1 | d4 | ram 0x10774e815 | stack - 0xcb
  let mut v11: u8; // d1 | d4 | ram 0x10774e816 | stack - 0xca
  let mut v12: u8; // d1 | d4 | ram 0x10774e817 | stack - 0xc9
  let mut v13: u8; // q1 | q4 | ram 0x10774e818 | stack - 0xc8
  let mut v14: u8; // q1 | q4 | ram 0x10774e819 | stack - 0xc7
  let mut v15: u8; // q1 | q4 | ram 0x10774e81a | stack - 0xc6
  let mut v16: u8; // q1 | q4 | ram 0x10774e81b | stack - 0xc5
  let mut v17: u8; // q1 | q4 | ram 0x10774e81c | stack - 0xc4
  let mut v18: u8; // q1 | q4 | ram 0x10774e81d | stack - 0xc3
  let mut v19: u8; // q1 | q4 | ram 0x10774e81e | stack - 0xc2
  let mut v20: u8; // q1 | q4 | ram 0x10774e81f | stack - 0xc1
  let mut v21: *mut i16; // stack - 0x90 | x11 | x21 | x8 | x9
  let mut v22: *mut i16; // stack - 0x90 | stack - 0xc0 | x8
  let mut v23: [u32; 2]; // stack - 0xa8 | w8
  let mut v24: u64; // x0
  let mut v25: u64; // x0 | x22 | x8
  let mut v26: *mut i16; // stack - 0x90 | x11 | x21
  let mut v27: i64; // q0 | x23 | x24
  let mut v28: i64; // x23 | x24
  let mut v29: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v30: u8; // b0 | tmps1
  let mut v31: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v32: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v33: u8; // b0 | tmps1
  let mut v34: u8; // b0 | tmps1
  let mut v35: u8; // b0 | tmps1
  let mut v36: u8; // b0 | tmps1
  let mut v37: u8; // b0 | tmps1
  let mut v38: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v39: [u8; 16]; // h0 | q0
  let mut v40: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v41: [u8; 16]; // h0 | q0
  let mut v42: i16; // h0 | w2
  let mut v43: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x100 | tmpd1 | tmpq1 | tmps1
  let mut v44: [u8; 16]; // h0 | q0
  let mut v45: [u8; 16]; // d0 | h0 | q0 | q5 | s0 | stack - 0xd0 | tmpd1 | tmpq1 | tmps1
  let mut v46: [u8; 16]; // h0 | q0 | q6 | stack - 0xe0
  let mut v47: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v48: [u8; 16]; // h0 | q0
  let mut v49: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v50: [u8; 16]; // h0 | q0
  let mut v51: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v52: [u8; 16]; // q0 | s0
  let mut v53: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v54: [u8; 16]; // q0 | s0
  let mut v55: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v56: [u8; 16]; // q0 | s0
  let mut v57: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v58: [u8; 16]; // q0 | s0
  let mut v59: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v60: [u8; 16]; // q0 | s0
  let mut v61: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v62: [u8; 16]; // q0 | s0
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v65: [u8; 16]; // d0 | q0
  let mut v66: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v69: [u8; 16]; // d0 | q0
  let mut v70: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v71: [u8; 16]; // d0 | q0
  let mut v72: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v73: [u8; 16]; // d0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // d0 | q0
  let mut v76: [u8; 16]; // d0 | q0 | tmpd1
  let mut v77: [u8; 16]; // d0 | q0
  let mut v78: [u8; 16]; // d0 | q0 | tmpd1
  let mut v79: [u8; 16]; // d0 | q0
  let mut v80: [u8; 16]; // d0 | q0 | tmpd1
  let mut v81: [u8; 16]; // d0 | q0
  let mut v82: [u8; 16]; // d0 | q0 | tmpd1
  let mut v83: [u8; 16]; // d0 | q0
  let mut v84: [u8; 16]; // d0 | q0 | tmpd1
  let mut v85: [u8; 16]; // d0 | q0
  let mut v86: [u8; 16]; // d0 | q0 | tmpd1
  let mut v87: [u8; 16]; // q0 | tmpd2
  let mut v88: [u8; 16]; // q0 | tmpd2
  let mut v89: [u8; 16]; // q0 | tmpd2
  let mut v90: [u8; 16]; // q0 | tmpd2
  let mut v91: [u8; 16]; // q0 | tmpd2
  let mut v92: [u8; 16]; // q0 | tmpd2
  let mut v93: [u8; 16]; // d0 | q0 | tmpd1
  let mut v94: [u8; 16]; // d0 | q0 | tmpd1
  let mut v95: [u8; 16]; // d0 | q0 | tmpd1
  let mut v96: [u8; 16]; // d0 | q0 | tmpd1
  let mut v97: [u8; 16]; // d0 | q0 | tmpd1
  let mut v98: [u8; 16]; // d0 | q0 | tmpd1
  let mut v99: [u8; 16]; // q0 | tmpd2
  let mut v100: [u8; 16]; // q0 | tmpd2
  let mut v101: [u8; 16]; // q0 | tmpd2
  let mut v102: [u8; 16]; // q0 | tmpd2
  let mut v103: [u8; 16]; // q0 | tmpd2
  let mut v104: [u8; 16]; // q0 | tmpd2
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0 | tmpd1
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0 | tmpd1
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // d0 | q0 | tmpd1
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // q0 | tmpd2
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // d0 | q0 | tmpd1
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // q0 | tmpd2
  let mut v129: [u8; 16]; // b1 | q1
  let mut v130: [u8; 16]; // b1 | q1
  let mut v131: [u8; 16]; // b1 | q1
  let mut v132: u8; // d1
  let mut v133: u8; // q1
  let mut v134: u8; // q1
  let mut v135: u8; // q1
  let mut v136: u8; // q1
  let mut v137: u8; // q1
  let mut v138: u8; // q1
  let mut v139: u8; // q1
  let mut v140: u8; // q1
  let mut v141: u8; // b16 | stack - 0x110
  let mut v142: u8; // h16 | stack - 0x10f
  let mut v143: u8; // s16 | stack - 0x10e
  let mut v144: u8; // s16 | stack - 0x10d
  let mut v145: u8; // d16 | stack - 0x10c
  let mut v146: u8; // d16 | stack - 0x10b
  let mut v147: u8; // d16 | stack - 0x10a
  let mut v148: u8; // d16 | stack - 0x109
  let mut v149: u8; // q16 | stack - 0x108
  let mut v150: u8; // q16 | stack - 0x107
  let mut v151: u8; // q16 | stack - 0x106
  let mut v152: u8; // q16 | stack - 0x105
  let mut v153: u8; // q16 | stack - 0x104
  let mut v154: u8; // q16 | stack - 0x103
  let mut v155: u8; // q16 | stack - 0x102
  let mut v156: u8; // q16 | stack - 0x101
  let mut v157: u8; // b17 | stack - 0x120
  let mut v158: u8; // h17 | stack - 0x11f
  let mut v159: u8; // s17 | stack - 0x11e
  let mut v160: u8; // s17 | stack - 0x11d
  let mut v161: u8; // d17 | stack - 0x11c
  let mut v162: u8; // d17 | stack - 0x11b
  let mut v163: u8; // d17 | stack - 0x11a
  let mut v164: u8; // d17 | stack - 0x119
  let mut v165: u8; // q17 | stack - 0x118
  let mut v166: u8; // q17 | stack - 0x117
  let mut v167: u8; // q17 | stack - 0x116
  let mut v168: u8; // q17 | stack - 0x115
  let mut v169: u8; // q17 | stack - 0x114
  let mut v170: u8; // q17 | stack - 0x113
  let mut v171: u8; // q17 | stack - 0x112
  let mut v172: u8; // q17 | stack - 0x111
  let mut v173: u8; // b18 | stack - 0x130
  let mut v174: u8; // h18 | stack - 0x12f
  let mut v175: u8; // s18 | stack - 0x12e
  let mut v176: u8; // s18 | stack - 0x12d
  let mut v177: u8; // d18 | stack - 0x12c
  let mut v178: u8; // d18 | stack - 0x12b
  let mut v179: u8; // d18 | stack - 0x12a
  let mut v180: u8; // d18 | stack - 0x129
  let mut v181: u8; // q18 | stack - 0x128
  let mut v182: u8; // q18 | stack - 0x127
  let mut v183: u8; // q18 | stack - 0x126
  let mut v184: u8; // q18 | stack - 0x125
  let mut v185: u8; // q18 | stack - 0x124
  let mut v186: u8; // q18 | stack - 0x123
  let mut v187: u8; // q18 | stack - 0x122
  let mut v188: u8; // q18 | stack - 0x121
  let mut v189: u64; // stack - 0x88 | stack - 0xb8 | x0
  let mut v190: u64; // stack - 0xb0
  let mut v191: u64; // stack - 0xa0 | x2
  let mut v192: u64; // stack - 0x78 | stack - 0x88 | x0 | x25 | x8
  let mut v193: *mut u8; // stack - 0x80 | x10 | x9
  let mut v194: u64; // stack - 0x78 | stack - 0x88 | x25
  let mut v195: u64; // stack - 0x70
  let mut v196: u8; // stack - 0x68
  
  v20 = dat_10774e81f;
  v19 = dat_10774e81e;
  v18 = dat_10774e81d;
  v17 = dat_10774e81c;
  v16 = dat_10774e81b;
  v15 = dat_10774e81a;
  v14 = dat_10774e819;
  v13 = dat_10774e818;
  v12 = dat_10774e817;
  v11 = dat_10774e816;
  v10 = dat_10774e815;
  v9 = dat_10774e814;
  v8 = dat_10774e813;
  v7 = dat_10774e812;
  v6 = dat_10774e811;
  v5 = dat_10774e810;
  if *a1 != -1 { // branch-flip
    v3 = a1[1] as *mut i16;
    v4 = a1[2];
    v21 = v3; // branch-flip
    v192 = v4;
    if 4 <= v4 {
      if 0x12 <= v4 { // branch-flip
        v193 = ___the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_;
        v194 = 2;
        if 0x43 <= v4 { // branch-flip
          v27 = 0;
          loop {
            v2 = (v3 as i64 + v27 + 0x20) as *mut [u8; 16];
            v157 = v2[-1][0];
            v158 = v2[-1][1];
            v159 = v2[-1][2];
            v160 = v2[-1][3];
            v161 = v2[-1][4];
            v162 = v2[-1][5];
            v163 = v2[-1][6];
            v164 = v2[-1][7];
            v165 = v2[-1][8];
            v166 = v2[-1][9];
            v167 = v2[-1][10];
            v168 = v2[-1][0xb];
            v169 = v2[-1][0xc];
            v170 = v2[-1][0xd];
            v171 = v2[-1][0xe];
            v172 = v2[-1][0xf];
            v132 = -(v2[-2][9] == b'/');
            v133 = -(v2[-2][10] == b'/');
            v134 = -(v2[-2][0xb] == b'/');
            v135 = -(v2[-2][0xc] == b'/');
            v136 = -(v2[-2][0xd] == b'/');
            v137 = -(v2[-2][0xe] == b'/');
            v138 = -(v2[-2][0xf] == b'/');
            v139 = -(v2[-1][0] == b'/');
            v140 = -(v2[-1][1] == b'/');
            v32[0] = -(v2[-2][0] == b':') & -(v2[-2][2] == b'/');
            v32[1] = -(v2[-2][1] == b':') & -(v2[-2][3] == b'/');
            v32[2] = -(v2[-2][2] == b':') & -(v2[-2][4] == b'/');
            v32[3] = -(v2[-2][3] == b':') & -(v2[-2][5] == b'/');
            v32[4] = -(v2[-2][4] == b':') & -(v2[-2][6] == b'/');
            v32[5] = -(v2[-2][5] == b':') & -(v2[-2][7] == b'/');
            v32[6] = -(v2[-2][6] == b':') & -(v2[-2][8] == b'/');
            v32[7] = -(v2[-2][7] == b':') & v132;
            v32[8] = -(v2[-2][8] == b':') & v133;
            v32[9] = -(v2[-2][9] == b':') & v134;
            v32[10] = -(v2[-2][10] == b':') & v135;
            v32[0xb] = -(v2[-2][0xb] == b':') & v136;
            v32[0xc] = -(v2[-2][0xc] == b':') & v137;
            v32[0xd] = -(v2[-2][0xd] == b':') & v138;
            v32[0xe] = -(v2[-2][0xe] == b':') & v139;
            v32[0xf] = -(v2[-2][0xf] == b':') & v140;
            v173 = v2[-1][2];
            v174 = v2[-1][3];
            v175 = v2[-1][4];
            v176 = v2[-1][5];
            v177 = v2[-1][6];
            v178 = v2[-1][7];
            v179 = v2[-1][8];
            v180 = v2[-1][9];
            v181 = v2[-1][10];
            v182 = v2[-1][0xb];
            v183 = v2[-1][0xc];
            v184 = v2[-1][0xd];
            v185 = v2[-1][0xe];
            v186 = v2[-1][0xf];
            v187 = (*v2)[0];
            v188 = (*v2)[1];
            v43._0_16_ = *v2;
            v45._0_16_ = v2[1];
            v141 = (*v2)[2];
            v142 = (*v2)[3];
            v143 = (*v2)[4];
            v144 = (*v2)[5];
            v145 = (*v2)[6];
            v146 = (*v2)[7];
            v147 = (*v2)[8];
            v148 = (*v2)[9];
            v149 = (*v2)[10];
            v150 = (*v2)[0xb];
            v151 = (*v2)[0xc];
            v152 = (*v2)[0xd];
            v153 = (*v2)[0xe];
            v154 = (*v2)[0xf];
            v155 = v2[1][0];
            v156 = v2[1][1];
            v46._0_16_ = *(&mut v2[1][2] as *mut [u8; 16]);
            v131._1_15_ = SUB1615(ZEXT916(CONCAT18(v140,CONCAT17(v139,CONCAT16(v138,CONCAT15(v137,CONCAT14(v136,CONCAT13(v135,CONCAT12(v134,CONCAT11(v133,v132))))))))) << 0x38,1);
            v131[0] = NEON_umaxv(v32._0_16_,1);
            if SUB164(v131._0_16_,0) & 1 != 0 { // branch-flip
              v36 = v32[0] & v5;
              v47[1] = v32[1] & v6;
              v47[2] = v32[2] & v7;
              v47[3] = v32[3] & v8;
              v47[4] = v32[4] & v9;
              v47[5] = v32[5] & v10;
              v47[6] = v32[6] & v11;
              v47[7] = v32[7] & v12;
              v47[8] = v32[8] & v13;
              v47[9] = v32[9] & v14;
              v47[10] = v32[10] & v15;
              v47[0xb] = v32[0xb] & v16;
              v47[0xc] = v32[0xc] & v17;
              v47[0xd] = v32[0xd] & v18;
              v47[0xe] = v32[0xe] & v19;
              v47[0xf] = v32[0xf] & v20;
              v32._0_16_ = NEON_ext(v47._0_16_,v47._0_16_,8,1);
              v59._0_4_ = (v47[1] as u32) << 0x10;
              v59._5_11_ = SUB1611(v47._0_16_,5);
              v59[4] = v47[2];
              v72._7_9_ = SUB169(v47._0_16_,7);
              v72._0_6_ = SUB166(v59._0_16_,0);
              v72[6] = v47[3];
              v84._9_7_ = SUB167(v47._0_16_,9);
              v84._0_8_ = SUB168(v72._0_16_,0);
              v84[8] = v47[4];
              v97._11_5_ = SUB165(v47._0_16_,0xb);
              v97._0_10_ = SUB1610(v84._0_16_,0);
              v97[10] = v47[5];
              v109._13_3_ = SUB163(v47._0_16_,0xd);
              v109._0_12_ = SUB1612(v97._0_16_,0);
              v109[0xc] = v47[6];
              v121._0_14_ = SUB1614(v109._0_16_,0);
              v121[0xe] = v47[7];
              v121[0xf] = v47[0xf];
              v48._2_14_ = SUB1614(v121._0_16_,2);
              v48._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v36);
              v60._4_12_ = SUB1612(v121._0_16_,4);
              v60._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v48._0_16_,0));
              v71._6_10_ = SUB1610(v121._0_16_,6);
              v71._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v60._0_16_,0));
              v83._8_8_ = SUB168(v121._0_16_,8);
              v83._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v71._0_16_,0));
              v91._10_6_ = SUB166(v121._0_16_,10);
              v91._0_9_ = SUB169(v83._0_16_,0);
              v91[9] = SUB161(v32._0_16_,4);
              v103._12_4_ = SUB164(v121._0_16_,0xc);
              v103._0_11_ = SUB1611(v91._0_16_,0);
              v103[0xb] = SUB161(v32._0_16_,5);
              v115._14_2_ = SUB162(v121._0_16_,0xe);
              v115._0_13_ = SUB1613(v103._0_16_,0);
              v115[0xd] = SUB161(v32._0_16_,6);
              v127._0_15_ = SUB1615(v115._0_16_,0);
              v127[0xf] = SUB161(v32._0_16_,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27,v48._0_2_ + ((v60._0_4_ as u32) >> 0x10) as i16 + ((v71._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v83._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v47[4]) + CONCAT11(SUB161(v32._0_16_,5),v47[5]) + CONCAT11(SUB161(v32._0_16_,6),v47[6]) + SUB162(v127._0_16_,0xe),0);
            }
            else {
              v25 = 0;
            }
            v33 = -(v157 == b':') & -(v173 == b'/') & v5;
            v40[1] = -(v158 == b':') & -(v174 == b'/') & v6;
            v40[2] = -(v159 == b':') & -(v175 == b'/') & v7;
            v40[3] = -(v160 == b':') & -(v176 == b'/') & v8;
            v40[4] = -(v161 == b':') & -(v177 == b'/') & v9;
            v40[5] = -(v162 == b':') & -(v178 == b'/') & v10;
            v40[6] = -(v163 == b':') & -(v179 == b'/') & v11;
            v40[7] = -(v164 == b':') & -(v180 == b'/') & v12;
            v40[8] = -(v165 == b':') & -(v181 == b'/') & v13;
            v40[9] = -(v166 == b':') & -(v182 == b'/') & v14;
            v40[10] = -(v167 == b':') & -(v183 == b'/') & v15;
            v40[0xb] = -(v168 == b':') & -(v184 == b'/') & v16;
            v40[0xc] = -(v169 == b':') & -(v185 == b'/') & v17;
            v40[0xd] = -(v170 == b':') & -(v186 == b'/') & v18;
            v40[0xe] = -(v171 == b':') & -(v187 == b'/') & v19;
            v40[0xf] = -(v172 == b':') & -(v188 == b'/') & v20;
            v32._0_16_ = NEON_ext(v40._0_16_,v40._0_16_,8,1);
            v53._0_4_ = (v40[1] as u32) << 0x10;
            v53._5_11_ = SUB1611(v40._0_16_,5);
            v53[4] = v40[2];
            v66._7_9_ = SUB169(v40._0_16_,7);
            v66._0_6_ = SUB166(v53._0_16_,0);
            v66[6] = v40[3];
            v78._9_7_ = SUB167(v40._0_16_,9);
            v78._0_8_ = SUB168(v66._0_16_,0);
            v78[8] = v40[4];
            v94._11_5_ = SUB165(v40._0_16_,0xb);
            v94._0_10_ = SUB1610(v78._0_16_,0);
            v94[10] = v40[5];
            v106._13_3_ = SUB163(v40._0_16_,0xd);
            v106._0_12_ = SUB1612(v94._0_16_,0);
            v106[0xc] = v40[6];
            v118._0_14_ = SUB1614(v106._0_16_,0);
            v118[0xe] = v40[7];
            v118[0xf] = v40[0xf];
            v41._2_14_ = SUB1614(v118._0_16_,2);
            v41._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v33);
            v54._4_12_ = SUB1612(v118._0_16_,4);
            v54._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v41._0_16_,0));
            v65._6_10_ = SUB1610(v118._0_16_,6);
            v65._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v54._0_16_,0));
            v77._8_8_ = SUB168(v118._0_16_,8);
            v77._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v65._0_16_,0));
            v88._10_6_ = SUB166(v118._0_16_,10);
            v88._0_9_ = SUB169(v77._0_16_,0);
            v88[9] = SUB161(v32._0_16_,4);
            v100._12_4_ = SUB164(v118._0_16_,0xc);
            v100._0_11_ = SUB1611(v88._0_16_,0);
            v100[0xb] = SUB161(v32._0_16_,5);
            v112._14_2_ = SUB162(v118._0_16_,0xe);
            v112._0_13_ = SUB1613(v100._0_16_,0);
            v112[0xd] = SUB161(v32._0_16_,6);
            v124._0_15_ = SUB1615(v112._0_16_,0);
            v124[0xf] = SUB161(v32._0_16_,7);
            v42 = v41._0_2_ + ((v54._0_4_ as u32) >> 0x10) as i16 + ((v65._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v77._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v40[4]) + CONCAT11(SUB161(v32._0_16_,5),v40[5]) + CONCAT11(SUB161(v32._0_16_,6),v40[6]) + SUB162(v124._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x10,v42,v25)) as u64;
            }
            v34 = -(SUB161(v43._0_16_,0) == b':') & -(v141 == b'/') & v5;
            v43[1] = -(SUB161(v43._0_16_,1) == b':') & -(v142 == b'/') & v6;
            v43[2] = -(SUB161(v43._0_16_,2) == b':') & -(v143 == b'/') & v7;
            v43[3] = -(SUB161(v43._0_16_,3) == b':') & -(v144 == b'/') & v8;
            v43[4] = -(SUB161(v43._0_16_,4) == b':') & -(v145 == b'/') & v9;
            v43[5] = -(SUB161(v43._0_16_,5) == b':') & -(v146 == b'/') & v10;
            v43[6] = -(SUB161(v43._0_16_,6) == b':') & -(v147 == b'/') & v11;
            v43[7] = -(SUB161(v43._0_16_,7) == b':') & -(v148 == b'/') & v12;
            v43[8] = -(SUB161(v43._0_16_,8) == b':') & -(v149 == b'/') & v13;
            v43[9] = -(SUB161(v43._0_16_,9) == b':') & -(v150 == b'/') & v14;
            v43[10] = -(SUB161(v43._0_16_,10) == b':') & -(v151 == b'/') & v15;
            v43[0xb] = -(SUB161(v43._0_16_,0xb) == b':') & -(v152 == b'/') & v16;
            v43[0xc] = -(SUB161(v43._0_16_,0xc) == b':') & -(v153 == b'/') & v17;
            v43[0xd] = -(SUB161(v43._0_16_,0xd) == b':') & -(v154 == b'/') & v18;
            v43[0xe] = -(SUB161(v43._0_16_,0xe) == b':') & -(v155 == b'/') & v19;
            v43[0xf] = -(SUB161(v43._0_16_,0xf) == b':') & -(v156 == b'/') & v20;
            v32._0_16_ = NEON_ext(v43._0_16_,v43._0_16_,8,1);
            v55._0_4_ = (v43[1] as u32) << 0x10;
            v55._5_11_ = SUB1611(v43._0_16_,5);
            v55[4] = v43[2];
            v68._7_9_ = SUB169(v43._0_16_,7);
            v68._0_6_ = SUB166(v55._0_16_,0);
            v68[6] = v43[3];
            v80._9_7_ = SUB167(v43._0_16_,9);
            v80._0_8_ = SUB168(v68._0_16_,0);
            v80[8] = v43[4];
            v95._11_5_ = SUB165(v43._0_16_,0xb);
            v95._0_10_ = SUB1610(v80._0_16_,0);
            v95[10] = v43[5];
            v107._13_3_ = SUB163(v43._0_16_,0xd);
            v107._0_12_ = SUB1612(v95._0_16_,0);
            v107[0xc] = v43[6];
            v119._0_14_ = SUB1614(v107._0_16_,0);
            v119[0xe] = v43[7];
            v119[0xf] = v43[0xf];
            v44._2_14_ = SUB1614(v119._0_16_,2);
            v44._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v34);
            v56._4_12_ = SUB1612(v119._0_16_,4);
            v56._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v44._0_16_,0));
            v67._6_10_ = SUB1610(v119._0_16_,6);
            v67._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v56._0_16_,0));
            v79._8_8_ = SUB168(v119._0_16_,8);
            v79._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v67._0_16_,0));
            v89._10_6_ = SUB166(v119._0_16_,10);
            v89._0_9_ = SUB169(v79._0_16_,0);
            v89[9] = SUB161(v32._0_16_,4);
            v101._12_4_ = SUB164(v119._0_16_,0xc);
            v101._0_11_ = SUB1611(v89._0_16_,0);
            v101[0xb] = SUB161(v32._0_16_,5);
            v113._14_2_ = SUB162(v119._0_16_,0xe);
            v113._0_13_ = SUB1613(v101._0_16_,0);
            v113[0xd] = SUB161(v32._0_16_,6);
            v125._0_15_ = SUB1615(v113._0_16_,0);
            v125[0xf] = SUB161(v32._0_16_,7);
            v42 = v44._0_2_ + ((v56._0_4_ as u32) >> 0x10) as i16 + ((v67._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v79._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v43[4]) + CONCAT11(SUB161(v32._0_16_,5),v43[5]) + CONCAT11(SUB161(v32._0_16_,6),v43[6]) + SUB162(v125._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x20,v42,v25)) as u64;
            }
            v35 = -(SUB161(v45._0_16_,0) == b':') & -(SUB161(v46._0_16_,0) == b'/') & v5;
            v45[1] = -(SUB161(v45._0_16_,1) == b':') & -(SUB161(v46._0_16_,1) == b'/') & v6;
            v45[2] = -(SUB161(v45._0_16_,2) == b':') & -(SUB161(v46._0_16_,2) == b'/') & v7;
            v45[3] = -(SUB161(v45._0_16_,3) == b':') & -(SUB161(v46._0_16_,3) == b'/') & v8;
            v45[4] = -(SUB161(v45._0_16_,4) == b':') & -(SUB161(v46._0_16_,4) == b'/') & v9;
            v45[5] = -(SUB161(v45._0_16_,5) == b':') & -(SUB161(v46._0_16_,5) == b'/') & v10;
            v45[6] = -(SUB161(v45._0_16_,6) == b':') & -(SUB161(v46._0_16_,6) == b'/') & v11;
            v45[7] = -(SUB161(v45._0_16_,7) == b':') & -(SUB161(v46._0_16_,7) == b'/') & v12;
            v45[8] = -(SUB161(v45._0_16_,8) == b':') & -(SUB161(v46._0_16_,8) == b'/') & v13;
            v45[9] = -(SUB161(v45._0_16_,9) == b':') & -(SUB161(v46._0_16_,9) == b'/') & v14;
            v45[10] = -(SUB161(v45._0_16_,10) == b':') & -(SUB161(v46._0_16_,10) == b'/') & v15;
            v45[0xb] = -(SUB161(v45._0_16_,0xb) == b':') & -(SUB161(v46._0_16_,0xb) == b'/') & v16;
            v45[0xc] = -(SUB161(v45._0_16_,0xc) == b':') & -(SUB161(v46._0_16_,0xc) == b'/') & v17;
            v45[0xd] = -(SUB161(v45._0_16_,0xd) == b':') & -(SUB161(v46._0_16_,0xd) == b'/') & v18;
            v45[0xe] = -(SUB161(v45._0_16_,0xe) == b':') & -(SUB161(v46._0_16_,0xe) == b'/') & v19;
            v45[0xf] = -(SUB161(v45._0_16_,0xf) == b':') & -(SUB161(v46._0_16_,0xf) == b'/') & v20;
            v32._0_16_ = NEON_ext(v45._0_16_,v45._0_16_,8,1);
            v57._0_4_ = (v45[1] as u32) << 0x10;
            v57._5_11_ = SUB1611(v45._0_16_,5);
            v57[4] = v45[2];
            v70._7_9_ = SUB169(v45._0_16_,7);
            v70._0_6_ = SUB166(v57._0_16_,0);
            v70[6] = v45[3];
            v82._9_7_ = SUB167(v45._0_16_,9);
            v82._0_8_ = SUB168(v70._0_16_,0);
            v82[8] = v45[4];
            v96._11_5_ = SUB165(v45._0_16_,0xb);
            v96._0_10_ = SUB1610(v82._0_16_,0);
            v96[10] = v45[5];
            v108._13_3_ = SUB163(v45._0_16_,0xd);
            v108._0_12_ = SUB1612(v96._0_16_,0);
            v108[0xc] = v45[6];
            v120._0_14_ = SUB1614(v108._0_16_,0);
            v120[0xe] = v45[7];
            v120[0xf] = v45[0xf];
            v46._2_14_ = SUB1614(v120._0_16_,2);
            v46._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v35);
            v58._4_12_ = SUB1612(v120._0_16_,4);
            v58._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v46._0_16_,0));
            v69._6_10_ = SUB1610(v120._0_16_,6);
            v69._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v58._0_16_,0));
            v81._8_8_ = SUB168(v120._0_16_,8);
            v81._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v69._0_16_,0));
            v90._10_6_ = SUB166(v120._0_16_,10);
            v90._0_9_ = SUB169(v81._0_16_,0);
            v90[9] = SUB161(v32._0_16_,4);
            v102._12_4_ = SUB164(v120._0_16_,0xc);
            v102._0_11_ = SUB1611(v90._0_16_,0);
            v102[0xb] = SUB161(v32._0_16_,5);
            v114._14_2_ = SUB162(v120._0_16_,0xe);
            v114._0_13_ = SUB1613(v102._0_16_,0);
            v114[0xd] = SUB161(v32._0_16_,6);
            v126._0_15_ = SUB1615(v114._0_16_,0);
            v126[0xf] = SUB161(v32._0_16_,7);
            v42 = v46._0_2_ + ((v58._0_4_ as u32) >> 0x10) as i16 + ((v69._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v81._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v45[4]) + CONCAT11(SUB161(v32._0_16_,5),v45[5]) + CONCAT11(SUB161(v32._0_16_,6),v45[6]) + SUB162(v126._0_16_,0xe);
            if v42 != 0 {
              v25 = (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v27 + 0x30,v42,v25)) as u64;
            }
            v28 = v27 + 0x40;
            if !((v27 + 0x82 < v4 && (v27 = v27 + 0x40, v28 = v27, v25 & 1 == 0))) {
              break;
            }
          }
        }
        else {
          v25 = 0;
          v28 = 0;
        }
        v20 = dat_10774e81f;
        v19 = dat_10774e81e;
        v18 = dat_10774e81d;
        v17 = dat_10774e81c;
        v16 = dat_10774e81b;
        v15 = dat_10774e81a;
        v14 = dat_10774e819;
        v13 = dat_10774e818;
        v12 = dat_10774e817;
        v11 = dat_10774e816;
        v10 = dat_10774e815;
        v9 = dat_10774e814;
        v8 = dat_10774e813;
        v7 = dat_10774e812;
        v6 = dat_10774e811;
        v5 = dat_10774e810;
        if (v25 & 1 == 0 && (v28 + 0x12 < v4)) {
          loop {
            v1 = (v3 as i64 + v28) as *mut u8;
            v29[0] = -(*v1 == b':') & -(v1[2] == b'/');
            v29[1] = -(v1[1] == b':') & -(v1[3] == b'/');
            v29[2] = -(v1[2] == b':') & -(v1[4] == b'/');
            v29[3] = -(v1[3] == b':') & -(v1[5] == b'/');
            v29[4] = -(v1[4] == b':') & -(v1[6] == b'/');
            v29[5] = -(v1[5] == b':') & -(v1[7] == b'/');
            v29[6] = -(v1[6] == b':') & -(v1[8] == b'/');
            v29[7] = -(v1[7] == b':') & -(v1[9] == b'/');
            v29[8] = -(v1[8] == b':') & -(v1[10] == b'/');
            v29[9] = -(v1[9] == b':') & -(v1[0xb] == b'/');
            v29[10] = -(v1[10] == b':') & -(v1[0xc] == b'/');
            v29[0xb] = -(v1[0xb] == b':') & -(v1[0xd] == b'/');
            v29[0xc] = -(v1[0xc] == b':') & -(v1[0xe] == b'/');
            v29[0xd] = -(v1[0xd] == b':') & -(v1[0xf] == b'/');
            v29[0xe] = -(v1[0xe] == b':') & -(v1[0x10] == b'/');
            v29[0xf] = -(v1[0xf] == b':') & -(v1[0x11] == b'/');
            v129._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == b'/'),CONCAT17(-(v1[0x10] == b'/'),CONCAT16(-(v1[0xf] == b'/'),CONCAT15(-(v1[0xe] == b'/'),CONCAT14(-(v1[0xd] == b'/'),CONCAT13(-(v1[0xc] == b'/'),CONCAT12(-(v1[0xb] == b'/'),CONCAT11(-(v1[10] == b'/'),-(v1[9] == b'/')))))))))) << 0x38,1);
            v129[0] = NEON_umaxv(v29._0_16_,1);
            if SUB164(v129._0_16_,0) & 1 != 0 { // branch-flip
              v30 = v29[0] & v5;
              v38[1] = v29[1] & v6;
              v38[2] = v29[2] & v7;
              v38[3] = v29[3] & v8;
              v38[4] = v29[4] & v9;
              v38[5] = v29[5] & v10;
              v38[6] = v29[6] & v11;
              v38[7] = v29[7] & v12;
              v38[8] = v29[8] & v13;
              v38[9] = v29[9] & v14;
              v38[10] = v29[10] & v15;
              v38[0xb] = v29[0xb] & v16;
              v38[0xc] = v29[0xc] & v17;
              v38[0xd] = v29[0xd] & v18;
              v38[0xe] = v29[0xe] & v19;
              v38[0xf] = v29[0xf] & v20;
              v32._0_16_ = NEON_ext(v38._0_16_,v38._0_16_,8,1);
              v51._0_4_ = (v38[1] as u32) << 0x10;
              v51._5_11_ = SUB1611(v38._0_16_,5);
              v51[4] = v38[2];
              v64._7_9_ = SUB169(v38._0_16_,7);
              v64._0_6_ = SUB166(v51._0_16_,0);
              v64[6] = v38[3];
              v76._9_7_ = SUB167(v38._0_16_,9);
              v76._0_8_ = SUB168(v64._0_16_,0);
              v76[8] = v38[4];
              v93._11_5_ = SUB165(v38._0_16_,0xb);
              v93._0_10_ = SUB1610(v76._0_16_,0);
              v93[10] = v38[5];
              v105._13_3_ = SUB163(v38._0_16_,0xd);
              v105._0_12_ = SUB1612(v93._0_16_,0);
              v105[0xc] = v38[6];
              v117._0_14_ = SUB1614(v105._0_16_,0);
              v117[0xe] = v38[7];
              v117[0xf] = v38[0xf];
              v39._2_14_ = SUB1614(v117._0_16_,2);
              v39._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v30);
              v52._4_12_ = SUB1612(v117._0_16_,4);
              v52._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v39._0_16_,0));
              v63._6_10_ = SUB1610(v117._0_16_,6);
              v63._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v52._0_16_,0));
              v75._8_8_ = SUB168(v117._0_16_,8);
              v75._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v63._0_16_,0));
              v87._10_6_ = SUB166(v117._0_16_,10);
              v87._0_9_ = SUB169(v75._0_16_,0);
              v87[9] = SUB161(v32._0_16_,4);
              v99._12_4_ = SUB164(v117._0_16_,0xc);
              v99._0_11_ = SUB1611(v87._0_16_,0);
              v99[0xb] = SUB161(v32._0_16_,5);
              v111._14_2_ = SUB162(v117._0_16_,0xe);
              v111._0_13_ = SUB1613(v99._0_16_,0);
              v111[0xd] = SUB161(v32._0_16_,6);
              v123._0_15_ = SUB1615(v111._0_16_,0);
              v123[0xf] = SUB161(v32._0_16_,7);
              v25 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v28,v39._0_2_ + ((v52._0_4_ as u32) >> 0x10) as i16 + ((v63._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v75._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v38[4]) + CONCAT11(SUB161(v32._0_16_,5),v38[5]) + CONCAT11(SUB161(v32._0_16_,6),v38[6]) + SUB162(v123._0_16_,0xe),0);
            }
            else {
              v25 = 0;
            }
            if !((v28 + 0x22 < v4 && (v28 = v28 + 0x10, v25 & 1 == 0))) {
              break;
            }
          }
        }
        v1 = (v3 as i64 + (v4 - 0x12)) as *mut u8;
        v31[0] = -(*v1 == b':') & -(v1[2] == b'/');
        v31[1] = -(v1[1] == b':') & -(v1[3] == b'/');
        v31[2] = -(v1[2] == b':') & -(v1[4] == b'/');
        v31[3] = -(v1[3] == b':') & -(v1[5] == b'/');
        v31[4] = -(v1[4] == b':') & -(v1[6] == b'/');
        v31[5] = -(v1[5] == b':') & -(v1[7] == b'/');
        v31[6] = -(v1[6] == b':') & -(v1[8] == b'/');
        v31[7] = -(v1[7] == b':') & -(v1[9] == b'/');
        v31[8] = -(v1[8] == b':') & -(v1[10] == b'/');
        v31[9] = -(v1[9] == b':') & -(v1[0xb] == b'/');
        v31[10] = -(v1[10] == b':') & -(v1[0xc] == b'/');
        v31[0xb] = -(v1[0xb] == b':') & -(v1[0xd] == b'/');
        v31[0xc] = -(v1[0xc] == b':') & -(v1[0xe] == b'/');
        v31[0xd] = -(v1[0xd] == b':') & -(v1[0xf] == b'/');
        v31[0xe] = -(v1[0xe] == b':') & -(v1[0x10] == b'/');
        v31[0xf] = -(v1[0xf] == b':') & -(v1[0x11] == b'/');
        v130._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x11] == b'/'),CONCAT17(-(v1[0x10] == b'/'),CONCAT16(-(v1[0xf] == b'/'),CONCAT15(-(v1[0xe] == b'/'),CONCAT14(-(v1[0xd] == b'/'),CONCAT13(-(v1[0xc] == b'/'),CONCAT12(-(v1[0xb] == b'/'),CONCAT11(-(v1[10] == b'/'),-(v1[9] == b'/')))))))))) << 0x38,1);
        v130[0] = NEON_umaxv(v31._0_16_,1);
        if SUB164(v130._0_16_,0) & 1 != 0 { // branch-flip
          v37 = v31[0] & dat_10774e810;
          v49[1] = v31[1] & dat_10774e811;
          v49[2] = v31[2] & dat_10774e812;
          v49[3] = v31[3] & dat_10774e813;
          v49[4] = v31[4] & dat_10774e814;
          v49[5] = v31[5] & dat_10774e815;
          v49[6] = v31[6] & dat_10774e816;
          v49[7] = v31[7] & dat_10774e817;
          v49[8] = v31[8] & dat_10774e818;
          v49[9] = v31[9] & dat_10774e819;
          v49[10] = v31[10] & dat_10774e81a;
          v49[0xb] = v31[0xb] & dat_10774e81b;
          v49[0xc] = v31[0xc] & dat_10774e81c;
          v49[0xd] = v31[0xd] & dat_10774e81d;
          v49[0xe] = v31[0xe] & dat_10774e81e;
          v49[0xf] = v31[0xf] & dat_10774e81f;
          v32._0_16_ = NEON_ext(v49._0_16_,v49._0_16_,8,1);
          v61._0_4_ = (v49[1] as u32) << 0x10;
          v61._5_11_ = SUB1611(v49._0_16_,5);
          v61[4] = v49[2];
          v74._7_9_ = SUB169(v49._0_16_,7);
          v74._0_6_ = SUB166(v61._0_16_,0);
          v74[6] = v49[3];
          v86._9_7_ = SUB167(v49._0_16_,9);
          v86._0_8_ = SUB168(v74._0_16_,0);
          v86[8] = v49[4];
          v98._11_5_ = SUB165(v49._0_16_,0xb);
          v98._0_10_ = SUB1610(v86._0_16_,0);
          v98[10] = v49[5];
          v110._13_3_ = SUB163(v49._0_16_,0xd);
          v110._0_12_ = SUB1612(v98._0_16_,0);
          v110[0xc] = v49[6];
          v122._0_14_ = SUB1614(v110._0_16_,0);
          v122[0xe] = v49[7];
          v122[0xf] = v49[0xf];
          v50._2_14_ = SUB1614(v122._0_16_,2);
          v50._0_2_ = CONCAT11(SUB161(v32._0_16_,0),v37);
          v62._4_12_ = SUB1612(v122._0_16_,4);
          v62._0_4_ = CONCAT13(SUB161(v32._0_16_,1),SUB163(v50._0_16_,0));
          v73._6_10_ = SUB1610(v122._0_16_,6);
          v73._0_6_ = CONCAT15(SUB161(v32._0_16_,2),SUB165(v62._0_16_,0));
          v85._8_8_ = SUB168(v122._0_16_,8);
          v85._0_8_ = CONCAT17(SUB161(v32._0_16_,3),SUB167(v73._0_16_,0));
          v92._10_6_ = SUB166(v122._0_16_,10);
          v92._0_9_ = SUB169(v85._0_16_,0);
          v92[9] = SUB161(v32._0_16_,4);
          v104._12_4_ = SUB164(v122._0_16_,0xc);
          v104._0_11_ = SUB1611(v92._0_16_,0);
          v104[0xb] = SUB161(v32._0_16_,5);
          v116._14_2_ = SUB162(v122._0_16_,0xe);
          v116._0_13_ = SUB1613(v104._0_16_,0);
          v116[0xd] = SUB161(v32._0_16_,6);
          v128._0_15_ = SUB1615(v116._0_16_,0);
          v128[0xf] = SUB161(v32._0_16_,7);
          if (v25 as u32 | __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsltTK35yF6pL_14delta_headless(&mut v21,v4 - 0x12,v50._0_2_ + ((v62._0_4_ as u32) >> 0x10) as i16 + ((v73._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v85._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v32._0_16_,4),v49[4]) + CONCAT11(SUB161(v32._0_16_,5),v49[5]) + CONCAT11(SUB161(v32._0_16_,6),v49[6]) + SUB162(v128._0_16_,0xe),v25)) & 1 != 0 {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
        }
        else if v25 & 1 != 0 {
          /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
        }
      }
      else {
        v25 = v4 + 1;
        v26 = v3;
        loop {
          if *v26 == 0x2f3a && *(&mut v26[1] as *mut u8) == b'/' {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
          v26 = (v26 as i64 + 1) as *mut i16;
          v25 -= 1;
          if !(4 <= v25) {
            break;
          }
        }
      }
    }
    else if (v4 == 3 && (*v3 == 0x2f3a && *(&mut v3[1] as *mut u8) == b'/')) {
      /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
    }
    v193 = core::ptr::null_mut__;
    v196 = 1;
    v195 = 0x3a0000003a;
    v21 = v3;
    v192 = v4;
    v194 = v4;
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v23,&mut v21);
    if v23[0] & 1 != 0 {
      if 0x10 <= v191 { // branch-flip
        if __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x40,v3,v191) == 1 {
// label_101929584:
          *a0 = 1;
          v27 = a1[1];
          a0[1] = *a1;
          a0[2] = v27;
          a0[3] = a1[2];
          return;
        }
      }
      else {
        while v191 != 0 {
          v26 = (v3 as i64 + 1) as *mut i16;
          if *(v3 as *mut u8) == b'@' {
            /* kuna: unstructured goto to label_101929584 */ panic!("kuna: unstructured goto to label_101929584");
          }
          v191 -= 1;
          v3 = v26;
        }
      }
    }
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&mut v21,a1);
  }
  else {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&mut v21);
    if v21 == 0xffffffffffffffff as *mut i16 {
      v24 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECsltTK35yF6pL_14delta_headless(v192,0x107dbb185,0x25);
      *a0 = 2;
      a0[1] = v24;
      return;
    }
    v22 = v21;
    v189 = v192;
    v190 = v193 as u64;
    __RNvCsltTK35yF6pL_14delta_headless13absolute_path(&mut v21,&mut v22);
  }
  if v21 == 0xffffffffffffffff as *mut i16 {
    *a0 = 2;
    a0[1] = v192;
    return;
  }
  *a0 = 0;
  a0[1] = v21 as u64;
  a0[2] = v192;
  a0[3] = v193 as u64;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1019297f8; symbol: __RNvCsltTK35yF6pL_14delta_headless19build_turn_observer
// Demangled: delta_headless::build_turn_observer
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless19build_turn_observer(mut a0: *mut u32, mut a1: *mut (), mut a2: *mut (), mut a3: u64, mut a4: u64, mut a5: u64, mut a6: *mut ())
{
  let mut v1: i64; // x10
  let mut v2: i64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: [u8; 16]; // q0 | q1 | q2 | ram 0x107d96e80 | ram 0x1095c8c70 | stack - 0x2af8 | stack - 0x2b00 | stack - 0x7e90 | x1:x0
  let mut v5: [u8; 5152]; // stack - 0x54e8
  let mut v6: [u8; 5168]; // stack - 0x6918
  let mut v7: [u8; 3600]; // stack - 0x7e70
  let mut v8: [u8; 312]; // stack - 0x6a50
  let mut v9: u64; // stack - 0x2b60
  let mut v10: [u8; 32]; // stack - 0x14a8
  let mut v11: [u8; 8]; // stack - 0x2b08
  let mut v12: [u8; 8]; // stack - 0x14c8
  let mut v13: [u32; 2]; // stack - 0x1488
  let mut v14: [u8; 5168]; // stack - 0x3f90
  let mut v15: u64; // stack - 0x2ae8
  let mut v16: *mut u64; // stack - 0x40c8 | x0
  let mut v17: *mut u64; // x0 | x1 | x20 | x8 | x9
  let mut v18: *mut i64; // x0 | x26
  let mut v19: *mut [u8; 16]; // x0 | x24
  let mut v20: *mut [u8; 16]; // x0 | x25
  let mut v21: *mut (); // x0 | x20
  let mut v22: u64; // x22 | x8
  let mut v23: i64; // x12 | x9
  let mut v24: u64; // x22 | x8
  let mut v25: u32; // w23
  let mut v26: *mut [u8; 16]; // x0 | x25
  let mut v27: i64; // stack - 0x2b00 | tmp_ldxn | x26 | x8
  let mut v28: *mut u8; // x27
  let mut v29: i64; // xzr
  let mut v30: [u8; 16]; // d0 | q0
  let mut v31: u64; // d1
  let mut v32: [u8; 16]; // q1
  let mut v33: u64; // q1
  let mut v34: [u8; 16]; // q2
  let mut v35: [u8; 16]; // q4
  let mut v36: u64; // stack - 0x7060
  let mut v37: u64; // stack - 0x40c0
  let mut v38: u64; // stack - 0x2b58
  let mut v39: u64; // stack - 0x2b50
  let mut v40: i64; // stack - 0x2b28 | x0 | x25
  let mut v41: i64; // stack - 0x2b20 | x1 | x26
  let mut v42: u64; // stack - 0x2b18 | x22 | x3
  let mut v43: u64; // stack - 0x2b10 | stack - 0x7e78 | x10 | x2
  let mut v44: i64; // stack - 0x2b00 | x8
  let mut v45: u64; // stack - 0x2af8
  let mut v46: u64; // stack - 0x2af0 | x8
  let mut v47: *mut *const (); // stack - 0x2ae0
  let mut v48: *mut (); // stack - 0x14d0 | x19 | x5
  let mut v49: i64; // stack - 0x14c0 | x0
  let mut v50: [u8; 16]; // q0 | q2 | ram 0x107d96e80 | stack - 0x1480 | stack - 0x7e90
  let mut v51: u64; // d0 | stack - 0x1470
  
  v36 = 0;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
  if v17 != core::ptr::null_mut__ { // branch-flip
    v28 = v5;
    *v17 = a5;
    v16 = v17;
    v37 = 0x1095c9538;
    memcpy(v6,v5,0x1430);
    v18 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v18[2] as *mut u8) != 0x1 {
      /* kuna: unstructured goto to label_1019299b8 */ panic!("kuna: unstructured goto to label_1019299b8");
    }
    v40 = *v18;
    v41 = v18[1];
  }
  else {
    v18 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8) as *mut i64;
// label_1019299b8:
    v4._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v41 = SUB168(v4._0_16_,8);
    v40 = SUB168(v4._0_16_,0);
    v18[1] = v41;
    *(&mut v18[2] as *mut u8) = 1;
  }
  *v18 = v40 + 1;
  memcpy(v7,a1,0x1420);
  memcpy(v8,a2,0x138);
  memcpy(v5,v7,0x2988);
  v4._0_16_ = dat_1095c8c70;
  *(&mut v28[0x29a0] as *mut [u8; 16]) = dat_1095c8c60;
  v9 = 0;
  v38 = 8;
  v39 = 0;
  *(&mut v28[0x29b0] as *mut [u8; 16]) = v4._0_16_;
  *((a6 as i64 + 0x568) as *mut i64) = *((a6 as i64 + 0x568) as *mut i64) + 1;
  v27 = *((a6 as i64 + 0x48) as *mut i64);
  v42 = a4; // branch-flip
  v43 = a3;
  if *((v27 + 0x10) as *mut i64) != 0 {
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(v27 + 0x10);
    v24 = *((v27 + 0x28) as *mut u64);
    v22 = *((v27 + 0x30) as *mut u32) as u64;
    if v24 <= v22 {
// label_1019299f8:
      if 0xfffffffe < v24 {
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_fullworktree_not_foundfile_backed_buffer_inode_must_have_a_file_pathdeltadb::client_,0xf,0x1095c9568); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if v24 == *((v27 + 0x18) as *mut u64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(v27 + 0x18);
      }
      v17 = (*((v27 + 0x20) as *mut i64) + v24 * 0x10) as *mut u64;
      v25 = 1;
      *v17 = 1;
      *(&mut v17[1] as *mut u32) = 1;
      *((v27 + 0x28) as *mut u64) = v24 + 1;
      *((v27 + 0x30) as *mut i32) = v24 as i32 + 1;
      /* kuna: unstructured goto to label_101929a3c */ panic!("kuna: unstructured goto to label_101929a3c");
    }
  }
  else {
    *((v27 + 0x10) as *mut i64) = 8;
    v24 = *((v27 + 0x28) as *mut u64);
    v22 = *((v27 + 0x30) as *mut u32) as u64;
    if v24 <= v22 {
      /* kuna: unstructured goto to label_1019299f8 */ panic!("kuna: unstructured goto to label_1019299f8");
    }
  }
  v17 = (*((v27 + 0x20) as *mut i64) + v22 * 0x10) as *mut u64;
  v25 = *(&mut v17[1] as *mut u32) | 1;
  *((v27 + 0x30) as *mut u32) = *(v17 as *mut u32);
  *v17 = 1;
  *(&mut v17[1] as *mut u32) = v25;
  v24 = v22;
// label_101929a3c:
  v26 = &mut v9 as *mut [u8; 16];
  *((v27 + 0x34) as *mut i32) = *((v27 + 0x34) as *mut i32) + 1;
  v18 = (v27 + 0x10) as *mut i64;
  if *v18 == 8 {
    *v18 = v29;
    /* kuna: unstructured goto to label_101929a60 */ panic!("kuna: unstructured goto to label_101929a60");
  }
// label_101929d54:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v18,0);
// label_101929a60:
  v4._0_16_ = dat_107d96e80;
  v27 = *((a6 as i64 + 0x48) as *mut i64);
  loop {
    v23 = *((v27 + 8) as *mut i64);
// label_101929a70:
    if v23 != -1 {
      if 0 <= v23 {
        /* kuna: unstructured goto to label_101929a7c */ panic!("kuna: unstructured goto to label_101929a7c");
      }
      v15 = 0x1095c9060;
      v47 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&mut v15,0x1095c9070);
      /* kuna: unstructured goto to label_101929d30 */ panic!("kuna: unstructured goto to label_101929d30");
    }
    InstructionSynchronizationBarrier();
  }
// label_101929a7c:
  v1 = v23 + 1;
  v2 = *((v27 + 8) as *mut i64);
  v3 = v2 != v23;
  v23 = v2;
  if v3 {
    /* kuna: unstructured goto to label_101929a70 */ panic!("kuna: unstructured goto to label_101929a70");
  }
  *((v27 + 8) as *mut i64) = v1;
  *(&mut v28[0x29e0] as *mut u32) = v25;
  *(&mut v28[0x29e4] as *mut u32) = v24 as u32;
  *(&mut v28[0x29f0] as *mut [u8; 16]) = dat_107d96e80;
  v44 = v27;
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,v11);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v12,v11);
  v48 = a6;
  memcpy(v13,v5,0x1420);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
  if v19 != core::ptr::null_mut__ { // branch-flip
    v30._8_8_ = 1;
    v30._0_8_ = 1;
    v31 = *(v26[2] as *mut u64);
    v33 = *((v26[2] as i64 + 8) as *mut u64);
    v34 = v26[3];
    v35 = *v26;
    v19[2] = v26[1];
    *(v19[3] as *mut u64) = v31;
    *(&mut v19[3][8] as *mut u64) = v33;
    v32 = v26[4];
    v19[4] = v34;
    v19[5] = v32;
    *v19 = v30._0_16_;
    v19[1] = v35;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1440,8) as *mut [u8; 16];
    if v20 != core::ptr::null_mut__ {
      *(*v20 as *mut u64) = 1;
      *((*v20 as i64 + 8) as *mut u64) = 1;
      memcpy(&mut v20[1],v14,0x1430);
      __RNvMs0_NtCs9gzNNEMJy83_12delta_runner4turnNtB5_18ThreadTurnObserver3new(&mut v15,v13,&mut v16,a3,v19,0x1095c8d38,v20,0x1095c8d78);
      if v49 != -1 {
        v27 = *((v49 + 8) as *mut i64);
        *((v49 + 8) as *mut i64) = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,0x50,8);
        }
      }
      if *((a6 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
        v51 = *((*((a6 as i64 + 0x140) as *mut i64) + *((a6 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
      }
      else {
        v51 = 0;
      }
      *(&mut v28[0x4080] as *mut u64) = *(&mut v28[0x4040] as *mut u64);
      *(&mut v28[0x4088] as *mut u64) = *(&mut v28[0x4048] as *mut u64);
      *(&mut v28[0x4090] as *mut [u8; 16]) = *(&mut v28[0x4050] as *mut [u8; 16]);
      v50._0_16_ = v4._0_16_;
      v13[0] = 5;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a6,v13);
      v4._8_8_ = v45;
      v4._0_8_ = v44;
      *(&mut a0[2] as *mut [u8; 16]) = v4._0_16_;
      *(&mut a0[6] as *mut u64) = v46;
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless(a6 as i64 + 0x58,v25,v24);
      *a0 = v25;
      a0[1] = v24 as u32;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1618,8) as *mut ();
      v26 = v20;
      if v21 != core::ptr::null_mut__ {
        memcpy(v21,&mut v15,0x1618);
        v4._0_16_ = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless(a6 as i64 + 0x28,v25,v24,v21,0x1095c8bc8);
        v17 = SUB168(v4._0_16_,8);
        if SUB168(v4._0_16_,0) != 0 {
          if *v17 as *mut *const () != core::ptr::null_mut__ {
            (*(*v17 as *mut *const ()))();
          }
          if v17[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v4._0_16_,0),v17[1],v17[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a6);
        return;
      }
      /* kuna: unstructured goto to label_101929d48 */ panic!("kuna: unstructured goto to label_101929d48");
    }
  }
  else {
// label_101929d30:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1440);
// label_101929d48:
  v18 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1618) as *mut i64;
  /* kuna: unstructured goto to label_101929d54 */ panic!("kuna: unstructured goto to label_101929d54");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101929d78; symbol: __RNvCsltTK35yF6pL_14delta_headless34build_context_with_workspace_store
// Demangled: delta_headless::build_context_with_workspace_store
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless34build_context_with_workspace_store(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut (), mut a3: u64, mut a4: *mut i64, mut a5: u64, mut a6: *mut u64, mut a7: *mut i64, mut a8: u64, mut a9: *mut [u8; 16], mut a10: u8, mut a11: *mut ())
{
  let mut v1: i64; // x10
  let mut v2: i64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: *mut u64; // stack - 0x7e0 | x15
  let mut v5: *mut u64; // stack - 0x7d8 | x14
  let mut v6: u16; // stack - 0x7f8 | w9
  let mut v7: *mut [u8; 16]; // stack + 0x8 | x24
  let mut v8: u8; // stack + 0x10 | stack - 0x864 | w13 | w8
  let mut v9: i64; // stack - 0x7b0 | x8
  let mut v10: u32; // stack - 0x820
  let mut v11: u64; // d1 | stack - 0xb0
  let mut v12: u32; // stack - 0x7d0 | w25
  let mut v13: *mut i64; // q0 | stack - 0x7c0 | stack - 0x818 | x10
  let mut v14: [u8; 16]; // q0 | stack - 0x90
  let mut v15: i64; // stack - 0x7c8 | tmp_ldxn | x0 | x11 | x24 | x8 | x9
  let mut v16: *mut u64; // x0 | x1 | x20 | x27 | x8 | x9
  let mut v17: *mut (); // x0 | x20
  let mut v18: *mut i64; // x1
  let mut v19: *mut i64; // stack - 0x7c0 | stack - 0x818 | stack - 0x820 | x0 | x1 | x21 | x8
  let mut v20: u64; // x22 | x8
  let mut v21: i64; // stack - 0x7b8 | stack - 0x810 | x12 | x9
  let mut v22: *mut i64; // stack - 0x818 | stack - 0x848 | x1 | x10 | x21 | x4
  let mut v23: *mut u64; // stack - 0x7f0 | x11
  let mut v24: u64; // stack + 0x0 | stack - 0x800 | stack - 0x870 | x12 | x14 | x8
  let mut v25: u64; // x13 | x14 | x16 | x22 | x8
  let mut v26: *mut u64; // stack - 0x7e8 | x13
  let mut v27: *mut u64; // stack - 0x828 | x20 | x6
  let mut v28: *mut (); // stack + 0x18 | stack - 0x820 | stack - 0x830 | x2 | x23
  let mut v29: u32; // stack - 0x7d0 | w25
  let mut v30: *mut u64; // x0 | x27
  let mut v31: *mut u64; // x0 | x28
  let mut v32: i64; // xzr
  let mut v33: [u8; 16]; // q0 | stack - 0x810 | x1:x0
  let mut v34: u64; // q0
  let mut v35: u64; // d1
  let mut v36: u64; // q1
  let mut v37: u64; // stack - 0x850 | x10 | x22 | x3
  let mut v38: *mut i64; // stack - 0x848 | x21 | x4 | x8
  let mut v39: *mut (); // stack - 0x830 | x2 | x23 | x8
  let mut v40: *mut u64; // stack - 0x828 | x20 | x6 | x9
  let mut v41: u32; // stack - 0x81c
  let mut v42: i64; // stack - 0x7b8 | stack - 0x810 | x0 | x8
  let mut v43: u64; // d0 | stack - 0x808
  let mut v44: u64; // d1 | stack - 0x800 | stack - 0xb0 | x12
  let mut v45: u64; // q1 | stack - 0x7f8 | stack - 0xa8
  let mut v46: [u8; 16]; // q2 | stack - 0x7f0 | stack - 0xa0
  let mut v47: *mut u64; // stack - 0x7e0 | x15
  let mut v48: *mut u64; // stack - 0x7d8 | x14
  let mut v49: u32; // stack - 0x7cc | w22
  let mut v50: i64; // stack - 0x7c8 | x8
  let mut v51: *mut i64; // stack - 0x7c0 | stack - 0x818
  let mut v52: i64; // stack - 0x7b8 | stack - 0x810 | x8
  let mut v53: *mut *const (); // stack - 0x7a8 | x9
  let mut v54: u64; // q1 | stack - 0xa8
  let mut v55: [u8; 16]; // q2 | stack - 0xa0
  let mut v56: [u8; 16]; // q1 | stack - 0x80
  
  v19 = *((a1 as i64 + 0x10) as *mut *mut i64);
  v15 = *v19;
  *v19 = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v6 = *((a1 as i64 + 0x38) as *mut u16);
  v22 = *((a1 as i64 + 0x18) as *mut *mut i64);
  v15 = *v22;
  *v22 = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v33 = *((a1 as i64 + 0x20) as *mut [u8; 16]);
  v15 = **((a1 as i64 + 0x28) as *mut *mut i64);
  **((a1 as i64 + 0x28) as *mut *mut i64) = v15 + 1;
  if v15 < 0 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v24 = *((a1 as i64 + 0x30) as *mut u64);
  v23 = *((a1 as i64 + 0x40) as *mut *mut u64);
  v25 = *v23;
  *v23 = v25 + 1;
  if 0xffffffffffffffff <= v25 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v26 = *((a1 as i64 + 0x48) as *mut *mut u64);
  v25 = *v26;
  *v26 = v25 + 1;
  if 0xffffffffffffffff <= v25 {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v4 = *((a1 as i64 + 0x50) as *mut *mut u64);
  v5 = *((a1 as i64 + 0x58) as *mut *mut u64);
  v25 = *v4;
  *v4 = v25 + 1;
  if (0xffffffffffffffff <= v25 || (v25 = *v5, *v5 = v25 + 1, 0xffffffffffffffff <= v25)) {
    (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
    return;
  }
  v41 = ((v19 as u64) >> 0x20) as u32;
  v10 = SUB84(v19,0);
  v43 = SUB168(v33,8);
  v42 = SUB168(v33,0);
  v45 = CONCAT62(v45._2_6_,v6);
  v46._8_8_ = v26 as u64;
  v46._0_8_ = v23 as u64;
  v13 = v22;
  v44 = v24;
  v47 = v4;
  v48 = v5;
  __RNvMse_Cs22YO9kUvf1T_14worktree_mountNtB5_18WorktreeMountStore3new(&mut v9,&mut v10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x140,8) as *mut u64;
  if v16 != core::ptr::null_mut__ { // branch-flip
    *v16 = 1;
    v16[1] = 1;
    memcpy(&mut v16[2],&mut v9,0x130);
    v28 = a11;
    v15 = *a7;
    *a7 = v15 + 1;
    if v15 < 0 {
      (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
      return;
    }
    v33 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache3new(a7);
    v19 = SUB168(v33,8);
    v31 = SUB168(v33,0);
    *((v28 as i64 + 0x568) as *mut i64) = *((v28 as i64 + 0x568) as *mut i64) + 1;
    v27 = *((v28 as i64 + 0x48) as *mut *mut u64);
    v22 = v19;
    v30 = v16;
    v37 = a3;
    v38 = a4;
    v39 = a2;
    v40 = a6;
    if v27[2] != 0 {
      /* kuna: unstructured goto to label_101929f30 */ panic!("kuna: unstructured goto to label_101929f30");
    }
    v27[2] = 8;
    v25 = v27[5];
    v20 = *(&mut v27[6] as *mut u32) as u64;
    if v25 <= v20 {
      /* kuna: unstructured goto to label_101929f50 */ panic!("kuna: unstructured goto to label_101929f50");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x140);
    v19 = v18;
    v27 = a6;
    v22 = a4;
    v28 = a2;
// label_101929f30:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(&mut v27[2],v19,0xffffffff);
    v25 = v27[5];
    v20 = *(&mut v27[6] as *mut u32) as u64;
    if v25 <= v20 {
// label_101929f50:
      if 0xfffffffe < v25 {
        __RINvNtCs82bWklYMk3w_3std9panicking11begin_panicReEB4_(_SlotMap_is_fullworktree_not_foundfile_backed_buffer_inode_must_have_a_file_pathdeltadb::client_,0xf,0x1095c9568);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dbb11d,0x1f,s_1095c8bb0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if v25 == v27[3] {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc2RcDG1_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTRL2_DNtNtB1b_3any3AnyEL_NtNtCsknDSj2gI8Pz_4gpui6window13DispatchPhaseQL1_NtB2b_6WindowQL0_NtNtB2d_3app3AppEEp6OutputuEL_EE8grow_oneB2d_(&mut v27[3]);
      }
      v16 = (v27[4] + v25 * 0x10) as *mut u64;
      v29 = 1;
      *v16 = 1;
      *(&mut v16[1] as *mut u32) = 1;
      v27[5] = v25 + 1;
      *(&mut v27[6] as *mut i32) = v25 as i32 + 1;
      /* kuna: unstructured goto to label_101929f94 */ panic!("kuna: unstructured goto to label_101929f94");
    }
  }
  v16 = (v27[4] + v20 * 0x10) as *mut u64;
  v29 = *(&mut v16[1] as *mut u32) | 1;
  *(&mut v27[6] as *mut u32) = *(v16 as *mut u32);
  *v16 = 1;
  *(&mut v16[1] as *mut u32) = v29;
  v25 = v20;
// label_101929f94:
  v7 = a9;
  *((v27 as i64 + 0x34) as *mut i32) = *((v27 as i64 + 0x34) as *mut i32) + 1;
  v19 = &mut v27[2];
  if *v19 == 8 {
    *v19 = v32;
    /* kuna: unstructured goto to label_101929fb8 */ panic!("kuna: unstructured goto to label_101929fb8");
  }
// label_10192a298:
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(v19,0);
// label_101929fb8:
  v8 = a10;
  v24 = a8;
  v15 = *((v28 as i64 + 0x48) as *mut i64);
  loop {
    v21 = *((v15 + 8) as *mut i64);
    while v21 != -1 {
      if v21 < 0 {
        v9 = 0x1095c9060;
        v53 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsltTK35yF6pL_14delta_headless;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109379724,&mut v9,0x1095c9070);
        (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
        return;
      }
      v1 = v21 + 1;
      v2 = *((v15 + 8) as *mut i64);
      v3 = v2 == v21;
      v21 = v2;
      if v3 {
        *((v15 + 8) as *mut i64) = v1;
        v52 = SUB168(dat_10774e830,8);
        v21 = v52;
        v51 = SUB168(dat_10774e830,0);
        v19 = v51;
        v12 = v29;
        v49 = v25 as i32;
        v50 = v15;
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,&mut v12);
        __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v13,&mut v12);
        v41 = ((v28 as u64) >> 0x20) as u32;
        v10 = SUB84(v28,0);
        v14._0_16_ = *v7;
        v56._0_16_ = v7[1];
        v20 = *v31;
        *v31 = v20 + 1;
        if (0xffffffffffffffff <= v20 || ((v22 != core::ptr::null_mut__ && (v15 = *v22, *v22 = v15 + 1, v15 < 0)))) {
          (*(SoftwareBreakpoint(1,0x10192a28c) as *mut *const ()))();
          return;
        }
        __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace3new(&mut v9,v14,v31,v22,&mut v10);
        if v42 != -1 {
          v15 = *((v42 + 8) as *mut i64);
          *((v42 + 8) as *mut i64) = v15 + -1;
          LORelease();
          if v15 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v42,0x50,8);
          }
        }
        if *((v28 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
          v43 = *((*((v28 as i64 + 0x140) as *mut i64) + *((v28 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
        }
        else {
          v43 = 0;
        }
        v44 = v11;
        v45 = v54;
        v46._0_16_ = v55._0_16_;
        v10 = 5;
        v13 = v19;
        v42 = v21;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v28,&mut v10);
        v13 = v51;
        v41 = ((v50 as u64) >> 0x20) as u32;
        v10 = v50 as u32;
        v42 = v52;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIduNtCs6jCfxCDgVeX_10rustc_hash13FxBuildHasherE6insertCsltTK35yF6pL_14delta_headless(v28 as i64 + 0x58,v29,v25);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x700,0x10) as *mut ();
        if v17 == core::ptr::null_mut__ {
          v19 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x700) as *mut i64;
          /* kuna: unstructured goto to label_10192a298 */ panic!("kuna: unstructured goto to label_10192a298");
        }
        memcpy(v17,&mut v9,0x700);
        v33 = __RNvMs_NtCsbVEi6q7nGrQ_7slotmap9secondaryINtB4_12SecondaryMapNtNtNtCsknDSj2gI8Pz_4gpui3app10entity_map8EntityIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtCs8Mbv00yxnRz_4core3any3AnyEL_EE6insertCsltTK35yF6pL_14delta_headless(v28 as i64 + 0x28,v29,v25,v17,0x1095c8c08);
        v16 = SUB168(v33,8);
        v15 = SUB168(v33,0);
        if v15 != 0 {
          if *v16 as *mut *const () != core::ptr::null_mut__ {
            (*(*v16 as *mut *const ()))(v15);
          }
          if v16[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v16[1],v16[2]);
          }
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v28);
        v33 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v28 as i64 + 0x28,v29,v25);
        if (SUB168(v33,0) != 0 && ((**((SUB168(v33,8) + 0x18) as *mut *mut *const ()))(&mut v9), v53 == 0xc9d60661509f9b0 as *mut *const () && v9 == -0x7d03343d044ebdfb)) {
          __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[0xd],SUB168(v33,0) + 0x570);
          v34 = v40[1];
          v35 = v40[2];
          v36 = v40[3];
          a0[5] = *v40;
          a0[6] = v34;
          *a0 = a1 as u64;
          a0[1] = v39 as u64;
          a0[2] = v37;
          a0[3] = v38 as u64;
          a0[4] = a5;
          a0[7] = v35;
          a0[8] = v36;
          a0[9] = a7 as u64;
          a0[10] = v31 as u64;
          a0[0xb] = v22 as u64;
          a0[0xc] = v24;
          a0[0x11] = v30 as u64;
          *(&mut a0[0x12] as *mut u32) = v29;
          *((a0 as i64 + 0x94) as *mut i32) = v25 as i32;
          a0[0x13] = CONCAT44(v41,v10);
          a0[0x14] = v13 as u64;
          a0[0x15] = v42;
          *(&mut a0[0x16] as *mut u8) = v8;
          return;
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,0x107dbb11d,0x1f,s_1095c8bb0);
      }
    }
    InstructionSynchronizationBarrier();
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10192a2e0; symbol: __RNvCsltTK35yF6pL_14delta_headless38commit_and_seal_trailing_user_messages
// Demangled: delta_headless::commit_and_seal_trailing_user_messages
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless38commit_and_seal_trailing_user_messages(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut (), mut a3: u64) // return-dupe x3
{
  let mut v1: [u8; 16]; // q0 | stack - 0x6d8 | stack - 0x6e0
  let mut v2: i64; // stack - 0x6d8 | x23
  let mut v3: u64; // stack - 0x6d0 | x22
  let mut v4: i64; // stack - 0x6e0 | x8
  let mut v5: [u8; 1104]; // stack - 0x6c8
  let mut v6: u64; // stack - 0x177 | stack - 0x268 | stack - 0x278 | w8 | w9 | x2 | x20
  let mut v7: u8; // stack - 0x178 | stack - 0x278 | w8
  let mut v8: [u8; 21]; // stack - 0x75
  let mut v9: *mut (); // stack - 0x270 | x0 | x25 | x9
  let mut v10: u64; // x0 | x26
  let mut v11: i64; // x27
  let mut v12: i64; // stack - 0x6d8 | x23
  let mut v13: i64; // stack - 0x6d0 | x22 | x8
  let mut v14: *mut (); // stack - 0x270 | x0 | x25 | x9
  let mut v15: u64; // d0 | stack - 0x268 | stack - 0x278 | x2 | x20
  let mut v16: u64; // q0 | stack - 0x260
  let mut v17: u64; // d1 | stack - 0x258
  let mut v18: u64; // q1 | stack - 0x250
  let mut v19: [u8; 16]; // q1 | stack - 0x248
  let mut v20: [u8; 16]; // q0 | stack - 0x238
  let mut v21: u64; // d0 | stack - 0x228
  let mut v22: u64; // q0 | stack - 0x220
  let mut v23: u64; // d1 | stack - 0x218
  let mut v24: u64; // q1 | stack - 0x210
  let mut v25: u64; // d1 | stack - 0x208
  let mut v26: u64; // q1 | stack - 0x200
  let mut v27: u64; // d0 | stack - 0x1f8
  let mut v28: u64; // q0 | stack - 0x1f0
  let mut v29: u64; // d0 | stack - 0x1e8
  let mut v30: u64; // q0 | stack - 0x1e0
  let mut v31: u64; // d1 | stack - 0x1d8
  let mut v32: u64; // q1 | stack - 0x1d0
  let mut v33: u64; // d1 | stack - 0x1c8
  let mut v34: u64; // q1 | stack - 0x1c0
  let mut v35: u64; // d0 | stack - 0x1b8
  let mut v36: u64; // q0 | stack - 0x1b0
  let mut v37: u64; // d0 | stack - 0x1a8
  let mut v38: u64; // q0 | stack - 0x1a0
  let mut v39: u64; // d1 | stack - 0x198
  let mut v40: u64; // q1 | stack - 0x190
  let mut v41: u64; // d0 | stack - 0x188
  let mut v42: u64; // q0 | stack - 0x180
  let mut v43: u32; // stack - 0x177 | stack - 0x277 | w9
  let mut v44: [u8; 3]; // stack - 0x173
  let mut v45: i64; // stack - 0x170
  let mut v46: u64; // d0 | stack - 0x168 | stack - 0x268
  let mut v47: u64; // q0 | stack - 0x160 | stack - 0x260
  let mut v48: u64; // d1 | stack - 0x158 | stack - 0x258
  let mut v49: u64; // q1 | stack - 0x150 | stack - 0x250
  let mut v50: [u8; 16]; // q1 | stack - 0x148 | stack - 0x248
  let mut v51: [u8; 16]; // q0 | stack - 0x138 | stack - 0x238
  let mut v52: u64; // d0 | stack - 0x128 | stack - 0x228
  let mut v53: u64; // q0 | stack - 0x120 | stack - 0x220
  let mut v54: u64; // d1 | stack - 0x118 | stack - 0x218
  let mut v55: u64; // q1 | stack - 0x110 | stack - 0x210
  let mut v56: u64; // d1 | stack - 0x108 | stack - 0x208
  let mut v57: u64; // q1 | stack - 0x100 | stack - 0x200
  let mut v58: u64; // d0 | stack - 0x1f8 | stack - 0xf8
  let mut v59: u64; // q0 | stack - 0x1f0 | stack - 0xf0
  let mut v60: u64; // d0 | stack - 0x1e8 | stack - 0xe8
  let mut v61: u64; // q0 | stack - 0x1e0 | stack - 0xe0
  let mut v62: u64; // d1 | stack - 0x1d8 | stack - 0xd8
  let mut v63: u64; // q1 | stack - 0x1d0 | stack - 0xd0
  let mut v64: u64; // d1 | stack - 0x1c8 | stack - 0xc8
  let mut v65: u64; // q1 | stack - 0x1c0 | stack - 0xc0
  let mut v66: u64; // d0 | stack - 0x1b8 | stack - 0xb8
  let mut v67: u64; // q0 | stack - 0x1b0 | stack - 0xb0
  let mut v68: u64; // d0 | stack - 0x1a8 | stack - 0xa8
  let mut v69: u64; // q0 | stack - 0x1a0 | stack - 0xa0
  let mut v70: u64; // d1 | stack - 0x198 | stack - 0x98
  let mut v71: u64; // q1 | stack - 0x190 | stack - 0x90
  let mut v72: u64; // d0 | stack - 0x188 | stack - 0x88
  let mut v73: u64; // q0 | stack - 0x180 | stack - 0x80
  
  v4 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29trailing_user_message_anchors(&mut v4);
  v3 = v13;
  if v13 == 0 {
    v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsltTK35yF6pL_14delta_headless(_the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_,0x30);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v10;
    if v4 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8); // return-dupe
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v5,a1);
  v2 = v12;
  v11 = v3 << 7;
  loop {
    v11 -= 0x80;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread28trim_message_edge_whitespace(a1,v5,v11 + v2);
    if !(v11 != 0) {
      break;
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread34prepare_trailing_user_message_seal(&mut v6,a1,v2,v3);
  if v6 as u8 != 0xff { // branch-flip
    v44 = (v6 >> 0x28) as [u8; 3];
    v68 = v37;
    v69 = v38;
    v70 = v39;
    v71 = v40;
    v72 = v41;
    v73 = v42;
    v60 = v29;
    v61 = v30;
    v62 = v31;
    v63 = v32;
    v64 = v33;
    v65 = v34;
    v66 = v35;
    v67 = v36;
    v52 = v21;
    v53 = v22;
    v54 = v23;
    v55 = v24;
    v56 = v25;
    v57 = v26;
    v58 = v27;
    v59 = v28;
    v46 = v15;
    v47 = v16;
    v48 = v17;
    v49 = v18;
    v50._0_16_ = v19._0_16_;
    v51._0_16_ = v20._0_16_;
    v7 = v6 as u8;
    v45 = v14 as i64;
    v43 = v6._1_4_;
    v9 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread42commit_prepared_trailing_user_message_seal(a1,&mut v7) as i64;
    if v9 == core::ptr::null_mut__ {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v8,a1);
      if 0 <= (a3 as i64) { // branch-flip
        if a3 == 0 {
          v9 = 0x1 as *mut ();
// label_10192a430:
          v6 = a3;
          v14 = v9;
          v15 = a3;
          __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread20commit_user_messagesNtNtCshxvaOLs88l5_5alloc6string6StringECsltTK35yF6pL_14delta_headless(a1,v2,v3,v8,&mut v6);
          v1._8_8_ = v12;
          v1._0_8_ = v4;
          *a0 = v1._0_16_;
          *(a0[1] as *mut i64) = v13;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = 1;
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
        if v9 != core::ptr::null_mut__ {
          memcpy(v9,a2,a3);
          /* kuna: unstructured goto to label_10192a430 */ panic!("kuna: unstructured goto to label_10192a430");
        }
      }
      else {
        v10 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a3);
      v9 = v14; // crossjump-dupe
    }
  }
  else {
    v9 = v14;
  }
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut *mut ()) = v9;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
  if v4 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10192a4e8; symbol: __RNvMCsltTK35yF6pL_14delta_headlessNtB2_16ThreadSyncReport10is_success
// Demangled: <delta_headless::ThreadSyncReport>::is_success
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsltTK35yF6pL_14delta_headlessNtB2_16ThreadSyncReport10is_success(mut a0: *mut ()) -> bool
{
  let mut v1: i64; // x10
  let mut v2: *mut i64; // x8
  let mut v3: *mut i64; // x8
  let mut v4: i64; // x10 | x9
  let mut v5: i64; // x11
  
  v2 = *((a0 as i64 + 8) as *mut *mut i64);
  v1 = *((a0 as i64 + 0x10) as *mut i64) * 0x38;
  loop {
    v4 = v1;
    if v4 == 0 {
      break;
    }
    v3 = &mut v2[7];
    v5 = *v2;
    v2 = v3;
    v1 = v4 + -0x38;
    if !(v5 != -1) {
      break;
    }
  }
  return v4 == 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10192a77c; symbol: __RNvMs0_CsltTK35yF6pL_14delta_headlessNtB5_10RunMetrics20record_model_request
// Demangled: <delta_headless::RunMetrics>::record_model_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_CsltTK35yF6pL_14delta_headlessNtB5_10RunMetrics20record_model_request(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: u64; // x8 | x9
  let mut v2: u64; // x10 | x8
  let mut v3: u64; // x10 | x9
  let mut v4: i64; // x1
  let mut v5: [u8; 16]; // q0
  let mut v6: u64; // q0 | x8
  
  v1 = a0[7] + 1;
  if a0[7] == 0xffffffffffffffff {
    v1 = 0xffffffffffffffff;
  }
  a0[7] = v1;
  v3 = a1[0xb];
  v1 = *a0 + a1[10];
  if CARRY8(*a0,a1[10]) {
    v1 = 0xffffffffffffffff;
  }
  *a0 = v1;
  v5 = NEON_uqadd(*(&mut a0[1] as *mut [u8; 16]),*(&mut a1[0xc] as *mut [u8; 16]),8);
  *(&mut a0[1] as *mut [u8; 16]) = v5;
  v2 = a0[3] + v3;
  if CARRY8(a0[3],v3) {
    v2 = 0xffffffffffffffff;
  }
  v6 = SUB168(v5,8);
  v3 = v1 + SUB168(v5,0);
  if CARRY8(v1,SUB168(v5,0)) {
    v3 = 0xffffffffffffffff;
  }
  v1 = v3 + v6;
  if CARRY8(v3,v6) {
    v1 = 0xffffffffffffffff;
  }
  a0[3] = v2;
  a0[4] = v1;
  v3 = v1 + v2;
  if CARRY8(v1,v2) {
    v3 = 0xffffffffffffffff;
  }
  a0[5] = v3;
  if v1 != 0 { // branch-flip
    a0[6] = (v6 as f64 / v1 as f64).to_bits();
    v4 = *a1;
  }
  else {
    a0[6] = 0;
    v4 = *a1;
  }
  if v4 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],v4,1);
  }
  if a1[3] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[4],a1[3],1);
  }
  if a1[6] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[7],a1[6],1); // tail-call
    return;
  }
  return;
}

