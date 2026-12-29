// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::anthropic_request
// Address: 0x103e98328; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request(mut a0: *mut struct_79, mut a1: *mut (), mut a2: *mut struct_80)
{
  let mut v1: *mut i32; // x8
  let mut v2: i64; // x9
  let mut v3: u8; // w24
  let mut v4: u64; // d0 | ram 0x109781308 | stack - 0x70
  let mut v5: *mut u64; // d0 | stack - 0x150 | x8
  let mut v6: i64; // stack - 0x268 | x8
  let mut v7: u64; // d0 | stack - 0x170 | stack - 0x70
  let mut v8: u8; // stack - 0x51
  let mut v9: u64; // x2
  let mut v10: u32; // w3 | w8
  let mut v11: i64; // stack - 0x260 | x9
  let mut v12: i64; // d0 | stack - 0x258
  let mut v13: i64; // q0 | stack - 0x250
  let mut v14: i64; // d1 | stack - 0x248
  let mut v15: i64; // q1 | stack - 0x240
  let mut v16: i64; // d0 | stack - 0x238
  let mut v17: i64; // q0 | stack - 0x230
  let mut v18: i64; // d1 | stack - 0x228
  let mut v19: i64; // q1 | stack - 0x220
  let mut v20: i64; // d0 | stack - 0x218
  let mut v21: i64; // q0 | stack - 0x210
  let mut v22: i64; // d1 | stack - 0x208
  let mut v23: i64; // q1 | stack - 0x200
  let mut v24: i64; // d0 | stack - 0x1f8
  let mut v25: i64; // q0 | stack - 0x1f0
  let mut v26: i64; // d1 | stack - 0x1e8
  let mut v27: i64; // q1 | stack - 0x1e0
  let mut v28: i64; // d0 | stack - 0x1d8
  let mut v29: i64; // q0 | stack - 0x1d0
  let mut v30: i64; // d1 | stack - 0x1c8
  let mut v31: i64; // q1 | stack - 0x1c0
  let mut v32: i64; // d0 | stack - 0x1b8
  let mut v33: i64; // q0 | stack - 0x1b0
  let mut v34: i64; // d1 | stack - 0x1a8
  let mut v35: i64; // q1 | stack - 0x1a0
  let mut v36: i64; // d0 | stack - 0x198
  let mut v37: i64; // q0 | stack - 0x190
  let mut v38: i64; // d1 | stack - 0x188
  let mut v39: i64; // q1 | stack - 0x180
  let mut v40: u8; // stack - 0x178 | w10 | w21
  let mut v41: u32; // stack - 0x177 | w11
  let mut v42: [u8; 3]; // stack - 0x173
  let mut v43: u64; // q0 | stack - 0x168 | stack - 0x68
  let mut v44: u64; // stack - 0x160 | stack - 0x60 | x8
  let mut v45: u64; // q0 | stack - 0x148
  let mut v46: [u8; 16]; // q1 | stack - 0x138 | stack - 0x140
  let mut v47: u64; // d0 | stack - 0x130
  let mut v48: u64; // q0 | stack - 0x128
  let mut v49: u64; // d1 | stack - 0x120
  let mut v50: u64; // q1 | stack - 0x118
  let mut v51: u64; // d0 | stack - 0x110
  let mut v52: u64; // q0 | stack - 0x108
  let mut v53: u64; // d1 | stack - 0x100
  let mut v54: u64; // q1 | stack - 0xf8
  let mut v55: u64; // d0 | stack - 0xf0
  let mut v56: u64; // q0 | stack - 0xe8
  let mut v57: u64; // d1 | stack - 0xe0
  let mut v58: u64; // q1 | stack - 0xd8
  let mut v59: u64; // d0 | stack - 0xd0
  let mut v60: u64; // q0 | stack - 0xc8
  let mut v61: u64; // d1 | stack - 0xc0
  let mut v62: u64; // q1 | stack - 0xb8
  let mut v63: u64; // d0 | stack - 0xb0
  let mut v64: u64; // q0 | stack - 0xa8
  let mut v65: u64; // d1 | stack - 0xa0
  let mut v66: *mut i32; // q1 | stack - 0x98
  let mut v67: u64; // d0 | stack - 0x90
  let mut v68: u64; // q0 | stack - 0x88
  let mut v69: u64; // stack - 0x80 | x8
  let mut v70: u64; // q0 | ram 0x109781310 | stack - 0x68
  let mut v71: u64; // ram 0x109781318 | stack - 0x60 | x8
  
  v3 = *(&mut (*a2).field_0xd0 as *mut u8) & *((a1 as i64 + 0x7b) as *mut u8);
  if (*a2).field_0xb0 == -1 {
    /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
  }
  v1 = (*a2).field_0xb8;
  v2 = (*a2).field_0xc0;
  if 5 <= v2 { // branch-flip
    if v2 == 5 {
      if *v1 != 0x67696878 || *(&mut v1[1] as *mut u8) != b'h' {
        /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
      }
      /* kuna: unstructured goto to label_103e98410 */ panic!("kuna: unstructured goto to label_103e98410");
    }
    if (v2 == 6 && (!(*v1 != 0x6964656d || *(&mut v1[1] as *mut i16) != 0x6d75))) {
      /* kuna: unstructured goto to label_103e98410 */ panic!("kuna: unstructured goto to label_103e98410");
    }
// label_103e98488:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    v46._0_8_ = 0x60000020;
    v5 = &mut v4;
    v45 = 0x109781510;
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0x58,&mut v5) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,&mut v8,0x1097813f8,0x109781540); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = *((a1 as i64 + 0x70) as *mut u64);
  }
  else {
    if v2 != 3 { // branch-flip
      if (v2 != 4 || (*v1 != 0x68676968)) {
        /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
      }
    }
    else if (*(v1 as *mut i16) != 0x6f6c || *((v1 as i64 + 2) as *mut u8) != b'w' && (*(v1 as *mut i16) != 0x616d || *((v1 as i64 + 2) as *mut u8) != b'x')) {
      /* kuna: unstructured goto to label_103e98488 */ panic!("kuna: unstructured goto to label_103e98488");
    }
// label_103e98410:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    v46._0_8_ = 0x60000020;
    v5 = &mut v4;
    v45 = 0x109781510;
    if __RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1 as i64 + 0x58,&mut v5) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrordescription___is_deprecated__use_Display_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n_n________________________________________________________________________________________________________________________________called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription___is_deprecated__use_Display_,0x37,&mut v8,0x1097813f8,0x109781540);
    }
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = *((a1 as i64 + 0x70) as *mut u64);
    if v3 & 1 != 0 {
      v10 = 4;
      /* kuna: unstructured goto to label_103e984e0 */ panic!("kuna: unstructured goto to label_103e984e0");
    }
  }
  v10 = 1;
  if v3 & 1 == 0 {
    v10 = 2;
  }
