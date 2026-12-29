// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102309a7c
// Symbol: __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator11admit_turns
// Demangled: <delta_runner::subagent_coordinator::SubagentExecutionCoordinator>::admit_turns

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator11admit_turns(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: i64; // x14 | x19 | x2
  let mut v2: *mut u64; // x10 | x9
  let mut v3: *mut u8; // tmp
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x110 | stack - 0x174 | stack - 0x178 | stack - 0x180 | stack - 0xb0
  let mut v5: [u8; 16]; // q2 | stack - 0x174 | stack - 0x178 | stack - 0x180 | stack - 0xdd | w10 | w12
  let mut v6: [u8; 16]; // q1 | stack - 0x100 | stack - 0x163 | stack - 0x167 | stack - 0x168 | stack - 0x16f | stack - 0x170 | stack - 0xa0
  let mut v7: [u8; 16]; // q0 | q2 | stack - 0x157 | stack - 0x158 | stack - 0x160 | stack - 0x90 | stack - 0xf0
  let mut v8: [u8; 16]; // q0 | stack - 0x120 | stack - 0x121
  let mut v9: [u8; 16]; // q0 | stack - 0xd7 | stack - 0xd8 | stack - 0xdc | stack - 0xe0 | w25
  let mut v10: [u8; 16]; // q2 | stack - 0xb7 | stack - 0xb8 | stack - 0xc0 | x27
  let mut v11: [u8; 16]; // q0 | stack - 0x121 | stack - 0x88 | stack - 0xa7 | stack - 0xd7
  let mut v12: i64; // x22
  let mut v13: i64; // x25
  let mut v14: [u8; 9]; // tmp
  let mut v15: i64; // stack - 0x80 | x23
  let mut v16: u64; // d0 | stack - 0x180 | stack - 0x1a0 | stack - 0xb0 | x10 | x12 | x15 | x19 | x9
  let mut v17: u64; // d0 | d2 | stack - 0x160 | stack - 0x180 | stack - 0x1a0 | stack - 0xb0 | x10 | x12 | x15 | x23
  let mut v18: u32; // stack - 0xdd | stack - 0xe0 | w12
  let mut v19: i64; // d0 | stack - 0x198 | x8
  let mut v20: u64; // d0 | d2 | stack - 0x1a8 | x0 | x10 | x11 | x12 | x13 | x14 | x15 | x19 | x8
  let mut v21: u64; // d0 | d1 | q0 | stack - 0xa8 | x0
  let mut v22: u64; // x0 | x10 | x11 | x13 | x16 | x4 | x8 | x9
  let mut v23: u64; // stack - 0xb0 | x0 | x10 | x11 | x23 | x8 | x9
  let mut v24: bool; // tmpzr | w3 | zr
  let mut v25: u64; // stack - 0xc0 | x0 | x11 | x12 | x14 | x16 | x26 | x27 | x5 | x8 | x9
  let mut v26: u8; // b0 | b1 | d0 | h0 | s0 | stack - 0xa8 | stack - 0xd8 | w10 | w11 | w21 | w22 | w25 | w8 | w9
  let mut v27: u8; // b0 | d0 | d1 | h0 | s0 | w8
  let mut v28: u64; // d0 | d2 | stack - 0x1b0 | x0 | x11 | x12 | x14 | x15 | x26 | x8
  let mut v29: *mut i64; // x10 | x8
  let mut v30: *mut u64; // x8
  let mut v31: *mut [u8; 16]; // x8
  let mut v32: *mut i64; // x8
  let mut v33: i64; // d0 | stack - 0x178 | x1 | x11 | x12 | x24 | x8 | x9
  let mut v34: u8; // b0 | b1 | d0 | h0 | h1 | s0 | stack - 0xa0 | w10
  let mut v35: i64; // d0 | stack - 0x168 | stack - 0x188 | stack - 0xe0 | x0 | x10 | x11 | x13 | x19 | x21 | x8 | x9
  let mut v36: i64; // x10 | x19 | x8 | x9
  let mut v37: u64; // x10 | x13
  let mut v38: u64; // d0 | d2 | stack - 0x170 | stack - 0x1a8 | x11 | x12 | x17 | x21 | x8
  let mut v39: u8; // w11 | w12
  let mut v40: u64; // x12
  let mut v41: u64; // x12
  let mut v42: i64; // x13
  let mut v43: u64; // x12 | x13 | x14 | x15 | x17
  let mut v44: u8; // b0 | b1 | d0 | h0 | h1 | s0 | s1 | w19
  let mut v45: i64; // x23 | x26 | x3
  let mut v46: i64; // x0 | x14 | x16 | x22 | x27
  let mut v47: u8; // stack - 0x178 | stack - 0xa8 | stack - 0xd8 | w21 | w28 | w9
  let mut v48: u64; // d0
  let mut v49: [u8; 16]; // d1 | q0 | q1 | stack - 0x90 | stack - 0x97 | stack - 0xa0 | x1:x0
  let mut v50: [u8; 16]; // d1 | q1
  let mut v51: u8; // b1 | h1 | s1
  let mut v52: u8; // d1 | h1 | s1
  let mut v53: u8; // d1 | s1
  let mut v54: u8; // d1 | s1
  let mut v55: u8; // d1
  let mut v56: u8; // d1
  let mut v57: u8; // d1
  let mut v58: u64; // stack - 0x180 | stack - 0x1a0 | stack - 0xb0 | x10 | x12 | x15 | x19
  let mut v59: i64; // q0 | stack - 0x190 | x8
  let mut v60: i64; // stack - 0x188 | x19 | x8
  let mut v61: u32; // stack - 0x177 | stack - 0x178
  let mut v62: u32; // stack - 0x174 | stack - 0xdd | w10 | w12
  let mut v63: u8; // stack - 0x170 | stack - 0xd0
  let mut v64: [u8; 7]; // stack - 0x16f | stack - 0xcf
  let mut v65: u8; // stack - 0x168 | stack - 0xc8
  let mut v66: i32; // stack - 0x167 | stack - 0xc7 | w3 | w6
  let mut v67: [u8; 3]; // stack - 0x163 | stack - 0xc3
  let mut v68: u64; // d0 | stack - 0x160 | stack - 0xb0 | stack - 0xc0 | x11 | x12
  let mut v69: u8; // stack - 0x121 | stack - 0x158 | stack - 0x91 | stack - 0xa8 | stack - 0xb8
  let mut v70: [u8; 7]; // stack - 0x157 | stack - 0x90 | stack - 0xa7 | stack - 0xb7
  let mut v71: i64; // stack - 0x150 | x15 | x8 | x9
  let mut v72: u64; // d0 | stack - 0x140 | stack - 0x177 | stack - 0xa7
  let mut v73: u64; // q0 | stack - 0x138 | stack - 0x16f | stack - 0x9f
  let mut v74: u64; // d1 | stack - 0x130
  let mut v75: [u8; 7]; // stack - 0x128
  let mut v76: u8; // stack - 0x121 | stack - 0x88
  let mut v77: [u8; 15]; // stack - 0x120
  let mut v78: u32; // stack - 0xdc
  let mut v79: u8; // stack - 0xd8 | w21 | w25 | w9
  let mut v80: [u8; 7]; // stack - 0xd7
  let mut v81: u8; // stack - 0xd0
  let mut v82: [u8; 7]; // stack - 0xcf
  let mut v83: u8; // stack - 0xc8
  let mut v84: i32; // stack - 0xc7 | w1 | w3
  let mut v85: [u8; 3]; // stack - 0xc3
  let mut v86: u64; // stack - 0xc0 | x11 | x27
  let mut v87: u8; // stack - 0x91 | stack - 0xb8
  let mut v88: [u8; 7]; // stack - 0x90 | stack - 0xb7
  let mut v89: u8; // stack - 0x158 | stack - 0xa8 | w16 | w22 | w28 | w9
  let mut v90: [u8; 7]; // stack - 0x157 | stack - 0xa7
  let mut v91: u8; // stack - 0x170 | stack - 0xa0
  let mut v92: [u8; 7]; // stack - 0x16f | stack - 0x9f
  let mut v93: u8; // stack - 0x168 | stack - 0x98
  let mut v94: i32; // stack - 0x167 | stack - 0x97 | w0 | w24 | w4 | w6
  let mut v95: u16; // stack - 0x93
  let mut v96: u8; // stack - 0x91 | stack - 0xb8
  let mut v97: [u8; 7]; // stack - 0x90 | stack - 0xb7
  let mut v98: u8; // stack - 0x89
  let mut v99: u8; // stack - 0x121 | stack - 0x158 | stack - 0x88
  let mut v100: [u8; 7]; // stack - 0x157 | stack - 0x87
  let mut v101: i64; // stack - 0x150 | stack - 0x80 | x11 | x15 | x2 | x23 | x8
  
  v19 = 0;
  v59 = 8;
  v60 = 0;
  if a1[0x23] <= a1[0x19] {
// label_10230af50:
    *a0 = v19;
    a0[1] = v59;
    a0[2] = v60;
    return;
  }
// label_102309ac4:
  if a1[0x22] != 0 {
    if *(&mut a1[5] as *mut u8) != 0x2 {
      v17 = a1[4];
      v49._0_16_ = *(&mut a1[6] as *mut [u8; 16]);
      v90 = (a1[5] >> 8) as [u8; 7];
      v89 = a1[5] as u8;
      v96 = SUB161(v49._0_16_,0xf);
      v95 = SUB162(v49._0_16_,0xd);
      v94 = SUB164(v49._0_16_,9);
      v93 = SUB161(v49._0_16_,8);
      v92 = SUB167(v49._0_16_,1);
      v91 = SUB161(v49._0_16_,0);
      v49._0_16_ = *(&mut a1[8] as *mut [u8; 16]);
      v100 = SUB167(v49._0_16_,9);
      v99 = SUB161(v49._0_16_,8);
      v98 = SUB161(v49._0_16_,7);
      v97 = SUB167(v49._0_16_,0);
      v38 = a1[3];
      if v38 != 0 { // branch-flip
        v28 = *a1;
        v20 = 0;
        if v28 <= a1[2] {
          v20 = v28;
        }
        v33 = a1[2] - v20;
        v35 = v38 - (v28 - v33);
        if v38 < v28 - v33 || v35 == 0 {
          v35 = 0;
          v28 = v33 + v38;
        }
      }
      else {
        v33 = 0;
        v28 = 0;
        v35 = 0;
      }
      v38 = a1[1];
      v16 = v38 + v33 * 0x30;
      v33 = v38 + v28 * 0x30;
      v62 = ((v33 as u64) >> 0x20) as u32;
      v61 = v33 as u32;
      v35 = v38 + v35 * 0x30;
      v64 = (v38 >> 8) as [u8; 7];
      v63 = v38 as u8;
      v67 = ((v35 as u64) >> 0x28) as [u8; 3];
      v66 = ((v35 as u64) >> 8) as i32;
      v65 = v35 as u8;
      v78 = 0;
      v18 = 0;
      v49._0_16_ = __RINvXs2_NtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque4iterINtB6_4IterNtCsd3o7nXBhynO_6thread8ThreadIdENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB1G_8position5checkRB19_NCNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB3o_28SubagentExecutionCoordinator18next_runnable_turn0E0INtNtNtB1O_3ops12control_flow11ControlFlowjEEB3q_(&mut v16,&mut v17,&mut v18);
      if SUB168(v49._0_16_,0) & 1 != 0 {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtCsd3o7nXBhynO_6thread8ThreadIdE11rotate_leftCs9gzNNEMJy83_12delta_runner(a1,SUB168(v49._0_16_,8) + 1);
      }
    }
    v38 = a1[3];
    if v38 != 0 {
      v28 = 1;
      v20 = v38;
// label_102309b7c:
      v25 = a1[2];
      v22 = v25 + 1;
      v23 = 0;
      if *a1 <= v22 {
        v23 = *a1;
      }
      a1[2] = v22 - v23;
      a1[3] = v20 - 1;
      v29 = (a1[1] + v25 * 0x30) as *mut i64;
      v35 = *v29;
      v47 = *(&mut v29[1] as *mut u8);
      v17 = *((v29 as i64 + 9) as *mut u64);
      v21 = *((v29 as i64 + 0x11) as *mut u64);
      v14 = *(((v29 as i64 + 9) as *mut u64) as *mut [u8; 9]);
      v90 = ((v21 as u64) >> 8) as [u8; 7];
      v89 = v21 as u8;
      v49._0_16_ = *((v29 as i64 + 0x19) as *mut [u8; 16]);
      v95 = SUB162(v49._0_16_,0xd);
      v94 = SUB164(v49._0_16_,9);
      v93 = SUB161(v49._0_16_,8);
      v92 = SUB167(v49._0_16_,1);
      v91 = SUB161(v49._0_16_,0);
      v97 = ((v29[5] as u64) >> 8) as [u8; 7];
      v96 = v29[5] as u8;
      if v47 == 2 {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_root_count_came_from_this_queuequeued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x23,0x10961df48); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v78 = ((v35 as u64) >> 0x20) as u32;
      v18 = v35 as u32;
      v11._9_7_ = v90;
      v11._0_9_ = v14;
      v83 = ((v21 as u64) >> 0x38) as u8;
      v82 = SUB167(v11._0_16_,8);
      v81 = ((v14 as [u8; 9]) >> 0x38) as u8;
      v80 = v14 as [u8; 7];
      v86 = SUB168(v49._0_16_,7);
      v85 = SUB163(v49._0_16_,4);
      v84 = SUB164(v49._0_16_,0);
      v79 = v47;
      v87 = v96;
      v88 = v97;
      if a1[0x1f] != 0 {
        v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x20],&mut v18);
        v22 = a1[0x1c];
        v23 = a1[0x1d];
        v26 = (v20 >> 0x39) as u8;
        v33 = 0;
        if v47 & 1 != 0 {
          v20 &= v23;
          v3 = (v22 + v20) as *mut u8;
          v34 = *v3;
          v44 = v3[1];
          v51 = v3[2];
          v52 = v3[3];
          v53 = v3[4];
          v54 = v3[5];
          v55 = v3[6];
          v27 = v3[7];
          v25 = CONCAT17(-(v27 == v26),CONCAT16(-(v55 == v26),CONCAT15(-(v54 == v26),CONCAT14(-(v53 == v26),CONCAT13(-(v52 == v26),CONCAT12(-(v51 == v26),CONCAT11(-(v44 == v26),-(v34 == v26)))))))) & 0x8080808080808080;
          loop {
            if v25 != 0 {
              v43 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
              v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
              v43 = v20 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23;
              v46 = v22 + v43 * -0x38;
              if ((!(CONCAT71(v88,v87) == *((v46 + -0x10) as *mut i64) && v86 == *((v46 + -0x18) as *mut u64)) || (v35 != *((v46 + -0x38) as *mut i64))) || ((*((v46 + -0x30) as *mut u8) != v47 || (!(CONCAT17(v83,v82) == *((v46 + -0x27) as *mut i64) && CONCAT17(v81,v80) == *((v46 + -0x2f) as *mut i64)))))) {
                v25 = v25 - 1 & v25;
                continue;
              }
// label_10230a254:
              v20 = a1[0xd];
              if *((v22 + v43 * -0x38 + -8) as *mut u64) >= a1[0x22] {
                /* kuna: unstructured goto to label_10230a270 */ panic!("kuna: unstructured goto to label_10230a270");
              }
              /* kuna: unstructured goto to label_102309d9c */ panic!("kuna: unstructured goto to label_102309d9c");
            }
            if NEON_umaxv(CONCAT17(-(v27 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v44 == 0xff),-(v34 == 0xff)))))))),1) & 1 != 0 {
              /* kuna: unstructured goto to label_102309d88 */ panic!("kuna: unstructured goto to label_102309d88");
            }
            v33 += 8;
            v20 = v20 + v33 & v23;
            v3 = (v22 + v20) as *mut u8;
            v34 = *v3;
            v44 = v3[1];
            v51 = v3[2];
            v52 = v3[3];
            v53 = v3[4];
            v54 = v3[5];
            v55 = v3[6];
            v27 = v3[7];
            v25 = CONCAT17(-(v27 == v26),CONCAT16(-(v55 == v26),CONCAT15(-(v54 == v26),CONCAT14(-(v53 == v26),CONCAT13(-(v52 == v26),CONCAT12(-(v51 == v26),CONCAT11(-(v44 == v26),-(v34 == v26)))))))) & 0x8080808080808080;
          }
        }
        loop {
          v20 &= v23;
          v21 = *((v22 + v20) as *mut u64);
          v34 = ((v21 as u64) >> 8) as u8;
          v44 = ((v21 as u64) >> 0x10) as u8;
          v51 = ((v21 as u64) >> 0x18) as u8;
          v52 = ((v21 as u64) >> 0x20) as u8;
          v53 = ((v21 as u64) >> 0x28) as u8;
          v54 = ((v21 as u64) >> 0x30) as u8;
          v55 = ((v21 as u64) >> 0x38) as u8;
          v25 = CONCAT17(-(v55 == v26),CONCAT16(-(v54 == v26),CONCAT15(-(v53 == v26),CONCAT14(-(v52 == v26),CONCAT13(-(v51 == v26),CONCAT12(-(v44 == v26),CONCAT11(-(v34 == v26),-(v21 as u8 == v26)))))))) & 0x8080808080808080;
          while v25 != 0 {
            v43 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
            v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
            v43 = v20 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23;
            v46 = v22 + v43 * -0x38;
            if (((CONCAT71(v88,v87) == *((v46 + -0x10) as *mut i64) && v86 == *((v46 + -0x18) as *mut u64) && (v35 == *((v46 + -0x38) as *mut i64))) && (*((v46 + -0x30) as *mut u8) == v47)) && ((CONCAT17(v81,v80) == *((v46 + -0x2f) as *mut i64) && CONCAT17(v83,v82) == *((v46 + -0x27) as *mut i64)) && v84 == *((v46 + -0x1f) as *mut i32))) {
              /* kuna: unstructured goto to label_10230a254 */ panic!("kuna: unstructured goto to label_10230a254");
            }
            v25 = v25 - 1 & v25;
          }
          if NEON_umaxv(CONCAT17(-(v55 == 0xff),CONCAT16(-(v54 == 0xff),CONCAT15(-(v53 == 0xff),CONCAT14(-(v52 == 0xff),CONCAT13(-(v51 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v34 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v33 += 8;
          v20 += v33;
        }
      }
// label_102309d88:
      v20 = a1[0xd];
      if a1[0x22] != 0 {
// label_102309d9c:
        v16 = CONCAT44(v78,v18);
        v62 = ((v80 as [u8; 7]) >> 0x18) as u32;
        v61 = CONCAT71(v80,v79) as u32;
        v67 = v85;
        v66 = v84;
        v65 = v83;
        v64 = v82;
        v63 = v81;
        v70 = v88;
        v69 = v87;
        v68 = v86;
        if v20 != 0 {
          v21 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs9gzNNEMJy83_12delta_runner(&mut a1[0xe],&mut v16);
          v35 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsd3o7nXBhynO_6thread8ThreadIdINtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque8VecDequeNtNtBS_9subagents25AttachedSubagentRuntimeIdEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1m_E0ECs9gzNNEMJy83_12delta_runner(a1[10],a1[0xb],v21,&mut v18);
          if v35 != 0 {
            v33 = *((v35 + -8) as *mut i64);
            if v33 != 0 {
              v46 = 0;
// label_102309e3c:
              if *((v35 + -8) as *mut i64) != 0 {
                v36 = *((v35 + -0x10) as *mut i64);
                v20 = v36 + 1;
                v22 = 0;
                if *((v35 + -0x20) as *mut u64) <= v20 {
                  v22 = *((v35 + -0x20) as *mut u64);
                }
                *((v35 + -0x10) as *mut u64) = v20 - v22;
                *((v35 + -8) as *mut i64) = *((v35 + -8) as *mut i64) + -1;
                v30 = (*((v35 + -0x18) as *mut i64) + v36 * 0x38) as *mut u64;
                v58 = *v30;
                v47 = *(&mut v30[1] as *mut u8);
                v72 = *((v30 as i64 + 9) as *mut u64);
                v73 = *((v30 as i64 + 0x11) as *mut u64);
                v74 = *(*((v30 as i64 + 0x19) as *mut [u8; 16]) as *mut u64);
                v75 = *((v30 as i64 + 0x21) as *mut u64) as [u8; 7];
                v11._0_16_ = *(&mut v30[5] as *mut [u8; 16]);
                v49._0_16_ = *((v30 as i64 + 0x19) as *mut [u8; 16]);
                v77._0_15_ = SUB1615(v11._0_16_,1);
                v76 = SUB161(v11._0_16_,0);
                if v47 != 2 {
                  v91 = ((v72 as u64) >> 0x38) as u8;
                  v90 = v72 as [u8; 7];
                  v93 = ((v73 as u64) >> 0x38) as u8;
                  v92 = v73 as [u8; 7];
                  v98 = SUB161(v49._0_16_,0xe);
                  v97 = SUB167(v49._0_16_,7);
                  v96 = SUB161(v49._0_16_,6);
                  v95 = SUB162(v49._0_16_,4);
                  v94 = SUB164(v49._0_16_,0);
                  v101 = SUB168(v11._0_16_,8);
                  v100 = SUB167(v11._0_16_,1);
                  v17 = v58;
                  v89 = v47;
                  v99 = v76;
                  if a1[0x13] != 0 {
                    v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x14],&mut v17);
                    v15 = v101;
                    v26 = (v20 >> 0x39) as u8;
                    v22 = a1[0x10];
                    v23 = a1[0x11];
                    v12 = CONCAT17(v98,v97);
                    v13 = CONCAT71(v100,v99);
                    v1 = CONCAT17(v93,v92);
                    v45 = CONCAT17(v91,v90);
                    v36 = 0;
                    if v47 & 1 != 0 {
                      v20 &= v23;
                      v49._0_8_ = *((v22 + v20) as *mut u64);
                      v49._8_8_ = 0;
                      v25 = CONCAT17(-((v49._0_8_ >> 0x38) as u8 == v26),CONCAT16(-((v49._0_8_ >> 0x30) as u8 == v26),CONCAT15(-((v49._0_8_ >> 0x28) as u8 == v26),CONCAT14(-((v49._0_8_ >> 0x20) as u8 == v26),CONCAT13(-((v49._0_8_ >> 0x18) as u8 == v26),CONCAT12(-((v49._0_8_ >> 0x10) as u8 == v26),CONCAT11(-((v49._0_8_ >> 8) as u8 == v26),-(v49._0_8_ as u8 == v26)))))))) & 0x8080808080808080;
                      loop {
                        if v25 != 0 {
                          v43 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
                          v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                          v42 = v22 + (v20 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23) * -0x38;
                          if (((!(v13 == *((v42 + -0x10) as *mut i64) && v12 == *((v42 + -0x18) as *mut i64)) || (v58 != *((v42 + -0x38) as *mut u64))) || (*((v42 + -0x30) as *mut u8) != v47)) || ((!(v1 == *((v42 + -0x27) as *mut i64) && v45 == *((v42 + -0x2f) as *mut i64)) || (v101 != *((v42 + -8) as *mut i64))))) {
                            v25 = v25 - 1 & v25;
                            continue;
                          }
// label_10230a07c:
                          if a1[0x19] != 0 {
                            v25 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x1a],&mut v17);
                            v36 = 0;
                            v22 = a1[0x16];
                            v23 = a1[0x17];
                            v26 = (v25 >> 0x39) as u8;
                            v25 &= v23;
                            v21 = *((v22 + v25) as *mut u64);
                            v20 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v21 as u64) >> 8) as u8 == v26),-(v21 as u8 == v26))))))));
                            loop {
                              v20 &= 0x8080808080808080;
                              if v20 != 0 {
                                if v47 & 1 != 0 { // branch-flip
                                  loop {
                                    v43 = (v20 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v20 >> 7 & 0xff00ff00ff00ff) << 8;
                                    v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                                    v42 = v22 + (v25 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23) * -0x40;
                                    if (((v13 == *((v42 + -0x18) as *mut i64) && v12 == *((v42 + -0x20) as *mut i64) && (v58 == *((v42 + -0x40) as *mut u64))) && (*((v42 + -0x38) as *mut u8) == v47)) && ((v1 == *((v42 + -0x2f) as *mut i64) && v45 == *((v42 + -0x37) as *mut i64) && (v15 == *((v42 + -0x10) as *mut i64))))) {
                                      /* kuna: unstructured goto to label_10230a1f8 */ panic!("kuna: unstructured goto to label_10230a1f8");
                                    }
                                    v20 = v20 - 1 & v20;
                                    if !(v20 != 0) {
                                      break;
                                    }
                                  }
                                }
                                else {
                                  loop {
                                    v43 = (v20 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v20 >> 7 & 0xff00ff00ff00ff) << 8;
                                    v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                                    v42 = v22 + (v25 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23) * -0x40;
                                    if ((v13 == *((v42 + -0x18) as *mut i64) && v12 == *((v42 + -0x20) as *mut i64) && (v58 == *((v42 + -0x40) as *mut u64))) && ((*((v42 + -0x38) as *mut u8) == v47 && (((CONCAT17(v91,v90) == *((v42 + -0x37) as *mut i64) && CONCAT17(v93,v92) == *((v42 + -0x2f) as *mut i64)) && v94 == *((v42 + -0x27) as *mut i32) && (v15 == *((v42 + -0x10) as *mut i64))))))) {
                                      /* kuna: unstructured goto to label_10230a1f8 */ panic!("kuna: unstructured goto to label_10230a1f8");
                                    }
                                    v20 = v20 - 1 & v20;
                                    if !(v20 != 0) {
                                      break;
                                    }
                                  }
                                }
                              }
                              if NEON_umaxv(CONCAT17(-(((v21 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v21 as u64) >> 8) as u8 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
                                break;
                              }
                              v36 += 8;
                              v25 = v25 + v36 & v23;
                              v21 = *((v22 + v25) as *mut u64);
                              v20 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v21 as u64) >> 8) as u8 == v26),-(v21 as u8 == v26))))))));
                            }
                          }
                          v24 = 0;
                          v20 = a1[0xd];
                          /* kuna: unstructured goto to label_10230a278 */ panic!("kuna: unstructured goto to label_10230a278");
                        }
                        if NEON_umaxv(CONCAT17(-(SUB161(v49._0_16_,7) == 0xff),CONCAT16(-(SUB161(v49._0_16_,6) == 0xff),CONCAT15(-(SUB161(v49._0_16_,5) == 0xff),CONCAT14(-(SUB161(v49._0_16_,4) == 0xff),CONCAT13(-(SUB161(v49._0_16_,3) == 0xff),CONCAT12(-(SUB161(v49._0_16_,2) == 0xff),CONCAT11(-(SUB161(v49._0_16_,1) == 0xff),-(SUB161(v49._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
                          /* kuna: unstructured goto to label_102309e30 */ panic!("kuna: unstructured goto to label_102309e30");
                        }
                        v36 += 8;
                        v20 = v20 + v36 & v23;
                        v49._0_8_ = *((v22 + v20) as *mut u64);
                        v49._8_8_ = 0;
                        v25 = CONCAT17(-((v49._0_8_ >> 0x38) as u8 == v26),CONCAT16(-((v49._0_8_ >> 0x30) as u8 == v26),CONCAT15(-((v49._0_8_ >> 0x28) as u8 == v26),CONCAT14(-((v49._0_8_ >> 0x20) as u8 == v26),CONCAT13(-((v49._0_8_ >> 0x18) as u8 == v26),CONCAT12(-((v49._0_8_ >> 0x10) as u8 == v26),CONCAT11(-((v49._0_8_ >> 8) as u8 == v26),-(v49._0_8_ as u8 == v26)))))))) & 0x8080808080808080;
                      }
                    }
                    loop {
                      v20 &= v23;
                      v21 = *((v22 + v20) as *mut u64);
                      v34 = ((v21 as u64) >> 8) as u8;
                      v44 = ((v21 as u64) >> 0x10) as u8;
                      v51 = ((v21 as u64) >> 0x18) as u8;
                      v52 = ((v21 as u64) >> 0x20) as u8;
                      v53 = ((v21 as u64) >> 0x28) as u8;
                      v54 = ((v21 as u64) >> 0x30) as u8;
                      v55 = ((v21 as u64) >> 0x38) as u8;
                      v25 = CONCAT17(-(v55 == v26),CONCAT16(-(v54 == v26),CONCAT15(-(v53 == v26),CONCAT14(-(v52 == v26),CONCAT13(-(v51 == v26),CONCAT12(-(v44 == v26),CONCAT11(-(v34 == v26),-(v21 as u8 == v26)))))))) & 0x8080808080808080;
                      while v25 != 0 {
                        v43 = (v25 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v25 >> 7 & 0xff00ff00ff00ff) << 8;
                        v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
                        v42 = v22 + (v20 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v23) * -0x38;
                        if ((v13 == *((v42 + -0x10) as *mut i64) && v12 == *((v42 + -0x18) as *mut i64) && (v58 == *((v42 + -0x38) as *mut u64))) && ((*((v42 + -0x30) as *mut u8) == v47 && (((CONCAT17(v91,v90) == *((v42 + -0x2f) as *mut i64) && CONCAT17(v93,v92) == *((v42 + -0x27) as *mut i64)) && v94 == *((v42 + -0x1f) as *mut i32) && (v101 == *((v42 + -8) as *mut i64))))))) {
                          /* kuna: unstructured goto to label_10230a07c */ panic!("kuna: unstructured goto to label_10230a07c");
                        }
                        v25 = v25 - 1 & v25;
                      }
                      if NEON_umaxv(CONCAT17(-(v55 == 0xff),CONCAT16(-(v54 == 0xff),CONCAT15(-(v53 == 0xff),CONCAT14(-(v52 == 0xff),CONCAT13(-(v51 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v34 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
                        break;
                      }
                      v36 += 8;
                      v20 += v36;
                    }
                  }
                  /* kuna: unstructured goto to label_102309e30 */ panic!("kuna: unstructured goto to label_102309e30");
                }
              }
              /* kuna: unstructured goto to label_10230af98 */ panic!("kuna: unstructured goto to label_10230af98");
            }
            v24 = 1;
            v47 = 2;
            v20 = a1[0xd];
            /* kuna: unstructured goto to label_10230a278 */ panic!("kuna: unstructured goto to label_10230a278");
          }
        }
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_queued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x24,0x10961df60); // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_root_count_came_from_this_queuequeued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x23,0x10961df48);
      }
// label_10230a270:
      v24 = 1;
      v47 = 2;
      /* kuna: unstructured goto to label_10230a278 */ panic!("kuna: unstructured goto to label_10230a278");
    }
  }
  /* kuna: unstructured goto to label_10230af50 */ panic!("kuna: unstructured goto to label_10230af50");
// label_10230a1f8:
  v20 = *((v35 + -8) as *mut u64);
  v22 = *((v35 + -0x20) as *mut u64);
  if v20 == v22 {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdE4growCs9gzNNEMJy83_12delta_runner(v35 + -0x20);
    v20 = *((v35 + -8) as *mut u64);
    v22 = *((v35 + -0x20) as *mut u64);
  }
  *((v35 + -8) as *mut u64) = v20 + 1;
  v20 = *((v35 + -0x10) as *mut i64) + v20;
  v23 = 0;
  if v22 <= v20 {
    v23 = v22;
  }
  v30 = (*((v35 + -0x18) as *mut i64) + (v20 - v23) * 0x38) as *mut u64;
  *((v30 as i64 + 9) as *mut u64) = v72;
  *((v30 as i64 + 0x11) as *mut u64) = v73;
  *v30 = v58;
  *(&mut v30[1] as *mut u8) = v47;
  *((v30 as i64 + 0x19) as *mut u64) = v74;
  *((v30 as i64 + 0x21) as *mut u64) = CONCAT17(v76,v75);
  v8._1_15_ = v77._0_15_;
  v8[0] = v76;
  *(&mut v30[5] as *mut [u8; 16]) = v8._0_16_;
// label_102309e30:
  v46 += 1;
  if v46 == v33 {
    /* kuna: unstructured goto to label_10230a700 */ panic!("kuna: unstructured goto to label_10230a700");
  }
  /* kuna: unstructured goto to label_102309e3c */ panic!("kuna: unstructured goto to label_102309e3c");
// label_10230a700:
  v24 = 1;
  v47 = 2;
  v20 = a1[0xd];
// label_10230a278:
  if v20 != 0 { // branch-flip
    v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs9gzNNEMJy83_12delta_runner(&mut a1[0xe],&mut v18);
    v22 = a1[10];
    v23 = a1[0xb];
    v34 = (v20 >> 0x39) as u8;
    v45 = CONCAT71(v88,v87);
    v33 = CONCAT44(v78,v18);
    v36 = CONCAT17(v83,v82);
    v46 = CONCAT17(v81,v80);
    v35 = 0;
    v25 = v86;
    v26 = v79;
    if v79 & 1 != 0 {
      v20 &= v23;
      v50._0_8_ = *((v22 + v20) as *mut u64);
      v50._8_8_ = 0;
      v43 = CONCAT17(-((v50._0_8_ >> 0x38) as u8 == v34),CONCAT16(-((v50._0_8_ >> 0x30) as u8 == v34),CONCAT15(-((v50._0_8_ >> 0x28) as u8 == v34),CONCAT14(-((v50._0_8_ >> 0x20) as u8 == v34),CONCAT13(-((v50._0_8_ >> 0x18) as u8 == v34),CONCAT12(-((v50._0_8_ >> 0x10) as u8 == v34),CONCAT11(-((v50._0_8_ >> 8) as u8 == v34),-(v50._0_8_ as u8 == v34)))))))) & 0x8080808080808080;
      loop {
        if v43 != 0 {
          v37 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
          v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
          v37 = v20 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v23;
          v1 = v22 + v37 * -0x50;
          if (((!(v45 == *((v1 + -0x28) as *mut i64) && v86 == *((v1 + -0x30) as *mut u64)) || (v33 != *((v1 + -0x50) as *mut i64))) || (*((v1 + -0x48) as *mut u8) != v79)) || (!(v36 == *((v1 + -0x3f) as *mut i64) && v46 == *((v1 + -0x47) as *mut i64)))) {
            v43 = v43 - 1 & v43;
            continue;
          }
// label_10230a41c:
          if *((v22 + v37 * -0x50 + -8) as *mut i64) == 0 {
            /* kuna: unstructured goto to label_10230a48c */ panic!("kuna: unstructured goto to label_10230a48c");
          }
          v20 = a1[3];
          v22 = *a1;
          if v20 == v22 {
            __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtCsd3o7nXBhynO_6thread8ThreadIdE4growCs9gzNNEMJy83_12delta_runner(a1);
            v20 = a1[3];
            v22 = *a1;
          }
          a1[3] = v20 + 1;
          v23 = 0;
          if v22 <= a1[2] + v20 {
            v23 = v22;
          }
          v31 = (a1[1] + ((a1[2] + v20) - v23) * 0x30) as *mut [u8; 16];
          v9._4_4_ = v78;
          v9._0_4_ = v18;
          v9[8] = v79;
          v9._9_7_ = v80;
          v10[8] = v87;
          v10._0_8_ = v86;
          v10._9_7_ = v88;
          *(v31[1] as *mut u64) = CONCAT71(v82,v81);
          *(&mut v31[1][8] as *mut u64) = CONCAT35(v85,CONCAT41(v84,v83));
          v31[2] = v10._0_16_;
          *v31 = v9._0_16_;
          /* kuna: unstructured goto to label_10230a6c8 */ panic!("kuna: unstructured goto to label_10230a6c8");
        }
        if NEON_umaxv(CONCAT17(-(SUB161(v50._0_16_,7) == 0xff),CONCAT16(-(SUB161(v50._0_16_,6) == 0xff),CONCAT15(-(SUB161(v50._0_16_,5) == 0xff),CONCAT14(-(SUB161(v50._0_16_,4) == 0xff),CONCAT13(-(SUB161(v50._0_16_,3) == 0xff),CONCAT12(-(SUB161(v50._0_16_,2) == 0xff),CONCAT11(-(SUB161(v50._0_16_,1) == 0xff),-(SUB161(v50._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_10230a48c */ panic!("kuna: unstructured goto to label_10230a48c");
        }
        v35 += 8;
        v20 = v20 + v35 & v23;
        v50._0_8_ = *((v22 + v20) as *mut u64);
        v50._8_8_ = 0;
        v43 = CONCAT17(-((v50._0_8_ >> 0x38) as u8 == v34),CONCAT16(-((v50._0_8_ >> 0x30) as u8 == v34),CONCAT15(-((v50._0_8_ >> 0x28) as u8 == v34),CONCAT14(-((v50._0_8_ >> 0x20) as u8 == v34),CONCAT13(-((v50._0_8_ >> 0x18) as u8 == v34),CONCAT12(-((v50._0_8_ >> 0x10) as u8 == v34),CONCAT11(-((v50._0_8_ >> 8) as u8 == v34),-(v50._0_8_ as u8 == v34)))))))) & 0x8080808080808080;
      }
    }
    loop {
      v20 &= v23;
      v21 = *((v22 + v20) as *mut u64);
      v44 = ((v21 as u64) >> 8) as u8;
      v51 = ((v21 as u64) >> 0x10) as u8;
      v52 = ((v21 as u64) >> 0x18) as u8;
      v53 = ((v21 as u64) >> 0x20) as u8;
      v54 = ((v21 as u64) >> 0x28) as u8;
      v55 = ((v21 as u64) >> 0x30) as u8;
      v27 = ((v21 as u64) >> 0x38) as u8;
      v43 = CONCAT17(-(v27 == v34),CONCAT16(-(v55 == v34),CONCAT15(-(v54 == v34),CONCAT14(-(v53 == v34),CONCAT13(-(v52 == v34),CONCAT12(-(v51 == v34),CONCAT11(-(v44 == v34),-(v21 as u8 == v34)))))))) & 0x8080808080808080;
      while v43 != 0 {
        v37 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
        v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
        v37 = v20 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v23;
        v1 = v22 + v37 * -0x50;
        if ((v45 == *((v1 + -0x28) as *mut i64) && v86 == *((v1 + -0x30) as *mut u64) && (v33 == *((v1 + -0x50) as *mut i64))) && ((*((v1 + -0x48) as *mut u8) == v79 && ((CONCAT17(v81,v80) == *((v1 + -0x47) as *mut i64) && CONCAT17(v83,v82) == *((v1 + -0x3f) as *mut i64)) && v84 == *((v1 + -0x37) as *mut i32))))) {
          /* kuna: unstructured goto to label_10230a41c */ panic!("kuna: unstructured goto to label_10230a41c");
        }
        v43 = v43 - 1 & v43;
      }
      if NEON_umaxv(CONCAT17(-(v27 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v44 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v35 += 8;
      v20 += v35;
    }
  }
  else {
    v45 = CONCAT71(v88,v87);
    v33 = CONCAT44(v78,v18);
    v36 = CONCAT17(v83,v82);
    v46 = CONCAT17(v81,v80);
    v25 = v86;
    v26 = v79;
  }
// label_10230a48c:
  v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs9gzNNEMJy83_12delta_runner(&mut a1[0xe],&mut v18);
  v22 = a1[10];
  v23 = a1[0xb];
  v34 = (v20 >> 0x39) as u8;
  v35 = 0;
  if v26 & 1 != 0 {
    v20 &= v23;
    v3 = (v22 + v20) as *mut u8;
    v44 = *v3;
    v51 = v3[1];
    v52 = v3[2];
    v53 = v3[3];
    v54 = v3[4];
    v55 = v3[5];
    v27 = v3[6];
    v57 = v3[7];
    v43 = CONCAT17(-(v57 == v34),CONCAT16(-(v27 == v34),CONCAT15(-(v55 == v34),CONCAT14(-(v54 == v34),CONCAT13(-(v53 == v34),CONCAT12(-(v52 == v34),CONCAT11(-(v51 == v34),-(v44 == v34)))))))) & 0x8080808080808080;
    loop {
      if v43 != 0 {
        v37 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
        v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
        v37 = v20 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v23;
        v1 = v22 + v37 * -0x50;
        if ((!(v45 == *((v1 + -0x28) as *mut i64) && v25 == *((v1 + -0x30) as *mut u64)) || (v33 != *((v1 + -0x50) as *mut i64))) || ((*((v1 + -0x48) as *mut u8) != v26 || (!(v36 == *((v1 + -0x3f) as *mut i64) && v46 == *((v1 + -0x47) as *mut i64)))))) {
          v43 = v43 - 1 & v43;
          continue;
        }
// label_10230a614:
        v35 = (((v37 * 0x50) as i64) >> 4) * -0x3333333333333333;
        v2 = (v22 + (v35 - 8 & v23)) as *mut u64;
        v21 = *v2;
        v48 = *((v22 + v35) as *mut u64);
        v20 = CONCAT17(-(((v48 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v48 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v48 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v48 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v48 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v48 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v48 as u64) >> 8) as u8 == 0xff),-(v48 as u8 == 0xff))))))));
        v20 = (v20 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v20 & 0x5555555555555555) << 1;
        v20 = (v20 & 0xcccccccccccccccc) >> 2 | (v20 & 0x3333333333333333) << 2;
        v20 = (v20 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v20 & 0xf0f0f0f0f0f0f0f) << 4;
        v20 = (v20 & 0xff00ff00ff00ff00) >> 8 | (v20 & 0xff00ff00ff00ff) << 8;
        v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v20 >> 0x20 | v20 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v21 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v21 as u64) >> 8) as u8 == 0xff),-(v21 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v39 = 0x80;
        }
        else {
          a1[0xc] = a1[0xc] + 1;
          v39 = 0xff;
        }
        v33 = v22 + v37 * -0x50;
        *((v22 + v35) as *mut u8) = v39;
        *(&mut v2[1] as *mut u8) = v39;
        a1[0xd] = a1[0xd] - 1;
        v35 = *((v33 + -0x20) as *mut i64);
        if ((v35 - 1) as u64) <= 0xfffffffffffffffd {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v33 + -0x18) as *mut u64),v35 * 0x38,8);
        }
        /* kuna: unstructured goto to label_10230a6c8 */ panic!("kuna: unstructured goto to label_10230a6c8");
      }
      if NEON_umaxv(CONCAT17(-(v57 == 0xff),CONCAT16(-(v27 == 0xff),CONCAT15(-(v55 == 0xff),CONCAT14(-(v54 == 0xff),CONCAT13(-(v53 == 0xff),CONCAT12(-(v52 == 0xff),CONCAT11(-(v51 == 0xff),-(v44 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_10230a6c8 */ panic!("kuna: unstructured goto to label_10230a6c8");
      }
      v35 += 8;
      v20 = v20 + v35 & v23;
      v3 = (v22 + v20) as *mut u8;
      v44 = *v3;
      v51 = v3[1];
      v52 = v3[2];
      v53 = v3[3];
      v54 = v3[4];
      v55 = v3[5];
      v27 = v3[6];
      v57 = v3[7];
      v43 = CONCAT17(-(v57 == v34),CONCAT16(-(v27 == v34),CONCAT15(-(v55 == v34),CONCAT14(-(v54 == v34),CONCAT13(-(v53 == v34),CONCAT12(-(v52 == v34),CONCAT11(-(v51 == v34),-(v44 == v34)))))))) & 0x8080808080808080;
    }
  }
  loop {
    v20 &= v23;
    v21 = *((v22 + v20) as *mut u64);
    v44 = ((v21 as u64) >> 8) as u8;
    v51 = ((v21 as u64) >> 0x10) as u8;
    v52 = ((v21 as u64) >> 0x18) as u8;
    v53 = ((v21 as u64) >> 0x20) as u8;
    v54 = ((v21 as u64) >> 0x28) as u8;
    v55 = ((v21 as u64) >> 0x30) as u8;
    v27 = ((v21 as u64) >> 0x38) as u8;
    v43 = CONCAT17(-(v27 == v34),CONCAT16(-(v55 == v34),CONCAT15(-(v54 == v34),CONCAT14(-(v53 == v34),CONCAT13(-(v52 == v34),CONCAT12(-(v51 == v34),CONCAT11(-(v44 == v34),-(v21 as u8 == v34)))))))) & 0x8080808080808080;
    while v43 != 0 {
      v37 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
      v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
      v37 = v20 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v23;
      v46 = v22 + v37 * -0x50;
      if ((v45 == *((v46 + -0x28) as *mut i64) && v25 == *((v46 + -0x30) as *mut u64) && (v33 == *((v46 + -0x50) as *mut i64))) && ((*((v46 + -0x48) as *mut u8) == v26 && ((CONCAT17(v81,v80) == *((v46 + -0x47) as *mut i64) && CONCAT17(v83,v82) == *((v46 + -0x3f) as *mut i64)) && v84 == *((v46 + -0x37) as *mut i32))))) {
        /* kuna: unstructured goto to label_10230a614 */ panic!("kuna: unstructured goto to label_10230a614");
      }
      v43 = v43 - 1 & v43;
    }
    if NEON_umaxv(CONCAT17(-(v27 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v44 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v35 += 8;
    v20 += v35;
  }
// label_10230a6c8:
  if !v24 {
    /* kuna: unstructured goto to label_10230a718 */ panic!("kuna: unstructured goto to label_10230a718");
  }
  if v28 == v38 {
    /* kuna: unstructured goto to label_10230af50 */ panic!("kuna: unstructured goto to label_10230af50");
  }
  v20 = a1[3];
  v28 += 1;
  if v20 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_root_count_came_from_this_queuequeued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x23,0x10961df48);
  }
  /* kuna: unstructured goto to label_102309b7c */ panic!("kuna: unstructured goto to label_102309b7c");
// label_10230a718:
  v63 = ((v72 as u64) >> 0x38) as u8;
  v62 = ((v72 as u64) >> 0x18) as u32;
  v61._1_3_ = v72 as [u8; 3];
  v61 = CONCAT31(v61._1_3_,v47);
  v65 = ((v73 as u64) >> 0x38) as u8;
  v64 = v73 as [u8; 7];
  v68 = CONCAT71(v75,((v74 as u64) >> 0x38) as u8);
  v67 = ((v74 as u64) >> 0x20) as [u8; 3];
  v66 = v74 as i32;
  v71 = SUB158(v77._0_15_,7);
  v70 = SUB157(v77._0_15_,0);
  v69 = v76;
  v16 = v58;
  v22 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x14],&mut v16);
  v35 = 0;
  v27 = (v22 >> 0x39) as u8;
  v28 = a1[0x10];
  v20 = a1[0x11];
  v22 &= v20;
  v3 = (v28 + v22) as *mut u8;
  v26 = *v3;
  v34 = v3[1];
  v44 = v3[2];
  v51 = v3[3];
  v52 = v3[4];
  v53 = v3[5];
  v54 = v3[6];
  v55 = v3[7];
  v38 = CONCAT17(-(v55 == v27),CONCAT16(-(v54 == v27),CONCAT15(-(v53 == v27),CONCAT14(-(v52 == v27),CONCAT13(-(v51 == v27),CONCAT12(-(v44 == v27),CONCAT11(-(v34 == v27),-(v26 == v27))))))));
  loop {
    v38 &= 0x8080808080808080;
    if v38 != 0 {
      if v47 & 1 != 0 { // branch-flip
        loop {
          v23 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
          v23 = v22 + ((LZCOUNT(v23 >> 0x20 | v23 << 0x20) as u64) >> 3) & v20;
          v33 = v28 + v23 * -0x38;
          if ((CONCAT71(v70,v69) == *((v33 + -0x10) as *mut i64) && v68 == *((v33 + -0x18) as *mut u64) && (v58 == *((v33 + -0x38) as *mut u64))) && ((*((v33 + -0x30) as *mut u8) == v47 && ((CONCAT17(v65,v64) == *((v33 + -0x27) as *mut i64) && CONCAT17(v63,CONCAT43(v62,v61._1_3_)) == *((v33 + -0x2f) as *mut i64) && (v71 == *((v33 + -8) as *mut i64))))))) {
            /* kuna: unstructured goto to label_10230a8b8 */ panic!("kuna: unstructured goto to label_10230a8b8");
          }
          v38 = v38 - 1 & v38;
          if !(v38 != 0) {
            break;
          }
        }
      }
      else {
        loop {
          v23 = (v38 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v38 >> 7 & 0xff00ff00ff00ff) << 8;
          v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
          v23 = v22 + ((LZCOUNT(v23 >> 0x20 | v23 << 0x20) as u64) >> 3) & v20;
          v33 = v28 + v23 * -0x38;
          if (((CONCAT71(v70,v69) == *((v33 + -0x10) as *mut i64) && v68 == *((v33 + -0x18) as *mut u64) && (v58 == *((v33 + -0x38) as *mut u64))) && (*((v33 + -0x30) as *mut u8) == v47)) && (((CONCAT17(v63,CONCAT43(v62,v61._1_3_)) == *((v33 + -0x2f) as *mut i64) && CONCAT17(v65,v64) == *((v33 + -0x27) as *mut i64)) && v66 == *((v33 + -0x1f) as *mut i32) && (v71 == *((v33 + -8) as *mut i64))))) {
            /* kuna: unstructured goto to label_10230a8b8 */ panic!("kuna: unstructured goto to label_10230a8b8");
          }
          v38 = v38 - 1 & v38;
          if !(v38 != 0) {
            break;
          }
        }
      }
    }
    if NEON_umaxv(CONCAT17(-(v55 == 0xff),CONCAT16(-(v54 == 0xff),CONCAT15(-(v53 == 0xff),CONCAT14(-(v52 == 0xff),CONCAT13(-(v51 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v34 == 0xff),-(v26 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v35 += 8;
    v22 = v22 + v35 & v20;
    v3 = (v28 + v22) as *mut u8;
    v26 = *v3;
    v34 = v3[1];
    v44 = v3[2];
    v51 = v3[3];
    v52 = v3[4];
    v53 = v3[5];
    v54 = v3[6];
    v55 = v3[7];
    v38 = CONCAT17(-(v55 == v27),CONCAT16(-(v54 == v27),CONCAT15(-(v53 == v27),CONCAT14(-(v52 == v27),CONCAT13(-(v51 == v27),CONCAT12(-(v44 == v27),CONCAT11(-(v34 == v27),-(v26 == v27))))))));
  }
// label_10230a948:
  v38 = a1[0x24];
  if v38 == 0xffffffffffffffff {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_a_process_cannot_admit_u64::MAX_subagent_activationsa_running_activation_must_have_a_root_countthe_root_count_came_from_this_queuequeued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x34,0x10961df18);
// label_10230af98:
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x24,0x10961df78);
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_queued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x24,0x10961df60);
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_the_root_count_came_from_this_queuequeued_roots_must_have_a_child_queuethe_child_count_came_from_this_queueno_entry_found_for_keyordered_map_type_mismatchtyped_map_not_present_,0x23,0x10961df48);
  }
  a1[0x24] = v38 + 1;
  v17 = v16;
  v90 = (CONCAT44(v62,v61) >> 8) as [u8; 7];
  v89 = v61 as u8;
  v96 = ((v67 as [u8; 3]) >> 0x10) as u8;
  v95 = v67 as u16;
  v94 = v66;
  v93 = v65;
  v92 = v64;
  v91 = v63;
  v100 = v70;
  v99 = v69;
  v98 = (v68 >> 0x38) as u8;
  v97 = v68 as [u8; 7];
  v101 = v71;
  v20 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x1a],&mut v17);
  v28 = v40;
  if a1[0x18] == 0 {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdyEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_yNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECs9gzNNEMJy83_12delta_runner(&mut a1[0x16],1,&mut a1[0x1a],1);
    v28 = v41;
  }
  v24 = 0;
  v35 = 0;
  v29 = a1[0x16] as *mut i64;
  v23 = a1[0x17];
  v47 = (v20 >> 0x38) as u8;
  v26 = v47 >> 1;
  v20 &= v23;
  v3 = (v29 as i64 + v20) as *mut u8;
  v34 = *v3;
  v44 = v3[1];
  v51 = v3[2];
  v52 = v3[3];
  v53 = v3[4];
  v54 = v3[5];
  v55 = v3[6];
  v27 = v3[7];
  v22 = CONCAT17(-(v27 == v26),CONCAT16(-(v55 == v26),CONCAT15(-(v54 == v26),CONCAT14(-(v53 == v26),CONCAT13(-(v52 == v26),CONCAT12(-(v51 == v26),CONCAT11(-(v44 == v26),-(v34 == v26)))))))) & 0x8080808080808080;
  if v22 == 0 {
    /* kuna: unstructured goto to label_10230aac0 */ panic!("kuna: unstructured goto to label_10230aac0");
  }
// label_10230a9cc:
  if v89 & 1 != 0 { // branch-flip
    loop {
      v25 = (v22 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v22 >> 7 & 0xff00ff00ff00ff) << 8;
      v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
      v25 = v20 + ((LZCOUNT(v25 >> 0x20 | v25 << 0x20) as u64) >> 3) & v23;
      if ((CONCAT71(v100,v99) == v29[v25 * -8 + -3] && CONCAT17(v98,v97) == v29[v25 * -8 + -4] && (v17 == v29[v25 * -8 + -8])) && ((*(&mut v29[v25 * -8 + -7] as *mut u8) == v89 && ((CONCAT17(v93,v92) == *((v29 as i64 + v25 * -0x40 + -0x2f) as *mut i64) && CONCAT17(v91,v90) == *((v29 as i64 + v25 * -0x40 + -0x37) as *mut i64) && (v101 == v29[v25 * -8 + -2])))))) {
        /* kuna: unstructured goto to label_10230ab84 */ panic!("kuna: unstructured goto to label_10230ab84");
      }
      v22 = v22 - 1 & v22;
      if !(v22 != 0) {
        break;
      }
    }
  }
  else {
    loop {
      v25 = (v22 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v22 >> 7 & 0xff00ff00ff00ff) << 8;
      v25 = (v25 & 0xffff0000ffff0000) >> 0x10 | (v25 & 0xffff0000ffff) << 0x10;
      v25 = v20 + ((LZCOUNT(v25 >> 0x20 | v25 << 0x20) as u64) >> 3) & v23;
      if (((CONCAT71(v100,v99) == v29[v25 * -8 + -3] && CONCAT17(v98,v97) == v29[v25 * -8 + -4] && (v17 == v29[v25 * -8 + -8])) && (*(&mut v29[v25 * -8 + -7] as *mut u8) == v89)) && (((CONCAT17(v91,v90) == *((v29 as i64 + v25 * -0x40 + -0x37) as *mut i64) && CONCAT17(v93,v92) == *((v29 as i64 + v25 * -0x40 + -0x2f) as *mut i64)) && v94 == *((v29 as i64 + v25 * -0x40 + -0x27) as *mut i32) && (v101 == v29[v25 * -8 + -2])))) {
        /* kuna: unstructured goto to label_10230ab84 */ panic!("kuna: unstructured goto to label_10230ab84");
      }
      v22 = v22 - 1 & v22;
      if !(v22 != 0) {
        break;
      }
    }
  }
// label_10230aac0:
  if v24 {
// label_10230aae4:
    if NEON_umaxv(CONCAT17(-(v27 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v44 == 0xff),-(v34 == 0xff)))))))),1) & 1 != 0 {
      /* kuna: unstructured goto to label_10230ab30 */ panic!("kuna: unstructured goto to label_10230ab30");
    }
    v24 = 1;
  }
  else {
    v28 = CONCAT17(-((v27 as u8) < b'\0'),CONCAT16(-((v55 as u8) < b'\0'),CONCAT15(-((v54 as u8) < b'\0'),CONCAT14(-((v53 as u8) < b'\0'),CONCAT13(-((v52 as u8) < b'\0'),CONCAT12(-((v51 as u8) < b'\0'),CONCAT11(-((v44 as u8) < b'\0'),-((v34 as u8) < b'\0'))))))));
    if v28 != 0 {
      v28 = (v28 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v28 & 0x5555555555555555) << 1;
      v28 = (v28 & 0xcccccccccccccccc) >> 2 | (v28 & 0x3333333333333333) << 2;
      v28 = (v28 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v28 & 0xf0f0f0f0f0f0f0f) << 4;
      v28 = (v28 & 0xff00ff00ff00ff00) >> 8 | (v28 & 0xff00ff00ff00ff) << 8;
      v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
      v28 = v20 + ((LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3) & v23;
      /* kuna: unstructured goto to label_10230aae4 */ panic!("kuna: unstructured goto to label_10230aae4");
    }
    v24 = 0;
    v28 = 0;
  }
  v35 += 8;
  v20 = v35 + v20 & v23;
  v3 = (v29 as i64 + v20) as *mut u8;
  v34 = *v3;
  v44 = v3[1];
  v51 = v3[2];
  v52 = v3[3];
  v53 = v3[4];
  v54 = v3[5];
  v55 = v3[6];
  v27 = v3[7];
  v22 = CONCAT17(-(v27 == v26),CONCAT16(-(v55 == v26),CONCAT15(-(v54 == v26),CONCAT14(-(v53 == v26),CONCAT13(-(v52 == v26),CONCAT12(-(v51 == v26),CONCAT11(-(v44 == v26),-(v34 == v26)))))))) & 0x8080808080808080;
  if v22 != 0 {
    /* kuna: unstructured goto to label_10230a9cc */ panic!("kuna: unstructured goto to label_10230a9cc");
  }
  /* kuna: unstructured goto to label_10230aac0 */ panic!("kuna: unstructured goto to label_10230aac0");
// label_10230a8b8:
  v35 = (((v23 * 0x38) as i64) >> 3) * 0x6db6db6db6db6db7;
  v2 = (v28 + (v35 - 8 & v20)) as *mut u64;
  v21 = *v2;
  v48 = *((v28 + v35) as *mut u64);
  v38 = CONCAT17(-(((v48 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v48 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v48 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v48 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v48 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v48 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v48 as u64) >> 8) as u8 == 0xff),-(v48 as u8 == 0xff))))))));
  v38 = (v38 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v38 & 0x5555555555555555) << 1;
  v38 = (v38 & 0xcccccccccccccccc) >> 2 | (v38 & 0x3333333333333333) << 2;
  v38 = (v38 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v38 & 0xf0f0f0f0f0f0f0f) << 4;
  v38 = (v38 & 0xff00ff00ff00ff00) >> 8 | (v38 & 0xff00ff00ff00ff) << 8;
  v38 = (v38 & 0xffff0000ffff0000) >> 0x10 | (v38 & 0xffff0000ffff) << 0x10;
  if 8 <= ((LZCOUNT(v38 >> 0x20 | v38 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v21 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v21 as u64) >> 8) as u8 == 0xff),-(v21 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
    v39 = 0x80;
  }
  else {
    a1[0x12] = a1[0x12] + 1;
    v39 = 0xff;
  }
  *((v28 + v35) as *mut u8) = v39;
  *(&mut v2[1] as *mut u8) = v39;
  a1[0x13] = a1[0x13] - 1;
  /* kuna: unstructured goto to label_10230a948 */ panic!("kuna: unstructured goto to label_10230a948");
