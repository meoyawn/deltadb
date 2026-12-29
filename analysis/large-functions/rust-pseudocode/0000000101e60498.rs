// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101e60498
// Symbol: __RINvNtCs5yj3heXl1W2_12delta_common13model_catalog22import_chatgpt_catalogINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1i_5slice4iter4IterNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENvB2q_14language_modelEECsf6Ugp14WWaS_9delta_app
// Demangled: delta_common::model_catalog::import_chatgpt_catalog::<core::iter::adapters::map::Map<core::slice::iter::Iter<openai_subscribed::ChatGptModel>, openai_subscribed::language_model>>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs5yj3heXl1W2_12delta_common13model_catalog22import_chatgpt_catalogINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtNtB1i_5slice4iter4IterNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENvB2q_14language_modelEECsf6Ugp14WWaS_9delta_app(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: *mut u8; // x9
  let mut v2: *mut u8; // x20 | x22
  let mut v3: *mut u8; // x10
  let mut v4: u32; // w8
  let mut v5: u64; // d1 | stack - 0x180
  let mut v6: u8; // stack - 0x110 | stack - 0x184 | stack - 0xb0 | w10 | w28 | w8 | w9
  let mut v7: u8; // stack - 0x110 | stack - 0x130 | stack - 0xb0 | w10 | w8
  let mut v8: *mut u64; // stack - 0x138 | x22
  let mut v9: u64; // d0 | stack - 0x110 | stack - 0x90
  let mut v10: u8; // stack - 0x110 | stack - 0xb0 | w28 | w8
  let mut v11: *mut u8; // x0 | x25
  let mut v12: u32; // w21 | w8 | w9
  let mut v13: i32; // w10 | w11 | w12 | w13 | w15 | w16 | w8 | w9
  let mut v14: *mut u8; // x0 | x8
  let mut v15: *mut u8; // x0 | x8
  let mut v16: u64; // d4 | x1 | x10 | x11 | x12 | x13 | x16 | x17 | x8 | x9
  let mut v17: *mut i64; // x10 | x8
  let mut v18: *mut u64; // x0 | x12 | x15 | x16 | x22 | x25 | x9
  let mut v19: i64; // x0 | x10 | x11 | x12 | x13 | x14 | x23 | x8 | x9
  let mut v20: *mut u64; // x10 | x11 | x15
  let mut v21: *mut u64; // x10
  let mut v22: *mut u64; // x0 | x10 | x22
  let mut v23: *mut u64; // x10
  let mut v24: i64; // x10 | x11 | x13 | x14
  let mut v25: i64; // stack - 0x178 | tmp_ldxn | x12 | x13 | x16 | x8 | x9
  let mut v26: u64; // x11 | x12 | x16 | x17 | x8
  let mut v27: i64; // stack - 0x170 | x14 | x9
  let mut v28: *mut i16; // x14
  let mut v29: i64; // x15 | x16 | x17
  let mut v30: *mut u32; // x13 | x16 | x21 | x22 | x23
  let mut v31: *mut u8; // x20 | x22
  let mut v32: *mut u32; // x21 | x22 | x23 | x8
  let mut v33: *mut u32; // x0 | x12 | x14 | x17 | x21 | x23 | x24 | x9
  let mut v34: *mut u32; // x0 | x14 | x17 | x24
  let mut v35: *mut [u8; 16]; // x26
  let mut v36: u64; // d0 | d3 | stack - 0x100 | stack - 0x120 | stack - 0xa0 | stack - 0xb0 | x23 | x26 | x8
  let mut v37: u64; // x27
  let mut v38: u64; // x28
  let mut v39: u8; // h3 | stack - 0x110 | stack - 0x130 | stack - 0xb0 | w10 | w11 | w14 | w15 | w20 | w28 | w8
  let mut v40: u8; // s3 | stack - 0x184 | stack - 0xb0 | w10 | w14 | w9
  let mut v41: u8; // s3 | w13
  let mut v42: u8; // d3
  let mut v43: u8; // d3
  let mut v44: u8; // d3
  let mut v45: u8; // d3
  let mut v46: *mut u16; // stack - 0x190 | x0 | x9
  let mut v47: i64; // q1 | stack - 0x178 | x10 | x8
  let mut v48: i64; // d0 | stack - 0x170 | x8 | x9
  let mut v49: u64; // q0 | stack - 0x168
  let mut v50: u64; // d0 | stack - 0x160
  let mut v51: u64; // q0 | stack - 0x158
  let mut v52: u64; // d1 | stack - 0x150
  let mut v53: u64; // q1 | stack - 0x148
  let mut v54: u64; // stack - 0x140 | x8
  let mut v55: [u8; 7]; // stack - 0x10f | stack - 0x12f
  let mut v56: [u8; 7]; // stack - 0x108 | stack - 0x128 | stack - 0x88
  let mut v57: u8; // stack - 0x121 | stack - 0xa0
  let mut v58: u8; // stack - 0x120
  let mut v59: [u8; 6]; // stack - 0x11f
  let mut v60: u8; // stack - 0x119
  let mut v61: [u8; 7]; // stack - 0x10f
  let mut v62: [u8; 7]; // stack - 0x108 | stack - 0x88
  let mut v63: u8; // stack - 0x101 | stack - 0x81 | stack - 0xa0
  let mut v64: [u8; 7]; // stack - 0x100 | stack - 0x80 | stack - 0x9f
  let mut v65: u8; // stack - 0xf9
  let mut v66: u64; // d0 | stack - 0xf0
  let mut v67: [u8; 7]; // stack - 0x88 | stack - 0xe8
  let mut v68: u8; // stack - 0x81 | stack - 0xa0 | stack - 0xe1 | w8
  let mut v69: [u8; 7]; // stack - 0x80 | stack - 0x9f | stack - 0xe0 | x8
  let mut v70: u64; // d0 | stack - 0x90 | stack - 0xd0
  let mut v71: [u8; 7]; // stack - 0x88 | stack - 0xc8
  let mut v72: u8; // stack - 0x81 | stack - 0xc1
  let mut v73: [u8; 7]; // stack - 0x80 | stack - 0xc0
  let mut v74: [u8; 7]; // stack - 0x10f | stack - 0xaf
  let mut v75: i64; // q0 | stack - 0xa8 | x8
  let mut v76: u8; // stack - 0x101 | stack - 0x121 | stack - 0x81 | stack - 0xa0 | stack - 0xe1 | w8
  let mut v77: [u8; 7]; // stack - 0x100 | stack - 0x80 | stack - 0x9f | stack - 0xe0 | x8
  let mut v78: u64; // q1 | stack - 0x98
  let mut v79: [u8; 7]; // stack - 0x108 | stack - 0x128 | stack - 0x88 | stack - 0xe8
  let mut v80: u8; // stack - 0x101 | stack - 0x121 | stack - 0x81 | stack - 0xa0 | w8
  let mut v81: [u8; 7]; // stack - 0x80 | stack - 0x9f | x8
  let mut v82: u8; // stack - 0x79
  
  v34 = 0x6770742d352e362d as *mut u32;
  __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1G_EE9from_iterINtNtNtB2z_8adapters3map3MapIB3N_INtNtNtB2B_5slice4iter4IterNtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENvB4M_14language_modelENCINvNtCs5yj3heXl1W2_12delta_common13model_catalog22import_chatgpt_catalogB4e_E0EECsf6Ugp14WWaS_9delta_app(&mut v5);
  v19 = v48 * 0x158;
  v25 = v47;
  v27 = v48;
  v8 = &mut v5;
  if v48 != 0 {
    v15 = (v47 + 0x138) as *mut u8;
    v24 = v19;
    loop {
      v39 = *v15;
      v29 = v39 as u64 - 0x17;
      if v39 <= 0x17 {
        v29 = 0;
      }
      if v29 != 0 { // branch-flip
        if v29 != 1 { // branch-flip
          v29 = *(&mut v15[0x10] as *mut i64);
          v18 = (*(&mut v15[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *(&mut v15[8] as *mut *mut u64);
          v29 = *(&mut v15[0x10] as *mut i64);
        }
        if v29 == 0xb {
// label_101e60584:
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v26 = v16 >> 0x20 | v16 << 0x20;
          v16 = 0x6770742d362e312d;
          if v26 != 0x6770742d362e312d { // branch-flip
// label_101e60528:
            v13 = 1;
            if v26 < v16 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e605b4 */ panic!("kuna: unstructured goto to label_101e605b4");
            }
          }
          else {
            v16 = (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v26 = v16 >> 0x20 | v16 << 0x20;
            v16 = 0x2d362e312d736f6c;
            if v26 != 0x2d362e312d736f6c {
              /* kuna: unstructured goto to label_101e60528 */ panic!("kuna: unstructured goto to label_101e60528");
            }
          }
          if v39 != 0x19 { // branch-flip
            v75 = *(&mut v15[8] as *mut i64);
            v74 = ((*(v15 as *mut u64) as u64) >> 8) as [u8; 7];
            v6 = *(v15 as *mut u64) as u8;
            v77 = ((*(&mut v15[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
            v76 = *(&mut v15[0x10] as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v15);
          }
          v79 = ((v75 as u64) >> 8) as [u8; 7];
          v9 = CONCAT17(v75 as u8,v74);
          if v6 != 0xff {
            v61._0_7_ = SUB87((v9 as u64) >> 8,0);
            v10 = v74 as u8;
            v62 = v79;
            /* kuna: unstructured goto to label_101e60960 */ panic!("kuna: unstructured goto to label_101e60960");
          }
          v19 = v48 * 0x158;
          v25 = v47;
          v27 = v48;
          v80 = v76;
          v81 = v77;
          break;
        }
      }
      else {
        v18 = &mut v15[1] as *mut u64;
        if v39 == 0xb {
          /* kuna: unstructured goto to label_101e60584 */ panic!("kuna: unstructured goto to label_101e60584");
        }
      }
// label_101e605b4:
      v15 = &mut v15[0x158];
      v24 -= 0x158;
      if !(v24 != 0) {
        break;
      }
    }
  }
  v47 = v25;
  v48 = v27;
  if v27 != 0 {
    v15 = (v25 + 0x138) as *mut u8;
    v24 = v19;
    loop {
      v39 = *v15;
      v29 = v39 as u64 - 0x17;
      if v39 <= 0x17 {
        v29 = 0;
      }
      if v29 != 0 { // branch-flip
        if v29 != 1 { // branch-flip
          v29 = *(&mut v15[0x10] as *mut i64);
          v18 = (*(&mut v15[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *(&mut v15[8] as *mut *mut u64);
          v29 = *(&mut v15[0x10] as *mut i64);
        }
        if v29 == 9 {
// label_101e60640:
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v16 = v16 >> 0x20 | v16 << 0x20;
          if v16 != 0x6770742d362d736f { // branch-flip
            v13 = 1;
            if v16 <= 0x6770742d362d736e {
              v13 = -1;
            }
            if v13 == 0 {
// label_101e606b0:
              if v39 != 0x19 { // branch-flip
                v75 = *(&mut v15[8] as *mut i64);
                v77 = ((*(&mut v15[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
                v76 = *(&mut v15[0x10] as *mut u64) as u8;
                v74 = ((*(v15 as *mut u64) as u64) >> 8) as [u8; 7];
                v6 = *(v15 as *mut u64) as u8;
              }
              else {
                __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v15);
              }
              v62 = ((v75 as u64) >> 8) as [u8; 7];
              v61[6] = v75 as u8;
              v61._0_6_ = ((v74 as [u8; 7]) >> 8) as [u8; 6];
              v10 = v74 as u8;
              v64 = v77;
              v63 = v76;
              if v6 != 0xff {
                /* kuna: unstructured goto to label_101e60960 */ panic!("kuna: unstructured goto to label_101e60960");
              }
              v19 = v48 * 0x158;
              v25 = v47;
              v27 = v48;
              break;
            }
          }
          else if *(&mut v18[1] as *mut u8) == 0x6c {
            /* kuna: unstructured goto to label_101e606b0 */ panic!("kuna: unstructured goto to label_101e606b0");
          }
        }
      }
      else {
        v18 = &mut v15[1] as *mut u64;
        if v39 == 9 {
          /* kuna: unstructured goto to label_101e60640 */ panic!("kuna: unstructured goto to label_101e60640");
        }
      }
      v15 = &mut v15[0x158];
      v24 -= 0x158;
      if !(v24 != 0) {
        break;
      }
    }
  }
  if v27 != 0 {
    v15 = (v25 + 0x138) as *mut u8;
    v24 = v19;
    loop {
      v39 = *v15;
      v29 = v39 as u64 - 0x17;
      if v39 <= 0x17 {
        v29 = 0;
      }
      if v29 != 0 { // branch-flip
        if v29 != 1 { // branch-flip
          v29 = *(&mut v15[0x10] as *mut i64);
          v18 = (*(&mut v15[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *(&mut v15[8] as *mut *mut u64);
          v29 = *(&mut v15[0x10] as *mut i64);
        }
        if v29 == 0xb {
// label_101e60780:
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v26 = v16 >> 0x20 | v16 << 0x20;
          v16 = 0x6770742d362d6173;
          if v26 != 0x6770742d362d6173 { // branch-flip
// label_101e60724:
            v13 = 1;
            if v26 < v16 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e607b0 */ panic!("kuna: unstructured goto to label_101e607b0");
            }
          }
          else {
            v16 = (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v26 = v16 >> 0x20 | v16 << 0x20;
            v16 = 0x2d362d6173747261;
            if v26 != 0x2d362d6173747261 {
              /* kuna: unstructured goto to label_101e60724 */ panic!("kuna: unstructured goto to label_101e60724");
            }
          }
          if v39 != 0x19 { // branch-flip
            v75 = *(&mut v15[8] as *mut i64);
            v77 = ((*(&mut v15[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
            v76 = *(&mut v15[0x10] as *mut u64) as u8;
            v74 = ((*(v15 as *mut u64) as u64) >> 8) as [u8; 7];
            v6 = *(v15 as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v15);
          }
          v56 = ((v75 as u64) >> 8) as [u8; 7];
          v55[6] = v75 as u8;
          v55._0_6_ = ((v74 as [u8; 7]) >> 8) as [u8; 6];
          v7 = v74 as u8;
          v59 = ((v77 as [u8; 7]) >> 8) as [u8; 6];
          v58 = v77 as u8;
          v39 = v6;
          if v6 != 0xff {
            /* kuna: unstructured goto to label_101e60970 */ panic!("kuna: unstructured goto to label_101e60970");
          }
          v19 = v48 * 0x158;
          v25 = v47;
          v27 = v48;
          v57 = v76;
          break;
        }
      }
      else {
        v18 = &mut v15[1] as *mut u64;
        if v39 == 0xb {
          /* kuna: unstructured goto to label_101e60780 */ panic!("kuna: unstructured goto to label_101e60780");
        }
      }
// label_101e607b0:
      v15 = &mut v15[0x158];
      v24 -= 0x158;
      if !(v24 != 0) {
        break;
      }
    }
  }
  if v27 != 0 {
    v24 = 0;
    loop {
      v39 = *((v25 + v24 + 0x138) as *mut u8);
      v29 = v39 as u64 - 0x17;
      if v39 <= 0x17 {
        v29 = 0;
      }
      if v29 != 0 { // branch-flip
        if v29 != 1 { // branch-flip
          v29 = *((v25 + v24 + 0x148) as *mut i64);
          v18 = (*((v25 + v24 + 0x140) as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *((v25 + v24 + 0x140) as *mut *mut u64);
          v29 = *((v25 + v24 + 0x148) as *mut i64);
        }
        if v29 == 0xb {
// label_101e60844:
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v30 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
          v33 = v34;
          if v30 != 0x6770742d352e362d as *mut u32 { // branch-flip
// label_101e607dc:
            v13 = 1;
            if v30 < v33 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e60874 */ panic!("kuna: unstructured goto to label_101e60874");
            }
          }
          else {
            v16 = (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v30 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
            v33 = 0x2d352e362d736f6c as *mut u32;
            if v30 != 0x2d352e362d736f6c as *mut u32 {
              /* kuna: unstructured goto to label_101e607dc */ panic!("kuna: unstructured goto to label_101e607dc");
            }
          }
          v24 = v25 + v24;
          if v39 != 0x19 { // branch-flip
            v36 = *((v24 + 0x138) as *mut u64);
            v75 = *((v24 + 0x140) as *mut i64);
            v77 = ((*((v24 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
            v76 = *((v24 + 0x148) as *mut u64) as u8;
            v74 = ((v36 as u64) >> 8) as [u8; 7];
            v6 = v36 as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,(v24 + 0x138) as *mut u64);
            v25 = v47;
            v27 = v48;
          }
          v79 = ((v75 as u64) >> 8) as [u8; 7];
          v9 = CONCAT17(v75 as u8,v74);
          v81 = v77;
          v80 = v76;
          v39 = v6;
          if v6 != 0xff {
            /* kuna: unstructured goto to label_101e60980 */ panic!("kuna: unstructured goto to label_101e60980");
          }
          break;
        }
      }
      else {
        v18 = (v25 + v24 + 0x139) as *mut u64;
        if v39 == 0xb {
          /* kuna: unstructured goto to label_101e60844 */ panic!("kuna: unstructured goto to label_101e60844");
        }
      }
// label_101e60874:
      v24 += 0x158;
      if !(v19 != v24) {
        break;
      }
    }
  }
  if v27 != 0 {
    if *((v25 + 0x138) as *mut u8) != 0x19 { // branch-flip
      v36 = *((v25 + 0x138) as *mut u64);
      v75 = *((v25 + 0x140) as *mut i64);
      v74 = ((v36 as u64) >> 8) as [u8; 7];
      v6 = v36 as u8;
      v77 = ((*((v25 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
      v76 = *((v25 + 0x148) as *mut u64) as u8;
    }
    else {
      __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,(v25 + 0x138) as *mut u64);
    }
    v57 = ((v75 as u64) >> 0x38) as u8;
    v56 = v75 as [u8; 7];
    v55._0_7_ = v74 as [u8; 7];
    v7 = v6;
    v36 = CONCAT71(v77,v76);
    /* kuna: unstructured goto to label_101e60990 */ panic!("kuna: unstructured goto to label_101e60990");
  }
  v7 = 0xff;
// label_101e60998:
  if v48 != 0 {
    v19 = v48 * 0x158;
    v15 = (v47 + 0x138) as *mut u8;
    loop {
      v39 = *v15;
      v25 = v39 as u64 - 0x17;
      if v39 <= 0x17 {
        v25 = 0;
      }
      if v25 != 0 { // branch-flip
        if v25 != 1 { // branch-flip
          v25 = *(&mut v15[0x10] as *mut i64);
          v18 = (*(&mut v15[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v18 = *(&mut v15[8] as *mut *mut u64);
          v25 = *(&mut v15[0x10] as *mut i64);
        }
        if v25 == 0xc {
// label_101e60a18:
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v30 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
          v33 = v34;
          if v30 != 0x6770742d352e362d as *mut u32 { // branch-flip
// label_101e609bc:
            v13 = 1;
            if v30 < v33 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e60a4c */ panic!("kuna: unstructured goto to label_101e60a4c");
            }
          }
          else {
            v12 = (*(&mut v18[1] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut v18[1] as *mut u32) & 0xff00ff) << 8;
            v30 = ((v12 >> 0x10 | v12 << 0x10) as u64) as *mut u32;
            v33 = 0x6c756e61 as *mut u32;
            if v30 != 0x6c756e61 as *mut u32 {
              /* kuna: unstructured goto to label_101e609bc */ panic!("kuna: unstructured goto to label_101e609bc");
            }
          }
          if v39 != 0x19 { // branch-flip
            v75 = *(&mut v15[8] as *mut i64);
            v74 = ((*(v15 as *mut u64) as u64) >> 8) as [u8; 7];
            v6 = *(v15 as *mut u64) as u8;
            v36 = *(&mut v15[0x10] as *mut u64);
            v77 = ((v36 as u64) >> 8) as [u8; 7];
            v76 = v36 as u8;
            v63 = ((v75 as u64) >> 0x38) as u8;
            v62 = v75 as [u8; 7];
            v65 = ((v36 as u64) >> 0x38) as u8;
            v64 = v36 as [u8; 7];
            v10 = v6;
            v61._0_7_ = v74 as [u8; 7];
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v15);
            v63 = ((v75 as u64) >> 0x38) as u8;
            v62 = v75 as [u8; 7];
            v65 = ((v77 as [u8; 7]) >> 0x30) as u8;
            v64 = CONCAT71(v77,v76) as [u8; 7];
            v10 = v6;
            v61._0_7_ = v74 as [u8; 7];
          }
          /* kuna: unstructured goto to label_101e61758 */ panic!("kuna: unstructured goto to label_101e61758");
        }
      }
      else {
        v18 = &mut v15[1] as *mut u64;
        if v39 == 0xc {
          /* kuna: unstructured goto to label_101e60a18 */ panic!("kuna: unstructured goto to label_101e60a18");
        }
      }
// label_101e60a4c:
      v15 = &mut v15[0x158];
      v19 -= 0x158;
      if !(v19 != 0) {
        break;
      }
    }
  }
  v10 = 0xff;
// label_101e61758:
  if a3 != core::ptr::null_mut__ { // branch-flip
    if 0 <= (a4 as i64) {
      /* kuna: unstructured goto to label_101e60aa4 */ panic!("kuna: unstructured goto to label_101e60aa4");
    }
    v36 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v36,a4);
// label_101e60aa4:
      if a4 == 0 {
        /* kuna: unstructured goto to label_101e60d08 */ panic!("kuna: unstructured goto to label_101e60d08");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = 1;
      v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut u64;
      if !(v18 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v18,a3,a4);
    if 8 <= a4 { // branch-flip
      if 0x40 <= a4 { // branch-flip
        v26 = a4 & 0x7fffffffffffffc0;
        v16 = a4 & 0x7fffffffffffffc0;
        v20 = &mut v18[4];
        loop {
          *(&mut v20[-4] as *mut u8) = -(((*(&mut v20[-4] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[-4] as *mut u8);
          *((v20 as i64 + -0x1f) as *mut u8) = -(((*((v20 as i64 + -0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1f) as *mut u8);
          *((v20 as i64 + -0x1e) as *mut u8) = -(((*((v20 as i64 + -0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1e) as *mut u8);
          *((v20 as i64 + -0x1d) as *mut u8) = -(((*((v20 as i64 + -0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1d) as *mut u8);
          *((v20 as i64 + -0x1c) as *mut u8) = -(((*((v20 as i64 + -0x1c) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1c) as *mut u8);
          *((v20 as i64 + -0x1b) as *mut u8) = -(((*((v20 as i64 + -0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1b) as *mut u8);
          *((v20 as i64 + -0x1a) as *mut u8) = -(((*((v20 as i64 + -0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x1a) as *mut u8);
          *((v20 as i64 + -0x19) as *mut u8) = -(((*((v20 as i64 + -0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x19) as *mut u8);
          *(&mut v20[-3] as *mut u8) = -(((*(&mut v20[-3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[-3] as *mut u8);
          *((v20 as i64 + -0x17) as *mut u8) = -(((*((v20 as i64 + -0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x17) as *mut u8);
          *((v20 as i64 + -0x16) as *mut u8) = -(((*((v20 as i64 + -0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x16) as *mut u8);
          *((v20 as i64 + -0x15) as *mut u8) = -(((*((v20 as i64 + -0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x15) as *mut u8);
          *((v20 as i64 + -0x14) as *mut u8) = -(((*((v20 as i64 + -0x14) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x14) as *mut u8);
          *((v20 as i64 + -0x13) as *mut u8) = -(((*((v20 as i64 + -0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x13) as *mut u8);
          *((v20 as i64 + -0x12) as *mut u8) = -(((*((v20 as i64 + -0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x12) as *mut u8);
          *((v20 as i64 + -0x11) as *mut u8) = -(((*((v20 as i64 + -0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0x11) as *mut u8);
          *(&mut v20[-2] as *mut u8) = -(((*(&mut v20[-2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[-2] as *mut u8);
          *((v20 as i64 + -0xf) as *mut u8) = -(((*((v20 as i64 + -0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0xf) as *mut u8);
          *((v20 as i64 + -0xe) as *mut u8) = -(((*((v20 as i64 + -0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0xe) as *mut u8);
          *((v20 as i64 + -0xd) as *mut u8) = -(((*((v20 as i64 + -0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0xd) as *mut u8);
          *((v20 as i64 + -0xc) as *mut u8) = -(((*((v20 as i64 + -0xc) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0xc) as *mut u8);
          *((v20 as i64 + -0xb) as *mut u8) = -(((*((v20 as i64 + -0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -0xb) as *mut u8);
          *((v20 as i64 + -10) as *mut u8) = -(((*((v20 as i64 + -10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -10) as *mut u8);
          *((v20 as i64 + -9) as *mut u8) = -(((*((v20 as i64 + -9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -9) as *mut u8);
          *(&mut v20[-1] as *mut u8) = -(((*(&mut v20[-1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[-1] as *mut u8);
          *((v20 as i64 + -7) as *mut u8) = -(((*((v20 as i64 + -7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -7) as *mut u8);
          *((v20 as i64 + -6) as *mut u8) = -(((*((v20 as i64 + -6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -6) as *mut u8);
          *((v20 as i64 + -5) as *mut u8) = -(((*((v20 as i64 + -5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -5) as *mut u8);
          *((v20 as i64 + -4) as *mut u8) = -(((*((v20 as i64 + -4) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -4) as *mut u8);
          *((v20 as i64 + -3) as *mut u8) = -(((*((v20 as i64 + -3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -3) as *mut u8);
          *((v20 as i64 + -2) as *mut u8) = -(((*((v20 as i64 + -2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -2) as *mut u8);
          *((v20 as i64 + -1) as *mut u8) = -(((*((v20 as i64 + -1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + -1) as *mut u8);
          v21 = &mut v20[8];
          *(v20 as *mut u8) = -(((*(v20 as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(v20 as *mut u8);
          *((v20 as i64 + 1) as *mut u8) = -(((*((v20 as i64 + 1) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 1) as *mut u8);
          *((v20 as i64 + 2) as *mut u8) = -(((*((v20 as i64 + 2) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 2) as *mut u8);
          *((v20 as i64 + 3) as *mut u8) = -(((*((v20 as i64 + 3) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 3) as *mut u8);
          *((v20 as i64 + 4) as *mut u8) = -(((*((v20 as i64 + 4) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 4) as *mut u8);
          *((v20 as i64 + 5) as *mut u8) = -(((*((v20 as i64 + 5) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 5) as *mut u8);
          *((v20 as i64 + 6) as *mut u8) = -(((*((v20 as i64 + 6) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 6) as *mut u8);
          *((v20 as i64 + 7) as *mut u8) = -(((*((v20 as i64 + 7) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 7) as *mut u8);
          *(&mut v20[1] as *mut u8) = -(((*(&mut v20[1] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[1] as *mut u8);
          *((v20 as i64 + 9) as *mut u8) = -(((*((v20 as i64 + 9) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 9) as *mut u8);
          *((v20 as i64 + 10) as *mut u8) = -(((*((v20 as i64 + 10) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 10) as *mut u8);
          *((v20 as i64 + 0xb) as *mut u8) = -(((*((v20 as i64 + 0xb) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0xb) as *mut u8);
          *((v20 as i64 + 0xc) as *mut u8) = -(((*((v20 as i64 + 0xc) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0xc) as *mut u8);
          *((v20 as i64 + 0xd) as *mut u8) = -(((*((v20 as i64 + 0xd) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0xd) as *mut u8);
          *((v20 as i64 + 0xe) as *mut u8) = -(((*((v20 as i64 + 0xe) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0xe) as *mut u8);
          *((v20 as i64 + 0xf) as *mut u8) = -(((*((v20 as i64 + 0xf) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0xf) as *mut u8);
          *(&mut v20[2] as *mut u8) = -(((*(&mut v20[2] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[2] as *mut u8);
          *((v20 as i64 + 0x11) as *mut u8) = -(((*((v20 as i64 + 0x11) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x11) as *mut u8);
          *((v20 as i64 + 0x12) as *mut u8) = -(((*((v20 as i64 + 0x12) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x12) as *mut u8);
          *((v20 as i64 + 0x13) as *mut u8) = -(((*((v20 as i64 + 0x13) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x13) as *mut u8);
          *((v20 as i64 + 0x14) as *mut u8) = -(((*((v20 as i64 + 0x14) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x14) as *mut u8);
          *((v20 as i64 + 0x15) as *mut u8) = -(((*((v20 as i64 + 0x15) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x15) as *mut u8);
          *((v20 as i64 + 0x16) as *mut u8) = -(((*((v20 as i64 + 0x16) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x16) as *mut u8);
          *((v20 as i64 + 0x17) as *mut u8) = -(((*((v20 as i64 + 0x17) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x17) as *mut u8);
          *(&mut v20[3] as *mut u8) = -(((*(&mut v20[3] as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *(&mut v20[3] as *mut u8);
          *((v20 as i64 + 0x19) as *mut u8) = -(((*((v20 as i64 + 0x19) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x19) as *mut u8);
          *((v20 as i64 + 0x1a) as *mut u8) = -(((*((v20 as i64 + 0x1a) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1a) as *mut u8);
          *((v20 as i64 + 0x1b) as *mut u8) = -(((*((v20 as i64 + 0x1b) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1b) as *mut u8);
          *((v20 as i64 + 0x1c) as *mut u8) = -(((*((v20 as i64 + 0x1c) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1c) as *mut u8);
          *((v20 as i64 + 0x1d) as *mut u8) = -(((*((v20 as i64 + 0x1d) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1d) as *mut u8);
          *((v20 as i64 + 0x1e) as *mut u8) = -(((*((v20 as i64 + 0x1e) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1e) as *mut u8);
          *((v20 as i64 + 0x1f) as *mut u8) = -(((*((v20 as i64 + 0x1f) as *mut u8) + 0xbf) as u8) < 0x1a) & 0x20 | *((v20 as i64 + 0x1f) as *mut u8);
          v16 -= 0x40;
          v20 = v21;
          if !(v16 != 0) {
            break;
          }
        }
        if a4 != v26 {
          v16 = v26;
          if a4 & 0x38 == 0 {
            /* kuna: unstructured goto to label_101e60bb4 */ panic!("kuna: unstructured goto to label_101e60bb4");
          }
          /* kuna: unstructured goto to label_101e60b70 */ panic!("kuna: unstructured goto to label_101e60b70");
        }
      }
      else {
        v16 = 0;
// label_101e60b70:
        v26 = a4 & 0x7ffffffffffffff8;
        v19 = v16 - v26;
        v22 = (v18 as i64 + v16) as *mut u64;
        loop {
          v36 = *v22;
          v39 = ((v36 as u64) >> 8) as u8;
          v40 = ((v36 as u64) >> 0x10) as u8;
          v41 = ((v36 as u64) >> 0x18) as u8;
          v42 = ((v36 as u64) >> 0x20) as u8;
          v43 = ((v36 as u64) >> 0x28) as u8;
          v44 = ((v36 as u64) >> 0x30) as u8;
          v45 = ((v36 as u64) >> 0x38) as u8;
          v16 = CONCAT17(-(((v45 + 0xbf) as u8) < 0x1a),CONCAT16(-(((v44 + 0xbf) as u8) < 0x1a),CONCAT15(-(((v43 + 0xbf) as u8) < 0x1a),CONCAT14(-(((v42 + 0xbf) as u8) < 0x1a),CONCAT13(-(((v41 + 0xbf) as u8) < 0x1a),CONCAT12(-(((v40 + 0xbf) as u8) < 0x1a),CONCAT11(-(((v39 + 0xbf) as u8) < 0x1a),-(((v36 as u8 + 0xbf) as u8) < 0x1a)))))))) & 0x2020202020202020;
          v23 = &mut v22[1];
          *v22 = CONCAT17((v16 >> 0x38) as u8 | v45,CONCAT16((v16 >> 0x30) as u8 | v44,CONCAT15((v16 >> 0x28) as u8 | v43,CONCAT14((v16 >> 0x20) as u8 | v42,CONCAT13((v16 >> 0x18) as u8 | v41,CONCAT12((v16 >> 0x10) as u8 | v40,CONCAT11((v16 >> 8) as u8 | v39,v16 as u8 | v36 as u8)))))));
          v19 += 8;
          v22 = v23;
          if !(v19 != 0) {
            break;
          }
        }
        if a4 != v26 {
          /* kuna: unstructured goto to label_101e60bb4 */ panic!("kuna: unstructured goto to label_101e60bb4");
        }
      }
    }
    else {
      v26 = 0;
// label_101e60bb4:
      v19 = a4 - v26;
      v15 = (v18 as i64 + v26) as *mut u8;
      loop {
        v39 = 0x20;
        if 0x1a <= *v15 as u32 - 0x41 {
          v39 = 0;
        }
        v14 = &mut v15[1];
        *v15 = v39 | *v15;
        v19 -= 1;
        v15 = v14;
        if !(v19 != 0) {
          break;
        }
      }
    }
    if 7 < (a4 as i64) {
      if a4 != 8 { // branch-flip
        if a4 == 10 {
          v26 = 0x656e746572707269;
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v16 = v16 >> 0x20 | v16 << 0x20;
          if v16 == 0x656e746572707269 {
            v12 = (*(&mut v18[1] as *mut u16) >> 8) as u32 | (*(&mut v18[1] as *mut u16) & 0xff00ff) << 8;
            v16 = v12 as u64;
            v26 = 0x7365;
            if v12 == 0x7365 {
              v12 = 0;
              /* kuna: unstructured goto to label_101e60cf4 */ panic!("kuna: unstructured goto to label_101e60cf4");
            }
          }
          v12 = 1;
          if v16 < v26 {
            v12 = 0xffffffff;
          }
          /* kuna: unstructured goto to label_101e60cf4 */ panic!("kuna: unstructured goto to label_101e60cf4");
        }
      }
      else if *v18 == 0x7373656e69737562 {
        /* kuna: unstructured goto to label_101e60cd4 */ panic!("kuna: unstructured goto to label_101e60cd4");
      }
// label_101e60cc0:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,a4,1);
      /* kuna: unstructured goto to label_101e60d08 */ panic!("kuna: unstructured goto to label_101e60d08");
    }
    if a4 != 3 { // branch-flip
      if (a4 != 4 || (*(v18 as *mut i32) != 0x6d616574)) {
        /* kuna: unstructured goto to label_101e60cc0 */ panic!("kuna: unstructured goto to label_101e60cc0");
      }
// label_101e60cd4:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,a4,1);
    }
    else {
      if *(v18 as *mut i16) == 0x7270 && *((v18 as i64 + 2) as *mut u8) == b'o' {
        /* kuna: unstructured goto to label_101e60cd4 */ panic!("kuna: unstructured goto to label_101e60cd4");
      }
      v12 = *(v18 as *mut [u8; 3]) & 0xff00ff;
      v4 = v12 >> 8 | ((*(v18 as *mut [u8; 3]) & 0xff00ff00) >> 8 | v12 << 8) << 0x10;
      v12 = (0x65647500 < v4) as u32;
      if v4 <= 0x656474ff {
        v12 = 0xffffffff;
      }
// label_101e60cf4:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,a4,1);
      if v12 != 0 {
        /* kuna: unstructured goto to label_101e60d08 */ panic!("kuna: unstructured goto to label_101e60d08");
      }
    }
    if v48 != 0 {
      v19 = v48 * 0x158;
      v15 = (v47 + 0x138) as *mut u8;
      loop {
        v39 = *v15;
        v25 = v39 as u64 - 0x17;
        if v39 <= 0x17 {
          v25 = 0;
        }
        if v25 != 0 { // branch-flip
          if v25 != 1 { // branch-flip
            v25 = *(&mut v15[0x10] as *mut i64);
            v18 = (*(&mut v15[8] as *mut i64) + 0x10) as *mut u64;
          }
          else {
            v18 = *(&mut v15[8] as *mut *mut u64);
            v25 = *(&mut v15[0x10] as *mut i64);
          }
          if v25 == 0xd {
// label_101e61074:
            v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v30 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
            v33 = v34;
            if v30 != 0x6770742d352e362d as *mut u32 { // branch-flip
// label_101e61018:
              v13 = 1;
              if v30 < v33 {
                v13 = -1;
              }
              if v13 != 0 {
                /* kuna: unstructured goto to label_101e610a4 */ panic!("kuna: unstructured goto to label_101e610a4");
              }
            }
            else {
              v16 = (*((v18 as i64 + 5) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 5) as *mut u64) & 0xff00ff00ff00ff) << 8;
              v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
              v30 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
              v33 = 0x2e362d7465727261 as *mut u32;
              if v30 != 0x2e362d7465727261 as *mut u32 {
                /* kuna: unstructured goto to label_101e61018 */ panic!("kuna: unstructured goto to label_101e61018");
              }
            }
            if v39 != 0x19 { // branch-flip
              v75 = *(&mut v15[8] as *mut i64);
              v74 = ((*(v15 as *mut u64) as u64) >> 8) as [u8; 7];
              v6 = *(v15 as *mut u64) as u8;
              v77 = ((*(&mut v15[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
              v76 = *(&mut v15[0x10] as *mut u64) as u8;
            }
            else {
              __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v15);
            }
            v79 = ((v75 as u64) >> 8) as [u8; 7];
            v9 = CONCAT17(v75 as u8,v74);
            v81 = v77;
            v80 = v76;
            if v6 != 0xff {
              v66 = CONCAT17(v75 as u8,v74);
              v67 = v79;
              v68 = v76;
              v69 = v77;
              /* kuna: unstructured goto to label_101e6111c */ panic!("kuna: unstructured goto to label_101e6111c");
            }
            break;
          }
        }
        else {
          v18 = &mut v15[1] as *mut u64;
          if v39 == 0xd {
            /* kuna: unstructured goto to label_101e61074 */ panic!("kuna: unstructured goto to label_101e61074");
          }
        }
// label_101e610a4:
        v15 = &mut v15[0x158];
        v19 -= 0x158;
        if !(v19 != 0) {
          break;
        }
      }
    }
    v39 = v10;
    if v10 != 0xff {
      if v10 != 0x19 { // branch-flip
        v75 = CONCAT17(v63,v62);
        v74 = v61._0_7_;
        v6 = v10;
        v77 = (CONCAT17(v65,v64) >> 8) as [u8; 7];
        v76 = v64 as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,&mut v10);
      }
      v66 = CONCAT17(v75 as u8,v74);
      v67 = ((v75 as u64) >> 8) as [u8; 7];
      v68 = v76;
      v69 = v77;
// label_101e6111c:
      v39 = v6;
    }
    v1 = _gpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
    v2 = _highBackName_;
    v11 = _gpt_5_6_solgpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
    v30 = 0x3 as *mut u32;
    v33 = 0x4 as *mut u32;
    v31 = _lowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
    v18 = _gpt_5_6_solgpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_ as *mut u64;
  }
  else {
// label_101e60d08:
    if v10 != 0xff { // branch-flip
      if v10 != 0x19 { // branch-flip
        v75 = CONCAT17(v63,v62);
        v74 = v61._0_7_;
        v6 = v10;
        v77 = (CONCAT17(v65,v64) >> 8) as [u8; 7];
        v76 = v64 as u8;
      }
      else {
        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,&mut v10);
      }
      v67 = ((v75 as u64) >> 8) as [u8; 7];
      v66 = CONCAT17(v75 as u8,v74);
      v1 = _gpt_5_6_solgpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v2 = _lowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v11 = _gpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v31 = _highBackName_;
      v30 = 0x4 as *mut u32;
      v33 = 0x3 as *mut u32;
      v18 = v11 as *mut u64;
      v68 = v76;
      v69 = v77;
      v39 = v6;
    }
    else {
      v1 = _gpt_5_6_solgpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v2 = _lowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v11 = _gpt_6_astralowinternal_error__entered_unreachable_codeinternally_tagged_enum_CloudRunnerStartupErrorCloudRunnerStartupErrorAuthenticationRequiredAccessDeniedThreadUnavailableClientUpdateRequiredauthentication_requiredaccess_deniedthread_unavailableclient_update_requiredtemporarily_unavailablesetup_failedsetup_timed_outsetup_interruptedrunner_failed_to_startrunner_did_not_connectinternal_;
      v30 = 0x4 as *mut u32;
      v33 = 0x3 as *mut u32;
      v31 = _highBackName_;
      v18 = v11 as *mut u64;
      v39 = 0xff;
    }
  }
  if v48 != 0 {
    v19 = 0;
    v35 = (&mut v6 as u64 | 1) as *mut [u8; 16];
    v15 = (v47 + v48 * 0x158) as *mut u8;
    loop {
      v40 = *((v47 + v19 + 0x138) as *mut u8);
      v25 = v40 as u64 - 0x17;
      if v40 <= 0x17 {
        v25 = 0;
      }
      v18 = v11 as *mut u64; // branch-flip
      if v25 != 0 {
        if v25 != 1 { // branch-flip
          v25 = *((v47 + v19 + 0x148) as *mut i64);
          v20 = (*((v47 + v19 + 0x140) as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v20 = *((v47 + v19 + 0x140) as *mut *mut u64);
          v25 = *((v47 + v19 + 0x148) as *mut i64);
        }
        if v25 == 0xb {
// label_101e60e34:
          v16 = (*v20 & 0xff00ff00ff00ff00) >> 8 | (*v20 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v26 = v16 >> 0x20 | v16 << 0x20;
          v16 = (*(v1 as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(v1 as *mut u64) & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v16 = v16 >> 0x20 | v16 << 0x20;
          if v26 != v16 { // branch-flip
// label_101e60dcc:
            v13 = 1;
            if v26 < v16 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e60e6c */ panic!("kuna: unstructured goto to label_101e60e6c");
            }
          }
          else {
            v16 = (*((v20 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v20 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v26 = v16 >> 0x20 | v16 << 0x20;
            v16 = (*((v1 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v1 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v16 = v16 >> 0x20 | v16 << 0x20;
            if v26 != v16 {
              /* kuna: unstructured goto to label_101e60dcc */ panic!("kuna: unstructured goto to label_101e60dcc");
            }
          }
          v19 = v47 + v19;
          if v40 != 0x19 { // branch-flip
            v36 = *((v19 + 0x138) as *mut u64);
            v75 = *((v19 + 0x140) as *mut i64);
            v74 = ((v36 as u64) >> 8) as [u8; 7];
            v6 = v36 as u8;
            v77 = ((*((v19 + 0x148) as *mut u64) as u64) >> 8) as [u8; 7];
            v76 = *((v19 + 0x148) as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,(v19 + 0x138) as *mut u64);
          }
          v79 = SUB167(*v35,8);
          v9 = SUB168(*v35,0);
          v81 = ((*(&mut (*v35)[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
          v80 = *(&mut (*v35)[0xf] as *mut u64) as u8;
          if v6 != 0xff {
            /* kuna: unstructured goto to label_101e60fc4 */ panic!("kuna: unstructured goto to label_101e60fc4");
          }
          if v48 == 0 {
            /* kuna: unstructured goto to label_101e61150 */ panic!("kuna: unstructured goto to label_101e61150");
          }
          v15 = (v47 + v48 * 0x158) as *mut u8;
          break;
        }
      }
      else {
        v20 = (v47 + v19 + 0x139) as *mut u64;
        if v40 == 0xb {
          /* kuna: unstructured goto to label_101e60e34 */ panic!("kuna: unstructured goto to label_101e60e34");
        }
      }
// label_101e60e6c:
      v19 += 0x158;
      if !(v48 * 0x158 - v19 != 0) {
        break;
      }
    }
    v14 = (v47 + 0x138) as *mut u8;
    loop {
      v40 = *v14;
      v19 = v40 as u64 - 0x17;
      if v40 <= 0x17 {
        v19 = 0;
      }
      if v19 != 0 { // branch-flip
        if v19 != 1 { // branch-flip
          v19 = *(&mut v14[0x10] as *mut i64);
          v20 = (*(&mut v14[8] as *mut i64) + 0x10) as *mut u64;
        }
        else {
          v20 = *(&mut v14[8] as *mut *mut u64);
          v19 = *(&mut v14[0x10] as *mut i64);
        }
        if v19 == 0xb {
// label_101e60ee0:
          v16 = (*v20 & 0xff00ff00ff00ff00) >> 8 | (*v20 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v26 = v16 >> 0x20 | v16 << 0x20;
          v16 = (*(v11 as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(v11 as *mut u64) & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v16 = v16 >> 0x20 | v16 << 0x20;
          if v26 != v16 { // branch-flip
// label_101e60e84:
            v13 = 1;
            if v26 < v16 {
              v13 = -1;
            }
            if v13 != 0 {
              /* kuna: unstructured goto to label_101e60f18 */ panic!("kuna: unstructured goto to label_101e60f18");
            }
          }
          else {
            v16 = (*((v20 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v20 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v26 = v16 >> 0x20 | v16 << 0x20;
            v16 = (*((v11 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v11 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v16 = v16 >> 0x20 | v16 << 0x20;
            if v26 != v16 {
              /* kuna: unstructured goto to label_101e60e84 */ panic!("kuna: unstructured goto to label_101e60e84");
            }
          }
          if v40 != 0x19 { // branch-flip
            v75 = *(&mut v14[8] as *mut i64);
            v77 = ((*(&mut v14[0x10] as *mut u64) as u64) >> 8) as [u8; 7];
            v76 = *(&mut v14[0x10] as *mut u64) as u8;
            v74 = ((*(v14 as *mut u64) as u64) >> 8) as [u8; 7];
            v6 = *(v14 as *mut u64) as u8;
          }
          else {
            __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v6,v14);
          }
          v79 = SUB167(*v35,8);
          v9 = SUB168(*v35,0);
          v81 = ((*(&mut (*v35)[0xf] as *mut u64) as u64) >> 8) as [u8; 7];
          v80 = *(&mut (*v35)[0xf] as *mut u64) as u8;
          v31 = v2;
          v30 = v33;
          if v6 != 0xff {
            /* kuna: unstructured goto to label_101e60fc4 */ panic!("kuna: unstructured goto to label_101e60fc4");
          }
          break;
        }
      }
      else {
        v20 = &mut v14[1] as *mut u64;
        if v40 == 0xb {
          /* kuna: unstructured goto to label_101e60ee0 */ panic!("kuna: unstructured goto to label_101e60ee0");
        }
      }
// label_101e60f18:
      v3 = &mut v14[0x20];
      v14 = &mut v14[0x158];
      if !(v3 != v15) {
        break;
      }
    }
  }
// label_101e61150:
  v31 = core::ptr::null_mut__;
  v11 = v18 as *mut u8;
  v40 = 0xff;
  if v7 != 0xff { // branch-flip
// label_101e61168:
    v16 = v7 as u64;
    v19 = v16 - 0x17;
    if v7 <= 0x17 {
      v19 = 0;
    }
    if v19 != 0 { // branch-flip
      if v19 != 1 {
        v26 = CONCAT17(v60,CONCAT61(v59,v58));
        v17 = (CONCAT17(v57,v56) + 0x10) as *mut i64;
        /* kuna: unstructured goto to label_101e6119c */ panic!("kuna: unstructured goto to label_101e6119c");
      }
      v17 = CONCAT17(v57,v56) as *mut i64;
      if CONCAT17(v60,CONCAT61(v59,v58)) == 0xb {
        /* kuna: unstructured goto to label_101e611b4 */ panic!("kuna: unstructured goto to label_101e611b4");
      }
// label_101e611e8:
      if v19 != 2 { // branch-flip
        if v19 == 1 {
          v17 = CONCAT17(v57,v56) as *mut i64;
          /* kuna: unstructured goto to label_101e61214 */ panic!("kuna: unstructured goto to label_101e61214");
        }
        v17 = (&mut v7 as u64 | 1) as *mut i64;
        v26 = v16;
      }
      else {
        v17 = (CONCAT17(v57,v56) + 0x10) as *mut i64;
// label_101e61214:
        v26 = CONCAT17(v60,CONCAT61(v59,v58));
      }
      if (v26 != 9 || (*v17 != 0x6f732d362d747067 || *(&mut v17[1] as *mut u8) != b'l')) {
        if v19 != 2 { // branch-flip
          if v19 == 1 {
            v17 = CONCAT17(v57,v56) as *mut i64;
            /* kuna: unstructured goto to label_101e61280 */ panic!("kuna: unstructured goto to label_101e61280");
          }
          v17 = (&mut v7 as u64 | 1) as *mut i64;
          v26 = v16;
        }
        else {
          v17 = (CONCAT17(v57,v56) + 0x10) as *mut i64;
// label_101e61280:
          v26 = CONCAT17(v60,CONCAT61(v59,v58));
        }
        if (v26 != 0xb || (*v17 != 0x73612d362d747067 || *((v17 as i64 + 3) as *mut i64) != 0x61727473612d362d)) {
          if v19 != 2 { // branch-flip
            if v19 == 1 {
              v18 = CONCAT17(v57,v56) as *mut u64;
              /* kuna: unstructured goto to label_101e612f8 */ panic!("kuna: unstructured goto to label_101e612f8");
            }
            v18 = (&mut v7 as u64 | 1) as *mut u64;
          }
          else {
            v18 = (CONCAT17(v57,v56) + 0x10) as *mut u64;
// label_101e612f8:
            v16 = CONCAT17(v60,CONCAT61(v59,v58));
          }
          if v16 != 0xb {
            /* kuna: unstructured goto to label_101e61470 */ panic!("kuna: unstructured goto to label_101e61470");
          }
          v16 = (*v18 & 0xff00ff00ff00ff00) >> 8 | (*v18 & 0xff00ff00ff00ff) << 8;
          v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
          v32 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
          if v32 != 0x6770742d352e362d as *mut u32 { // branch-flip
// label_101e61348:
            v13 = 1;
            if v32 < v34 {
              v13 = -1;
            }
          }
          else {
            v34 = 0x2d352e362d736f6c as *mut u32;
            v16 = (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v18 as i64 + 3) as *mut u64) & 0xff00ff00ff00ff) << 8;
            v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
            v32 = (v16 >> 0x20 | v16 << 0x20) as *mut u32;
            if v32 != 0x2d352e362d736f6c as *mut u32 {
              /* kuna: unstructured goto to label_101e61348 */ panic!("kuna: unstructured goto to label_101e61348");
            }
            v13 = 0;
          }
          if v13 != 0 {
            /* kuna: unstructured goto to label_101e61470 */ panic!("kuna: unstructured goto to label_101e61470");
          }
        }
      }
    }
    else {
      v17 = (&mut v7 as u64 | 1) as *mut i64;
      v26 = v16;
// label_101e6119c:
      if v26 != 0xb {
        /* kuna: unstructured goto to label_101e611e8 */ panic!("kuna: unstructured goto to label_101e611e8");
      }
// label_101e611b4:
      if *v17 != 0x2d312e362d747067 || *((v17 as i64 + 3) as *mut i64) != 0x6c6f732d312e362d {
        /* kuna: unstructured goto to label_101e611e8 */ panic!("kuna: unstructured goto to label_101e611e8");
      }
    }
    v19 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIdNtCseVDtDuS7p7U_14language_model13LanguageModelE3getBO_ECsf6Ugp14WWaS_9delta_app(&mut v5,&mut v7);
    if v19 == 0 {
      /* kuna: unstructured goto to label_101e61470 */ panic!("kuna: unstructured goto to label_101e61470");
    }
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel23supported_effort_levels(&mut v6,v19);
    v19 = CONCAT71(v77,v76);
    if v19 != 0 {
      v25 = v19 * 0x38;
      v17 = (v75 + 0x28) as *mut i64;
      loop {
        v41 = *(&mut v17[-2] as *mut u8);
        v27 = v41 as u64 - 0x17;
        if v41 <= 0x17 {
          v27 = 0;
        }
        if v27 != 0 {
          if v27 != 1 {
            v28 = (v17[-1] + 0x10) as *mut i16;
            if *v17 == 3 {
              /* kuna: unstructured goto to label_101e613f0 */ panic!("kuna: unstructured goto to label_101e613f0");
            }
            /* kuna: unstructured goto to label_101e61398 */ panic!("kuna: unstructured goto to label_101e61398");
          }
          v28 = v17[-1] as *mut i16;
          if *v17 != 3 {
            /* kuna: unstructured goto to label_101e61398 */ panic!("kuna: unstructured goto to label_101e61398");
          }
// label_101e613f0:
          if *v28 != 0x6f6c || *(&mut v28[1] as *mut u8) != b'w' {
            /* kuna: unstructured goto to label_101e61398 */ panic!("kuna: unstructured goto to label_101e61398");
          }
          v22 = (v75 + 0x20) as *mut u64;
          v34 = 0xffffffffffffffff as *mut u32;
          loop {
            if 0x19 <= *(&mut v22[-4] as *mut u8) {
              v17 = v22[-3] as *mut i64;
              v25 = *v17;
              *v17 = v25 + -1;
              LORelease();
              if v25 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v22[-3]);
              }
            }
            if 0x19 <= *(&mut v22[-1] as *mut u8) {
              v25 = *(*v22 as *mut i64);
              *(*v22 as *mut i64) = v25 + -1;
              LORelease();
              if v25 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v22);
              }
            }
            v22 = &mut v22[7];
            v19 -= 1;
            if !(v19 != 0) {
              break;
            }
          }
          if CONCAT71(v74,v6) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,CONCAT71(v74,v6) * 0x38,8);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v46 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
          if v46 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          *(&mut v46[1] as *mut u8) = 0x77;
          *v46 = 0x6f6c;
          v36 = 3;
          v33 = core::ptr::null_mut__;
          /* kuna: unstructured goto to label_101e61474 */ panic!("kuna: unstructured goto to label_101e61474");
        }
        v28 = (v17 as i64 + -0xf) as *mut i16;
        if v41 == 3 {
          /* kuna: unstructured goto to label_101e613f0 */ panic!("kuna: unstructured goto to label_101e613f0");
        }
// label_101e61398:
        v17 = &mut v17[7];
        v25 -= 0x38;
        if !(v25 != 0) {
          break;
        }
      }
      v22 = (v75 + 0x20) as *mut u64;
      v34 = 0xffffffffffffffff as *mut u32;
      loop {
        if 0x19 <= *(&mut v22[-4] as *mut u8) {
          v17 = v22[-3] as *mut i64;
          v25 = *v17;
          *v17 = v25 + -1;
          LORelease();
          if v25 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v22[-3]);
          }
        }
        if 0x19 <= *(&mut v22[-1] as *mut u8) {
          v25 = *(*v22 as *mut i64);
          *(*v22 as *mut i64) = v25 + -1;
          LORelease();
          if v25 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v22);
          }
        }
        v22 = &mut v22[7];
        v19 -= 1;
        if !(v19 != 0) {
          break;
        }
      }
    }
    v33 = core::ptr::null_mut__;
    if CONCAT71(v74,v6) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,CONCAT71(v74,v6) * 0x38,8);
    }
    v36 = 0xffffffffffffffff;
  }
  else {
// label_101e61470:
    v36 = 0xffffffffffffffff;
  }
// label_101e61474:
  if v10 != 0xff { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v33 == core::ptr::null_mut__ {
// label_101e617bc:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
      /* kuna: unstructured goto to label_101e617c8 */ panic!("kuna: unstructured goto to label_101e617c8");
    }
    *(&mut v33[1] as *mut u16) = 0x6d75;
    *v33 = 0x6964656d;
    v37 = 6;
    if v39 != 0xff {
      /* kuna: unstructured goto to label_101e61500 */ panic!("kuna: unstructured goto to label_101e61500");
    }
// label_101e614bc:
    v38 = 0xffffffffffffffff;
  }
  else {
    v37 = 0xffffffffffffffff;
    if v39 == 0xff {
      /* kuna: unstructured goto to label_101e614bc */ panic!("kuna: unstructured goto to label_101e614bc");
    }
// label_101e61500:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v34 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_101e617bc */ panic!("kuna: unstructured goto to label_101e617bc");
    }
    *(&mut v34[1] as *mut u16) = 0x6d75;
    *v34 = 0x6964656d;
    v38 = 6;
  }
  if v31 != core::ptr::null_mut__ { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v30,1) as *mut u64;
    if v11 as *mut u64 == core::ptr::null_mut__ {
// label_101e617c8:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v30);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3);
    }
    memcpy(v11,v31,v30 as u64);
    v32 = v30;
  }
  else {
    v32 = 0xffffffffffffffff as *mut u32;
  }
  v75 = SUB168(dat_1095fa0f8,8);
  v74 = SUB167(dat_1095fa0f8,1);
  v6 = SUB161(dat_1095fa0f8,0);
  v78 = SUB168(dat_1095fa108,8);
  v77 = SUB167(dat_1095fa108,1);
  v76 = SUB161(dat_1095fa108,0);
  v9 = 0x1095fa038;
  v80 = 0;
  v79 = 0x1095fa048;
  v82 = ((&mut v8 as u64) >> 0x38) as u8;
  v81 = SUB87(&mut v8,0);
  __RINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7_7HashMapNtCs275vtTs9oZI_19language_model_core15LanguageModelIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtNtNtB1N_4iter6traits7collect6ExtendTBP_uEE6extendINtNtNtB3a_8adapters3map3MapINtNtB40_10filter_map9FilterMapINtNtNtB1N_5slice4iter4IterReENCINvNtCs5yj3heXl1W2_12delta_common13model_catalog22import_chatgpt_catalogIB3W_IB4T_NtCs3ndUjl8Zbi1_17openai_subscribed12ChatGptModelENvB6K_14language_modelEEsc_0ENCINvXs8_NtB9_3setINtB88_7HashSetBP_B1I_EIB34_BP_E6extendB4n_E0EECsf6Ugp14WWaS_9delta_app(&mut v6,&mut v9);
  a0[0x21] = CONCAT71(v74,v6);
  a0[0x22] = v75;
  a0[0x23] = CONCAT71(v77,v76);
  a0[0x24] = v78;
  a0[4] = v50;
  a0[5] = v51;
  a0[6] = v52;
  a0[7] = v53;
  a0[0x17] = CONCAT17(v60,CONCAT61(v59,v58));
  a0[0x1a] = CONCAT17(v65,v64);
  *a0 = v5;
  a0[1] = v47;
  a0[2] = v48;
  a0[3] = v49;
  a0[0x15] = CONCAT71(v55._0_7_,v7);
  a0[0x16] = CONCAT17(v57,v56);
  a0[0x18] = CONCAT71(v61._0_7_,v10);
  a0[0x19] = CONCAT17(v63,v62);
  *(&mut a0[0x1b] as *mut u8) = v39;
  a0[0x1d] = CONCAT71(v69,v68);
  *((a0 as i64 + 0xd9) as *mut u64) = v66;
  *((a0 as i64 + 0xe1) as *mut u64) = CONCAT17(v68,v67);
  *(&mut a0[0x1e] as *mut u8) = v40;
  a0[0x20] = CONCAT71(v73,v72);
  *((a0 as i64 + 0xf1) as *mut u64) = v70;
  *((a0 as i64 + 0xf9) as *mut u64) = CONCAT17(v72,v71);
  a0[8] = v54;
  a0[9] = v37;
  a0[10] = v33 as u64;
  a0[0xb] = 6;
  a0[0xc] = v38;
  a0[0xd] = v34 as u64;
  a0[0xe] = 6;
  a0[0xf] = v36;
  a0[0x10] = v46 as u64;
  a0[0x11] = 3;
  a0[0x12] = v32 as u64;
  a0[0x13] = v11 as u64;
  a0[0x14] = v30 as u64;
  return;
// label_101e60960:
  v55._0_7_ = v61._0_7_;
  v7 = v10;
  v56 = v62;
  v59 = ((v77 as [u8; 7]) >> 8) as [u8; 6];
  v58 = v77 as u8;
  v39 = v6;
  v63 = v76;
  v64 = v77;
// label_101e60970:
  v9 = CONCAT71(v55._0_7_,v7);
  v79 = v56;
  v81 = (CONCAT62(v59,CONCAT11(v58,v76)) >> 8) as [u8; 7];
// label_101e60980:
  v57 = ((v79 as [u8; 7]) >> 0x30) as u8;
  v56 = CONCAT61(v79 as [u8; 6],((v9 as u64) >> 0x38) as u8);
  v55._0_7_ = v9 as [u8; 7];
  v36 = CONCAT71(v81,v76);
  v7 = v39;
  v80 = v76;
// label_101e60990:
  v60 = ((v36 as u64) >> 0x38) as u8;
  v59 = ((v36 as u64) >> 8) as [u8; 6];
  v58 = v36 as u8;
  /* kuna: unstructured goto to label_101e60998 */ panic!("kuna: unstructured goto to label_101e60998");
// label_101e60fc4:
  v71 = v79;
  v70 = v9;
  v73 = v81;
  v72 = v80;
  v40 = v6;
  if v7 != 0xff {
    /* kuna: unstructured goto to label_101e61168 */ panic!("kuna: unstructured goto to label_101e61168");
  }
  /* kuna: unstructured goto to label_101e61470 */ panic!("kuna: unstructured goto to label_101e61470");
}