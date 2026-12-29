// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::AgentMessage>::from_thread_messages
// Address: 0x10356330c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsdNV5Aq88hmr_5agentNtB2_12AgentMessage20from_thread_messages(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: *mut [u8; 16]; // x8
  let mut v2: bool; // tmp
  let mut v3: [u8; 16]; // q1 | stack - 0x108
  let mut v4: [u8; 16]; // q1 | stack - 0x108
  let mut v5: [u8; 16]; // q0 | stack - 0x238 | stack - 0x240 | stack - 0xf0 | stack - 0xf8 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x220 | stack - 0x228 | stack - 0xf0 | stack - 0xf8 | x8
  let mut v7: u64; // stack - 0x2b0 | x8 | x9
  let mut v8: i64; // stack - 0x240 | x8
  let mut v9: *mut i64; // stack - 0x128 | stack - 0x1f0 | x25 | x8
  let mut v10: i64; // stack - 0x130 | stack - 0x1e0 | x28
  let mut v11: *mut i64; // d0 | stack - 0x118 | stack - 0x280 | x10 | x8 | x9
  let mut v12: i64; // stack - 0x228 | x8
  let mut v13: [u8; 16]; // d1 | q0 | q1 | stack - 0x190 | stack - 0x290 | x8
  let mut v14: i64; // d0 | stack - 0x2e8 | x8
  let mut v15: i64; // stack - 0x1d0 | x8
  let mut v16: *mut i64; // stack - 0x210 | stack - 0x280 | x10 | x8
  let mut v17: *mut u64; // stack - 0x2c8 | stack - 0x2d0 | x20
  let mut v18: *mut u64; // x8
  let mut v19: *mut i64; // stack - 0x128 | stack - 0x1c8 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x208 | stack - 0x280 | x10 | x25 | x8 | x9
  let mut v20: i64; // stack - 0x228 | stack - 0x230 | stack - 0x240 | x21 | x8
  let mut v21: *mut i64; // stack - 0x118 | stack - 0x1d8 | x21 | x9
  let mut v22: *mut u64; // stack - 0x2c8 | stack - 0x2d0 | x20 | x8
  let mut v23: *mut u64; // stack - 0x2b8 | stack - 0x2c8 | stack - 0x2f0 | x20 | x28
  let mut v24: *mut u64; // stack - 0x2b8 | stack - 0x2f0 | x20 | x28
  let mut v25: i64; // stack - 0x130 | stack - 0x1e0 | stack - 0x218 | stack - 0x220 | stack - 0x238 | stack - 0x2d8 | x0 | x21 | x28 | x8
  let mut v26: i64; // q0 | stack - 0x2e0 | x8
  let mut v27: i64; // stack - 0x2d8 | x21 | x8
  let mut v28: *mut u64; // stack - 0x2b8 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x2f0 | x20 | x28
  let mut v29: u64; // stack - 0x2c0 | x8
  let mut v30: *mut u64; // stack - 0x2b8 | stack - 0x2f0 | x20 | x28
  let mut v31: u64; // d2 | stack - 0x2a8 | x8
  let mut v32: u64; // q2 | stack - 0x2a0 | x1
  let mut v33: u64; // d1 | stack - 0x298 | x2
  let mut v34: u64; // q1 | stack - 0x190 | stack - 0x290 | x0 | x8
  let mut v35: u64; // d0 | stack - 0x288 | x9
  let mut v36: *mut i64; // q0 | stack - 0x280 | x10 | x8
  let mut v37: [u8; 16]; // q2 | stack - 0x278 | x1 | x10 | x11
  let mut v38: [u8; 16]; // q0 | stack - 0x268
  let mut v39: [u8; 16]; // q1 | stack - 0x258
  let mut v40: u64; // stack - 0x248 | x9
  let mut v41: i64; // stack - 0x238 | x0 | x8
  let mut v42: i64; // stack - 0x230 | x21 | x8
  let mut v43: i64; // stack - 0x220 | x0 | x8
  let mut v44: i64; // stack - 0x218 | x21 | x8
  let mut v45: *mut i64; // stack - 0x208 | stack - 0x280 | x10 | x8
  let mut v46: u64; // stack - 0x200 | stack - 0x288 | x9
  let mut v47: *mut i64; // stack - 0x1f8 | x11 | x9
  let mut v48: *mut i64; // stack - 0x128 | stack - 0x1e8 | stack - 0x1f0 | x25 | x8
  let mut v49: i64; // stack - 0x130 | stack - 0x1e0 | x28
  let mut v50: *mut i64; // stack - 0x1d8 | x21 | x8
  let mut v51: *mut i64; // stack - 0x1c8 | x8 | x9
  let mut v52: *mut i64; // stack - 0x1b8 | x9
  let mut v53: [u8; 16]; // d0 | q0 | stack - 0x1b0 | stack - 0x2a8 | stack - 0x2b0
  let mut v54: [u8; 16]; // d1 | q1 | stack - 0x1a0 | stack - 0x298 | stack - 0x2a0
  let mut v55: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x180
  let mut v56: [u8; 16]; // d0 | q0 | stack - 0x170
  let mut v57: [u8; 16]; // d2 | q1 | q2 | stack - 0x160
  let mut v58: i64; // d0 | d2 | stack - 0x150
  let mut v59: i64; // q0 | q2 | stack - 0x148
  let mut v60: i64; // d1 | d2 | d3 | stack - 0x140
  let mut v61: i64; // q1 | q2 | q3 | stack - 0x138
  let mut v62: *mut i64; // stack - 0x128 | stack - 0x1f0 | x25
  let mut v63: i64; // stack - 0x120 | x8
  let mut v64: *mut i64; // d0 | q0 | stack - 0x110 | stack - 0x280 | x10 | x8
  let mut v65: u64; // q0 | stack - 0x108 | stack - 0x288 | x9
  let mut v66: *mut i64; // stack - 0x100 | x10
  let mut v67: i64; // stack - 0x228 | stack - 0x240 | stack - 0xf8 | x8
  let mut v68: i64; // d0 | stack - 0x220 | stack - 0x238 | stack - 0xf0 | x8
  let mut v69: i64; // q0 | stack - 0x218 | stack - 0x230 | stack - 0xe8 | x8 | x9
  let mut v70: i64; // d0 | stack - 0xe0
  let mut v71: i64; // q0 | stack - 0xd8
  let mut v72: i64; // d0 | stack - 0xd0
  let mut v73: i64; // q0 | stack - 0xc8
  let mut v74: i64; // d0 | stack - 0xc0
  let mut v75: i64; // q0 | stack - 0xb8
  let mut v76: i64; // d0 | stack - 0xb0
  let mut v77: i64; // q0 | stack - 0xa8
  let mut v78: i64; // d0 | stack - 0xa0
  let mut v79: i64; // q0 | stack - 0x98
  let mut v80: i64; // d0 | stack - 0x90
  let mut v81: i64; // q0 | stack - 0x88
  let mut v82: i64; // d0 | stack - 0x80
  let mut v83: i64; // q0 | stack - 0x78
  
  v14 = 0;
  v26 = 8;
  v29 = *a1;
  v22 = a1[1] as *mut u64;
  v24 = &mut v22[a1[2] * 0xe];
  v27 = 0;
  v17 = v22;
  v28 = v22;
  v30 = v24;
  if a1[2] != 0 {
    loop {
      v23 = &mut v22[0xe];
      if *v22 == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_1035638d4 */ panic!("kuna: unstructured goto to label_1035638d4");
      }
      v35 = v22[5];
      v36 = v22[6] as *mut i64;
      v33 = v22[3];
      v34 = v22[4];
      v31 = v22[1];
      v32 = v22[2];
      v38._0_16_ = *(&mut v22[9] as *mut [u8; 16]);
      v39._0_16_ = *(&mut v22[0xb] as *mut [u8; 16]);
      v40 = v22[0xd];
      v37._0_16_ = *(&mut v22[7] as *mut [u8; 16]);
      v7 = *v22;
      __RNvMs1_NtCsd3o7nXBhynO_6thread16request_messagesNtB5_7Message19prepend_sender_name(&mut v7);
      if v7 == 1 {
        v47 = &mut v36[v37._0_8_ * 0x15];
        v16 = v36;
        v45 = v36;
        v8 = 0;
        v41 = 8;
        v42 = 0;
        v12 = 0;
        v43 = 8;
        v44 = 0;
        v46 = v35;
        v9 = core::ptr::null_mut__;
        v15 = 0;
// label_10356346c:
        loop {
          v19 = v45;
          if v16 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103563550 */ panic!("kuna: unstructured goto to label_103563550");
          }
// label_103563604:
          v45 = v19;
          if v15 == 0 {
// label_103563728:
            if v16 != core::ptr::null_mut__ {
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages12ContentBlockENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v16);
            }
            if v9 != core::ptr::null_mut__ {
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v9);
            }
            if v15 != 0 {
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v15);
            }
            v25 = v27;
            if (v42 != 0 || (v44 == 0)) {
              v68 = v41;
              v67 = v8;
              v69 = v42;
              if v27 == v14 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&mut v14);
              }
              v18 = (v26 + v25 * 0x40) as *mut u64;
              *v18 = 1;
              v3._8_8_ = v66 as u64;
              v3._0_8_ = v65;
              v18[1] = v11 as u64;
              v18[2] = v64 as u64;
              *(&mut v18[3] as *mut [u8; 16]) = v3._0_16_;
              v5._8_8_ = v68;
              v5._0_8_ = v67;
              *(&mut v18[5] as *mut [u8; 16]) = v5._0_16_;
              v18[7] = v69;
              v27 = v25 + 1;
              if v44 != 0 {
                v2 = 0;
                v25 = v27;
                /* kuna: unstructured goto to label_1035637f0 */ panic!("kuna: unstructured goto to label_1035637f0");
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBH_(&mut v12);
              if v12 != 0 {
                v25 = v43;
                v20 = v12;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v20 * 0x88,8); // crossjump-dupe
              }
            }
            else {
              v2 = 1;
// label_1035637f0:
              v68 = v43;
              v67 = v12;
              v69 = v44;
              if v25 == v14 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&mut v14);
              }
              v18 = (v26 + v25 * 0x40) as *mut u64;
              *v18 = 0;
              v4._8_8_ = v66 as u64;
              v4._0_8_ = v65;
              v18[1] = v11 as u64;
              v18[2] = v64 as u64;
              *(&mut v18[3] as *mut [u8; 16]) = v4._0_16_;
              v6._8_8_ = v68;
              v6._0_8_ = v67;
              *(&mut v18[5] as *mut [u8; 16]) = v6._0_16_;
              v18[7] = v69;
              v27 = v25 + 1;
              if (v2 && (__RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBH_(&mut v8), v8 != 0)) {
                v25 = v41;
                v20 = v8;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v20 * 0x88,8);
              }
            }
            if 2 <= v7 {
              (**((v31 + 0x20) as *mut *mut *const ()))(v34,v32,v33);
            }
            /* kuna: unstructured goto to label_1035638b0 */ panic!("kuna: unstructured goto to label_1035638b0");
          }
          v19 = v51;
          if v51 == v52 {
// label_10356371c:
            v51 = v19;
            __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v15);
            v15 = 0;
            /* kuna: unstructured goto to label_103563728 */ panic!("kuna: unstructured goto to label_103563728");
          }
          v19 = &mut v51[0x11];
          v25 = *v51;
          if v25 == -1 {
            /* kuna: unstructured goto to label_10356371c */ panic!("kuna: unstructured goto to label_10356371c");
          }
          v56._0_16_ = *(&mut v51[9] as *mut [u8; 16]);
          v57._0_16_ = *(&mut v51[0xb] as *mut [u8; 16]);
          v58 = v51[0xd];
          v59 = v51[0xe];
          v60 = v51[0xf];
          v61 = v51[0x10];
          v53._0_16_ = *(&mut v51[1] as *mut [u8; 16]);
          v54._0_16_ = *(&mut v51[3] as *mut [u8; 16]);
          v13._0_16_ = *(&mut v51[5] as *mut [u8; 16]);
          v55._0_16_ = *(&mut v51[7] as *mut [u8; 16]);
          v51 = v19;
          if v25 != -0x7ffffffffffffffc {
            /* kuna: unstructured goto to label_1035634d4 */ panic!("kuna: unstructured goto to label_1035634d4");
          }