// label_103e984e0:
  v4 = dat_109781308;
  v70 = dat_109781310;
  v71 = dat_109781318;
  v63 = (*a2).field_0xa0;
  v64 = (*a2).field_0xa8;
  v65 = (*a2).field_0xb0;
  v66 = (*a2).field_0xb8;
  v67 = (*a2).field_0xc0;
  v68 = (*a2).field_0xc8;
  v69 = (*a2).field_0xd0;
  v55 = (*a2).field_0x60;
  v56 = (*a2).field_0x68;
  v57 = (*a2).field_0x70;
  v58 = (*a2).field_0x78;
  v59 = (*a2).field_0x80;
  v60 = (*a2).field_0x88;
  v61 = (*a2).field_0x90;
  v62 = (*a2).field_0x98;
  v47 = (*a2).field_0x20;
  v48 = (*a2).field_0x28;
  v49 = (*a2).field_0x30;
  v50 = (*a2).field_0x38;
  v51 = (*a2).field_0x40;
  v52 = (*a2).field_0x48;
  v53 = (*a2).field_0x50;
  v54 = (*a2).field_0x58;
  v5 = (*a2).field_0x0;
  v45 = (*a2).field_0x8;
  v46._0_16_ = *&mut (*a2).field_0x10;
  __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&mut v6,&mut v5,&mut v7,v9,v10,0x1000,2,&mut v4);
  if v6 != -1 {
    (*a0).field_0xb0 = v32;
    (*a0).field_0xb8 = v33;
    (*a0).field_0xc0 = v34;
    (*a0).field_0xc8 = v35;
    (*a0).field_0xd0 = v36;
    (*a0).field_0xd8 = v37;
    (*a0).field_0xe0 = v38;
    (*a0).field_0xe8 = v39;
    (*a0).field_0x70 = v24;
    (*a0).field_0x78 = v25;
    (*a0).field_0x80 = v26;
    (*a0).field_0x88 = v27;
    (*a0).field_0x90 = v28;
    (*a0).field_0x98 = v29;
    (*a0).field_0xa0 = v30;
    (*a0).field_0xa8 = v31;
    (*a0).field_0x30 = v16;
    (*a0).field_0x38 = v17;
    (*a0).field_0x40 = v18;
    (*a0).field_0x48 = v19;
    (*a0).field_0x50 = v20;
    (*a0).field_0x58 = v21;
    (*a0).field_0x60 = v22;
    (*a0).field_0x68 = v23;
    (*a0).field_0x10 = v12;
    (*a0).field_0x18 = v13;
    (*a0).field_0x20 = v14;
    (*a0).field_0x28 = v15;
    *((*a0).field_0xf1 as *mut u32) = v41;
    (*a0).field_0xf4 = CONCAT31(v42,v41._3_1_);
    if *((a1 as i64 + 0x7d) as *mut u8) == b'\0' {
      v40 = 2;
    }
    (*a0).field_0xf0 = v40;
  }
  (*a0).field_0x0 = v6;
  (*a0).field_0x8 = v11;
  return;
}