// label_10230ab30:
  v20 = *((v29 as i64 + v28) as *mut u8) as u64;
  if b'\0' <= *((v29 as i64 + v28) as *mut u8) {
    v35 = *v29;
    v28 = CONCAT17(-(v35 < 0),CONCAT16(-((((v35 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v35 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v35 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v35 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v35 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v35 as u64) >> 8) as u8) < b'\0'),-((v35 as u8) < b'\0'))))))));
    v28 = (v28 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v28 & 0x5555555555555555) << 1;
    v28 = (v28 & 0xcccccccccccccccc) >> 2 | (v28 & 0x3333333333333333) << 2;
    v28 = (v28 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v28 & 0xf0f0f0f0f0f0f0f) << 4;
    v28 = (v28 & 0xff00ff00ff00ff00) >> 8 | (v28 & 0xff00ff00ff00ff) << 8;
    v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
    v28 = (LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3;
    v20 = *((v29 as i64 + v28) as *mut u8) as u64;
  }
  *((v29 as i64 + v28) as *mut u8) = v47 >> 1;
  *((v29 as i64 + (v28 - 8 & v23) + 8) as *mut u8) = v47 >> 1;
  a1[0x18] = a1[0x18] - (v20 & 1);
  a1[0x19] = a1[0x19] + 1;
  v29[v28 * -8 + -2] = v101;
  v29[v28 * -8 + -6] = CONCAT71(v92,v91);
  v29[v28 * -8 + -5] = CONCAT17(v96,CONCAT25(v95,CONCAT41(v94,v93)));
  v29[v28 * -8 + -4] = CONCAT17(v98,v97);
  v29[v28 * -8 + -3] = CONCAT71(v100,v99);
  v29[v28 * -8 + -8] = v17;
  v29[v28 * -8 + -7] = CONCAT71(v90,v89);
  v25 = v28;