// label_103563668:
          v25 = v44;
          if v44 == v12 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&mut v12);
          }
          v18 = (v43 + v25 * 0x88) as *mut u64;
          v18[1] = v53._0_8_;
          v18[2] = v53._8_8_;
          v18[9] = v56._0_8_;
          v18[10] = v56._8_8_;
          v18[0xb] = v57._0_8_;
          v18[0xc] = v57._8_8_;
          v18[0xd] = v58;
          v18[0xe] = v59;
          v18[0xf] = v60;
          v18[0x10] = v61;
          v18[3] = v54._0_8_;
          v18[4] = v54._8_8_;
          *(&mut v18[5] as *mut [u8; 16]) = v13._0_16_;
          *v18 = 0x8000000000000004;
          v18[7] = v55._0_8_;
          v18[8] = v55._8_8_;
          v44 = v25 + 1;
          if v9 != core::ptr::null_mut__ {
            loop {
              v19 = v48;
              if v48 == v50 {
                /* kuna: unstructured goto to label_10356353c */ panic!("kuna: unstructured goto to label_10356353c");
              }
// label_103563488:
              v48 = &mut v19[0x11];
              v25 = *v19;
              if v25 == -1 {
// label_10356353c:
                loop {
                  loop {
                    __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v9);
                    v9 = core::ptr::null_mut__;
                    v19 = v45;
                    if v16 == core::ptr::null_mut__ {
                      /* kuna: unstructured goto to label_103563604 */ panic!("kuna: unstructured goto to label_103563604");
                    }
// label_103563550:
                    v19 = v45;
                    if v45 == v47 {
                      /* kuna: unstructured goto to label_103563604 */ panic!("kuna: unstructured goto to label_103563604");
                    }
                    v19 = &mut v45[0x15];
                    v21 = *v45 as *mut i64;
                    if v21 == 0xffffffffffffffff as *mut i64 {
                      /* kuna: unstructured goto to label_103563604 */ panic!("kuna: unstructured goto to label_103563604");
                    }
                    v76 = v45[0xd];
                    v77 = v45[0xe];
                    v78 = v45[0xf];
                    v79 = v45[0x10];
                    v80 = v45[0x11];
                    v81 = v45[0x12];
                    v82 = v45[0x13];
                    v83 = v45[0x14];
                    v68 = v45[5];
                    v69 = v45[6];
                    v70 = v45[7];
                    v71 = v45[8];
                    v72 = v45[9];
                    v73 = v45[10];
                    v74 = v45[0xb];
                    v75 = v45[0xc];
                    v64 = v45[1] as *mut i64;
                    v65 = v45[2];
                    v67 = SUB168(*(&mut v45[3] as *mut [u8; 16]),8);
                    v66 = SUB168(*(&mut v45[3] as *mut [u8; 16]),0);
                    v45 = v19;
                    v11 = v21;
                    __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content(&mut v10,&mut v11);
                    v25 = v10;
                    v19 = v45;
                    if v10 == -1 {
                      /* kuna: unstructured goto to label_103563604 */ panic!("kuna: unstructured goto to label_103563604");
                    }
                    v19 = v62;
                    v21 = &mut v62[v63 * 0x11];
                    if v9 != core::ptr::null_mut__ {
                      break;
                    }
                    v48 = v62;
                    v9 = v62;
                    v49 = v10;
                    v50 = v21;
                    if v62 != v21 {
                      /* kuna: unstructured goto to label_103563488 */ panic!("kuna: unstructured goto to label_103563488");
                    }
                  }
                  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCsdNV5Aq88hmr_5agent14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v9);
                  v9 = v19;
                  v48 = v19;
                  v49 = v25;
                  v50 = v21;
                  if !(v19 == v21) {
                    break;
                  }
                }
                /* kuna: unstructured goto to label_103563488 */ panic!("kuna: unstructured goto to label_103563488");
              }
              v53._0_16_ = *(&mut v19[1] as *mut [u8; 16]);
              v54._0_16_ = *(&mut v19[3] as *mut [u8; 16]);
              v13._0_16_ = *(&mut v19[5] as *mut [u8; 16]);
              v55._0_16_ = *(&mut v19[7] as *mut [u8; 16]);
              v56._0_16_ = *(&mut v19[9] as *mut [u8; 16]);
              v57._0_16_ = *(&mut v19[0xb] as *mut [u8; 16]);
              v58 = v19[0xd];
              v59 = v19[0xe];
              v60 = v19[0xf];
              v61 = v19[0x10];
              if v25 == -0x7ffffffffffffffc {
                /* kuna: unstructured goto to label_103563668 */ panic!("kuna: unstructured goto to label_103563668");
              }
