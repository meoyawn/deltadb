// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::open_ai_request
// Address: 0x103e9818c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request(mut a0: *mut struct_82, mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64)
{
  let mut v1: i64; // x25 | x8 | x9
  let mut v2: u8; // stack - 0x157 | w22 | w9
  let mut v3: i64; // x9
  let mut v4: u64; // x1
  let mut v5: u8; // w23
  let mut v6: u8; // w24
  let mut v7: u8; // stack - 0x158 | w8
  let mut v8: u64; // d0 | ram 0x109781320 | stack - 0x150
  let mut v9: i64; // stack - 0x2b0 | x20
  let mut v10: [u8; 16]; // q0 | stack - 0x130
  let mut v11: [u8; 328]; // stack - 0x2a0
  let mut v12: u32; // w0 | w22
  let mut v13: u64; // x0
  let mut v14: i64; // x25 | x8
  let mut v15: i64; // x24 | x9
  let mut v16: i64; // stack - 0x2a8 | x24
  let mut v17: u8; // stack - 0x158 | w8
  let mut v18: u8; // stack - 0x157 | w9
  let mut v19: u32; // stack - 0x156 | w10
  let mut v20: u16; // stack - 0x152 | w10
  let mut v21: u64; // q0 | ram 0x109781328 | stack - 0x148
  let mut v22: u64; // ram 0x109781330 | stack - 0x140 | x10
  let mut v23: [u8; 16]; // q1 | stack - 0x120
  let mut v24: u64; // d0 | stack - 0x110
  let mut v25: u64; // q0 | stack - 0x108
  let mut v26: u64; // d1 | stack - 0x100
  let mut v27: u64; // q1 | stack - 0xf8
  let mut v28: u64; // d0 | stack - 0xf0
  let mut v29: u64; // q0 | stack - 0xe8
  let mut v30: u64; // d1 | stack - 0xe0
  let mut v31: u64; // q1 | stack - 0xd8
  let mut v32: u64; // d0 | stack - 0xd0
  let mut v33: u64; // q0 | stack - 0xc8
  let mut v34: u64; // d1 | stack - 0xc0
  let mut v35: u64; // q1 | stack - 0xb8
  let mut v36: u64; // d0 | stack - 0xb0
  let mut v37: u64; // q0 | stack - 0xa8
  let mut v38: u64; // d1 | stack - 0xa0
  let mut v39: u64; // q1 | stack - 0x98
  let mut v40: u64; // d0 | stack - 0x90
  let mut v41: u64; // q0 | stack - 0x88
  let mut v42: u64; // d1 | stack - 0x80
  let mut v43: u64; // q1 | stack - 0x78
  let mut v44: u64; // d0 | stack - 0x70
  let mut v45: u64; // q0 | stack - 0x68
  let mut v46: u64; // stack - 0x60 | x10
  
  v5 = a2[0xd][0];
  v6 = *((a1 as i64 + 0x7b) as *mut u8);
  if *(a2[0xb] as *mut i64) != -1 { // branch-flip
    v13 = __RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(*(&mut a2[0xb][8] as *mut u64),*(a2[0xc] as *mut u64));
    v12 = v13 as u32;
    if v13 & 0xff == 0 {
      v12 = 0xffffffff;
    }
  }
  else {
    v12 = 0xff;
  }
  v14 = *((a1 as i64 + 0x30) as *mut i64);
  v1 = *((a1 as i64 + 0x38) as *mut i64) * 0x28;
  loop {
    v15 = v1;
    if v15 == 0 {
      break;
    }
    v1 = v14 + 0x28;
    v3 = *((v14 + 0x10) as *mut i64);
    v4 = *((v14 + 0x18) as *mut u64);
    v14 = v1;
    v1 = v15 + -0x28;
    if !(__RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(v3 + 0x10,v4) & 0xff != 0) {
      break;
    }
  }
  v8 = dat_109781320;
  v21 = dat_109781328;
  v22 = dat_109781330;
  v40 = *(a2[10] as *mut u64);
  v41 = *(&mut a2[10][8] as *mut u64);
  v42 = *(a2[0xb] as *mut u64);
  v43 = *(&mut a2[0xb][8] as *mut u64);
  v44 = *(a2[0xc] as *mut u64);
  v45 = *(&mut a2[0xc][8] as *mut u64);
  v46 = *(a2[0xd] as *mut u64);
  v32 = *(a2[6] as *mut u64);
  v33 = *(&mut a2[6][8] as *mut u64);
  v34 = *(a2[7] as *mut u64);
  v35 = *(&mut a2[7][8] as *mut u64);
  v36 = *(a2[8] as *mut u64);
  v37 = *(&mut a2[8][8] as *mut u64);
  v38 = *(a2[9] as *mut u64);
  v39 = *(&mut a2[9][8] as *mut u64);
  v24 = *(a2[2] as *mut u64);
  v25 = *(&mut a2[2][8] as *mut u64);
  v26 = *(a2[3] as *mut u64);
  v27 = *(&mut a2[3][8] as *mut u64);
  v28 = *(a2[4] as *mut u64);
  v29 = *(&mut a2[4][8] as *mut u64);
  v30 = *(a2[5] as *mut u64);
  v31 = *(&mut a2[5][8] as *mut u64);
  v10._0_16_ = *a2;
  v23._0_16_ = a2[1];
  __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&mut v9,v10,*((a1 as i64 + 0x58) as *mut i64) + 0x10,*((a1 as i64 + 0x60) as *mut u64),*((a1 as i64 + 0x80) as *mut u8),1,0,a7,0xff,v15 != 0,&mut v8);
  if v9 != 2 {
    memcpy((*a0).field_0x10,v11,0x148);
    *((*a0).field_0x15a as *mut u32) = v19;
    (*a0).field_0x15e = v20;
    v7 = 0;
    v2 = v12 as u8;
    if v5 & v6 & ((v12 ^ 0xffffffff) & 0xff != 0) == 0 {
      v7 = v17;
      v2 = v18;
    }
    (*a0).field_0x158 = v7;
    (*a0).field_0x159 = v2;
  }
  (*a0).field_0x0 = v9;
  (*a0).field_0x8 = v16;
  return;
}