// label_10230ab84:
  v29[v25 * -8 + -1] = v38;
  v4._8_4_ = v61;
  v4._0_8_ = v16;
  v4._12_4_ = v62;
  v6._1_7_ = v64;
  v6[0] = v63;
  v6[8] = v65;
  v6._9_4_ = v66;
  v6._13_3_ = v67;
  v7[8] = v69;
  v7._0_8_ = v68;
  v7._9_7_ = v70;
  v90 = SUB167(v4._0_16_,9);
  v89 = v61 as u8;
  v17 = v16;
  v96 = ((v67 as [u8; 3]) >> 0x10) as u8;
  v95 = v67 as u16;
  v94 = v66;
  v93 = v65;
  v92 = v64;
  v91 = v63;
  v100 = v70;
  v99 = v69;
  v98 = (v68 >> 0x38) as u8;
  v97 = v68 as [u8; 7];
  v25 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtCsd3o7nXBhynO_6thread8ThreadIdECs9gzNNEMJy83_12delta_runner(&mut a1[0x20],&mut v17);
  v34 = v91;
  v26 = v89;
  v23 = v17;
  v20 = a1[0x1c];
  v22 = a1[0x1d];
  v47 = (v25 >> 0x38) as u8;
  v44 = v47 >> 1;
  v33 = CONCAT17(v93,v92);
  v35 = 0;
  v28 = v25;
  if v89 & 1 != 0 {
    v43 = v25 & v22;
    v3 = (v20 + v43) as *mut u8;
    v51 = *v3;
    v52 = v3[1];
    v53 = v3[2];
    v54 = v3[3];
    v55 = v3[4];
    v27 = v3[5];
    v57 = v3[6];
    v56 = v3[7];
    v28 = CONCAT17(-(v56 == v44),CONCAT16(-(v57 == v44),CONCAT15(-(v27 == v44),CONCAT14(-(v55 == v44),CONCAT13(-(v54 == v44),CONCAT12(-(v53 == v44),CONCAT11(-(v52 == v44),-(v51 == v44)))))))) & 0x8080808080808080;
    loop {
      if v28 == 0 {
        if NEON_umaxv(CONCAT17(-(v56 == 0xff),CONCAT16(-(v57 == 0xff),CONCAT15(-(v27 == 0xff),CONCAT14(-(v55 == 0xff),CONCAT13(-(v54 == 0xff),CONCAT12(-(v53 == 0xff),CONCAT11(-(v52 == 0xff),-(v51 == 0xff)))))))),1) & 1 == 0 {
          v35 += 8;
          v43 = v43 + v35 & v22;
          v3 = (v20 + v43) as *mut u8;
          v51 = *v3;
          v52 = v3[1];
          v53 = v3[2];
          v54 = v3[3];
          v55 = v3[4];
          v27 = v3[5];
          v57 = v3[6];
          v56 = v3[7];
          v28 = CONCAT17(-(v56 == v44),CONCAT16(-(v57 == v44),CONCAT15(-(v27 == v44),CONCAT14(-(v55 == v44),CONCAT13(-(v54 == v44),CONCAT12(-(v53 == v44),CONCAT11(-(v52 == v44),-(v51 == v44)))))))) & 0x8080808080808080;
          continue;
        }
        /* kuna: unstructured goto to label_10230ad48 */ panic!("kuna: unstructured goto to label_10230ad48");
      }
      v37 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
      v29 = (v20 + (v43 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v22) * -0x38) as *mut i64;
      if (((v29[-2] == CONCAT71(v100,v99) && v29[-3] == CONCAT17(v98,v97) && (v29[-7] == v17)) && (*(&mut v29[-6] as *mut u8) == v89)) && (*((v29 as i64 - 0x27) as *mut i64) == v33 && *((v29 as i64 - 0x2f) as *mut i64) == CONCAT17(v91,v90))) {
        /* kuna: unstructured goto to label_10230ae1c */ panic!("kuna: unstructured goto to label_10230ae1c");
      }
      v28 = v28 - 1 & v28;
    }
  }
  loop {
    v28 &= v22;
    v21 = *((v20 + v28) as *mut u64);
    v51 = ((v21 as u64) >> 8) as u8;
    v52 = ((v21 as u64) >> 0x10) as u8;
    v53 = ((v21 as u64) >> 0x18) as u8;
    v54 = ((v21 as u64) >> 0x20) as u8;
    v55 = ((v21 as u64) >> 0x28) as u8;
    v27 = ((v21 as u64) >> 0x30) as u8;
    v57 = ((v21 as u64) >> 0x38) as u8;
    v43 = CONCAT17(-(v57 == v44),CONCAT16(-(v27 == v44),CONCAT15(-(v55 == v44),CONCAT14(-(v54 == v44),CONCAT13(-(v53 == v44),CONCAT12(-(v52 == v44),CONCAT11(-(v51 == v44),-(v21 as u8 == v44)))))))) & 0x8080808080808080;
    while v43 != 0 {
      v37 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
      v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
      v29 = (v20 + (v28 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v22) * -0x38) as *mut i64;
      if ((v29[-2] == CONCAT71(v100,v99) && v29[-3] == CONCAT17(v98,v97) && (v29[-7] == v17)) && ((*(&mut v29[-6] as *mut u8) == v89 && ((*((v29 as i64 - 0x2f) as *mut i64) == CONCAT17(v91,v90) && *((v29 as i64 - 0x27) as *mut i64) == CONCAT17(v93,v92)) && *((v29 as i64 - 0x1f) as *mut i32) == v94)))) {
        /* kuna: unstructured goto to label_10230ae1c */ panic!("kuna: unstructured goto to label_10230ae1c");
      }
      v43 = v43 - 1 & v43;
    }
    if NEON_umaxv(CONCAT17(-(v57 == 0xff),CONCAT16(-(v27 == 0xff),CONCAT15(-(v55 == 0xff),CONCAT14(-(v54 == 0xff),CONCAT13(-(v53 == 0xff),CONCAT12(-(v52 == 0xff),CONCAT11(-(v51 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v35 += 8;
    v28 += v35;
  }
// label_10230ad48:
  if a1[0x1e] != 0 { // branch-flip
    v32 = (v91 as u64 | v33 << 8) as *mut i64;
  }
  else {
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCsd3o7nXBhynO_6thread8ThreadIdjEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_jNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECs9gzNNEMJy83_12delta_runner(&mut a1[0x1c],1,&mut a1[0x20],1);
    v32 = (v34 as u64 | v33 << 8) as *mut i64;
  }
  v29 = v32;
  if v26 != 2 {
    v78._3_1_ = ((v78 as u32) >> 0x18) as u8;
    v78._0_3_ = ((v62 as u32) >> 8) as [u8; 3];
    v18._0_3_ = ((v61 as u32) >> 8) as [u8; 3];
    v18._3_1_ = v62 as u8;
    v29 = a1[0x1c] as *mut i64;
    v28 = a1[0x1d];
    v25 = v28 & v25;
    v35 = *((v29 as i64 + v25) as *mut i64);
    v20 = CONCAT17(-(v35 < 0),CONCAT16(-((((v35 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v35 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v35 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v35 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v35 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v35 as u64) >> 8) as u8) < b'\0'),-((v35 as u8) < b'\0'))))))));
    if v20 == 0 {
      v35 = 8;
      loop {
        v25 = v25 + v35 & v28;
        v33 = *((v29 as i64 + v25) as *mut i64);
        v20 = CONCAT17(-(v33 < 0),CONCAT16(-((((v33 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v33 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v33 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v33 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v33 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v33 as u64) >> 8) as u8) < b'\0'),-((v33 as u8) < b'\0'))))))));
        v35 += 8;
        if !(v20 == 0) {
          break;
        }
      }
    }
    v20 = (v20 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v20 & 0x5555555555555555) << 1;
    v20 = (v20 & 0xcccccccccccccccc) >> 2 | (v20 & 0x3333333333333333) << 2;
    v20 = (v20 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v20 & 0xf0f0f0f0f0f0f0f) << 4;
    v20 = (v20 & 0xff00ff00ff00ff00) >> 8 | (v20 & 0xff00ff00ff00ff) << 8;
    v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
    v22 = v25 + ((LZCOUNT(v20 >> 0x20 | v20 << 0x20) as u64) >> 3) & v28;
    v20 = *((v29 as i64 + v22) as *mut u8) as u64;
    if b'\0' <= *((v29 as i64 + v22) as *mut u8) {
      v35 = *v29;
      v20 = CONCAT17(-(v35 < 0),CONCAT16(-((((v35 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v35 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v35 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v35 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v35 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v35 as u64) >> 8) as u8) < b'\0'),-((v35 as u8) < b'\0'))))))));
      v20 = (v20 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v20 & 0x5555555555555555) << 1;
      v20 = (v20 & 0xcccccccccccccccc) >> 2 | (v20 & 0x3333333333333333) << 2;
      v20 = (v20 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v20 & 0xf0f0f0f0f0f0f0f) << 4;
      v20 = (v20 & 0xff00ff00ff00ff00) >> 8 | (v20 & 0xff00ff00ff00ff) << 8;
      v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
      v22 = (LZCOUNT(v20 >> 0x20 | v20 << 0x20) as u64) >> 3;
      v20 = *((v29 as i64 + v22) as *mut u8) as u64;
    }
    *((v29 as i64 + v22) as *mut u8) = v47 >> 1;
    *((v29 as i64 + (v22 - 8 & v28) + 8) as *mut u8) = v47 >> 1;
    v29 = &mut v29[v22 * -7];
    v29[-7] = v23;
    *(&mut v29[-6] as *mut u8) = v26;
    *((v29 as i64 - 0x2f) as *mut u32) = v18;
    *((v29 as i64 - 0x2c) as *mut u32) = v62;
    v29[-5] = v32 as i64;
    v29[-4] = CONCAT17(v96,CONCAT25(v95,CONCAT41(v94,v93)));
    v29[-3] = v68;
    v29[-2] = CONCAT71(v70,v69);
    v29[-1] = 0;
    a1[0x1e] = a1[0x1e] - (v20 & 1);
    a1[0x1f] = a1[0x1f] + 1;
    v17 = v68;
    v89 = v69;
    v90 = v70;
  }