// label_1035634d4:
              v20 = v42;
              if v42 == v8 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&mut v8);
              }
              v19 = (v41 + v20 * 0x88) as *mut i64;
              v19[1] = v53._0_8_;
              v19[2] = v53._8_8_;
              v19[9] = v56._0_8_;
              v19[10] = v56._8_8_;
              v19[0xb] = v57._0_8_;
              v19[0xc] = v57._8_8_;
              v19[0xd] = v58;
              v19[0xe] = v59;
              v19[0xf] = v60;
              v19[0x10] = v61;
              v19[3] = v54._0_8_;
              v19[4] = v54._8_8_;
              *(&mut v19[5] as *mut [u8; 16]) = v13._0_16_;
              *v19 = v25;
              v19[7] = v55._0_8_;
              v19[8] = v55._8_8_;
              v42 = v20 + 1;
              if v9 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10356346c */ panic!("kuna: unstructured goto to label_10356346c");
              }
            }
          }
        }
      }
      v66 = &mut v36[v37._0_8_ * 0x15];
      v11 = v36;
      v64 = v36;
      v65 = v35;
      v67 = 0;
      v71 = 0;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtCsdNV5Aq88hmr_5agent14MessageContentEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapINtNtB4_9into_iter8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages12ContentBlockEBR_NvB13_35message_content_from_thread_contentEE9from_iterB13_(&mut v13[8],&mut v11);
      v25 = v27;
      v53._8_8_ = v31;
      v53._0_8_ = v7;
      v54._8_8_ = v33;
      v54._0_8_ = v32;
      v13._0_8_ = v34;
      if v27 == v14 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent12AgentMessageE8grow_oneBO_(&mut v14);
      }
      v1 = (v26 + v25 * 0x40) as *mut [u8; 16];
      *(v1[2] as *mut u64) = v13._0_8_;
      *(&mut v1[2][8] as *mut u64) = v13._8_8_;
      *(v1[3] as *mut u64) = v55._0_8_;
      *(&mut v1[3][8] as *mut u64) = v55._8_8_;
      *v1 = v53._0_16_;
      *(v1[1] as *mut u64) = v54._0_8_;
      *(&mut v1[1][8] as *mut u64) = v54._8_8_;
      v27 = v25 + 1;
// label_1035638b0:
      if (v37._8_8_ != -1 && (v37._8_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38._0_8_,v37._8_8_,1);
      }
      v22 = v23;
      if !(v23 != v24) {
        break;
      }
    }
    v23 = v24;
// label_1035638d4:
    v28 = v23;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsd3o7nXBhynO_6thread16request_messages7MessageENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v17);
  *a0 = v14;
  a0[1] = v26;
  a0[2] = v27;
  return;
}