// label_10230ae1c:
  v35 = v60;
  v29[-1] = v29[-1] + 1;
  a1[4] = v4._0_8_;
  a1[5] = v4._8_8_;
  *(&mut a1[6] as *mut [u8; 16]) = v6._0_16_;
  *(&mut a1[8] as *mut [u8; 16]) = v7._0_16_;
  if v60 == v19 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs9gzNNEMJy83_12delta_runner13system_prompt9RulesFileE8grow_oneBQ_(&mut v19);
  }
  v31 = (v59 + v35 * 0x40) as *mut [u8; 16];
  v5._8_4_ = v61;
  v5._0_8_ = v16;
  v5._12_4_ = v62;
  *(v31[1] as *mut u64) = CONCAT71(v64,v63);
  *(&mut v31[1][8] as *mut u64) = CONCAT35(v67,CONCAT41(v66,v65));
  *(v31[2] as *mut u64) = v68;
  *(&mut v31[2][8] as *mut u64) = CONCAT71(v70,v69);
  *v31 = v5._0_16_;
  *(v31[3] as *mut i64) = v71;
  *(&mut v31[3][8] as *mut u64) = v38;
  v60 = v35 + 1;
  if a1[0x23] <= a1[0x19] {
    /* kuna: unstructured goto to label_10230af50 */ panic!("kuna: unstructured goto to label_10230af50");
  }
  /* kuna: unstructured goto to label_102309ac4 */ panic!("kuna: unstructured goto to label_102309ac4");
}