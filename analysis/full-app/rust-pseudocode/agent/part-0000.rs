// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101134f48; symbol: __RINvMCsdNV5Aq88hmr_5agentNtB3_12AgentMessage4userNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app
// Demangled: <agent::AgentMessage>::user::<alloc::string::String>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMCsdNV5Aq88hmr_5agentNtB3_12AgentMessage4userNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: *mut u64; // x0
  let mut v2: u64; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
  if v1 != core::ptr::null_mut__ {
    *v1 = 0x8000000000000000;
    v2 = a1[1];
    v1[1] = *a1;
    v1[2] = v2;
    v1[3] = a1[2];
    *a0 = 0;
    a0[5] = 1;
    a0[6] = v1 as u64;
    a0[7] = 1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10216f0fc; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError8category
// Demangled: <agent::ModelError>::category
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError8category(mut a0: u64) -> u8 // return-dupe x3
{
  let mut v1: i64; // x8
  let mut v2: u8; // w0 | w9
  let mut v3: u64; // x9
  let mut v4: u8; // w10 | w11
  
  v1 = 0;
  if 0x19 <= a0 {
    v1 = a0 - 0x19;
  }
  if 3 <= v1 {
    v2 = 7;
    if v1 != 5 {
      v2 = 1;
    }
    v4 = 5;
    if v1 != 3 {
      v4 = 9;
    }
    if 5 <= v1 {
      return v2;
    }
    return v4;
  }
  if v1 != 0 {
    if v1 == 1 {
      return 4;
    }
    return 3;
  }
  v3 = a0 - 0xf;
  if a0 <= 0xe {
    v3 = 2;
  }
  if v3 <= 10 {
    if 1 << (v3 & 0x3f) & 0x6b0 != 0 {
      return 0xb;
    }
    if 1 << (v3 & 0x3f) & 0x148 != 0 {
      return 5;
    }
    if v3 == 2 {
      return *(((a0 - (a0 != 0)) + 0x107dffef4) as *mut u8);
    }
  }
  if v3 == 0 {
    return 2;
  }
  return 8;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1024094d4; symbol: __RINvNtCsdNV5Aq88hmr_5agent16input_accounting17hash_serializableNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolECs9gzNNEMJy83_12delta_runner
// Demangled: agent::input_accounting::hash_serializable::<language_model_core::request::LanguageModelRequestTool>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCsdNV5Aq88hmr_5agent16input_accounting17hash_serializableNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolECs9gzNNEMJy83_12delta_runner(mut a0: *mut u8, mut a1: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x50 | x1 | x21
  let mut v2: i64; // stack - 0x50 | x1 | x21
  let mut v3: *mut u8; // sp | stack - 0x38 | x8
  let mut v4: i64; // stack - 0x48 | x0 | x20
  let mut v5: i64; // stack - 0x48 | x0 | x20
  let mut v6: u64; // stack - 0x40
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
  if v5 == 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v2 = 0x80;
  v6 = 0;
  v3 = &mut v2;
  v4 = __RINvXNvNtCs275vtTs9oZI_19language_model_core7requestsd_1__NtB5_24LanguageModelRequestToolNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs9gzNNEMJy83_12delta_runner(a1,&mut v3);
  v1 = v2;
  if v4 != 0 { // branch-flip
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,1);
    }
  }
  else {
    v4 = v5;
    if v2 != -1 {
      __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(&mut a0[1],v5,v6);
      *a0 = 0;
      if v1 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v1,1);
      return;
    }
  }
  *(&mut a0[8] as *mut i64) = v4;
  *a0 = 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103561528; symbol: __RNvCsdNV5Aq88hmr_5agent21estimate_input_tokens
// Demangled: agent::estimate_input_tokens
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent21estimate_input_tokens(mut a0: u64) -> [u8; 16]
{
  let mut v1: u64; // x8
  let mut v2: [u8; 16]; // x1 | x19
  let mut v3: i64; // stack - 0x40 | x1
  let mut v4: *mut u8; // sp | stack - 0x28 | x8
  let mut v5: i64; // stack - 0x38 | x0 | x19 | x8
  let mut v6: [u8; 16]; // x19 | x1:x0
  let mut v7: i64; // stack - 0x38 | x0 | x8
  let mut v8: i64; // stack - 0x30 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
  if v7 == 0 {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v3 = 0x80;
  v8 = 0;
  v4 = &mut v3;
  v5 = __RINvXNvNtCs275vtTs9oZI_19language_model_core7requestsp_1__NtB5_20LanguageModelRequestNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECsdNV5Aq88hmr_5agent(a0,&mut v4);
  if v5 != 0 { // branch-flip
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
    }
  }
  else {
    v5 = v7;
    if v3 != -1 {
      v1 = v8 + 3;
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v3,1);
      }
      v2._8_8_ = 0;
      v2._0_8_ = v1 >> 2;
      return v2._0_16_ << 0x40;
    }
  }
  v6._8_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCsdNV5Aq88hmr_5agent(v5);
  v6._0_8_ = 1;
  return v6._0_16_;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035615f8; symbol: __RNvCsdNV5Aq88hmr_5agent22image_count_in_request
// Demangled: agent::image_count_in_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent22image_count_in_request(mut a0: *mut ()) -> i64 // early-return
{
  let mut v1: [u8; 6]; // d29 | d5 | tmpd1
  let mut v2: [u8; 6]; // d0 | d8 | tmpd1
  let mut v3: [u8; 3]; // s0 | s11
  let mut v4: [u8; 6]; // d12 | tmpd1
  let mut v5: [u8; 6]; // d11 | tmpd1
  let mut v6: [u8; 6]; // d15 | tmpd1
  let mut v7: i64; // x0
  let mut v8: i64; // x1
  let mut v9: i64; // x2
  let mut v10: i64; // q2 | x3 | x6
  let mut v11: *mut u64; // x4
  let mut v12: *mut u8; // x4 | x7
  let mut v13: *mut u8; // tmp_ldxn | x4 | x7
  let mut v14: u64; // x3 | x5
  let mut v15: u64; // x5
  let mut v16: i64; // d0 | d1 | d2 | x7
  let mut v17: i64; // x10
  let mut v18: i64; // x17
  let mut v19: u64; // x19 | x5 | x8
  let mut v20: i64; // d3 | q1
  let mut v21: i64; // d2 | q3
  let mut v22: i64; // d4 | q2
  let mut v23: i64; // d3 | q4
  let mut v24: i64; // d5 | q3
  let mut v25: i64; // d4 | q5
  let mut v26: i64; // d6 | q4
  let mut v27: i64; // q6
  let mut v28: i64; // d7
  let mut v29: i64; // q7
  let mut v30: i64; // d16
  let mut v31: i64; // q16
  let mut v32: i64; // d17
  let mut v33: i64; // q17
  let mut v34: i64; // d18
  let mut v35: i64; // q18
  let mut v36: i64; // d19
  let mut v37: i64; // q19
  let mut v38: i64; // d20
  let mut v39: i64; // q20
  let mut v40: i64; // d21
  let mut v41: i64; // q21
  let mut v42: i64; // d22
  let mut v43: i64; // q22
  let mut v44: i64; // d23
  let mut v45: i64; // q23
  let mut v46: i64; // d24
  let mut v47: i64; // q24
  let mut v48: i64; // d25 | stack - 0xb0
  let mut v49: i64; // q25 | stack - 0xa8
  
  if *((a0 as i64 + 0x30) as *mut i64) == 0 {
    return 0;
  }
  v17 = 0;
  v7 = 0;
  loop {
    v9 = *((a0 as i64 + 0x28) as *mut i64) + v17 * 0x28;
    v18 = *((v9 + 0x10) as *mut i64);
    if v18 != 0 {
      v8 = 0;
      loop {
        v11 = (*((v9 + 8) as *mut i64) + v8 * 0xa0) as *mut u64;
        v14 = *v11 ^ 0x8000000000000000;
        if 0 <= (*v11 as i64) {
          v14 = 4;
        }
        v16 = 0;
        if 1 << (v14 & 0x3f) & 0x57 == 0 {
          if v14 != 3 { // branch-flip
            v14 = v11[3];
            if v14 != 0 { // branch-flip
              v12 = v11[2] as *mut u8;
              if 8 <= v14 { // branch-flip
                if 0x20 <= v14 { // branch-flip
                  v48 = 0;
                  v49 = 0;
                  v16 = 0;
                  v10 = 0;
                  v15 = v14 & 0xffffffffffffffe0;
                  v20 = 0;
                  v21 = 0;
                  v22 = 0;
                  v23 = 0;
                  v19 = v14 & 0xffffffffffffffe0;
                  v32 = 0;
                  v33 = 0;
                  v24 = 0;
                  v25 = 0;
                  v28 = 0;
                  v29 = 0;
                  v26 = 0;
                  v27 = 0;
                  v36 = 0;
                  v37 = 0;
                  v30 = 0;
                  v31 = 0;
                  v38 = 0;
                  v39 = 0;
                  v44 = 0;
                  v45 = 0;
                  v34 = 0;
                  v35 = 0;
                  v42 = 0;
                  v43 = 0;
                  v40 = 0;
                  v41 = 0;
                  v46 = 0;
                  v47 = 0;
                  v13 = v12;
                  loop {
                    v1 = CONCAT14(!-(v13[0x18] == 0xff),CONCAT12(!-(v13[0x18] == 0xff),(!-(*v13 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v2 = CONCAT14(!-(v13[0xd8] == 0xff),CONCAT12(!-(v13[0xd8] == 0xff),(!-(v13[0xc0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v3 = CONCAT12(!-(v13[0x198] == 0xff),CONCAT11(!-(v13[0x198] == 0xff),!-(v13[0x180] == 0xff))) & 0xff00ff;
                    v4 = CONCAT14((v3 >> 0x10) as u8,v3 as u32) as [u8; 6] & 0xffff0000ffff;
                    v5 = CONCAT14(!-(v13[0x1f8] == 0xff),CONCAT12(!-(v13[0x1f8] == 0xff),(!-(v13[0x1e0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v6 = CONCAT14(!-(v13[600] == 0xff),CONCAT12(!-(v13[600] == 0xff),(!-(v13[0x240] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v36 += (!-(v13[0x150] == 0xff) & 1) as u64;
                    v37 += (!-(v13[0x168] == 0xff) & 1) as u64;
                    v26 += (!-(v13[0x120] == 0xff) & 1) as u64;
                    v27 += (!-(v13[0x138] == 0xff) & 1) as u64;
                    v28 += (!-(v13[0xf0] == 0xff) & 1) as u64;
                    v29 += (!-(v13[0x108] == 0xff) & 1) as u64;
                    v32 += (!-(v13[0x90] == 0xff) & 1) as u64;
                    v33 += (!-(v13[0xa8] == 0xff) & 1) as u64;
                    v24 += (v2 as u8 & 1) as u64;
                    v25 += ((v2 >> 0x20) as u8 & 1) as u64;
                    v22 += (!-(v13[0x60] == 0xff) & 1) as u64;
                    v23 += (!-(v13[0x78] == 0xff) & 1) as u64;
                    v20 += (!-(v13[0x30] == 0xff) & 1) as u64;
                    v21 += (!-(v13[0x48] == 0xff) & 1) as u64;
                    v16 += (v1 as u8 & 1) as u64;
                    v10 += ((v1 >> 0x20) as u8 & 1) as u64;
                    v46 += (!-(v13[0x2d0] == 0xff) & 1) as u64;
                    v47 += (!-(v13[0x2e8] == 0xff) & 1) as u64;
                    v40 += (!-(v13[0x2a0] == 0xff) & 1) as u64;
                    v41 += (!-(v13[0x2b8] == 0xff) & 1) as u64;
                    v42 += (!-(v13[0x270] == 0xff) & 1) as u64;
                    v43 += (!-(v13[0x288] == 0xff) & 1) as u64;
                    v44 += (!-(v13[0x210] == 0xff) & 1) as u64;
                    v45 += (!-(v13[0x228] == 0xff) & 1) as u64;
                    v34 += (v6 as u8 & 1) as u64;
                    v35 += ((v6 >> 0x20) as u8 & 1) as u64;
                    v38 += (v5 as u8 & 1) as u64;
                    v39 += ((v5 >> 0x20) as u8 & 1) as u64;
                    v48 += (!-(v13[0x1b0] == 0xff) & 1) as u64;
                    v49 += (!-(v13[0x1c8] == 0xff) & 1) as u64;
                    v30 += (v4 as u8 & 1) as u64;
                    v31 += ((v4 >> 0x20) as u8 & 1) as u64;
                    v13 = &mut v13[0x300];
                    v19 -= 0x20;
                    if !(v19 != 0) {
                      break;
                    }
                  }
                  v16 = v30 + v16 + v34 + v24 + v38 + v22 + v40 + v26 + v48 + v20 + v42 + v28 + v44 + v32 + v46 + v36 + v31 + v10 + v35 + v25 + v39 + v23 + v41 + v27 + v49 + v21 + v43 + v29 + v45 + v33 + v47 + v37;
                  if v14 == v15 {
                    /* kuna: unstructured goto to label_103561688 */ panic!("kuna: unstructured goto to label_103561688");
                  }
                  v19 = v15;
                  if v14 & 0x18 == 0 {
                    /* kuna: unstructured goto to label_103561aa0 */ panic!("kuna: unstructured goto to label_103561aa0");
                  }
                }
                else {
                  v16 = 0;
                  v19 = 0;
                }
                v15 = v14 & 0xfffffffffffffff8;
                v20 = 0;
                v21 = 0;
                v22 = 0;
                v10 = v19 - v15;
                v13 = &mut v12[v19 * 0x18 + 0x60];
                v23 = 0;
                v24 = 0;
                v25 = 0;
                v26 = 0;
                loop {
                  v3 = CONCAT12(!-(v13[-0x48] == 0xff),CONCAT11(!-(v13[-0x48] == 0xff),!-(v13[-0x60] == 0xff))) & 0xff00ff;
                  v1 = CONCAT14((v3 >> 0x10) as u8,v3 as u32) as [u8; 6] & 0xffff0000ffff;
                  v2 = CONCAT14(!-(v13[0x18] == 0xff),CONCAT12(!-(v13[0x18] == 0xff),(!-(*v13 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                  v25 += (!-(v13[0x30] == 0xff) & 1) as u64;
                  v26 += (!-(v13[0x48] == 0xff) & 1) as u64;
                  v21 += (v2 as u8 & 1) as u64;
                  v22 += ((v2 >> 0x20) as u8 & 1) as u64;
                  v23 += (!-(v13[-0x30] == 0xff) & 1) as u64;
                  v24 += (!-(v13[-0x18] == 0xff) & 1) as u64;
                  v16 += (v1 as u8 & 1) as u64;
                  v20 += ((v1 >> 0x20) as u8 & 1) as u64;
                  v13 = &mut v13[0xc0];
                  v10 += 8;
                  if !(v10 != 0) {
                    break;
                  }
                }
                v16 = v16 + v21 + v23 + v25 + v20 + v22 + v24 + v26;
                if v14 == v15 {
                  /* kuna: unstructured goto to label_103561688 */ panic!("kuna: unstructured goto to label_103561688");
                }
              }
              else {
                v15 = 0;
                v16 = 0;
              }
// label_103561aa0:
              v10 = v14 - v15;
              v12 = &mut v12[v15 * 0x18];
              loop {
                v13 = &mut v12[0x18];
                if *v12 != 0xff {
                  v16 += 1;
                }
                v10 -= 1;
                v12 = v13;
                if !(v10 != 0) {
                  break;
                }
              }
            }
            else {
              v16 = 0;
            }
          }
          else {
            v16 = 1;
          }
        }
// label_103561688:
        v7 = v16 + v7;
        v8 += 1;
        if !(v8 != v18) {
          break;
        }
      }
    }
    v17 += 1;
    if v17 == *((a0 as i64 + 0x30) as *mut i64) {
      return v7;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103561af4; symbol: __RNvCsdNV5Aq88hmr_5agent28soft_compaction_request_text
// Demangled: agent::soft_compaction_request_text
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent28soft_compaction_request_text(mut a0: u64)
{
  let mut v1: u64; // stack - 0x40 | x0
  let mut v2: *mut u8; // sp | stack - 0x30 | x8
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: u64; // stack - 0x38 | x1
  let mut v5: *mut *const (); // stack - 0x28
  
  v3 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsdNV5Aq88hmr_5agent();
  v4 = SUB168(v3,8);
  v1 = SUB168(v3,0);
  v5 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
  v2 = &mut v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x107eb0e81,&mut v2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103561b44; symbol: __RNvCsdNV5Aq88hmr_5agent32replace_unreplayable_compactions
// Demangled: agent::replace_unreplayable_compactions
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent32replace_unreplayable_compactions(mut a0: *mut ()) // return-dupe
{
  let mut v1: *mut i64; // stack - 0x90 | x8
  let mut v2: [u8; 16]; // q0 | stack - 0x88
  let mut v3: *mut u8; // sp | stack - 0x70 | x23
  let mut v4: *mut i64; // x20 | x26 | x27
  let mut v5: i64; // x21
  let mut v6: *mut i64; // x20 | x26
  let mut v7: *mut i64; // x20 | x26
  let mut v8: i64; // stack - 0x78 | x8
  let mut v9: *mut *const (); // stack - 0x68
  
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return;
  }
  v5 = *((a0 as i64 + 0x10) as *mut i64) * 0xa0;
  v4 = *((a0 as i64 + 8) as *mut *mut i64);
  v6 = *((a0 as i64 + 8) as *mut *mut i64);
  loop {
    v7 = &mut v6[0x14];
    if (*v6 == -0x7ffffffffffffffa && ((*(&mut v4[1] as *mut [u8; 16]))[0] != 0xfe)) {
      v1 = &mut v4[9];
      v9 = __RNvXs1j_NtCs8Mbv00yxnRz_4core3fmtQINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
      v3 = &mut v1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10938f911,&mut v3);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v4);
      *v4 = -0x8000000000000000;
      *(&mut v4[1] as *mut [u8; 16]) = v2._0_16_;
      v4[3] = v8;
    }
    v5 -= 0xa0;
    v4 = v7;
    v6 = v7;
    if !(v5 != 0) {
      break;
    }
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103561c28; symbol: __RNvCsdNV5Aq88hmr_5agent34validate_open_ai_compacted_context
// Demangled: agent::validate_open_ai_compacted_context
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent34validate_open_ai_compacted_context(mut a0: *mut u8, mut a1: u64, mut a2: u64) -> *mut i64 // early-return
{
  let mut v1: u64; // stack - 0xb8 | x0 | x19 | x20
  let mut v2: *mut i64; // stack - 0xe0
  let mut v3: i64; // stack - 0xc0 | x22 | x8
  let mut v4: u64; // stack - 0x78 | x8
  let mut v5: *mut i64; // stack - 0xd8 | x0 | x20 | x28 | x8
  let mut v6: *mut i64; // stack - 0xc8 | stack - 0xd8 | x0 | x19 | x20 | x25 | x28 | x8
  let mut v7: i64; // stack - 0xc0 | x22 | x8 | x9
  let mut v8: u64; // x21
  let mut v9: *mut i64; // stack - 0xc8 | x20 | x25
  let mut v10: *mut i64; // stack - 0xc8 | stack - 0xd8 | x20 | x25 | x28 | x8
  let mut v11: i64; // stack - 0xc0 | stack - 0xd0 | x22
  let mut v12: *mut i64; // stack - 0xc8 | x20 | x25
  let mut v13: [u8; 16]; // q0 | stack - 0xb8 | x0 | x19 | x20 | x8
  let mut v14: [u8; 16]; // q1 | stack - 0xa8
  let mut v15: [u8; 16]; // q2 | stack - 0x98
  let mut v16: [u8; 16]; // q3 | stack - 0x88
  let mut v17: u64; // stack - 0x70 | x1 | x24
  let mut v18: u64; // stack - 0x68 | x2 | x23
  
  if *a0 == 0xff {
    return core::ptr::null_mut__;
  }
  if *a0 == 0xfe {
    a0 = &mut a0[8];
  }
  v7 = (a0[0x18] as u8) as u64 - 0x17;
  if (a0[0x18] as u8) <= 0x17 {
    v7 = 0;
  }
  if v7 != 0 {
    if v7 != 1 { // branch-flip
      v7 = *(&mut a0[0x28] as *mut i64);
      v6 = (*(&mut a0[0x20] as *mut i64) + 0x10) as *mut i64;
    }
    else {
      v6 = *(&mut a0[0x20] as *mut *mut i64);
      v7 = *(&mut a0[0x28] as *mut i64);
    }
    if (v7 == 0x1f && (((*v6 == 0x722e69616e65706f && v6[1] == 0x7365736e6f707365) && v6[2] == 0x692d7475706e692e) && *((v6 as i64 + 0x17) as *mut i64) == 0x31762e736d657469)) {
      __RNvNtCs6bkl8SmslFi_7open_ai9responses25provider_compaction_items(&mut v3,a0,a0);
      v7 = v3;
      v1 = v13._0_8_;
      if v3 == -2 {
        return v13._0_8_ as *mut i64;
      }
      if v3 != -1 {
        v9 = (v13._0_8_ + v13._8_8_ * 9 * 8) as *mut i64;
        v2 = v13._0_8_ as *mut i64;
        v10 = v13._0_8_ as *mut i64;
        v11 = v3;
        v6 = v13._0_8_ as *mut i64;
        v5 = v13._0_8_ as *mut i64;
        v12 = v9;
        if v13._8_8_ != 0 {
          loop {
            v6 = &mut v5[9];
            if *v5 == -1 {
              /* kuna: unstructured goto to label_103561e38 */ panic!("kuna: unstructured goto to label_103561e38");
            }
            v13._0_16_ = *(&mut v5[1] as *mut [u8; 16]);
            v14._0_16_ = *(&mut v5[3] as *mut [u8; 16]);
            v15._0_16_ = *(&mut v5[5] as *mut [u8; 16]);
            v16._0_16_ = *(&mut v5[7] as *mut [u8; 16]);
            v3 = *v5;
            v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f43,0x11,&mut v3) as *mut i64;
            if ((v5 != core::ptr::null_mut__ && (*v5 == -0x7ffffffffffffffd)) && (v4 = v5[3], 0xa00001 <= v4)) {
              v10 = v6;
              v17 = a1;
              v18 = a2;
              v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsdNV5Aq88hmr_5agent30OversizedOpenAiCompactionStateE4fromB1l_(&mut v4) as *mut i64;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v3);
              __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtNtCsiplOEWqr4uH_10serde_json5value5ValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v2);
              return v6;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v3);
            v5 = v6;
            if !(v6 != v9) {
              break;
            }
          }
          v6 = v9;
        }
// label_103561e38:
        v10 = v6;
        if v9 as i64 - v6 as i64 != 0 {
          v8 = (v9 as i64 - v6 as i64) as u64 / 0x48;
          loop {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v6);
            v6 = &mut v6[9];
            v8 -= 1;
            if !(v8 != 0) {
              break;
            }
          }
        }
        if v7 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v7 * 0x48,8);
        }
      }
    }
  }
  return core::ptr::null_mut__;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103561e88; symbol: __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content
// Demangled: agent::message_content_from_thread_content
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent35message_content_from_thread_content(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe x6
{
  let mut v1: [u8; 16]; // q0 | q2 | ram 0x107eb0f5f | ram 0x107eb0f64 | stack - 0x240
  let mut v2: [u8; 16]; // q0 | stack - 0x261 | stack - 0x263 | stack - 0x264 | stack - 0x268 | stack - 0x269 | stack - 0x26b | stack - 0x26c | stack - 0x26d | stack - 0x26f | stack - 0x270
  let mut v3: [u8; 16]; // q1 | stack - 0x254 | stack - 0x258 | stack - 0x259 | stack - 0x260
  let mut v4: [u8; 16]; // q0 | stack - 0x110
  let mut v5: [u8; 16]; // q1 | stack - 0x100 | stack - 0x230
  let mut v6: [u8; 16]; // q1 | q3 | ram 0x1096ec218 | stack - 0xc8 | x1:x0
  let mut v7: u32; // stack - 0x268
  let mut v8: u32; // stack - 0x268
  let mut v9: u8; // stack - 0x264
  let mut v10: u16; // stack - 0x263
  let mut v11: u16; // stack - 0x263
  let mut v12: u8; // stack - 0x261
  let mut v13: u8; // stack - 0x261
  let mut v14: [u8; 7]; // stack - 0x260
  let mut v15: [u8; 7]; // stack - 0x260
  let mut v16: u8; // stack - 0x259
  let mut v17: u8; // stack - 0x259
  let mut v18: i64; // d1 | stack - 0x1f0 | x8
  let mut v19: u8; // stack - 0x270 | w27
  let mut v20: [u8; 16]; // q0 | ram 0x107bc1a10 | stack - 0xd0 | x1:x0 | x8
  let mut v21: u32; // stack - 0x88 | w8
  let mut v22: u32; // ram 0x1096ec2a1 | stack - 0x1a8 | stack - 0x80 | stack - 0x88 | w8 | w9
  let mut v23: u32; // stack - 0x258 | w23
  let mut v24: [u8; 16]; // d0 | q0 | stack - 0x128 | stack - 0x130 | stack - 0x259 | stack - 0x260 | x22 | x23 | x8
  let mut v25: *mut i64; // stack - 0x178 | stack - 0x1e8 | x0
  let mut v26: [u8; 17]; // stack - 0x71
  let mut v27: u32; // stack - 0x1a8 | stack - 0x268
  let mut v28: i64; // stack - 0x140 | x0
  let mut v29: u64; // stack - 0xe8
  let mut v30: *mut [u8; 16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | x0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  let mut v31: *mut [u8; 16]; // stack - 0x188 | stack - 0x280 | stack - 0x290 | stack - 0xb0 | x26 | x9
  let mut v32: *mut [u8; 16]; // stack - 0x130 | stack - 0x198 | stack - 0x268 | stack - 0x280 | stack - 0xd0 | x24 | x26 | x8
  let mut v33: i64; // stack - 0x268 | tmp_ldxn | x8
  let mut v34: i32; // w0
  let mut v35: *mut u64; // x0 | x20
  let mut v36: *mut [u8; 16]; // stack - 0x180 | stack - 0x248 | stack - 0x268 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  let mut v37: *mut i64; // stack - 0x178 | stack - 0x1e8 | x0 | x19
  let mut v38: *mut u8; // x0 | x20
  let mut v39: *mut [u8; 16]; // stack - 0x188 | stack - 0x250 | stack - 0x260 | stack - 0x270 | stack - 0x280 | stack - 0xb0 | x0 | x20 | x21 | x28 | x9
  let mut v40: *mut [u8; 16]; // stack - 0x180 | stack - 0x240 | stack - 0x248 | stack - 0x260 | stack - 0xa8 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x20 | x22 | x23 | x24 | x26 | x27
  let mut v41: u64; // d0 | q0 | stack - 0x128 | stack - 0x250 | x0 | x23 | x24 | x26 | x8
  let mut v42: *mut (); // stack - 0xc0 | x0 | x23
  let mut v43: u64; // x8 | x9
  let mut v44: *mut [u8; 16]; // stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x188 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0xa8 | stack - 0xb0 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v45: *mut [u8; 16]; // stack - 0x180 | stack - 0x268 | stack - 0xa8 | stack - 0xc0 | x0 | x20 | x21 | x24 | x25 | x26 | x28 | x8
  let mut v46: *mut [u8; 16]; // stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x268 | stack - 0xa8 | stack - 0xb8 | stack - 0xc0 | stack - 0xc8 | x0 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x27 | x28 | x8 | x9
  let mut v47: *mut [u8; 16]; // stack - 0x250 | stack - 0x270 | x20 | x21
  let mut v48: *mut [u8; 16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xb8 | stack - 0xc8 | stack - 0xd0 | x21 | x22 | x23 | x24 | x26 | x27 | x9
  let mut v49: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x10 | x20 | x21 | x22 | x23 | x24 | x25 | x26 | x9
  let mut v50: u8; // stack - 0x264 | w25
  let mut v51: *mut *mut i64; // x1 | x25
  let mut v52: *mut [u8; 16]; // stack - 0x188 | stack - 0x198 | stack - 0x290 | x0 | x26 | x9
  let mut v53: *mut [u8; 16]; // stack - 0x128 | stack - 0x188 | stack - 0x190 | stack - 0x260 | stack - 0x290 | stack - 0xb8 | stack - 0xc8 | stack - 0xe0 | x0 | x10 | x21 | x22 | x23 | x24 | x26 | x27 | x28 | x9
  let mut v54: *mut [u8; 16]; // stack - 0x248 | stack - 0x268 | stack - 0xb0 | stack - 0xc0 | x20 | x21 | x28 | x8
  let mut v55: u64; // d1 | q0
  let mut v56: u64; // q1
  let mut v57: [u8; 16]; // q4 | stack - 0x230
  let mut v58: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x180 | stack - 0x190 | stack - 0x260 | stack - 0x288 | stack - 0xa8 | stack - 0xc8 | x10 | x20 | x21 | x22 | x24 | x26 | x9
  let mut v59: *mut [u8; 16]; // stack - 0x130 | stack - 0x188 | stack - 0x198 | stack - 0x238 | stack - 0x268 | stack - 0x280 | stack - 0xb0 | stack - 0xd0 | x0 | x24 | x26 | x8 | x9
  let mut v60: u8; // stack - 0x274 | w22 | w23 | w8
  let mut v61: u16; // stack - 0x26f
  let mut v62: u8; // stack - 0x26d | stack - 0x75 | stack - 0x7d | stack - 0x85
  let mut v63: u8; // stack - 0x19d | stack - 0x26c
  let mut v64: u16; // stack - 0x26b
  let mut v65: u8; // stack - 0x269
  let mut v66: u8; // stack - 0x1a5 | stack - 0x264
  let mut v67: u16; // stack - 0x263
  let mut v68: u8; // stack - 0x261
  let mut v69: [u8; 7]; // stack - 0x260
  let mut v70: u8; // stack - 0x259
  let mut v71: u32; // stack - 0x254 | stack - 0x75 | w8
  let mut v72: u32; // stack - 0x250 | w23
  let mut v73: u32; // stack - 0x24c | stack - 0x75 | w8
  let mut v74: *mut [u8; 16]; // d0 | ram 0x107397500 | stack - 0x248 | stack - 0x268 | x26 | x28 | x8
  let mut v75: *mut [u8; 16]; // q0 | ram 0x107397508 | stack - 0x240 | x26
  let mut v76: *mut [u8; 16]; // stack - 0x238 | x8
  let mut v77: u64; // stack - 0x230
  let mut v78: u64; // d0 | ram 0x107eb0ba0 | stack - 0x228 | x8
  let mut v79: u64; // d3 | stack - 0x220
  let mut v80: *mut u8; // q3 | stack - 0x218 | x10
  let mut v81: *mut u8; // d2 | stack - 0x210 | x8
  let mut v82: u64; // q2 | stack - 0x208
  let mut v83: u64; // stack - 0x200 | x8
  let mut v84: *mut i64; // q1 | stack - 0x1e8 | x0
  let mut v85: u64; // d0 | stack - 0x1e0
  let mut v86: u64; // q0 | stack - 0x1d8
  let mut v87: [u8; 16]; // q0 | stack - 0x1d0
  let mut v88: u64; // d2 | stack - 0x1c0
  let mut v89: u64; // q2 | stack - 0x1b8
  let mut v90: u64; // stack - 0x1b0 | x8
  let mut v91: u8; // stack - 0x1a5
  let mut v92: [u8; 3]; // ram 0x1096ec2a5 | stack - 0x1a4 | stack - 0x7c
  let mut v93: u8; // stack - 0x19d
  let mut v94: [u8; 3]; // stack - 0x19c
  let mut v95: *mut [u8; 16]; // stack - 0x128 | stack - 0x190 | stack - 0x260 | stack - 0xc8 | x21 | x22 | x24 | x9
  let mut v96: *mut [u8; 16]; // stack - 0x180 | stack - 0xa8 | stack - 0xc8 | x20 | x22 | x24 | x26
  let mut v97: u64; // stack - 0x170
  let mut v98: u64; // stack - 0x168
  let mut v99: u64; // stack - 0x138 | x1 | x8
  let mut v100: *mut [u8; 16]; // d1 | stack - 0x120 | x24
  let mut v101: u64; // q1 | stack - 0x118
  let mut v102: u64; // stack - 0x228 | stack - 0xf0 | x8
  let mut v103: *mut [u8; 16]; // stack - 0xe0 | x0
  let mut v104: u64; // stack - 0xd8 | x8
  let mut v105: *mut [u8; 16]; // stack - 0x120 | stack - 0x128 | stack - 0x130 | stack - 0x180 | stack - 0x190 | stack - 0x198 | stack - 0x260 | stack - 0x268 | stack - 0x280 | stack - 0x288 | stack - 0xa8 | stack - 0xc0 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x20 | x21 | x22 | x23 | x24 | x26 | x28 | x8 | x9
  let mut v106: *mut [u8; 16]; // stack - 0x188 | stack - 0x280 | stack - 0xb0 | x28 | x9
  let mut v107: *mut [u8; 16]; // stack - 0x180 | stack - 0xa8 | x20 | x24 | x26
  let mut v108: u8; // stack - 0x85
  let mut v109: [u8; 3]; // stack - 0x84
  let mut v110: [u8; 3]; // stack - 0x7c
  let mut v111: u32; // stack - 0x78 | w8
  let mut v112: [u8; 3]; // stack - 0x74
  let mut v113: u32; // stack - 0x1a0 | w8
  let mut v114: u32; // stack - 0x1a8 | stack - 0x80 | w8
  
  v17 = v70;
  v14 = v69;
  v12 = v68;
  v10 = v67;
  v50 = v66;
  v7 = v27;
  v53 = 0x8000000000000004 as *mut [u8; 16];
  v43 = *(*a1 as *mut u64) ^ 0x8000000000000000;
  if 0 <= (*(*a1 as *mut u64) as i64) {
    v43 = 4;
  }
  if 3 <= (v43 as i64) { // branch-flip
    if 5 <= (v43 as i64) { // branch-flip
      if v43 != 5 { // branch-flip
        v44 = &mut v21 as *mut [u8; 16];
        v54 = &mut v22 as *mut [u8; 16];
        v33 = *(&mut (*a1)[8] as *mut i64);
        v53 = &mut a1[1];
        v49 = *(*v53 as *mut *mut [u8; 16]);
        v48 = *(&mut a1[1][8] as *mut *mut [u8; 16]);
        v36 = *(a1[2] as *mut *mut [u8; 16]);
        v40 = *(&mut a1[2][8] as *mut *mut [u8; 16]);
        v39 = *(a1[3] as *mut *mut [u8; 16]);
        v45 = *(&mut a1[3][8] as *mut *mut [u8; 16]);
        if 2 <= v33 {
          v66 = ((v36 as u64) >> 0x20) as u8;
          v9 = v66;
          v68 = ((v36 as u64) >> 0x38) as u8;
          v13 = v68;
          v67 = ((v36 as u64) >> 0x28) as u16;
          v11 = v67;
          v27 = SUB84(v36,0);
          v8 = v27;
          v70 = ((v40 as u64) >> 0x38) as u8;
          v16 = v70;
          v69 = SUB87(v40,0);
          v15 = v69;
          a1 = v40;
          v27 = v7;
          v66 = v50;
          v67 = v10;
          v68 = v12;
          v69 = v14;
          if v33 != 2 { // branch-flip
            if v33 == 3 {
              v70 = v17;
              __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v23,0x107eb0f24,0x1f);
              v92 = dat_1096ec2a5;
              v22 = dat_1096ec2a1;
              a1 = ((v23 as u8) as u64) as *mut [u8; 16];
              v112 = ((v71 as u32) >> 8) as [u8; 3];
              v111._0_3_ = ((v23 as u32) >> 8) as [u8; 3];
              v111._3_1_ = v71 as u8;
              v53 = 0xfe as *mut [u8; 16];
              v60 = 0x18;
              v45 = v36;
              v46 = 0x6 as *mut [u8; 16];
              v58 = v48;
              v44 = 0x107eb0f74 as *mut [u8; 16];
              v40 = v74;
              v36 = CONCAT44(v73,v72) as *mut [u8; 16];
              v59 = v49;
              /* kuna: unstructured goto to label_103562c08 */ panic!("kuna: unstructured goto to label_103562c08");
            }
            v32 = v49;
            v95 = v48;
            v31 = v39;
            v96 = v45;
            if v40 <= (0x17 as *mut [u8; 16]) {
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v62 = 0;
              v61 = 0;
              v19 = 0;
              v67 = 0;
              v66 = 0;
              v27 = 0;
              v69 = 0;
              v68 = 0;
              memcpy(&mut v19,&mut v36[1],v40 as u64);
              v109 = SUB43(CONCAT22(v64,CONCAT11(v63,v62)) >> 8,0);
              v21 = CONCAT13(v62,CONCAT21(v61,v19));
              v47 = CONCAT26(v67,CONCAT15(v66,CONCAT41(v27,v65))) as *mut [u8; 16];
              v53 = CONCAT71(v69,v68) as *mut [u8; 16];
// label_103562458:
              v19 = 0x19;
              v33 = *(*v36 as *mut i64);
              *(*v36 as *mut i64) = v33 + -1;
              LORelease();
              v27 = v8;
              v66 = v9;
              v67 = v11;
              v68 = v13;
              v69 = v15;
              if v33 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
              }
              v36 = v47;
              v48 = v53;
              v40 = v53;
              /* kuna: unstructured goto to label_1035626c4 */ panic!("kuna: unstructured goto to label_1035626c4");
            }
            if (0xa1 as *mut [u8; 16]) <= v40 {
// label_1035626c0:
              a1 = 0x19 as *mut [u8; 16];
              v70 = v17;
// label_1035626c4:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
              v53 = v48;
              if v39 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_103562d58 */ panic!("kuna: unstructured goto to label_103562d58");
              }
              v53 = (*dat_1099fcff8)() as *mut [u8; 16];
              if v53[1][0] != 0x1 {
                /* kuna: unstructured goto to label_103562d64 */ panic!("kuna: unstructured goto to label_103562d64");
              }
              v28 = *(*v53 as *mut i64);
              v99 = *(&mut (*v53)[8] as *mut u64);
              v48 = v40;
              /* kuna: unstructured goto to label_103562700 */ panic!("kuna: unstructured goto to label_103562700");
            }
            v53 = core::ptr::null_mut__;
            v44 = v40;
            if (0x20 as *mut [u8; 16]) <= v40 {
              v44 = 0x20 as *mut [u8; 16];
            }
            loop {
              if (*v53)[v36[1] as i64] != b'\n' {
                /* kuna: unstructured goto to label_103562690 */ panic!("kuna: unstructured goto to label_103562690");
              }
              v53 = &mut (*v53)[1] as *mut [u8; 16];
              if !(v44 != v53) {
                break;
              }
            }
            v53 = v44;
// label_103562690:
            if 0x80 < ((v40 as i64 - v53 as i64) as u64) {
              /* kuna: unstructured goto to label_1035626c0 */ panic!("kuna: unstructured goto to label_1035626c0");
            }
            v44 = v39;
            v46 = v45;
            if v53 <= v40 {
              v44 = v53;
              loop {
                if v40 == v44 {
                  if (v40 as i64 - v53 as i64) + 0x20 < -(v53 as i64) + 0x20 {
                    /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                  }
                  v47 = (-(v53 as i64) + 0x107eb1670) as *mut [u8; 16];
                  a1 = 0x18 as *mut [u8; 16];
                  v53 = v40;
                  /* kuna: unstructured goto to label_103562458 */ panic!("kuna: unstructured goto to label_103562458");
                }
                v38 = *v44;
                v44 = &mut (*v44)[1] as *mut [u8; 16];
                if !(v38[v36[1] as i64] == b' ') {
                  break;
                }
              }
              /* kuna: unstructured goto to label_1035626c0 */ panic!("kuna: unstructured goto to label_1035626c0");
            }
// label_103562db4:
            v96 = v46;
            v31 = v44;
            v70 = v17;
            __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v53,v40,v40,0x1096ec6c8);
            v17 = v70;
// label_103562dc8:
            v70 = v17;
            v53 = __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(0x107eb1650,0xa0) as *mut [u8; 16];
          }
          else {
            if v48 <= (0x17 as *mut [u8; 16]) {
              v65 = 0;
              v64 = 0;
              v63 = 0;
              v62 = 0;
              v61 = 0;
              v19 = 0;
              v67 = 0;
              v66 = 0;
              v27 = 0;
              v69 = 0;
              v68 = 0;
              memcpy(&mut v19,&mut v49[1],v48 as u64);
              v110 = SUB43(CONCAT22(v64,CONCAT11(v63,v62)) >> 8,0);
              v114 = CONCAT13(v62,CONCAT21(v61,v19));
              v53 = CONCAT26(v67,CONCAT15(v66,CONCAT41(v27,v65))) as *mut [u8; 16];
              v60 = SUB81(v48,0);
              v44 = CONCAT71(v69,v68) as *mut [u8; 16];
// label_1035623d8:
              v68 = ((v49 as u64) >> 0x38) as u8;
              v67 = ((v49 as u64) >> 0x28) as u16;
              v66 = ((v49 as u64) >> 0x20) as u8;
              v27 = SUB84(v49,0);
              v70 = ((v48 as u64) >> 0x38) as u8;
              v69 = SUB87(v48,0);
              v19 = 0x19;
              v33 = *(*v49 as *mut i64);
              *(*v49 as *mut i64) = v33 + -1;
              LORelease();
              if v33 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
              }
              v48 = v44;
              v49 = v53;
// label_1035625dc:
              if v40 <= (0x17 as *mut [u8; 16]) {
                v65 = 0;
                v64 = 0;
                v63 = 0;
                v62 = 0;
                v61 = 0;
                v19 = 0;
                v67 = 0;
                v66 = 0;
                v27 = 0;
                v69 = 0;
                v68 = 0;
                memcpy(&mut v19,&mut v36[1],v40 as u64);
                v112 = (CONCAT22(v64,CONCAT11(v63,v62)) >> 8) as [u8; 3];
                v111 = CONCAT13(v62,CONCAT21(v61,v19));
                v53 = CONCAT26(v67,CONCAT15(v66,CONCAT41(v27,v65))) as *mut [u8; 16];
                v40 = CONCAT71(v69,v68) as *mut [u8; 16];
// label_103562624:
                v19 = 0x19;
                v33 = *(*v36 as *mut i64);
                *(*v36 as *mut i64) = v33 + -1;
                LORelease();
                v27 = v8;
                v66 = v9;
                v67 = v11;
                v68 = v13;
                v69 = v15;
                v70 = v16;
                if v33 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
                }
                v36 = v53;
                /* kuna: unstructured goto to label_1035628f8 */ panic!("kuna: unstructured goto to label_1035628f8");
              }
              if v40 <= (0xa0 as *mut [u8; 16]) {
                v53 = core::ptr::null_mut__;
                v44 = v40;
                if (0x20 as *mut [u8; 16]) <= v40 {
                  v44 = 0x20 as *mut [u8; 16];
                }
                loop {
                  if (*v53)[v36[1] as i64] != b'\n' {
                    /* kuna: unstructured goto to label_1035628b4 */ panic!("kuna: unstructured goto to label_1035628b4");
                  }
                  v53 = &mut (*v53)[1] as *mut [u8; 16];
                  if !(v44 != v53) {
                    break;
                  }
                }
                v53 = v44;
// label_1035628b4:
                if ((v40 as i64 - v53 as i64) as u64) <= 0x80 {
                  v17 = v70;
                  v44 = v31;
                  v46 = v96;
                  if v40 < v53 {
                    /* kuna: unstructured goto to label_103562db4 */ panic!("kuna: unstructured goto to label_103562db4");
                  }
                  v44 = v53;
                  loop {
                    if v40 == v44 {
                      if (v40 as i64 - v53 as i64) + 0x20 < -(v53 as i64) + 0x20 {
                        /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                      }
                      v53 = (-(v53 as i64) + 0x107eb1670) as *mut [u8; 16];
                      a1 = 0x18 as *mut [u8; 16];
                      /* kuna: unstructured goto to label_103562624 */ panic!("kuna: unstructured goto to label_103562624");
                    }
                    v38 = *v44;
                    v44 = &mut (*v44)[1] as *mut [u8; 16];
                    if !(v38[v36[1] as i64] == b' ') {
                      break;
                    }
                  }
                }
              }
              a1 = 0x19 as *mut [u8; 16];
// label_1035628f8:
              v92 = v110;
              v22 = v114;
              v53 = 0xfe as *mut [u8; 16];
              v46 = v48;
              v58 = v45;
              v44 = v49;
              v59 = v39;
              /* kuna: unstructured goto to label_103562c08 */ panic!("kuna: unstructured goto to label_103562c08");
            }
            if (0xa1 as *mut [u8; 16]) <= v48 {
// label_1035625d4:
              v60 = 0x19;
              v70 = v17;
              /* kuna: unstructured goto to label_1035625dc */ panic!("kuna: unstructured goto to label_1035625dc");
            }
            v53 = core::ptr::null_mut__;
            v44 = v48;
            if (0x20 as *mut [u8; 16]) <= v48 {
              v44 = 0x20 as *mut [u8; 16];
            }
            loop {
              if (*v53)[v49[1] as i64] != b'\n' {
                /* kuna: unstructured goto to label_1035625a4 */ panic!("kuna: unstructured goto to label_1035625a4");
              }
              v53 = &mut (*v53)[1] as *mut [u8; 16];
              if !(v44 != v53) {
                break;
              }
            }
            v53 = v44;
// label_1035625a4:
            if 0x80 < ((v48 as i64 - v53 as i64) as u64) {
              /* kuna: unstructured goto to label_1035625d4 */ panic!("kuna: unstructured goto to label_1035625d4");
            }
            v70 = v17;
            if v53 <= v48 {
              v44 = v53;
              loop {
                if v48 == v44 {
                  if (v48 as i64 - v53 as i64) + 0x20 < -(v53 as i64) + 0x20 {
                    /* kuna: unstructured goto to label_103562dc8 */ panic!("kuna: unstructured goto to label_103562dc8");
                  }
                  v53 = (-(v53 as i64) + 0x107eb1670) as *mut [u8; 16];
                  v60 = 0x18;
                  v44 = v48;
                  /* kuna: unstructured goto to label_1035623d8 */ panic!("kuna: unstructured goto to label_1035623d8");
                }
                v38 = *v44;
                v44 = &mut (*v44)[1] as *mut [u8; 16];
                if !(v38[v49[1] as i64] == b' ') {
                  break;
                }
              }
              /* kuna: unstructured goto to label_1035625d4 */ panic!("kuna: unstructured goto to label_1035625d4");
            }
          }
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v53,v48,v48,0x1096ec6c8);
          (*(SoftwareBreakpoint(1,0x103562df8) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        if v33 != 0 {
          v58 = *(a1[4] as *mut *mut [u8; 16]);
          v46 = *(&mut a1[4][8] as *mut *mut [u8; 16]);
          if v49 == core::ptr::null_mut__ {
            v53 = 0xff as *mut [u8; 16];
            v40 = v45;
            /* kuna: unstructured goto to label_103562c04 */ panic!("kuna: unstructured goto to label_103562c04");
          }
          v20._0_16_ = *v53;
          v105 = v36;
          v30 = v40;
          v106 = v39;
          v107 = v45;
          __RNCNvCsdNV5Aq88hmr_5agent35message_content_from_thread_contents_0B3_(&mut v19,v20);
          v53 = (v19 as u64) as *mut [u8; 16];
          v94 = SUB43(CONCAT13(v65,CONCAT21(v64,v63)) >> 8,0);
          v113 = CONCAT13(v63,CONCAT12(v62,v61));
          v60 = v27 as u8;
          v92 = SUB43(CONCAT13(v68,CONCAT21(v67,v66)) >> 8,0);
          v22 = CONCAT13(v66,v27._1_3_);
          v44 = CONCAT17(v70,v69) as *mut [u8; 16];
          v48 = CONCAT44(v71,v23) as *mut [u8; 16];
          a1 = ((v72 as u8) as u64) as *mut [u8; 16];
          v112 = ((v73 as u32) >> 8) as [u8; 3];
          v111._0_3_ = ((v72 as u32) >> 8) as [u8; 3];
          v111._3_1_ = v73 as u8;
          v59 = v76;
          v40 = v75;
          v54 = v74;
          /* kuna: unstructured goto to label_103562c04 */ panic!("kuna: unstructured goto to label_103562c04");
        }
        v24._0_16_ = *v53;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
        v45 = v36;
        v53 = v40;
        if v35 != core::ptr::null_mut__ {
          v20._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsdNV5Aq88hmr_5agent(&mut v49[1],v48);
          v65 = ((v20 as u64) >> 0x38) as u8;
          v64 = ((v20 as u64) >> 0x28) as u16;
          v63 = ((v20 as u64) >> 0x20) as u8;
          v62 = ((v20 as u64) >> 0x18) as u8;
          v61 = ((v20 as u64) >> 8) as u16;
          v19 = v20 as u8;
          v68 = 0;
          v67 = 0;
          v66 = 1;
          v27 = 0x3579090;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v35[1],0x107eb0e81,&mut v19);
          *v35 = 0x8000000000000001;
          *a0 = 1;
          a0[1] = v35 as u64;
          a0[2] = 1;
          v33 = *(*v49 as *mut i64);
          *(*v49 as *mut i64) = v33 + -1;
          LORelease();
          if v33 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v24);
          return;
        }
      }
      else {
        v45 = *(&mut (*a1)[8] as *mut *mut [u8; 16]);
        v47 = *(a1[1] as *mut *mut [u8; 16]);
        v74 = *(&mut a1[1][8] as *mut *mut [u8; 16]);
        v65 = ((v47 as u64) >> 0x38) as u8;
        v64 = ((v47 as u64) >> 0x28) as u16;
        v63 = ((v47 as u64) >> 0x20) as u8;
        v62 = ((v47 as u64) >> 0x18) as u8;
        v61 = ((v47 as u64) >> 8) as u16;
        v19 = v47 as u8;
        v68 = ((v74 as u64) >> 0x38) as u8;
        v67 = ((v74 as u64) >> 0x28) as u16;
        v66 = ((v74 as u64) >> 0x20) as u8;
        v27 = SUB84(v74,0);
        v70 = 0;
        v69 = 0;
        v71 = 0;
        v23 = 0;
        v73 = ((v47 as u64) >> 0x20) as u32;
        v72 = SUB84(v47,0);
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v18,&mut v19);
        if v18 == -1 {
          v25 = v84;
          v37 = v84;
          if dat_109a3e0f8 != 0 {
            v24._8_8_ = __RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
            v24._0_8_ = &mut v25 as i64;
            v6._8_8_ = 0;
            v6._0_8_ = v20._8_8_;
            v20._0_16_ = v6._0_16_ << 0x40;
            v76 = 0x107eb0f6f as *mut [u8; 16];
            v77 = 5;
            v80 = v24;
            v79 = 0x1093ae435;
            v65 = 0;
            v64 = 0;
            v63 = 0;
            v62 = 0;
            v61 = 0;
            v19 = 0;
            v68 = 0;
            v67 = 0;
            v66 = 1;
            v27 = 0x7eb0f6f;
            v70 = ((dat_10774e6b0 as u64) >> 0x38) as u8;
            v69 = dat_10774e6b0 as [u8; 7];
            v71 = ((dat_10774e6b8 as u64) >> 0x20) as u32;
            v23 = dat_10774e6b8 as u32;
            v73 = 1;
            v72 = 0x9350fd7;
            v74 = dat_107397500;
            v75 = dat_107397508;
            v78 = dat_107eb0ba0;
            v81 = v20;
            v82 = 0x1096ed418;
            __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(v26,&mut v19);
            v37 = v25;
          }
          *a0 = 0;
          a0[1] = 8;
          a0[2] = 0;
          if *v37 != 1 { // branch-flip
            if (*v37 == 0 && (v37[2] != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37[1],v37[2],1);
            }
          }
          else {
            v43 = v37[1] & 3;
            if 2 <= v43 - 2 && v43 != 0 {
              v33 = v37[1] - 1;
              v68 = ((v33 as u64) >> 0x38) as u8;
              v67 = ((v33 as u64) >> 0x28) as u16;
              v66 = ((v33 as u64) >> 0x20) as u8;
              v27 = v33 as u32;
              v19 = 3;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v27);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v37,0x28,8);
          if v45 == core::ptr::null_mut__ {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v45,1); // return-dupe
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
        if v35 != core::ptr::null_mut__ {
          v35[3] = v85;
          v35[4] = v86;
          *(&mut v35[5] as *mut [u8; 16]) = v87._0_16_;
          v35[7] = v88;
          v35[8] = v89;
          v35[9] = v90;
          v35[1] = v18;
          v35[2] = v84 as u64;
          *v35 = 0x8000000000000007;
          *a0 = 1;
          a0[1] = v35 as u64;
          a0[2] = 1;
          if v45 == core::ptr::null_mut__ {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,v45,1);
          return;
        }
      }
    }
    else if v43 != 3 { // branch-flip
      v47 = *(&mut a1[9][8] as *mut *mut [u8; 16]);
      v48 = *(a1[10] as *mut *mut [u8; 16]);
      v20._0_16_ = *a1;
      v105 = *(a1[1] as *mut *mut [u8; 16]);
      v49 = *(a1[3] as *mut *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut [u8; 16];
      if v36 != core::ptr::null_mut__ {
        v33 = *(*v47 as *mut i64);
        *(*v47 as *mut i64) = v33 + 1;
        if 0 <= v33 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,v20);
          v41 = *(a1[2] as *mut u64);
          v71 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 0x20) as u32;
          v23 = *(&mut a1[1][8] as *mut u64) as u32;
          v73 = ((v41 as u64) >> 0x20) as u32;
          v72 = v41 as u32;
          v74 = *(&mut a1[2][8] as *mut *mut [u8; 16]);
          v6._0_16_ = a1[2];
          v2._1_2_ = v61;
          v2[0] = v19;
          v2[3] = v62;
          v2[4] = v63;
          v2._5_2_ = v64;
          v2[7] = v65;
          v2._8_4_ = v27;
          v2[0xc] = v66;
          v2._13_2_ = v67;
          v2[0xf] = v68;
          v3[7] = v70;
          v3._0_7_ = v69;
          v3._8_4_ = v23;
          v3._12_4_ = v71;
          v83 = *(a1[9] as *mut u64);
          v79 = *(a1[7] as *mut u64);
          v80 = *(&mut a1[7][8] as *mut *mut u8);
          v81 = *(a1[8] as *mut *mut u8);
          v82 = *(&mut a1[8][8] as *mut u64);
          *(v36[5] as *mut u64) = v79;
          *(&mut v36[5][8] as *mut *mut u8) = v80;
          *(v36[6] as *mut *mut u8) = v81;
          *(&mut v36[6][8] as *mut u64) = v82;
          v1._0_16_ = a1[5];
          v57 = a1[6];
          v76 = SUB168(v1._0_16_,8);
          v75 = SUB168(v1._0_16_,0);
          v78 = SUB168(v57,8);
          v77 = SUB168(v57,0);
          v36[3] = v1._0_16_;
          v36[4] = v57;
          v36[1] = v3._0_16_;
          v36[2] = v6._0_16_;
          *v36 = v2._0_16_;
          *(v36[7] as *mut u64) = v83;
          *(&mut v36[7][8] as *mut *mut [u8; 16]) = v47;
          *(v36[8] as *mut *mut [u8; 16]) = v48;
          v65 = 0;
          v64 = 0;
          v63 = 0;
          v62 = 0;
          v61 = 0;
          v19 = 1;
          v68 = ((v36 as u64) >> 0x38) as u8;
          v67 = ((v36 as u64) >> 0x28) as u16;
          v66 = ((v36 as u64) >> 0x20) as u8;
          v27 = SUB84(v36,0);
          v70 = 0;
          v69 = 1;
          if v49 != 0xffffffffffffffff as *mut [u8; 16] { // branch-flip
            v38 = *(&mut a1[3][8] as *mut *mut u8);
            v41 = *(a1[4] as *mut u64);
            v50 = a1[4][8];
          }
          else {
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20,8) as *mut u8;
            v40 = v53;
            if v38 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103562d4c */ panic!("kuna: unstructured goto to label_103562d4c");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1b,1) as *mut u64;
            if v35 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1b);
// label_103562e04:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4);
// label_103562e10:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10);
// label_103562e1c:
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,2);
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            *v35 = dat_107eb0f54;
            v35[1] = CONCAT53(dat_107eb0f5f,dat_107eb0f5c);
            v1._5_11_ = dat_107eb0f64;
            v1._0_5_ = dat_107eb0f5f;
            *((v35 as i64 + 0xb) as *mut [u8; 16]) = v1._0_16_;
            *v38 = 0;
            *(&mut v38[8] as *mut u64) = 0x1b;
            *(&mut v38[0x10] as *mut *mut u64) = v35;
            *(&mut v38[0x18] as *mut u64) = 0x1b;
            v50 = 1;
            v41 = 1;
            v49 = 0x1 as *mut [u8; 16];
          }
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsdNV5Aq88hmr_5agent14MessageContentE8grow_oneBO_(&mut v19);
          v33 = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27)));
          *((v33 + 0x88) as *mut u64) = 0x8000000000000004;
          v55 = *(&mut (*a1)[8] as *mut u64);
          *((v33 + 0x90) as *mut u64) = *(*a1 as *mut u64);
          *((v33 + 0x98) as *mut u64) = v55;
          *((v33 + 0xa0) as *mut u64) = *(a1[1] as *mut u64);
          *((v33 + 0xa8) as *mut *mut [u8; 16]) = v49;
          *((v33 + 0xb0) as *mut *mut u8) = v38;
          *((v33 + 0xb8) as *mut u64) = v41;
          *((v33 + 0xc0) as *mut *mut [u8; 16]) = v47;
          *((v33 + 200) as *mut *mut [u8; 16]) = v48;
          *((v33 + 0xd0) as *mut u8) = v50;
          a0[2] = 2;
          *a0 = CONCAT17(v65,CONCAT25(v64,CONCAT14(v63,CONCAT13(v62,CONCAT21(v61,v19)))));
          a0[1] = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27)));
          return;
        }
        (*(SoftwareBreakpoint(1,0x103562df8) as *mut *const ()))();
        return;
      }
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        v41 = *(a1[1] as *mut u64);
        v35[1] = *(&mut (*a1)[8] as *mut u64);
        v35[2] = v41;
        v35[3] = *(&mut a1[1][8] as *mut u64);
        v41 = *(&mut a1[2][8] as *mut u64);
        v35[4] = *(a1[2] as *mut u64);
        v35[5] = v41;
        v35[6] = *(a1[3] as *mut u64);
        v41 = 0x8000000000000006;
        /* kuna: unstructured goto to label_103562000 */ panic!("kuna: unstructured goto to label_103562000");
      }
    }
  }
  else if v43 != 0 { // branch-flip
    if v43 != 1 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        v41 = *(a1[1] as *mut u64);
        *((v35 as i64 + 9) as *mut u64) = *(&mut (*a1)[8] as *mut u64);
        *((v35 as i64 + 0x11) as *mut u64) = v41;
        *((v35 as i64 + 0x19) as *mut u32) = *(&mut a1[1][8] as *mut u32);
        *v35 = 0x8000000000000003;
        *(&mut v35[1] as *mut u8) = 0;
        /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
      }
    }
    else {
      v45 = *(&mut (*a1)[8] as *mut *mut [u8; 16]);
      v47 = *(a1[1] as *mut *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
      if v35 != core::ptr::null_mut__ {
        *v35 = 0x8000000000000002;
        v35[1] = v45 as u64;
        v35[2] = v47 as u64;
        /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
      }
    }
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
    if v35 != core::ptr::null_mut__ {
      v41 = *(a1[1] as *mut u64);
      v35[1] = *(&mut (*a1)[8] as *mut u64);
      v35[2] = v41;
      v35[3] = *(&mut a1[1][8] as *mut u64);
      v41 = 0x8000000000000000;
// label_103562000:
      *v35 = v41;
      /* kuna: unstructured goto to label_103562c84 */ panic!("kuna: unstructured goto to label_103562c84");
    }
  }
  loop {
    v36 = v45;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x88);
    v40 = v53;
// label_103562d4c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x20);
    v53 = v48;
// label_103562d58:
    v39 = v47;
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
// label_103562d64:
    v6._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v99 = SUB168(v6._0_16_,8);
    v28 = SUB168(v6._0_16_,0);
    *(&mut (*v53)[8] as *mut u64) = v99;
    v53[1][0] = 1;
    v48 = v40;
// label_103562700:
    *(*v53 as *mut i64) = v28 + 1;
    v6._0_16_ = dat_1096ec218;
    v25 = core::ptr::null_mut__;
    v97 = 8;
    *(&mut v54[4][8] as *mut [u8; 16]) = dat_1096ec208;
    *(&mut v54[5][8] as *mut [u8; 16]) = v6._0_16_;
    v98 = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut [u8; 16];
    if v40 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e04 */ panic!("kuna: unstructured goto to label_103562e04");
    }
    *(*v40 as *mut u32) = 0x65707974;
    v29 = 4;
    v103 = v40;
    v104 = 4;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut [u8; 16];
    if v40 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e10 */ panic!("kuna: unstructured goto to label_103562e10");
    }
    v51 = &mut v25;
    *(&mut (*v40)[8] as *mut u16) = 0x6e6f;
    *(*v40 as *mut u64) = dat_107eb0f7a;
    v20._0_16_ = dat_107bc1a10;
    v105 = v40;
    v30 = 0xa as *mut [u8; 16];
    v41 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v54[0xc];
    v100 = v104 as *mut [u8; 16];
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v41,v24,v20);
    v24._0_8_ = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27)));
    v24[0xf] = v70;
    v24._8_7_ = v69;
    v100 = CONCAT44(v71,v23) as *mut [u8; 16];
    v101 = CONCAT44(v73,v72);
    v4._8_8_ = v75 as u64;
    v4._0_8_ = v74 as u64;
    v5._8_8_ = v77;
    v5._0_8_ = v76 as u64;
    v102 = v78;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(2,1) as *mut [u8; 16];
    if v40 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562e1c */ panic!("kuna: unstructured goto to label_103562e1c");
    }
    v44 = v95;
    v52 = v32;
    *(*v40 as *mut u16) = 0x6469;
    v29 = 2;
    v103 = v40;
    v104 = 2;
    v60 = SUB81(a1,0);
    if v32 != core::ptr::null_mut__ {
      __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCsdNV5Aq88hmr_5agent(&mut v19,v95,0,1,1);
      a1 = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27))) as *mut [u8; 16];
      if v19 & 1 == 0 {
        v49 = CONCAT17(v70,v69) as *mut [u8; 16];
        if v44 != core::ptr::null_mut__ {
          memcpy(v49,&mut v52[1],v44 as u64);
        }
        v20._0_8_ = 0x8000000000000003;
        v53 = v44;
        /* kuna: unstructured goto to label_103562928 */ panic!("kuna: unstructured goto to label_103562928");
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,CONCAT17(v70,v69));
// label_103562d84:
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,v26,0x1096ec2f0,0x1096ec3d0);
// label_103562da8:
      v53 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v52,v51) as *mut [u8; 16];
      v48 = v44;
      v40 = v48;
      v17 = v70;
      v44 = v31;
      v46 = v96;
      /* kuna: unstructured goto to label_103562db4 */ panic!("kuna: unstructured goto to label_103562db4");
    }
    v20._0_8_ = 0x8000000000000000;
// label_103562928:
    v20._8_8_ = a1 as u64;
    v105 = v49;
    v30 = v53;
    v41 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v54[0xc];
    v100 = v104 as *mut [u8; 16];
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v41,v24,v20);
    v24._0_8_ = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27)));
    v24[0xf] = v70;
    v24._8_7_ = v69;
    v100 = CONCAT44(v71,v23) as *mut [u8; 16];
    v101 = CONCAT44(v73,v72);
    v4._8_8_ = v75 as u64;
    v4._0_8_ = v74 as u64;
    v5._8_8_ = v77;
    v5._0_8_ = v76 as u64;
    v102 = v78;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11,1) as *mut [u8; 16];
    if v53 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x11);
    }
    v40 = v96;
    v53[1][0] = 0x74;
    *v53 = dat_107eb0f43;
    v29 = 0x11;
    v103 = v53;
    v104 = 0x11;
    if 0 <= (v96 as i64) {
      /* kuna: unstructured goto to label_1035629e8 */ panic!("kuna: unstructured goto to label_1035629e8");
    }
    v41 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v41,v40);
// label_1035629e8:
      v53 = v31;
      if v40 == core::ptr::null_mut__ {
        v42 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_103562a20 */ panic!("kuna: unstructured goto to label_103562a20");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v41 = 1;
      v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,1) as *mut ();
      if !(v42 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v42,&mut v53[1],v40 as u64);
// label_103562a20:
    v20._8_8_ = v40 as u64;
    v20._0_8_ = 0x8000000000000003;
    v30 = v40;
    v105 = v42;
    v41 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v28,&mut v29);
    v24._0_16_ = v54[0xc];
    v100 = v104 as *mut [u8; 16];
    v44 = &mut v24;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(&mut v19,&mut v25,v41,v24,v20);
    v24._0_8_ = CONCAT17(v68,CONCAT25(v67,CONCAT14(v66,v27)));
    v24[0xf] = v70;
    v24._8_7_ = v69;
    v100 = CONCAT44(v71,v23) as *mut [u8; 16];
    v101 = CONCAT44(v73,v72);
    v4._8_8_ = v75 as u64;
    v4._0_8_ = v74 as u64;
    v5._8_8_ = v77;
    v5._0_8_ = v76 as u64;
    v102 = v78;
    if v24._0_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v24);
    }
    v41 = *(&mut v54[5][8] as *mut u64);
    v55 = *(v54[6] as *mut u64);
    v56 = *(&mut v54[6][8] as *mut u64);
    *(v39[2] as *mut u64) = *(v54[5] as *mut u64);
    *(&mut v39[2][8] as *mut u64) = v41;
    *(v39[3] as *mut u64) = v55;
    *(&mut v39[3][8] as *mut u64) = v56;
    *(v39[4] as *mut u64) = v99;
    v41 = *(v54[4] as *mut u64);
    v55 = *(&mut v54[4][8] as *mut u64);
    *v39 = v54[3];
    *(v39[1] as *mut u64) = v41;
    *(&mut v39[1][8] as *mut u64) = v55;
    v70 = ((v39 as u64) >> 0x38) as u8;
    v69 = SUB87(v39,0);
    v71 = 0;
    v23 = 1;
    v68 = SUB161(dat_107e08d20,0xf);
    v67 = SUB162(dat_107e08d20,0xd);
    v66 = SUB161(dat_107e08d20,0xc);
    v27 = SUB164(dat_107e08d20,8);
    v65 = SUB161(dat_107e08d20,7);
    v64 = SUB162(dat_107e08d20,5);
    v63 = SUB161(dat_107e08d20,4);
    v62 = SUB161(dat_107e08d20,3);
    v61 = SUB162(dat_107e08d20,1);
    v19 = SUB161(dat_107e08d20,0);
    v24._0_16_ = ZEXT816(1) << 0x40;
    v100 = core::ptr::null_mut__;
    v105 = 0x60000020 as *mut [u8; 16];
    v20._8_8_ = 0x1096ec3a0;
    v20._0_8_ = v44 as u64;
    v34 = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v19,v20);
    v58 = v100;
    v52 = v53;
    if v34 != 0 {
      /* kuna: unstructured goto to label_103562d84 */ panic!("kuna: unstructured goto to label_103562d84");
    }
    v44 = v24._0_8_ as *mut [u8; 16];
    v41 = v24._8_8_;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v30,0x107eb0f24,0x1f);
    v6._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v58);
    v51 = SUB168(v6._0_16_,8);
    v52 = SUB168(v6._0_16_,0);
    if v51 != core::ptr::null_mut__ { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v51,v52) as *mut [u8; 16];
    }
    else {
      v59 = v52;
    }
    if v59 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103562da8 */ panic!("kuna: unstructured goto to label_103562da8");
    }
    *(*v59 as *mut u64) = 1;
    *(&mut (*v59)[8] as *mut u64) = 1;
    memcpy(&mut v59[1],v41 as *mut (),v58 as u64);
    if v44 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,v44,1);
    }
    v40 = v107;
    v39 = v106;
    v22 = v21;
    *(&mut (*v54)[3] as *mut u32) = CONCAT31(v109,v108);
    a1 = (v30 as u64 & 0xff) as *mut [u8; 16];
    v112 = ((v30 as u64) >> 0x28) as [u8; 3];
    v111._0_3_ = *(&mut v54[0xf][1] as *mut u32) as [u8; 3];
    v111._3_1_ = ((v30 as u64) >> 0x20) as u8;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v19);
    v33 = *(*v53 as *mut i64);
    *(*v53 as *mut i64) = v33 + -1;
    LORelease();
    if v33 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v31);
    }
    if v32 != core::ptr::null_mut__ {
      v33 = *(*v32 as *mut i64);
      *(*v32 as *mut i64) = v33 + -1;
      LORelease();
      if v33 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v32);
      }
    }
    v53 = 0xfe as *mut [u8; 16];
    v46 = v36;
    v44 = v36;
    v54 = v39;
// label_103562c04:
    v45 = v46;
    v46 = v48;
    v36 = v54;
// label_103562c08:
    v47 = &mut v21 as *mut [u8; 16];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x88,8) as *mut u64;
    v48 = v46;
    v49 = v58;
    v54 = v36;
    if !(v35 == core::ptr::null_mut__) {
      break;
    }
  }
  *((v35 as i64 + 9) as *mut u32) = v113;
  *((v35 as i64 + 0xc) as *mut u32) = CONCAT31(v94,v93);
  *(&mut v35[2] as *mut u8) = v60;
  *((v35 as i64 + 0x11) as *mut u32) = v22;
  *((v35 as i64 + 0x14) as *mut u32) = CONCAT31(v92,v91);
  v35[3] = v44 as u64;
  v35[4] = v46 as u64;
  *(&mut v35[5] as *mut u8) = a1 as u8;
  *((v35 as i64 + 0x29) as *mut u32) = v111;
  *((v35 as i64 + 0x2c) as *mut u32) = CONCAT31(v112,v111._3_1_);
  v35[6] = v36 as u64;
  v35[7] = v40 as u64;
  *v35 = 0x8000000000000008;
  *(&mut v35[1] as *mut u8) = v53 as u8;
  v35[8] = v59 as u64;
  v35[9] = v58 as u64;
  v35[10] = v45 as u64;
// label_103562c84:
  *a0 = 1;
  a0[1] = v35 as u64;
  a0[2] = 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103562e34; symbol: __RNvCsdNV5Aq88hmr_5agent36replace_images_in_compaction_request
// Demangled: agent::replace_images_in_compaction_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent36replace_images_in_compaction_request(mut a0: *mut ()) -> i64
{
  let mut v1: [u8; 16]; // q0 | ram 0x107eb0f84 | ram 0x107eb0f8c
  let mut v2: [u8; 16]; // q3 | ram 0x107eb0fa4 | ram 0x107eb0fac | x1:x0
  let mut v3: [u8; 16]; // q0 | ram 0x107eb0fb4 | ram 0x107eb0fbc
  let mut v4: [u8; 16]; // q1 | ram 0x107eb0fc4 | ram 0x107eb0fcc
  let mut v5: *mut u64; // x0 | x20 | x22
  let mut v6: [u8; 16]; // q0 | ram 0x107d9c400 | stack - 0x80
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut [u8; 16]; // x0 | x21
  let mut v9: *mut u64; // x0 | x26
  let mut v10: u64; // x1
  let mut v11: i64; // stack - 0x90 | x8
  let mut v12: i64; // x8
  let mut v13: i64; // stack - 0x88 | x9
  let mut v14: u64; // x1 | x2 | x8 | x9
  let mut v15: i64; // x19
  let mut v16: i64; // x1 | x21
  let mut v17: *mut u64; // x0 | x22
  let mut v18: *mut [u8; 16]; // x23
  let mut v19: *mut [u8; 16]; // x20 | x23
  let mut v20: *mut [u8; 16]; // x23
  let mut v21: i64; // x24
  let mut v22: i64; // x25
  let mut v23: *mut u64; // x0 | x26
  
  v6 = dat_107d9c400;
  v13 = *((a0 as i64 + 0x28) as *mut i64);
  v14 = *((a0 as i64 + 0x30) as *mut u64);
  if v14 != 0 { // branch-flip
    v10 = v14 - (*((v13 + v14 * 0x28 + -7) as *mut u8) == b'\0');
    if v14 < v10 {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v10,v14,0x1096ec1d8);
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v10 = 0;
  }
  v15 = 0;
  if v10 != 0 {
    v11 = v13 + v10 * 0x28;
    loop {
      v12 = *((v13 + 0x10) as *mut i64);
      if v12 != 0 {
        v18 = *((v13 + 8) as *mut *mut [u8; 16]);
        v19 = v18;
        loop {
          v20 = &mut v19[10];
          v14 = *(*v19 as *mut u64) ^ 0x8000000000000000;
          if 0 <= (*(*v19 as *mut u64) as i64) {
            v14 = 4;
          }
          if 1 << (v14 & 0x3f) & 0x57 == 0 {
            if v14 != 3 { // branch-flip
              if *(&mut v19[1][8] as *mut i64) != 0 {
                v22 = *(v19[1] as *mut i64);
                v21 = *(&mut v19[1][8] as *mut i64) * 0x18;
                v23 = (v22 + 8) as *mut u64;
                loop {
                  if *(&mut v23[-1] as *mut u8) != 0xff {
                    v2._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0x61);
                    v16 = SUB168(v2._0_16_,8);
                    v17 = SUB168(v2._0_16_,0);
                    v5 = v17;
                    if v16 != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                      v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,v17) as *mut u64;
                    }
                    if v5 == core::ptr::null_mut__ {
                      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v16);
                      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
                    }
                    *v5 = 1;
                    v5[1] = 1;
                    v5[2] = dat_107eb0f84;
                    v5[3] = dat_107eb0f8c;
                    v4._8_8_ = dat_107eb0fcc;
                    v4._0_8_ = dat_107eb0fc4;
                    *(&mut v5[10] as *mut [u8; 16]) = v4._0_16_;
                    v5[0xc] = dat_107eb0fd4;
                    v5[0xd] = dat_107eb0fdc;
                    v2._8_8_ = dat_107eb0fac;
                    v2._0_8_ = dat_107eb0fa4;
                    v3._8_8_ = dat_107eb0fbc;
                    v3._0_8_ = dat_107eb0fb4;
                    *(&mut v5[6] as *mut [u8; 16]) = v2._0_16_;
                    *(&mut v5[8] as *mut [u8; 16]) = v3._0_16_;
                    *(&mut v5[0xe] as *mut u8) = 0x5d;
                    *(&mut v5[4] as *mut [u8; 16]) = dat_107eb0f94;
                    if *(&mut v23[-1] as *mut u8) != 0xff { // branch-flip
                      if 0x19 <= *(&mut v23[-1] as *mut u8) {
                        v7 = *(*v23 as *mut i64);
                        *(*v23 as *mut i64) = v7 + -1;
                        LORelease();
                        v9 = v23;
                        if v7 == 1 {
                          /* kuna: unstructured goto to label_103562f8c */ panic!("kuna: unstructured goto to label_103562f8c");
                        }
                      }
                    }
                    else {
                      v7 = *(*v23 as *mut i64);
                      *(*v23 as *mut i64) = v7 + -1;
                      LORelease();
                      if v7 == 1 {
                        v9 = (v22 + 8) as *mut u64;
// label_103562f8c:
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v9);
                      }
                    }
                    *(&mut v23[-1] as *mut u8) = 0xff;
                    v15 += 1;
                    *v23 = v5 as u64;
                    v23[1] = 0x61;
                  }
                  v22 += 0x18;
                  v23 = &mut v23[3];
                  v21 -= 0x18;
                  if !(v21 != 0) {
                    break;
                  }
                }
              }
            }
            else {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x61,1) as *mut [u8; 16];
              if v8 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x61);
              }
              v8[6][0] = 0x5d;
              *(v8[2] as *mut u64) = dat_107eb0fa4;
              *(&mut v8[2][8] as *mut u64) = dat_107eb0fac;
              *(v8[3] as *mut u64) = dat_107eb0fb4;
              *(&mut v8[3][8] as *mut u64) = dat_107eb0fbc;
              *(v8[4] as *mut u64) = dat_107eb0fc4;
              *(&mut v8[4][8] as *mut u64) = dat_107eb0fcc;
              *(v8[5] as *mut u64) = dat_107eb0fd4;
              *(&mut v8[5][8] as *mut u64) = dat_107eb0fdc;
              v1._8_8_ = dat_107eb0f8c;
              v1._0_8_ = dat_107eb0f84;
              *v8 = v1._0_16_;
              v8[1] = dat_107eb0f94;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v19);
              *v19 = v6;
              v15 += 1;
              *(v19[1] as *mut *mut [u8; 16]) = v8;
              *(&mut v19[1][8] as *mut u64) = 0x61;
            }
          }
          v19 = v20;
          if !(v20 != &mut v18[v12 * 10]) {
            break;
          }
        }
      }
      v13 += 0x28;
      if !(v13 != v11) {
        break;
      }
    }
  }
  return v15;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035630d0; symbol: __RNvCsdNV5Aq88hmr_5agent37normalized_provider_rejection_message
// Demangled: agent::normalized_provider_rejection_message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent37normalized_provider_rejection_message(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // stack - 0x100
  let mut v2: i64; // stack - 0xb8 | x8
  let mut v3: u64; // stack - 0x50 | stack - 0x70 | x1 | x20
  let mut v4: [u64; 4]; // stack - 0x48 | stack - 0x50 | stack - 0x68 | stack - 0x70 | x1 | x2 | x20 | x21 | x8
  let mut v5: i64; // x0
  let mut v6: *mut i64; // x0
  let mut v7: *mut (); // x0 | x21
  let mut v8: u64; // x9
  let mut v9: *mut (); // x22
  let mut v10: u64; // x23
  let mut v11: [u8; 16]; // q0 | stack - 0xa8 | stack - 0xf0
  let mut v12: u64; // d0 | stack - 0x98 | stack - 0xe0
  let mut v13: u64; // q0 | stack - 0x90 | stack - 0xd8
  let mut v14: u64; // d1 | stack - 0x88 | stack - 0xd0
  let mut v15: u64; // q1 | stack - 0x80 | stack - 0xc8
  let mut v16: u64; // stack - 0x78 | stack - 0xc0 | x8
  let mut v17: *mut i64; // stack - 0xb0 | x0 | x22
  let mut v18: [u8; 16]; // q0 | stack - 0xa8
  let mut v19: u64; // d0 | stack - 0x98
  let mut v20: u64; // q0 | stack - 0x90
  let mut v21: u64; // d1 | stack - 0x88
  let mut v22: u64; // q1 | stack - 0x80
  let mut v23: u64; // stack - 0x78 | x8
  let mut v24: u64; // stack - 0x48 | stack - 0x68 | x2 | x21
  
  v4[1] = 0;
  v4[2] = 0;
  v3 = a1;
  v4[0] = a2;
  v4[3] = a1;
  v24 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
  if v2 != -1 {
    v12 = v19;
    v13 = v20;
    v14 = v21;
    v15 = v22;
    v16 = v23;
    v11._0_16_ = v18._0_16_;
    v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1);
    if ((((v5 == 0 || (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v5) as *mut i64, v6 == core::ptr::null_mut__)) && (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v1) as *mut i64, v6 == core::ptr::null_mut__)) || (*v6 != -0x7ffffffffffffffd)) && ((((v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1), v5 == 0 || (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v5) as *mut i64, v6 == core::ptr::null_mut__)) && (v6 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v1) as *mut i64, v6 == core::ptr::null_mut__)) || (*v6 != -0x7ffffffffffffffd)))) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
      /* kuna: unstructured goto to label_1035632bc */ panic!("kuna: unstructured goto to label_1035632bc");
    }
    a1 = v6[3];
    if 0 <= (a1 as i64) { // branch-flip
      if a1 == 0 {
        v7 = 0x1 as *mut ();
// label_1035632e4:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
        *a0 = a1;
        a0[1] = v7 as u64;
        a0[2] = a1;
        return;
      }
      v9 = v6[2] as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1) as *mut ();
      if v7 != core::ptr::null_mut__ {
        memcpy(v7,v9,a1);
        /* kuna: unstructured goto to label_1035632e4 */ panic!("kuna: unstructured goto to label_1035632e4");
      }
    }
    else {
      v10 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a1);
  }
  if *v17 != 1 { // branch-flip
    if (*v17 == 0 && (v17[2] != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],v17[2],1);
    }
  }
  else {
    v8 = v17[1] & 3;
    if 2 <= v8 - 2 && v8 != 0 {
      v4[0] = v17[1] - 1;
      v3 = CONCAT71(v3._1_7_,3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v4);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x28,8);
// label_1035632bc:
  a0[1] = a1;
  a0[2] = a2;
  *a0 = 0xffffffffffffffff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10356330c; symbol: __RNvMCsdNV5Aq88hmr_5agentNtB2_12AgentMessage20from_thread_messages
// Demangled: <agent::AgentMessage>::from_thread_messages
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

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103563914; symbol: __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest11with_thread
// Demangled: <agent::PreparedAgentRequest>::with_thread
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest11with_thread(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x18c | stack - 0x190 | stack - 0x198 | stack - 0x90
  let mut v2: *mut u8; // stack - 0x1a0 | stack - 0x298 | x20
  let mut v3: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90
  let mut v4: *mut u8; // stack - 0x1a0 | x20 | x8 | x9
  let mut v5: *mut u8; // stack - 0x538 | x8
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x178 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x90
  let mut v7: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90 | x1 | x8
  let mut v8: u8; // stack - 0x51
  let mut v9: u64; // stack - 0x530
  let mut v10: u64; // stack - 0x528
  let mut v11: u64; // stack - 0x1e0 | stack - 0x4a8 | stack - 0x80 | x8
  let mut v12: i64; // stack - 0x318 | x8
  let mut v13: *mut u8; // stack - 0x1a0 | stack - 0x298 | x1 | x20
  let mut v14: u64; // d0 | stack - 0x290 | stack - 0x90
  let mut v15: u64; // q0 | stack - 0x288 | stack - 0x88
  let mut v16: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x4b8 | stack - 0x90
  let mut v17: u64; // stack - 0x1e0 | stack - 0x4a8 | stack - 0x80 | x8
  let mut v18: [u8; 16]; // d1 | q1 | stack - 0x168 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x78 | stack - 0x80 | x8
  let mut v19: [u8; 16]; // q0 | stack - 0x158 | stack - 0x1b0 | stack - 0x70
  let mut v20: i64; // stack - 0x198 | x8
  let mut v21: u32; // stack - 0x190
  let mut v22: u32; // stack - 0x18c
  let mut v23: u64; // stack - 0x188
  let mut v24: u64; // stack - 0x180
  let mut v25: u64; // d0 | stack - 0x178 | stack - 0x1d0
  let mut v26: u64; // q0 | stack - 0x170 | stack - 0x1c8
  let mut v27: [u8; 16]; // q1 | stack - 0x168
  let mut v28: [u8; 16]; // q0 | stack - 0x158
  let mut v29: u64; // d1 | stack - 0x1c0 | stack - 0x80 | x8
  let mut v30: u64; // q1 | stack - 0x1b8 | stack - 0x78
  let mut v31: [u8; 16]; // q0 | stack - 0x70
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v4,a2);
  v1._0_16_ = ZEXT816(1) << 0x40;
  v29 = 0;
  v5 = v1;
  v9 = 0x1096ec3a0;
  v10 = 0x60000020;
  if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v4,&mut v5) == 0 {
    v6._0_16_ = v1._0_16_;
    v18._0_8_ = v29;
    __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id(&mut v5,a1,v6);
    __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v4,a2);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v1,a2);
    if v4 != 0xffffffffffffffff as *mut u8 { // branch-flip
      v6._8_8_ = v26;
      v6._0_8_ = v25;
      v18._0_16_ = v27._0_16_;
      v19._0_16_ = v28._0_16_;
      if v4 == 0x3 as *mut u8 {
        (**((v20 + 0x20) as *mut *mut *const ()))(v24,CONCAT44(v22,v21),v23);
      }
    }
    else {
      v6._0_16_ = v1._0_16_;
      v18._8_8_ = v30;
      v18._0_8_ = v29;
      v19._0_16_ = v31._0_16_;
    }
    v1._0_16_ = ZEXT816(1) << 0x40;
    v29 = 0;
    v21 = 0x60000020;
    v22 = 0;
    v4 = v1;
    v20 = 0x1096ec3a0;
    if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v6,&mut v4) == 0 {
      v16._0_16_ = v1._0_16_;
      v17 = v29;
      if (v7._0_8_ != -1 && (v7._0_8_ != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
      }
      v7._0_16_ = v16._0_16_;
      v3 = v7._0_16_;
      v11 = v17;
      if v12 != 2 {
        v7._0_8_ = SUB168(v16._0_16_,0);
        if v7._0_8_ != -1 { // branch-flip
          v7._0_16_ = v3;
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v7);
          v1._8_4_ = v21;
          v1._0_8_ = v20;
          v1._12_4_ = v22;
          v2 = v4;
        }
        else {
          v2 = 0xffffffffffffffff as *mut u8;
        }
        if (v13 != 0xffffffffffffffff as *mut u8 && (v13 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v13,1);
        }
        v14 = v1._0_8_;
        v15 = v1._8_8_;
        v13 = v2;
      }
      memcpy(a0,&mut v5,0x348);
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,&mut v8,0x1096ec2f0,0x1096ec3d0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103563b48; symbol: __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id
// Demangled: <agent::PreparedAgentRequest>::with_thread_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id(mut a0: *mut (), mut a1: *mut (), mut a2: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x50
  let mut v2: i64; // x1
  let mut v3: u64; // stack - 0x40 | x8
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a2);
  v2 = *((a1 as i64 + 0x68) as *mut i64);
  if v2 != -1 && v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x70) as *mut u64),v2,1);
  }
  *((a1 as i64 + 0x68) as *mut i64) = v1._0_8_;
  *((a1 as i64 + 0x70) as *mut u64) = v1._8_8_;
  *((a1 as i64 + 0x78) as *mut u64) = v3;
  if *((a1 as i64 + 0x220) as *mut i64) == 2 {
    memcpy(a0,a1,0x348);
    if *(*a2 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),*(*a2 as *mut i64),1); // tail-call
      return;
    }
    return;
  }
  v1._0_16_ = *a2;
  v3 = *(a2[1] as *mut u64);
  v2 = *((a1 as i64 + 0x288) as *mut i64);
  if (v2 != -1 && (v2 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x290) as *mut u64),v2,1);
  }
  *((a1 as i64 + 0x288) as *mut u64) = v1._0_8_;
  *((a1 as i64 + 0x290) as *mut u64) = v1._8_8_;
  *((a1 as i64 + 0x298) as *mut u64) = v3;
  memcpy(a0,a1,0x348); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103563c58; symbol: __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest27into_language_model_request
// Demangled: <agent::PreparedAgentRequest>::into_language_model_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest27into_language_model_request(mut a0: *mut [u8; 16], mut a1: *mut [u8; 16])
{
  let mut v1: i64; // tmp_ldxn | x1 | x20 | x21 | x8
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut i64; // x8
  let mut v4: *mut i64; // x0 | x20
  let mut v5: *mut u64; // x21
  let mut v6: u64; // q0
  let mut v7: u64; // d1
  let mut v8: [u8; 16]; // q1
  let mut v9: u64; // q1
  
  v6 = *(&mut a1[10][8] as *mut u64);
  v7 = *(a1[0xb] as *mut u64);
  v9 = *(&mut a1[0xb][8] as *mut u64);
  *(a0[10] as *mut u64) = *(a1[10] as *mut u64);
  *(&mut a0[10][8] as *mut u64) = v6;
  *(a0[0xb] as *mut u64) = v7;
  *(&mut a0[0xb][8] as *mut u64) = v9;
  v6 = *(&mut a1[0xc][8] as *mut u64);
  *(a0[0xc] as *mut u64) = *(a1[0xc] as *mut u64);
  *(&mut a0[0xc][8] as *mut u64) = v6;
  *(a0[0xd] as *mut u64) = *(a1[0xd] as *mut u64);
  v6 = *(&mut a1[6][8] as *mut u64);
  v7 = *(a1[7] as *mut u64);
  v9 = *(&mut a1[7][8] as *mut u64);
  *(a0[6] as *mut u64) = *(a1[6] as *mut u64);
  *(&mut a0[6][8] as *mut u64) = v6;
  *(a0[7] as *mut u64) = v7;
  *(&mut a0[7][8] as *mut u64) = v9;
  v6 = *(&mut a1[8][8] as *mut u64);
  v7 = *(a1[9] as *mut u64);
  v9 = *(&mut a1[9][8] as *mut u64);
  *(a0[8] as *mut u64) = *(a1[8] as *mut u64);
  *(&mut a0[8][8] as *mut u64) = v6;
  *(a0[9] as *mut u64) = v7;
  *(&mut a0[9][8] as *mut u64) = v9;
  v6 = *(&mut a1[2][8] as *mut u64);
  v7 = *(a1[3] as *mut u64);
  v9 = *(&mut a1[3][8] as *mut u64);
  *(a0[2] as *mut u64) = *(a1[2] as *mut u64);
  *(&mut a0[2][8] as *mut u64) = v6;
  *(a0[3] as *mut u64) = v7;
  *(&mut a0[3][8] as *mut u64) = v9;
  v6 = *(&mut a1[4][8] as *mut u64);
  v7 = *(a1[5] as *mut u64);
  v9 = *(&mut a1[5][8] as *mut u64);
  *(a0[4] as *mut u64) = *(a1[4] as *mut u64);
  *(&mut a0[4][8] as *mut u64) = v6;
  *(a0[5] as *mut u64) = v7;
  *(&mut a0[5][8] as *mut u64) = v9;
  v8 = a1[1];
  *a0 = *a1;
  a0[1] = v8;
  if 0x19 <= (a1[0x11][0] as u8) {
    v1 = **(&mut a1[0x11][8] as *mut *mut i64);
    **(&mut a1[0x11][8] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x11][8]);
    }
  }
  if 0x19 <= (a1[0x12][8] as u8) {
    v1 = **(a1[0x13] as *mut *mut i64);
    **(a1[0x13] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x13]);
    }
  }
  if 0x19 <= (a1[0x14][0] as u8) {
    v1 = **(&mut a1[0x14][8] as *mut *mut i64);
    **(&mut a1[0x14][8] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x14][8]);
    }
  }
  if 0x19 <= (a1[0x15][8] as u8) {
    v1 = **(a1[0x16] as *mut *mut i64);
    **(a1[0x16] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x16]);
    }
  }
  if (a1[0x18][8] != 0xff && (0x19 <= (a1[0x18][8] as u8))) {
    v1 = **(a1[0x19] as *mut *mut i64);
    **(a1[0x19] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x19]);
    }
  }
  if (a1[0x1a][0] != 0xff && (0x19 <= (a1[0x1a][0] as u8))) {
    v1 = **(&mut a1[0x1a][8] as *mut *mut i64);
    **(&mut a1[0x1a][8] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x1a][8]);
    }
  }
  if 0x19 <= (a1[0x17][0] as u8) {
    v1 = **(&mut a1[0x17][8] as *mut *mut i64);
    **(&mut a1[0x17][8] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x17][8]);
    }
  }
  if (a1[0x1b][8] != 0xff && (0x19 <= (a1[0x1b][8] as u8))) {
    v1 = **(a1[0x1c] as *mut *mut i64);
    **(a1[0x1c] as *mut *mut i64) = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[0x1c]);
    }
  }
  v1 = **(a1[0x1d] as *mut *mut i64);
  **(a1[0x1d] as *mut *mut i64) = v1 + -1;
  LORelease();
  if v1 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtCs275vtTs9oZI_19language_model_core24LanguageModelEffortLevelE9drop_slowCseVDtDuS7p7U_14language_model(&mut a1[0x1d]);
  }
  if *(a1[0x22] as *mut i64) != 2 {
    v1 = *(&mut a1[0x28][8] as *mut i64);
    if (v1 != -1 && (v1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[0x29] as *mut u64),v1,1);
    }
    v1 = *(a1[0x2a] as *mut i64);
    if (v1 != -1 && (v1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[0x2a][8] as *mut u64),v1,1);
    }
    v1 = *(&mut a1[0x2b][8] as *mut i64);
    if (v1 != -1 && (v1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[0x2c] as *mut u64),v1,1);
    }
    v1 = *(a1[0x25] as *mut i64);
    if v1 != 0 {
      v4 = *(&mut a1[0x24][8] as *mut *mut i64);
      loop {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(v4);
        if *v4 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4[1],*v4 * 0xa0,8);
        }
        v3 = v4[3] as *mut i64;
        if v3 != core::ptr::null_mut__ {
          v2 = *v3;
          *v3 = v2 + -1;
          LORelease();
          if v2 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(&mut v4[3]);
          }
        }
        v4 = &mut v4[5];
        v1 -= 1;
        if !(v1 != 0) {
          break;
        }
      }
    }
    if *(a1[0x24] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[0x24][8] as *mut u64),*(a1[0x24] as *mut i64) * 0x28,8);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut a1[0x25][8]);
    if *(&mut a1[0x25][8] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[0x26] as *mut u64),*(&mut a1[0x25][8] as *mut i64) << 7,8);
    }
    v1 = *(a1[0x28] as *mut i64);
    if v1 != 0 {
      v5 = (*(&mut a1[0x27][8] as *mut i64) + 8) as *mut u64;
      loop {
        if v5[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v5,v5[-1],1);
        }
        v5 = &mut v5[3];
        v1 -= 1;
        if !(v1 != 0) {
          break;
        }
      }
    }
    if *(a1[0x27] as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[0x27][8] as *mut u64),*(a1[0x27] as *mut i64) * 0x18,8);
    }
    v1 = *(a1[0x2d] as *mut i64);
    if v1 != -1 && v1 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[0x2d][8] as *mut u64),v1,1);
      __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut a1[0x32]); // tail-call
      return;
    }
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut a1[0x32]); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103563fe0; symbol: __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest3new
// Demangled: <agent::PreparedAgentRequest>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest3new(mut a0: *mut u64, mut a1: *mut i64, mut a2: *mut ()) // return-dupe x3
{
  let mut v1: *mut u8; // tmp
  let mut v2: *mut [u8; 16]; // tmp
  let mut v3: *mut i64; // stack - 0x2d8 | x1 | x10 | x19 | x8
  let mut v4: u64; // stack - 0x2e8 | stack - 0x338 | x8
  let mut v5: *mut [u8; 16]; // x10 | x22 | x25
  let mut v6: *mut [u8; 16]; // stack - 0x2e0 | x0 | x22 | x8
  let mut v7: *mut *mut i64; // stack - 0x90 | x24
  let mut v8: u64; // stack - 0x300 | stack - 0xc0 | x10
  let mut v9: u32; // w21 | w23
  let mut v10: u8; // stack - 0x2cc | w19 | w8 | w9
  let mut v11: u8; // stack - 0x2c8 | w8 | w9
  let mut v12: [u8; 16]; // q0 | stack - 0x100 | stack - 0xb0 | stack - 0xf8 | x8
  let mut v13: *mut [u8; 16]; // tmp
  let mut v14: [u8; 16]; // stack - 0x2c0
  let mut v15: [u8; 16]; // q1 | stack - 0x188
  let mut v16: [u8; 8]; // d0 | q0 | stack - 0x120 | w8
  let mut v17: [u8; 16]; // q0 | ram 0x1096ec240 | stack - 0x120 | stack - 0x308 | stack - 0x330 | stack - 0xc8 | stack - 0xd0 | w8 | x11 | x2 | x8
  let mut v18: *mut *const (); // q0 | stack - 0x118 | stack - 0x88 | x8
  let mut v19: u64; // stack - 0x138 | stack - 0x348 | x21 | x28 | x8 | x9
  let mut v20: u64; // stack - 0x110 | stack - 0x80 | x8
  let mut v21: *mut i64; // stack - 0xe8 | x19 | x8
  let mut v22: *mut *mut i64; // d0 | stack - 0x120 | stack - 0x90 | x19 | x24 | x9
  let mut v23: [u8; 16]; // q1 | ram 0x1096ec250 | stack - 0x108 | stack - 0x300 | stack - 0xb8 | stack - 0xc0 | w8 | x10 | x20 | x8
  let mut v24: [u8; 17]; // stack - 0x71
  let mut v25: bool; // cy | tmpcy
  let mut v26: i32; // w0
  let mut v27: u64; // stack - 0x128 | stack - 0x138 | stack - 0x2f8 | x0 | x1 | x21 | x26 | x28 | x8 | x9
  let mut v28: i64; // stack - 0x130 | tmp_ldxn | x0 | x12 | x28 | x8
  let mut v29: *mut u64; // x0 | x20
  let mut v30: u64; // stack - 0x138 | stack - 0x348 | x0 | x21 | x26 | x28 | x8 | x9
  let mut v31: u8; // w8
  let mut v32: *mut u8; // x9
  let mut v33: u64; // ram 0x1096ec250 | stack - 0x330 | stack - 0xc0 | x11 | x20 | x9
  let mut v34: i64; // x13
  let mut v35: i64; // stack - 0x130 | stack - 0x300 | tmp_ldxn | x0 | x10 | x11 | x19 | x26 | x27 | x8 | x9
  let mut v36: *mut i64; // stack - 0x2d8 | stack - 0x308 | stack - 0xe8 | x1 | x10 | x11 | x19 | x8 | x9
  let mut v37: *mut u64; // x0 | x20 | x8
  let mut v38: *mut [u8; 16]; // x0 | x10 | x21 | x22 | x25
  let mut v39: *mut i64; // x11 | x21 | x23
  let mut v40: *mut i64; // x21 | x23
  let mut v41: *mut [u8; 16]; // stack - 0x2e0 | stack - 0x310 | stack - 0xe0 | x0 | x10 | x22 | x25 | x8
  let mut v42: *mut i64; // x21 | x23 | x24
  let mut v43: u64; // x25 | x28
  let mut v44: u64; // stack - 0x128 | stack - 0x340 | x1 | x19 | x25 | x28 | x8
  let mut v45: i64; // stack - 0x130 | stack - 0x300 | stack - 0x308 | stack - 0xc8 | stack - 0xd0 | x0 | x10 | x11 | x2 | x26 | x27 | x8 | x9
  let mut v46: [u8; 16]; // q0 | ram 0x1096ec240 | stack - 0x330 | x1:x0
  let mut v47: u64; // stack - 0x1a8 | stack - 0x2e8 | stack - 0x338 | x10 | x8 | x9
  let mut v48: u64; // stack - 0x2f0 | stack - 0xd8 | x8 | x9
  let mut v49: i32; // stack - 0x2b0 | w8
  let mut v50: u64; // stack - 0x2a8 | x10
  let mut v51: u64; // stack - 0x1a8 | x9
  let mut v52: u8; // stack - 0x194 | w8
  let mut v53: u8; // stack - 0x193 | w20
  let mut v54: u8; // stack - 0x192 | w9
  let mut v55: [u8; 16]; // q0 | stack - 0x178
  let mut v56: u64; // d0 | stack - 0x168
  let mut v57: u64; // q0 | stack - 0x160
  let mut v58: u64; // d1 | stack - 0x158
  let mut v59: u64; // q1 | stack - 0x150
  let mut v60: u64; // d0 | stack - 0x148
  let mut v61: u64; // q0 | stack - 0x140
  let mut v62: i64; // stack - 0x130 | stack - 0x300 | x0 | x10 | x26 | x27 | x8 | x9
  let mut v63: u64; // stack - 0x128 | stack - 0x2f8 | x1 | x19 | x26 | x28 | x8 | x9
  let mut v64: *mut *const (); // d1 | stack - 0x110 | stack - 0x88 | x0 | x8
  let mut v65: u64; // q1 | stack - 0x108
  let mut v66: u64; // stack - 0x100 | x8
  let mut v67: u64; // stack - 0xf8
  let mut v68: u8; // stack - 0xf0 | w8
  let mut v69: [u8; 7]; // stack - 0xef
  let mut v70: *mut [u8; 16]; // stack - 0xe0 | x22
  let mut v71: u64; // stack - 0xd8 | x8
  let mut v72: [u8; 16]; // q0 | stack - 0xa0 | stack - 0xef | stack - 0xf0 | w8
  let mut v73: *mut *const (); // q0 | stack - 0x110 | stack - 0x118 | stack - 0x88 | x0
  
  memcpy(v14,a2,0x138);
  v10 = *((a2 as i64 + 400) as *mut u8);
  v3 = *((a2 as i64 + 0x160) as *mut *mut i64);
  v6 = *((a2 as i64 + 0x168) as *mut *mut [u8; 16]);
  v11 = *((a2 as i64 + 0x191) as *mut u8);
  v48 = *((a2 as i64 + 0x170) as *mut u64);
  v35 = *((a2 as i64 + 0x178) as *mut i64);
  v41 = *((a2 as i64 + 0x180) as *mut *mut [u8; 16]);
  v43 = *((a2 as i64 + 0x188) as *mut u64);
  v45 = *((a2 as i64 + 0x150) as *mut i64);
  v7 = *((a2 as i64 + 0x158) as *mut *mut *mut i64);
  v9 = *((a2 as i64 + 0x138) as *mut u32);
  v4 = *((a2 as i64 + 0x140) as *mut u64);
  v8 = *((a2 as i64 + 0x148) as *mut u64);
  v38 = core::ptr::null_mut__;
  if v35 != -1 {
    v38 = v41;
  }
  v5 = a1[1] as *mut [u8; 16];
  v30 = a1[2];
  __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown18from_request_parts(v15,v38,v43,v45,v7,v5,v30,v53);
  if (v53 ^ 1) & 1 != 0 { // branch-flip
// label_10356426c:
    v33 = 0;
  }
  else if v9 & 1 != 0 { // branch-flip
    v33 = 1;
    v47 = v4;
  }
  else {
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel11provider_id(v16,v14);
    v33 = dat_1096ec250;
    v46 = dat_1096ec240;
    v17._0_16_ = dat_1096ec240;
    v23._0_8_ = dat_1096ec250;
    v26 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v16,v17);
    if v26 != 0 { // branch-flip
      if 0x19 <= v17[0] {
        v28 = *(v17._8_8_ as *mut i64);
        *(v17._8_8_ as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v17 as u64 | 8);
        }
      }
      v25 = 0x19 <= v16[0];
    }
    else {
      if 0x19 <= v17[0] {
        v28 = *(v17._8_8_ as *mut i64);
        *(v17._8_8_ as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v17 as u64 | 8);
        }
      }
      if 0x19 <= v16[0] {
        v28 = *(v18 as *mut i64);
        *(v18 as *mut i64) = v28 + -1;
        LORelease();
        if v28 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18);
        }
      }
      __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel20upstream_provider_id(v16,v14);
      v17._0_16_ = v46;
      v23._0_8_ = v33;
      v27 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v16,v17);
      v25 = 0x19 <= v16[0];
      if v27 & 1 == 0 {
        if v25 {
          v28 = *(v18 as *mut i64);
          *(v18 as *mut i64) = v28 + -1;
          LORelease();
          if v28 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18);
          }
        }
        /* kuna: unstructured goto to label_10356426c */ panic!("kuna: unstructured goto to label_10356426c");
      }
    }
    if v25 {
      v28 = *(v18 as *mut i64);
      *(v18 as *mut i64) = v28 + -1;
      LORelease();
      if v28 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v18);
      }
    }
    if v30 == 0 {
      /* kuna: unstructured goto to label_10356426c */ panic!("kuna: unstructured goto to label_10356426c");
    }
    v38 = v5;
    loop {
      v2 = &mut v38[3];
      v13 = &mut v38[3];
      v38 = &mut v38[4];
      v28 = *(&mut (*v13)[8] as *mut i64) * 0x88;
      v36 = *(*v2 as *mut *mut i64);
      while v28 != 0 {
        v39 = &mut v36[0x11];
        v34 = *v36;
        v28 -= 0x88;
        v36 = v39;
        if v34 == -0x7ffffffffffffff8 {
          v47 = 0;
          if v50 <= v51 {
            v47 = v51 - v50;
          }
          if v49 == 0 {
            v47 = v51;
          }
          v33 = 1;
          /* kuna: unstructured goto to label_103564270 */ panic!("kuna: unstructured goto to label_103564270");
        }
      }
      v33 = 0;
      if !(v38 != &mut v5[v30 * 4]) {
        break;
      }
    }
  }
// label_103564270:
  v27 = v30 + 1;
  v37 = (v27 * 0x28) as *mut u64;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,8);
  if v28 != 0 {
    v62 = v28;
    v63 = 0;
    v19 = v27;
    if v35 == -1 {
      v44 = 0;
      v35 = *a1;
      if v30 <= v27 {
        /* kuna: unstructured goto to label_103564320 */ panic!("kuna: unstructured goto to label_103564320");
      }
// label_1035644cc:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(&mut v19,v44,v30,8,0x28);
      v44 = v63;
// label_103564324:
      v37 = (v30 * 0x40) as *mut u64;
      v38 = (v62 + v44 * 0x28) as *mut [u8; 16];
      v44 = v44 + ((&mut v37[-8] as u64) >> 6) + 1;
      v41 = v5;
      loop {
        v17._0_16_ = *v41;
        v23._0_16_ = v41[1];
        v12._0_16_ = v41[2];
        v72._0_16_ = v41[3];
        v41 = &mut v41[4];
        __RNvXs4_CsdNV5Aq88hmr_5agentNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageINtNtCs8Mbv00yxnRz_4core7convert4FromNtB5_12AgentMessageE4from(v16,v17);
        *(v38[2] as *mut u64) = v66;
        *v38 = v16._0_16_;
        *(v38[1] as *mut *mut *const ()) = v64;
        *(&mut v38[1][8] as *mut u64) = v65;
        v38 = &mut v38[2][8] as *mut [u8; 16];
        v37 = &mut v37[-8];
        if !(v37 != core::ptr::null_mut__) {
          break;
        }
      }
// label_103564390:
      if v35 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v35 << 6,8);
      }
      v63 = v44;
      if (v44 != 0 && (*((v62 + v44 * 0x28 + -8) as *mut u8) = 1, v44 != 0)) {
        v30 = (v44 * 0x28 - 0x28) / 0x28;
        v32 = (v62 + v30 * 0x28 + 0x20) as *mut u8;
        v35 = v44 * 0x28;
        loop {
          if v35 + -0x28 == 0 {
            /* kuna: unstructured goto to label_103564428 */ panic!("kuna: unstructured goto to label_103564428");
          }
          v30 -= 1;
          v1 = (v62 + -0x2f + v35) as *mut u8;
          v32 = &mut v32[-0x28];
          v35 -= 0x28;
          if !(*v1 != b'\0') {
            break;
          }
        }
        if v44 <= v30 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v30,v44,0x1096ec1f0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *v32 = 1;
      }
// label_103564428:
      if v10 & 1 != 0 {
        v36 = v3;
        v41 = v6;
        if v3 != 0xffffffffffffffff as *mut i64 {
          /* kuna: unstructured goto to label_10356445c */ panic!("kuna: unstructured goto to label_10356445c");
        }
        __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel20default_effort_level(v16,v14);
        if v68 != 0x2 {
          v23._8_8_ = v65;
          v23._0_8_ = v64 as u64;
          v17._0_16_ = v16._0_16_;
          v12._8_8_ = v67;
          v12._0_8_ = v66;
          v72._1_7_ = v69;
          v72[0] = v68;
          v21 = core::ptr::null_mut__;
          v70 = 0x1 as *mut [u8; 16];
          v71 = 0;
          v20 = 0x60000020;
          v22 = &mut v21;
          v73 = 0x1096ec3a0 as *mut *const ();
          if __RNvXs5_CsamPR2zE3gqe_18gpui_shared_stringNtB5_12SharedStringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v23[8],&mut v22) == 0 {
            v41 = v70;
            v36 = v21;
            v48 = v71;
            if 0x19 <= v17[0] {
              v35 = *(v17._8_8_ as *mut i64);
              *(v17._8_8_ as *mut i64) = v35 + -1;
              LORelease();
              if v35 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v17 as u64 | 8);
              }
            }
            if 0x19 <= v23[8] {
              v35 = *(v12._0_8_ as *mut i64);
              *(v12._0_8_ as *mut i64) = v35 + -1;
              LORelease();
              if v35 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v12);
              }
            }
            /* kuna: unstructured goto to label_10356445c */ panic!("kuna: unstructured goto to label_10356445c");
          }
          /* kuna: unstructured goto to label_1035648cc */ panic!("kuna: unstructured goto to label_1035648cc");
        }
      }
      v36 = 0xffffffffffffffff as *mut i64;
// label_10356445c:
      v31 = 1;
      if v11 & v52 == 0 {
        v31 = 2;
      }
      if (v7 as u64) >> 0x38 == 0 {
        /* kuna: unstructured goto to label_103564488 */ panic!("kuna: unstructured goto to label_103564488");
      }
      v43 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v43,v37);
// label_103564488:
        v27 = v63;
        v35 = v62;
        v30 = v19;
        if v7 == core::ptr::null_mut__ {
          break;
        }
        v37 = ((v7 as i64) << 7) as *mut u64;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v43 = 8;
        v64 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v37,8) as *mut *const ();
        if v64 != core::ptr::null_mut__ {
// label_1035644f0:
          v44 = (v9 & v54 & (v53 ^ 1)) as u64;
          v20 = 0;
          v17._8_8_ = v45;
          v17._0_8_ = v45;
          v23._8_8_ = v45 + v7 as i64 * 0x78;
          v23._0_8_ = v8;
          v18 = core::ptr::null_mut__;
          v16._0_8_ = &mut v20 as [u8; 8];
          v22 = v7;
          v73 = v64;
          __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1G_8adapters3map8map_foldBX_NtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestTooluNvYBX_INtNtB1I_7convert4IntoB3d_E4intoNCINvNvB1A_8for_each4callB3d_NCINvMsj_B8_INtB8_3VecB3d_E14extend_trustedINtB2G_3MapBI_B4p_EE0E0E0EBZ_(v17,v16);
          v16._0_8_ = v22 as [u8; 8];
          v18 = v73;
          v64 = v20 as *mut *const ();
          if v53 & 1 != 0 { // branch-flip
            *a0 = v33;
            a0[1] = v47;
            a0[2] = 0;
            a0[4] = v30;
            a0[5] = v35;
            a0[6] = v27;
            a0[7] = v22 as u64;
            a0[8] = v73 as u64;
            a0[9] = v20;
            a0[10] = 0;
            a0[0xb] = 8;
            a0[0xc] = dat_106fe71c0;
            a0[0xd] = dat_106fe71c8;
            a0[0x10] = 0xffffffffffffffff;
            a0[0x13] = 0xffffffffffffffff;
            a0[0x16] = v36 as u64;
            a0[0x17] = v41 as u64;
            a0[0x18] = v48;
            *(&mut a0[0x19] as *mut u32) = 0;
            *(&mut a0[0x1a] as *mut u8) = v10;
            *((a0 as i64 + 0xd1) as *mut u8) = v31;
            *((a0 as i64 + 0xd2) as *mut u16) = 0xffff;
            memcpy(&mut a0[0x1b],v14,0x138);
            a0[0x42] = v44;
            a0[0x43] = v4;
            a0[0x44] = 2;
            a0[99] = v56;
            a0[100] = v57;
            a0[0x65] = v58;
            a0[0x66] = v59;
            a0[0x67] = v60;
            a0[0x68] = v61;
            *(&mut a0[0x5f] as *mut [u8; 16]) = v15._0_16_;
            *(&mut a0[0x61] as *mut [u8; 16]) = v55._0_16_;
            if v10 & 1 != 0 {
              return;
            }
          }
          else {
            if v27 != 0 {
              v45 = v35;
              loop {
                if *((v45 + 0x10) as *mut i64) != 0 {
                  v28 = *((v45 + 0x10) as *mut i64) * 0xa0;
                  v39 = *((v45 + 8) as *mut *mut i64);
                  v42 = *((v45 + 8) as *mut *mut i64);
                  loop {
                    v40 = &mut v39[0x14];
                    if (*v39 == -0x7ffffffffffffffa && ((*(&mut v42[1] as *mut [u8; 16]))[0] != 0xfe)) {
                      v21 = &mut v42[9];
                      v73 = __RNvXs1j_NtCs8Mbv00yxnRz_4core3fmtQINtNtCshxvaOLs88l5_5alloc4sync3ArceENtB6_7Display3fmtCsdNV5Aq88hmr_5agent;
                      v22 = &mut v21;
                      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x10938f911,&mut v22);
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(v42);
                      *v42 = -0x8000000000000000;
                      *(&mut v42[1] as *mut [u8; 16]) = v17._0_16_;
                      v42[3] = v23._0_8_;
                    }
                    v28 -= 0xa0;
                    v39 = v40;
                    v42 = v40;
                    if !(v28 != 0) {
                      break;
                    }
                  }
                }
                v45 += 0x28;
                if !(v45 != v35 + v27 * 0x28) {
                  break;
                }
              }
            }
            *a0 = v33;
            a0[1] = v47;
            a0[2] = 0;
            a0[4] = v30;
            a0[5] = v35;
            a0[6] = v27;
            a0[7] = v16._0_8_;
            a0[8] = v18 as u64;
            a0[9] = v64 as u64;
            a0[10] = 0;
            a0[0xb] = 8;
            a0[0xc] = dat_106fe71c0;
            a0[0xd] = dat_106fe71c8;
            a0[0x10] = 0xffffffffffffffff;
            a0[0x13] = 0xffffffffffffffff;
            a0[0x16] = v36 as u64;
            a0[0x17] = v41 as u64;
            a0[0x18] = v48;
            *(&mut a0[0x19] as *mut u32) = 0;
            *(&mut a0[0x1a] as *mut u8) = v10;
            *((a0 as i64 + 0xd1) as *mut u8) = v31;
            *((a0 as i64 + 0xd2) as *mut u16) = 0xffff;
            memcpy(&mut a0[0x1b],v14,0x138);
            a0[0x42] = v44;
            a0[0x43] = v4;
            a0[0x44] = 2;
            a0[99] = v56;
            a0[100] = v57;
            a0[0x65] = v58;
            a0[0x66] = v59;
            a0[0x67] = v60;
            a0[0x68] = v61;
            *(&mut a0[0x5f] as *mut [u8; 16]) = v15._0_16_;
            *(&mut a0[0x61] as *mut [u8; 16]) = v55._0_16_;
            if v10 & 1 != 0 {
              return;
            }
          }
          if v3 as i64 + 1 <= 1 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v3,1);
          return;
        }
      }
      v64 = 0x8 as *mut *const ();
      /* kuna: unstructured goto to label_1035644f0 */ panic!("kuna: unstructured goto to label_1035644f0");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa0,8) as *mut u64;
    if v29 != core::ptr::null_mut__ {
      v44 = v63;
      *v29 = 0x8000000000000000;
      v29[1] = v35;
      v29[2] = v41 as u64;
      v29[3] = v43;
      if v63 == v19 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v19);
      }
      v37 = (v62 + v44 * 0x28) as *mut u64;
      *v37 = 1;
      v37[1] = v29 as u64;
      v37[2] = 1;
      v37[3] = 0;
      *(&mut v37[4] as *mut u16) = 0x201;
      v44 += 1;
      v35 = *a1;
      v37 = v29;
      v63 = v44;
      if v19 - v44 < v30 {
        /* kuna: unstructured goto to label_1035644cc */ panic!("kuna: unstructured goto to label_1035644cc");
      }
// label_103564320:
      if v30 != 0 {
        /* kuna: unstructured goto to label_103564324 */ panic!("kuna: unstructured goto to label_103564324");
      }
      /* kuna: unstructured goto to label_103564390 */ panic!("kuna: unstructured goto to label_103564390");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa0);
// label_1035648cc:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,v24,0x1096ec2f0,0x1096ec3d0);
  }
  v46 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v37);
  v44 = SUB168(v46,8);
  v30 = SUB168(v46,0);
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v30,v44,0x1096ec1f0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103564908; symbol: __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse
// Demangled: <agent::RequestItemField>::parse
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(mut a0: *mut i64, mut a1: i64) -> u64 // return-dupe x2
{
  if a1 == 0x11 {
    if (*a0 == 0x6574707972636e65 && a0[1] == 0x6e65746e6f635f64) && *(&mut a0[2] as *mut u8) == b't' {
      return 1;
    }
    return 2;
  }
  if a1 == 6 {
    if *(a0 as *mut i32) == 0x7074756f && *((a0 as i64 + 4) as *mut i16) == 0x7475 {
      return 0;
    }
    return 2;
  }
  return 2;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10356498c; symbol: __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes
// Demangled: <agent::PromptStructureBreakdown>::total_bytes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown11total_bytes(mut a0: *mut [u8; 16]) -> i64
{
  let mut v1: *mut u16; // tmp
  let mut v2: bool; // tmpzr | w15 | zr
  let mut v3: i64; // x9
  let mut v4: i64; // x10
  let mut v5: *mut i64; // x11 | x13
  let mut v6: u64; // x12
  let mut v7: u64; // x12
  let mut v8: *mut i64; // x12
  let mut v9: *mut i64; // x11 | x13 | x14
  let mut v10: *mut i64; // x11 | x13 | x14
  
  v5 = *(&mut a0[2][8] as *mut *mut i64);
  v2 = v5 != core::ptr::null_mut__;
  v4 = *(&mut a0[3][8] as *mut i64);
  v3 = 0;
  if v5 != core::ptr::null_mut__ && v4 != 0 {
    v9 = core::ptr::null_mut__;
    v6 = *(a0[3] as *mut u64);
    loop {
      if !v2 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      if v9 != core::ptr::null_mut__ { // branch-flip
        v7 = v6;
        if *((v9 as i64 + 0x16a) as *mut u16) <= v6 {
          /* kuna: unstructured goto to label_103564a4c */ panic!("kuna: unstructured goto to label_103564a4c");
        }
// label_103564a20:
        v10 = v9;
      }
      else {
        while  {
          v9 = v5;
          v6 != 0
        } {
          v6 -= 1;
          v5 = v9[0x2e] as *mut i64;
        }
        v5 = core::ptr::null_mut__;
        v7 = 0;
        if *((v9 as i64 + 0x16a) as *mut i16) != 0 {
          /* kuna: unstructured goto to label_103564a20 */ panic!("kuna: unstructured goto to label_103564a20");
        }
// label_103564a4c:
        loop {
          v10 = *v9 as *mut i64;
          if v10 == core::ptr::null_mut__ {
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
            __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
          }
          v5 = (v5 as i64 + 1) as *mut i64;
          v1 = &mut v9[0x2d] as *mut u16;
          v7 = *v1 as u64;
          v9 = v10;
          if !(*((v10 as i64 + 0x16a) as *mut u16) <= *v1) {
            break;
          }
        }
      }
      if v5 != core::ptr::null_mut__ { // branch-flip
        v8 = &mut v10[v7 + 0x2f];
        loop {
          v9 = *v8 as *mut i64;
          v8 = &mut v9[0x2e];
          v5 = (v5 as i64 + -1) as *mut i64;
          if !(v5 != core::ptr::null_mut__) {
            break;
          }
        }
        v6 = 0;
      }
      else {
        v6 = v7 + 1;
        v9 = v10;
      }
      v5 = core::ptr::null_mut__;
      v3 = v10[v7 + 0x22] + v3;
      v2 = 1;
      v4 -= 1;
      if !(v4 != 0) {
        break;
      }
    }
  }
  return SUB168(*a0,0) + SUB168(a0[1],0) + SUB168(*a0,8) + SUB168(a0[1],8) + *(a0[2] as *mut i64) + *(a0[4] as *mut i64) + *(&mut a0[4][8] as *mut i64) + v3;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103564aa8; symbol: __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown18from_request_parts
// Demangled: <agent::PromptStructureBreakdown>::from_request_parts
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown18from_request_parts(mut a0: *mut i64, mut a1: i64, mut a2: i64, mut a3: *mut (), mut a4: i64, mut a5: *mut i64, mut a6: i64, mut a7: u32)
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x90 | x19 | x8
  let mut v3: *mut *mut *mut *mut *mut *mut i64; // stack - 0x78 | stack - 0xb0 | x2 | x25 | x8 | x9
  let mut v4: i64; // stack - 0xc0 | x20 | x8
  let mut v5: *mut *mut *mut *mut *mut *mut i64; // x8
  let mut v6: u16; // w24 | w27
  let mut v7: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x80 | stack - 0xb8 | x22
  let mut v8: *mut i64; // stack - 0x108 | x0 | x20
  let mut v9: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa8 | x24 | x27
  let mut v10: i64; // d1 | stack - 0x110 | x1 | x19
  let mut v11: *mut i64; // q1 | stack - 0x108 | x0 | x20 | x24 | x8
  let mut v12: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0xe8 | x28
  let mut v13: i64; // d0 | stack - 0x88 | stack - 0xc0 | x1
  let mut v14: i64; // d0 | stack - 0x88 | stack - 0xc0 | x1
  let mut v15: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x80 | stack - 0xa0 | stack - 0xb8 | stack - 0xe8 | x0 | x20 | x22 | x28 | x8
  let mut v16: i32; // w0
  let mut v17: i64; // stack - 0x110 | x1 | x19 | x8
  let mut v18: *mut *mut *mut *mut *mut *mut *mut i64; // x19 | x8
  let mut v19: *mut u64; // x26 | x9
  let mut v20: *mut u64; // x26 | x9
  let mut v21: u64; // x10 | x11 | x8 | x9
  let mut v22: u64; // x10 | x8 | x9
  let mut v23: *mut u8; // x10
  let mut v24: *mut *mut *mut *mut *mut *mut i64; // stack - 0x78 | stack - 0xb0 | x20 | x25 | x9
  let mut v25: i64; // x21
  let mut v26: i64; // stack - 0x100 | x20 | x23
  let mut v27: *mut i64; // stack - 0x108 | x0 | x24
  let mut v28: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa8 | x24
  let mut v29: *mut i64; // stack - 0x140 | x1 | x26 | x8
  let mut v30: *mut u64; // x26 | x9
  let mut v31: *mut u64; // x26 | x9
  let mut v32: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa0 | stack - 0xb8 | stack - 0xe8 | x0 | x20 | x28
  let mut v33: *mut *mut *mut *mut *mut *mut i64; // stack - 0x118 | stack - 0xe0 | x8 | x9
  let mut v34: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0xf0 | stack - 0xf8 | x20 | x8 | x9
  let mut v35: [u8; 8]; // d0 | q0 | stack - 0x100 | stack - 0xf0 | x8
  let mut v36: *mut *mut *mut *mut *mut *mut i64; // d1 | stack - 0x118 | stack - 0xe0 | x8
  let mut v37: i64; // q1 | stack - 0xd8
  let mut v38: i64; // d0 | stack - 0xd0 | x10 | x8
  let mut v39: i64; // q0 | stack - 0xc8 | x8 | x9
  let mut v40: *mut *mut *mut *mut *mut *mut i64; // stack - 0x118 | stack - 0x78 | stack - 0xb0 | stack - 0xe0 | x20 | x25 | x8 | x9
  let mut v41: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa8 | x24
  let mut v42: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0xa0 | stack - 0xb8 | stack - 0xe8 | x28
  let mut v43: u64; // stack - 0x98
  let mut v44: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x90 | stack - 0xa8 | x24 | x27
  let mut v45: *mut *mut *mut *mut *mut *mut *mut i64; // q0 | stack - 0x80 | stack - 0xb8 | x22
  let mut v46: *mut *mut *mut *mut *mut *mut i64; // stack - 0x78 | stack - 0xb0 | x25 | x9
  
  v17 = 0;
  if a1 != 0 {
    v17 = a2;
  }
  if a4 != 0 { // branch-flip
    v27 = core::ptr::null_mut__;
    v29 = (a3 as i64 + 0x48) as *mut i64;
    loop {
      if v29[-3] != -1 { // branch-flip
        __RINvNtCsiplOEWqr4uH_10serde_json3ser6to_vecNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v10,&mut v29[-3]);
        v8 = v11;
        if v10 != -1 { // branch-flip
          v26 = v34._0_8_;
          if v10 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10,1);
          }
        }
        else {
          if *v11 != 1 { // branch-flip
            if (*v11 == 0 && (v11[2] != 0)) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[1],v11[2],1);
            }
          }
          else {
            v22 = v11[1] & 3;
            if 2 <= v22 - 2 && v22 != 0 {
              v11 = (v11[1] - 1) as *mut i64;
              v10 = -0xfd;
              __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v11);
            }
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,0x28,8);
// label_103564b20:
          v26 = 0;
        }
      }
      else {
        if 0xfffffffffffffffd < (v29[-2] as u64) {
          /* kuna: unstructured goto to label_103564b20 */ panic!("kuna: unstructured goto to label_103564b20");
        }
        v26 = *v29;
      }
      v27 = (v27 as i64 + v29[-4] + v29[-7] + v26) as *mut i64;
      v29 = &mut v29[0xf];
      a4 -= 1;
      if !(a4 != 0) {
        break;
      }
    }
  }
  else {
    v27 = core::ptr::null_mut__;
  }
  v34._0_16_ = ZEXT816(0);
  v38 = 0;
  v39 = 0;
  v37 = 0;
  v10 = v17;
  v11 = v27;
  v35._0_16_ = v34._0_16_;
  if a6 != 0 {
    v29 = &mut a5[a6 * 8];
    loop {
      v17 = a5[7];
      if v17 != 0 {
        v19 = a5[6] as *mut u64;
        v20 = v19;
        v30 = v19;
// label_103564c60:
        v31 = &mut v30[0x11];
        v22 = *v30 ^ 0x8000000000000000;
        if 0 <= (*v30 as i64) {
          v22 = 5;
        }
        if 4 <= (v22 as i64) {
          if 6 <= (v22 as i64) {
            if v22 != 6 { // branch-flip
              if v22 != 7 {
                if *(&mut v20[1] as *mut u8) != 0xfe { // branch-flip
                  v22 = v20[10];
                  if a7 & 1 == 0 {
                    v21 = v22 + 0x14;
                    /* kuna: unstructured goto to label_103564fb8 */ panic!("kuna: unstructured goto to label_103564fb8");
                  }
                  if *(&mut v20[1] as *mut u8) != 0xff { // branch-flip
                    v21 = *(&mut v20[4] as *mut u8) as u64;
                    if 0x18 <= *(&mut v20[4] as *mut u8) {
                      v21 = v20[6];
                    }
                    v21 = v20[8] + v21;
                  }
                  else {
                    v21 = 0;
                  }
                }
                else {
                  v22 = *(&mut v20[5] as *mut u8) as u64;
                  if 0x18 <= v22 {
                    v22 = v20[7];
                  }
                  v21 = v20[9];
                }
                v21 += v22;
                /* kuna: unstructured goto to label_103564fb8 */ panic!("kuna: unstructured goto to label_103564fb8");
              }
              __RINvNtCsiplOEWqr4uH_10serde_json3ser6to_vecNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v13,&mut v20[1]);
              v32 = v15;
              if v13 != -1 { // branch-flip
                v24 = v40;
                if v13 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v13,1);
                }
              }
              else {
                if *v15 != 0x1 as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                  if (*v15 == core::ptr::null_mut__ && (v15[2] != core::ptr::null_mut__)) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[1],v15[2],1);
                  }
                }
                else {
                  v22 = v15[1] as u64 & 3;
                  if 2 <= v22 - 2 && v22 != 0 {
                    v15 = (v15[1] as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
                    v13 = -0xfd;
                    __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v15);
                  }
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x28,8);
                v24 = core::ptr::null_mut__;
              }
              v38 += v24 as i64;
            }
            else {
              if v20[4] != 0xffffffffffffffff { // branch-flip
                v22 = v20[6];
              }
              else {
                v22 = 0;
              }
              v38 = v22 + v38 + v20[3];
            }
            /* kuna: unstructured goto to label_103564c54 */ panic!("kuna: unstructured goto to label_103564c54");
          }
          if v22 != 4 {
            __RINvNtCsiplOEWqr4uH_10serde_json3ser6to_vecNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&mut v13,&mut v20[6]);
            v32 = v15;
            if v13 != -1 { // branch-flip
              v24 = v40;
              if v13 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v13,1);
              }
            }
            else {
              if *v15 != 0x1 as *mut *mut *mut *mut *mut *mut i64 { // branch-flip
                if (*v15 == core::ptr::null_mut__ && (v15[2] != core::ptr::null_mut__)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15[1],v15[2],1);
                }
              }
              else {
                v22 = v15[1] as u64 & 3;
                if 2 <= v22 - 2 && v22 != 0 {
                  v15 = (v15[1] as i64 + -1) as *mut *mut *mut *mut *mut *mut *mut i64;
                  v13 = -0xfd;
                  __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v15);
                }
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x28,8);
              v24 = core::ptr::null_mut__;
            }
            v35._0_8_ = (v35._0_8_ as i64 + v24 as i64) as [u8; 8];
            /* kuna: unstructured goto to label_103564c54 */ panic!("kuna: unstructured goto to label_103564c54");
          }
          v22 = v20[6];
          if v22 != 0 { // branch-flip
            v26 = 0;
            v23 = v20[5] as *mut u8;
            loop {
              while *v23 != b'\0' {
                if *v23 != 0x2 {
                  v26 = *(&mut v23[0x10] as *mut i64) + v26;
                }
                v22 -= 1;
                v23 = &mut v23[0x20];
                if v22 == 0 {
                  /* kuna: unstructured goto to label_103564d78 */ panic!("kuna: unstructured goto to label_103564d78");
                }
              }
              v26 = *(&mut v23[0x18] as *mut i64) + v26;
              v23 = &mut v23[0x20];
              v22 -= 1;
              if !(v22 != 0) {
                break;
              }
            }
// label_103564d78:
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v20[1]);
            v32 = v12;
            v33 = v36;
            v4 = v13;
            v7 = v45;
            v24 = v46;
          }
          else {
            v26 = 0;
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v20[1]);
            v32 = v12;
            v33 = v36;
            v4 = v13;
            v7 = v45;
            v24 = v46;
          }
          v13 = v14;
          v36 = v33;
          v14 = v13;
          v45 = v7;
          v46 = v24;
          if v32 != core::ptr::null_mut__ {
            loop {
              v13 = v4;
              v6 = *((v32 as i64 + 0x16a) as *mut u16);
              v25 = ((v6 as u64) as *mut *mut *mut *mut *mut *mut *mut i64) as i64 * 0x18;
              v28 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut i64;
              v18 = &mut v32[1];
              loop {
                v9 = (v6 as u64) as *mut *mut *mut *mut *mut *mut *mut i64;
                v4 = v13;
                v2 = v44;
                if v25 == 0 {
                  /* kuna: unstructured goto to label_103564e10 */ panic!("kuna: unstructured goto to label_103564e10");
                }
                v2 = &mut v18[3];
                v5 = v18[2];
                v3 = v24;
                if v5 <= v24 {
                  v3 = v5;
                }
                v16 = memcmp(v7,v18[1],v3 as u64);
                v4 = v24 as i64 - v5 as i64;
                if v16 != 0 {
                  v4 = v16 as i64;
                }
                v1 = 0 < v4;
                if v4 <= -1 {
                  v1 = 0xff;
                }
                v28 = (v28 as i64 + 1) as *mut *mut *mut *mut *mut *mut *mut i64;
                v25 -= 0x18;
                v18 = v2;
                if !(v1 == 0x1) {
                  break;
                }
              }
              v9 = v28;
              v4 = v13;
              v2 = v44;
              if v1 == b'\0' {
                v40 = v33;
                v13 = -1;
                v15 = v32;
                v41 = v28;
                v42 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut i64;
                if v14 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v14,1);
                }
                /* kuna: unstructured goto to label_103564f6c */ panic!("kuna: unstructured goto to label_103564f6c");
              }
// label_103564e10:
              v13 = v14;
              v44 = v9;
              v14 = v13;
              if v33 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_10356509c */ panic!("kuna: unstructured goto to label_10356509c");
              }
              v32 = v32[v44 as i64 + 0x2e] as *mut *mut *mut *mut *mut *mut *mut i64;
              v33 = (v33 as i64 + -1) as *mut *mut *mut *mut *mut *mut i64;
              v44 = v2;
            }
          }
          v42 = core::ptr::null_mut__;
          v15 = v7;
          v40 = v24;
          v41 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut i64;
          /* kuna: unstructured goto to label_103564f6c */ panic!("kuna: unstructured goto to label_103564f6c");
        }
        if 2 <= (v22 as i64) { // branch-flip
          if v22 == 2 {
            v22 = v20[2];
            if *a5 != 1 {
              /* kuna: unstructured goto to label_103564c48 */ panic!("kuna: unstructured goto to label_103564c48");
            }
// label_103564cf4:
            v34._8_8_ += v22;
          }
        }
        else if v22 != 0 { // branch-flip
          v21 = v20[3];
// label_103564fb8:
          v39 += v21;
        }
        else {
          v22 = v20[3];
          if *a5 == 1 {
            /* kuna: unstructured goto to label_103564cf4 */ panic!("kuna: unstructured goto to label_103564cf4");
          }
// label_103564c48:
          v34._0_8_ += v22;
        }
        /* kuna: unstructured goto to label_103564c54 */ panic!("kuna: unstructured goto to label_103564c54");
      }
// label_103564c18:
      a5 = &mut a5[8];
      if !(a5 != v29) {
        break;
      }
    }
  }
  a0[4] = v35._0_8_ as i64;
  a0[5] = v12 as i64;
  a0[6] = v36 as i64;
  a0[7] = v37;
  a0[8] = v38;
  a0[9] = v39;
  *a0 = v10;
  a0[1] = v11 as i64;
  a0[2] = v34._0_8_;
  a0[3] = v34._8_8_;
  return;
// label_10356509c:
  v43 = 0;
  v15 = v45;
  v40 = v46;
  v41 = &mut v12 as *mut *mut *mut *mut *mut *mut *mut i64;
  v42 = v32;
// label_103564f6c:
  v27 = __RNvMs3_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_5EntryNtNtBd_6string6StringyE10or_defaultCsdNV5Aq88hmr_5agent(&mut v13) as *mut i64;
  *v27 = *v27 + v26;
// label_103564c54:
  v20 = v31;
  v30 = v31;
  if v31 == &mut v19[v17 * 0x11] {
    /* kuna: unstructured goto to label_103564c18 */ panic!("kuna: unstructured goto to label_103564c18");
  }
  /* kuna: unstructured goto to label_103564c60 */ panic!("kuna: unstructured goto to label_103564c60");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103565104; symbol: __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes
// Demangled: <agent::PromptStructureBreakdown>::total_tool_output_bytes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_CsdNV5Aq88hmr_5agentNtB4_24PromptStructureBreakdown23total_tool_output_bytes(mut a0: *mut ()) -> i64
{
  let mut v1: *mut u16; // tmp
  let mut v2: bool; // tmpzr | w13 | zr
  let mut v3: i64; // x0
  let mut v4: u64; // x8
  let mut v5: u64; // x8
  let mut v6: *mut i64; // x8
  let mut v7: i64; // x9
  let mut v8: *mut i64; // x10 | x11
  let mut v9: *mut i64; // x10 | x11 | x12
  let mut v10: *mut i64; // x10 | x11 | x12
  
  v8 = *((a0 as i64 + 0x28) as *mut *mut i64);
  v2 = v8 != core::ptr::null_mut__;
  v7 = *((a0 as i64 + 0x38) as *mut i64);
  if v8 == core::ptr::null_mut__ || v7 == 0 {
    return 0;
  }
  v3 = 0;
  v9 = core::ptr::null_mut__;
  v4 = *((a0 as i64 + 0x30) as *mut u64);
  loop {
    if !v2 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
    }
    if v9 != core::ptr::null_mut__ { // branch-flip
      v5 = v4;
      if *((v9 as i64 + 0x16a) as *mut u16) <= v4 {
        /* kuna: unstructured goto to label_1035651a8 */ panic!("kuna: unstructured goto to label_1035651a8");
      }
// label_10356517c:
      v10 = v9;
    }
    else {
      while  {
        v9 = v8;
        v4 != 0
      } {
        v4 -= 1;
        v8 = v9[0x2e] as *mut i64;
      }
      v8 = core::ptr::null_mut__;
      v5 = 0;
      if *((v9 as i64 + 0x16a) as *mut i16) != 0 {
        /* kuna: unstructured goto to label_10356517c */ panic!("kuna: unstructured goto to label_10356517c");
      }
// label_1035651a8:
      loop {
        v10 = *v9 as *mut i64;
        if v10 == core::ptr::null_mut__ {
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecf58);
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ecfa0);
        }
        v8 = (v8 as i64 + 1) as *mut i64;
        v1 = &mut v9[0x2d] as *mut u16;
        v5 = *v1 as u64;
        v9 = v10;
        if !(*((v10 as i64 + 0x16a) as *mut u16) <= *v1) {
          break;
        }
      }
    }
    if v8 != core::ptr::null_mut__ { // branch-flip
      v6 = &mut v10[v5 + 0x2f];
      loop {
        v9 = *v6 as *mut i64;
        v6 = &mut v9[0x2e];
        v8 = (v8 as i64 + -1) as *mut i64;
        if !(v8 != core::ptr::null_mut__) {
          break;
        }
      }
      v4 = 0;
    }
    else {
      v4 = v5 + 1;
      v9 = v10;
    }
    v8 = core::ptr::null_mut__;
    v3 = v10[v5 + 0x22] + v3;
    v2 = 1;
    v7 -= 1;
    if v7 == 0 {
      return v3;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10356520c; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError11retry_delay
// Demangled: <agent::ModelError>::retry_delay
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError11retry_delay(mut a0: *mut u64, mut a1: *mut u64, mut a2: i32) -> [u8; 16]
{
  let mut v1: i32; // w8 | w9
  let mut v2: u32; // w22
  let mut v3: *mut i64; // stack - 0x80 | x0 | x19 | x8
  let mut v4: *mut u64; // stack - 0x68 | x0 | x8
  let mut v5: u8; // stack - 0x41 | w8
  let mut v6: bool; // tmpzr | zr
  let mut v7: [u8; 16]; // x1:x0 | x8
  let mut v8: *mut i64; // stack - 0x80 | x0 | x19
  let mut v9: u64; // x1 | x10 | x8
  let mut v10: u64; // x10 | x11 | x23 | x8 | x9
  let mut v11: i64; // x8
  let mut v12: u32; // w8 | w9
  let mut v13: *mut u64; // stack - 0x70 | x0 | x9
  let mut v14: *mut u64; // x9
  let mut v15: *mut u64; // x9
  let mut v16: u32; // w10 | w11 | w22 | w8 | w9
  let mut v17: u64; // x10 | x11 | x8 | x9
  let mut v18: u32; // w20 | w8 | w9
  let mut v19: u64; // x21
  let mut v20: i32; // w24 | w8 | w9
  let mut v21: f64; // d0 | x9
  let mut v22: i64; // stack - 0x78 | x0
  let mut v23: *mut u64; // stack - 0x70 | x9
  let mut v24: [u8; 16]; // q0 | ram 0x1073974f0 | stack - 0x60
  let mut v25: u8; // stack - 0x50
  
  v17 = *a0;
  v10 = 0;
  if 0x19 <= v17 {
    v10 = v17 - 0x19;
  }
  v9 = 0xffffffff;
  v13 = 0x1 as *mut u64;
  if 1 << (v10 & 0x3f) & 0x76 != 0 {
    v7._8_8_ = v9; // return-dupe
    v7._0_8_ = v13 as u64;
    return v7._0_16_;
  }
  if v10 != 0 { // branch-flip
// label_1035652a8:
    if (0x4 as *mut u64) < a1 {
      v9 = 0xffffffff; // return-dupe
      v7._8_8_ = v9;
      v7._0_8_ = v13 as u64;
      return v7._0_16_;
    }
    v18 = 200000000 << ((a1 as u32 & 0x1f) as u64);
    v18 += ((v18 >> 9) as u64 * 0x44b83 >> 0x27) as u32 * -1000000000;
    v19 = ((((1 << ((a1 as u32 & 0x1f) as u64)) * 0xcd) as u32) >> 10) as u64 & 0x3f;
    v13 = 0xcd as *mut u64;
  }
  else {
    v10 = v17 - 0xf;
    if v17 <= 0xe {
      v10 = 2;
    }
    v9 = 0xffffffff;
    v13 = 0x1 as *mut u64;
    if 1 << (v10 & 0x3f) & 0x6b3 != 0 {
      v7._8_8_ = v9;
      v7._0_8_ = v13 as u64;
      return v7._0_16_;
    }
    v13 = 0x148 as *mut u64;
    if 1 << (v10 & 0x3f) & 0x148 != 0 {
      /* kuna: unstructured goto to label_1035652a8 */ panic!("kuna: unstructured goto to label_1035652a8");
    }
    v24._0_16_ = dat_1073974f0;
    v25 = 0;
    v4 = a0;
    __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtB6_3ops5range14RangeInclusivejENCNvMsb_CsdNV5Aq88hmr_5agentNtB1Q_10ModelError5retry0ENtNtB6_4time8DurationINtNtB6_6option6OptionNtNtB6_7convert10InfallibleENCINvXsI_B2Y_IB2W_INtNtCshxvaOLs88l5_5alloc3vec3VecB2A_EEINtNtNtB4_6traits7collect12FromIteratorIB2W_B2A_EE9from_iterBQ_E0B41_EB1Q_(&mut v3,&mut v4);
    v13 = v14;
    if v3 == 0xffffffffffffffff as *mut i64 {
      v9 = 0xffffffff;
      v7._8_8_ = v9;
      v7._0_8_ = v13 as u64;
      return v7._0_16_;
    }
    if v23 <= a1 { // branch-flip
      v18 = 0xffffffff;
    }
    else {
      v23 = (v22 + a1 as i64 * 0x10) as *mut u64;
      v19 = *v23;
      v18 = *(&mut v23[1] as *mut u32);
    }
    v13 = v23;
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,(v3 as i64) << 4,8);
      v13 = v15;
    }
  }
  v9 = 0xffffffff;
  if a2 == 0 {
    v7._8_8_ = v9;
    v7._0_8_ = v13 as u64;
    return v7._0_16_;
  }
  v9 = 0xffffffff;
  if v18 == 0xffffffff {
    v7._8_8_ = v9;
    v7._0_8_ = v13 as u64;
    return v7._0_16_;
  }
  v8 = __RNvNtNtCs77UFKVQlO0I_4rand4rngs6thread3rng() as *mut i64;
  v3 = v8;
  v10 = v8[0x2a];
  if 0x3f <= v10 { // branch-flip
    if v10 != 0x3f { // branch-flip
      __RNvXs2_NtNtCs77UFKVQlO0I_4rand4rngs9reseedingINtB5_13ReseedingCoreNtNtCsEQAqx59iEE_11rand_chacha6chacha12ChaCha12CoreNtNtCsgJ8uYsmVZoK_9rand_core2os5OsRngENtNtB1V_5block12BlockRngCore8generateCsdNV5Aq88hmr_5agent(&mut v8[0x22],&mut v8[2]);
      v8[0x2a] = 2;
      v10 = v8[2];
    }
    else {
      v2 = *((v8 as i64 + 0x10c) as *mut u32);
      __RNvXs2_NtNtCs77UFKVQlO0I_4rand4rngs9reseedingINtB5_13ReseedingCoreNtNtCsEQAqx59iEE_11rand_chacha6chacha12ChaCha12CoreNtNtCsgJ8uYsmVZoK_9rand_core2os5OsRngENtNtB1V_5block12BlockRngCore8generateCsdNV5Aq88hmr_5agent(&mut v8[0x22],&mut v8[2]);
      v8[0x2a] = 1;
      v10 = CONCAT44(*(&mut v8[2] as *mut u32),v2);
    }
  }
  else {
    v8[0x2a] = v10 + 2;
    v10 = *((v8 as i64 + v10 * 4 + 0x10) as *mut u64);
  }
  v21 = (v18 as f64 / 1000000000.0 + v19 as f64) * ((f64::from_bits((v10 >> 0xc | 0x3ff0000000000000) as u64) + -1.0) * 0.1 + 0.0);
  if v21 < 0.0 {
    v5 = 0;
    /* kuna: unstructured goto to label_1035655d0 */ panic!("kuna: unstructured goto to label_1035655d0");
  }
  v16 = ((v21).to_bits() >> 0x34) as u32 & 0x7ff;
  if 0x3e0 <= v16 { // branch-flip
    v10 = (v21).to_bits() & 0xfffffffffffff | 0x10000000000000;
    if 0x3ff <= v16 { // branch-flip
      if 0x433 <= v16 { // branch-flip
        if 0x43f <= v16 {
          loop {
            v5 = 1;
// label_1035655d0:
            v4 = &mut v5 as *mut u64;
            v24._0_8_ = __RNvXsb_NtCs8Mbv00yxnRz_4core4timeNtB5_21TryFromFloatSecsErrorNtNtB7_3fmt7Display3fmt as u64;
            __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109457e24,&mut v4,0x1096ec2b8);
          }
        }
        v20 = 0;
        v10 <<= (v16 - 0x433) as u64 & 0x3f;
      }
      else {
        v10 >>= (0x433 - v16) as u64 & 0x3f;
        v17 = ((v21).to_bits() as i64) << ((v16 - 0x3ff) as u64 & 0x3f) & 0xfffffffffffff;
        v9 = v17 * 1000000000;
        v12 = (v9 >> 0x34) as u32 | (SUB168(ZEXT816(v17) * ZEXT816(1000000000),8) << 0xc) as u32;
        v16 = 0;
        if v9 & 0x8000000000000 != 0 {
          v16 = ((v9 & 0xffffffffffe00 != 0x8000000000000) | v12) & 1;
        }
        v1 = v16 + v12;
        if v1 == 1000000000 {
          v10 += 1;
        }
        v20 = 0;
        if v1 != 1000000000 {
          v20 = v1;
        }
      }
    }
    else {
      v16 -= 0x3d3;
      v9 = v10 << (v16 as u64 & 0x3f);
      v6 = v16 & 0x40 == 0;
      v17 = v9;
      if v6 {
        v17 = (v10 >> 1) >> (!v16 as u64 & 0x3f);
      }
      v10 = 0;
      if v6 {
        v10 = v9;
      }
      v17 = SUB168(ZEXT816(v10) * ZEXT816(1000000000),8) + v17 * 1000000000;
      v12 = (v17 >> 0x20) as u32;
      v16 = 0;
      if v17 & 0x80000000 != 0 {
        v16 = ((v10 * 1000000000 != 0 || v17 & 0xffffffff != 0x80000000) | v12) & 1;
      }
      v1 = v16 + v12;
      v10 = (v1 == 1000000000) as u64;
      v20 = 0;
      if v1 != 1000000000 {
        v20 = v1;
      }
    }
  }
  else {
    v10 = 0;
    v20 = 0;
  }
  v11 = *v8;
  *v8 = v11 + -1;
  if v11 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell10UnsafeCellINtNtNtCs77UFKVQlO0I_4rand4rngs9reseeding12ReseedingRngNtNtCsEQAqx59iEE_11rand_chacha6chacha12ChaCha12CoreNtNtCsgJ8uYsmVZoK_9rand_core2os5OsRngEEE9drop_slowB1p_(&mut v3);
  }
  v13 = (v10 + v19) as *mut u64;
  if CARRY8(v10,v19) {
// label_1035655c4:
    v18 = 0xffffffff;
  }
  else {
    v18 = v20 + v18;
    if 1000000000 <= v18 {
      if v13 == 0xffffffffffffffff as *mut u64 {
        /* kuna: unstructured goto to label_1035655c4 */ panic!("kuna: unstructured goto to label_1035655c4");
      }
      v13 = (v13 as i64 + 1) as *mut u64;
      v18 += 0xc4653600;
    }
  }
  v16 = 999999999;
  if v18 != 0xffffffff {
    v16 = v18;
  }
  v9 = v16 as u64;
  if v18 == 0xffffffff {
    v13 = 0xffffffffffffffff as *mut u64;
  }
  v7._8_8_ = v9;
  v7._0_8_ = v13 as u64;
  return v7._0_16_;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103565604; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError26provider_rejection_message
// Demangled: <agent::ModelError>::provider_rejection_message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError26provider_rejection_message(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u64; // x10
  let mut v2: u64; // x9
  
  v2 = *a1;
  v1 = 0;
  if 0x19 <= v2 {
    v1 = v2 - 0x19;
  }
  if 5 <= ((v1 - 2) as u64) {
    if v1 != 0 {
      a1 = a1[1] as *mut u64;
      v2 = *a1;
    }
    if v2 <= 0xe {
      __RNvCsdNV5Aq88hmr_5agent37normalized_provider_rejection_message(a0,a1[3],a1[4]); // tail-call
      return;
    }
  }
  *a0 = 0xfffffffffffffffe;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103565648; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError29is_transient_provider_failure
// Demangled: <agent::ModelError>::is_transient_provider_failure
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError29is_transient_provider_failure(mut a0: *mut u64) -> u64
{
  if 0xf <= *a0 {
    return 0;
  }
  return __RNvMs0_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionError12is_transient(); // tail-call
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103565664; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata
// Demangled: <agent::ModelError>::compaction_diagnostic_metadata
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError30compaction_diagnostic_metadata(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: [u8; 16]; // d0 | q0 | ram 0x107eb1708 | ram 0x107eb1718 | stack - 0x140 | stack - 0x88 | stack - 0x90 | stack - 0xd8 | stack - 0xe0 | x8 | x9
  let mut v2: i64; // q1 | stack - 0x150 | x0
  let mut v3: u64; // stack - 0xf8
  let mut v4: u64; // d1 | stack - 0x188
  let mut v5: [u8; 16]; // d0 | stack - 0x140 | stack - 0xf8
  let mut v6: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1a0 | stack - 0x90 | stack - 0xe0
  let mut v7: i64; // x0 | x10
  let mut v8: *mut u64; // x0 | x19 | x8
  let mut v9: *mut u64; // x0
  let mut v10: u64; // stack - 0x88 | stack - 0x90 | stack - 0xd8 | x0 | x8
  let mut v11: *mut i64; // x0 | x22 | x8
  let mut v12: *mut i64; // x8
  let mut v13: u64; // stack - 0xd0 | x23 | x9
  let mut v14: u64; // stack - 0xd0 | x19
  let mut v15: [u8; 16]; // d0 | q0
  let mut v16: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1a0 | x1:x0
  let mut v17: u64; // q1 | stack - 0x180
  let mut v18: u64; // d0 | stack - 0x178
  let mut v19: [u8; 16]; // d0 | q0 | ram 0x1096ec208 | stack - 0x170
  let mut v20: [u8; 16]; // d1 | q0 | q1 | ram 0x1096ec218 | stack - 0x160
  let mut v21: i64; // stack - 0x148 | x1 | x8
  let mut v22: *mut u64; // q0 | stack - 0x138 | stack - 0xf0
  let mut v23: [u8; 16]; // q1 | stack - 0x128 | stack - 0x130 | stack - 0x68 | stack - 0x70 | stack - 0xe8 | x8
  let mut v24: [u8; 16]; // q1 | stack - 0x110 | stack - 0x50 | stack - 0x58 | x10 | x8
  let mut v25: u64; // stack - 0x100 | stack - 0x48 | x8
  let mut v26: *mut u64; // stack - 0xf0 | x0
  let mut v27: u64; // stack - 0x130 | stack - 0xe8 | x8
  let mut v28: u64; // d0 | stack - 0x140 | stack - 0x80 | stack - 0xd0 | x19 | x23 | x8
  let mut v29: u64; // q0 | stack - 0x138 | stack - 0x78 | stack - 0xc8
  let mut v30: u64; // stack - 0x110 | stack - 0x50 | stack - 0xa0 | x10 | x8
  let mut v31: u64; // d0 | q0 | stack - 0x138 | stack - 0x140 | stack - 0x80
  let mut v32: u64; // d1 | q0 | stack - 0x130 | stack - 0x138 | stack - 0x78
  let mut v33: u64; // q1 | stack - 0x128 | stack - 0x70
  let mut v34: u64; // stack - 0x68
  let mut v35: u64; // stack - 0x58
  let mut v36: u64; // stack - 0x110 | stack - 0x50 | x10 | x8
  let mut v37: u64; // stack - 0x48 | x8
  
  v13 = *a1;
  v7 = 0;
  if 0x19 <= v13 {
    v7 = v13 - 0x19;
  }
  if 5 <= ((v7 - 2) as u64) {
    if v7 != 0 {
      a1 = a1[1] as *mut u64;
      v13 = *a1;
    }
    if v13 == 0x19 {
      v11 = a1[1] as *mut i64;
      v1._0_16_ = dat_107eb1718;
      v7 = (**((*v11 + 0x20) as *mut *mut *const ()))(v11,v1);
      v8 = &mut a1[1];
      if v7 != 0 {
        v8 = (v7 + 0x18) as *mut u64;
      }
      v1._0_16_ = dat_107eb1708;
      v8 = (**((*(*v8 as *mut i64) + 0x20) as *mut *mut *const ()))(*v8 as *mut i64,v1) as *mut u64;
      if v8 == core::ptr::null_mut__ {
        *a0 = 0xffffffffffffffff;
        return;
      }
      v11 = (*dat_1099fcff8)() as *mut i64;
      if *(&mut v11[2] as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_103565d58 */ panic!("kuna: unstructured goto to label_103565d58");
      }
      v2 = *v11;
      v21 = v11[1];
      loop {
        *v11 = v2 + 1;
        v4 = 0;
        v17 = 8;
        v18 = 0;
        v19._0_16_ = dat_1096ec208;
        v20._0_16_ = dat_1096ec218;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17,1) as *mut u64;
        v16 = dat_10774e700;
        if v9 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x17);
// label_103565d80:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
// label_103565d8c:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
// label_103565d98:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
// label_103565da4:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x12);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        *v9 = dat_107eb1016;
        v9[1] = CONCAT17(dat_107eb1025,dat_107eb101e);
        *((v9 as i64 + 0xf) as *mut u64) = CONCAT71(dat_107eb1026,dat_107eb1025);
        v3 = 0x17;
        v26 = v9;
        v27 = 0x17;
        v13 = *v8;
        v6._0_16_ = dat_10774e700;
        v28 = v13;
        v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
        v5 = v3;
        v22 = v26;
        v23._0_8_ = v27;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
        v5 = CONCAT88(v31,v1._8_8_);
        v24._8_8_ = v36;
        v24._0_8_ = v35;
        v25 = v37;
        if v1._8_8_ != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut u64;
        if v9 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103565d80 */ panic!("kuna: unstructured goto to label_103565d80");
        }
        *v9 = dat_107eb102d;
        v9[1] = CONCAT35(dat_107eb103a,dat_107eb1035);
        *((v9 as i64 + 0xd) as *mut u64) = CONCAT53(dat_107eb103d,dat_107eb103a);
        v3 = 0x15;
        v26 = v9;
        v27 = 0x15;
        v15._0_8_ = v13 as f64 / 1048576.0;
        v15._8_8_ = 0;
        __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB6_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromdE4from(v1,v15._0_16_);
        v23._8_8_ = v34;
        v23._0_8_ = v33;
        v5 = CONCAT88(v32,v31);
        v24._0_8_ = v36;
        v10 = v1._8_8_;
        if v1._0_8_ != -1 {
          v6._0_16_ = v1._0_16_;
          v28 = v31;
          v29 = v32;
          v30 = v36;
          v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
          v5 = v3;
          v22 = v26;
          v23._0_8_ = v27;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
          v5 = CONCAT88(v31,v1._8_8_);
          v24._8_8_ = v36;
          v24._0_8_ = v35;
          v25 = v37;
          if v1._8_8_ != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
          if v9 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103565d8c */ panic!("kuna: unstructured goto to label_103565d8c");
          }
          *v9 = CONCAT35(dat_107eb1047,dat_107eb1042);
          *((v9 as i64 + 5) as *mut u64) = CONCAT53(dat_107eb104a,dat_107eb1047);
          v3 = 0xd;
          v26 = v9;
          v27 = 0xd;
          v6._0_16_ = v16;
          v28 = 0xa00000;
          v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
          v5 = v3;
          v22 = v26;
          v23._0_8_ = v27;
          __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
          v5 = CONCAT88(v31,v1._8_8_);
          v24._8_8_ = v36;
          v24._0_8_ = v35;
          v25 = v37;
          if v1._8_8_ != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u64;
          if v9 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_103565d98 */ panic!("kuna: unstructured goto to label_103565d98");
          }
          *((v9 as i64 + 7) as *mut u32) = 0x62696d5f;
          *v9 = dat_107eb104f;
          v3 = 0xb;
          v26 = v9;
          v27 = 0xb;
          __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB6_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromdE4from(v1,ZEXT816(0x4024000000000000));
          v23._8_8_ = v34;
          v23._0_8_ = v33;
          v5 = CONCAT88(v32,v31);
          v24._0_8_ = v36;
          v10 = v1._8_8_;
          if v1._0_8_ != -1 {
            v6._0_16_ = v1._0_16_;
            v28 = v31;
            v29 = v32;
            v30 = v36;
            v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
            v5 = v3;
            v22 = v26;
            v23._0_8_ = v27;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
            v5 = CONCAT88(v31,v1._8_8_);
            v24._8_8_ = v36;
            v24._0_8_ = v35;
            v25 = v37;
            if v1._8_8_ != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x12,1) as *mut u64;
            if v9 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103565da4 */ panic!("kuna: unstructured goto to label_103565da4");
            }
            *(&mut v9[2] as *mut u16) = 0x746e;
            *v9 = dat_107eb105a;
            v9[1] = dat_107eb1062;
            v3 = 0x12;
            v26 = v9;
            v27 = 0x12;
            v13 = v8[1];
            v6._0_16_ = v16;
            v28 = v13;
            v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
            v5 = v3;
            v22 = v26;
            v23._0_8_ = v27;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
            v5 = CONCAT88(v31,v1._8_8_);
            v24._8_8_ = v36;
            v24._0_8_ = v35;
            v25 = v37;
            if v1._8_8_ != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut u64;
            if v9 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
              __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
            }
            *((v9 as i64 + 0xf) as *mut u32) = 0x746e756f;
            *v9 = dat_107eb106c;
            v9[1] = dat_107eb1074;
            v3 = 0x13;
            v26 = v9;
            v27 = 0x13;
            v14 = v8[2];
            v6._0_16_ = v16;
            v28 = v14;
            v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
            v5 = v3;
            v22 = v26;
            v23._0_8_ = v27;
            __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
            v5 = CONCAT88(v31,v1._8_8_);
            v24._8_8_ = v36;
            v24._0_8_ = v35;
            v25 = v37;
            if v1._8_8_ != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut u64;
            if v9 != core::ptr::null_mut__ {
              *v9 = dat_107eb0b90;
              v9[1] = dat_107eb0b98;
              v3 = 0x10;
              v26 = v9;
              v27 = 0x10;
              v28 = 0;
              if v14 <= v13 {
                v28 = v13 - v14;
              }
              v6._0_16_ = v16;
              v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v2,&mut v3);
              v5 = v3;
              v22 = v26;
              v23._0_8_ = v27;
              __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v1,&mut v4,v10,&mut v5,v6);
              v5 = CONCAT88(v31,v1._8_8_);
              v25 = v37;
              if v1._8_8_ != -1 {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
              }
              a0[4] = v19._8_8_;
              a0[5] = v20._0_8_;
              a0[6] = v20._8_8_;
              a0[7] = v2;
              a0[8] = v21;
              *a0 = v4;
              a0[1] = v17;
              a0[2] = v18;
              a0[3] = v19._0_8_;
              return;
            }
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
          }
        }
        v1._0_8_ = v10;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107eb0fe5,0x2b,v1,0x1096ec2d0,0x1096ec310);
        v11 = v12;
// label_103565d58:
        v16 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
        v21 = SUB168(v16,8);
        v2 = SUB168(v16,0);
        v11[1] = v21;
        *(&mut v11[2] as *mut u8) = 1;
      }
    }
  }
  *a0 = 0xffffffffffffffff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103565dc8; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata
// Demangled: <agent::ModelError>::request_item_size_diagnostic_metadata
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError37request_item_size_diagnostic_metadata(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: i64; // q1 | stack - 0x160 | x0
  let mut v2: u64; // stack - 0x108
  let mut v3: [u8; 8]; // stack - 0xa0
  let mut v4: u64; // d1 | stack - 0x198
  let mut v5: u64; // d0 | stack - 0x108 | stack - 0x150
  let mut v6: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1b0 | stack - 0xf0
  let mut v7: *mut i64; // stack - 0xd8 | stack - 0xe8 | x0 | x21
  let mut v8: *mut u64; // x0
  let mut v9: u64; // x0
  let mut v10: *mut (); // x0 | x23
  let mut v11: *mut (); // x22
  let mut v12: [u8; 16]; // q0 | ram 0x10774e700 | stack - 0x1b0 | x1:x0
  let mut v13: u64; // q1 | stack - 0x190
  let mut v14: u64; // d0 | stack - 0x188
  let mut v15: [u8; 16]; // d0 | q0 | ram 0x1096ec208 | stack - 0x180
  let mut v16: [u8; 16]; // d1 | q0 | q1 | ram 0x1096ec218 | stack - 0x170
  let mut v17: i64; // stack - 0x158 | x1 | x8
  let mut v18: *mut u64; // q0 | stack - 0x100 | stack - 0x148
  let mut v19: u64; // d1 | stack - 0x140 | stack - 0x88 | stack - 0xf8 | x8
  let mut v20: u64; // q1 | stack - 0x138 | stack - 0x80
  let mut v21: [u8; 16]; // q0 | stack - 0x130 | stack - 0x78
  let mut v22: [u8; 16]; // q1 | stack - 0x120 | stack - 0x68
  let mut v23: u64; // stack - 0x110 | stack - 0x58 | x8
  let mut v24: *mut u64; // stack - 0x100 | x0
  let mut v25: u64; // stack - 0xf8 | x8
  let mut v26: *mut (); // stack - 0xe0 | x0 | x23 | x8
  let mut v27: *mut i64; // stack - 0xd8 | stack - 0xe8 | x21
  let mut v28: i64; // d0 | stack - 0x150 | stack - 0x98 | x8
  let mut v29: u64; // d1 | stack - 0x88
  let mut v30: u64; // q1 | stack - 0x80
  let mut v31: [u8; 16]; // q0 | stack - 0x78
  let mut v32: [u8; 16]; // q1 | stack - 0x68
  let mut v33: u64; // stack - 0x58 | x8
  
  if *a1 != 0x1a {
    *a0 = 0xffffffffffffffff;
    return;
  }
  v7 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v7[2] as *mut u8) != 0x1 { // branch-flip
    v12 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v17 = SUB168(v12,8);
    v1 = SUB168(v12,0);
    v7[1] = v17;
    *(&mut v7[2] as *mut u8) = 1;
  }
  else {
    v1 = *v7;
    v17 = v7[1];
  }
  *v7 = v1 + 1;
  v4 = 0;
  v13 = 8;
  v14 = 0;
  v15._0_16_ = dat_1096ec208;
  v16._0_16_ = dat_1096ec218;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xb,1) as *mut u64;
  v12 = dat_10774e700;
  if v8 != core::ptr::null_mut__ { // branch-flip
    *((v8 as i64 + 7) as *mut u32) = 0x7865646e;
    *v8 = dat_107eb107f;
    v2 = 0xb;
    v24 = v8;
    v25 = 0xb;
    v26 = a1[2] as *mut ();
    v6._0_16_ = dat_10774e700;
    v9 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v1,&mut v2);
    v5 = v2;
    v18 = v24;
    v19 = v25;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v3,&mut v4,v9,&mut v5,v6);
    v19 = v29;
    v20 = v30;
    v21._0_16_ = v31._0_16_;
    v22._0_16_ = v32._0_16_;
    v23 = v33;
    if v28 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u64;
    if v8 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035661b8 */ panic!("kuna: unstructured goto to label_1035661b8");
    }
    *((v8 as i64 + 4) as *mut u8) = 100;
    *(v8 as *mut u32) = 0x6c656966;
    v2 = 5;
    v24 = v8;
    v25 = 5;
    v11 = *((*(&mut a1[5] as *mut u8) as u64 * 8 + 0x1096ec460) as *mut *mut ());
    v7 = *((*(&mut a1[5] as *mut u8) as u64 * 8 + 0x107eb12f8) as *mut *mut i64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1) as *mut ();
    if v10 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035661c4 */ panic!("kuna: unstructured goto to label_1035661c4");
    }
    memcpy(v10,v11,v7 as u64);
    v6._8_8_ = v7 as u64;
    v6._0_8_ = 0x8000000000000003;
    v26 = v10;
    v27 = v7;
    v9 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v1,&mut v2);
    v5 = v2;
    v18 = v24;
    v19 = v25;
    __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v3,&mut v4,v9,&mut v5,v6);
    v19 = v29;
    v20 = v30;
    v21._0_16_ = v31._0_16_;
    v22._0_16_ = v32._0_16_;
    v23 = v33;
    if v28 != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xe,1) as *mut u64;
    if v8 != core::ptr::null_mut__ {
      *v8 = CONCAT26(dat_107eb109a,dat_107eb1094);
      *((v8 as i64 + 6) as *mut u64) = CONCAT62(dat_107eb109c,dat_107eb109a);
      v2 = 0xe;
      v24 = v8;
      v25 = 0xe;
      v26 = a1[3] as *mut ();
      v6._0_16_ = v12;
      v9 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v1,&mut v2);
      v5 = v2;
      v18 = v24;
      v19 = v25;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v3,&mut v4,v9,&mut v5,v6);
      v19 = v29;
      v20 = v30;
      v21._0_16_ = v31._0_16_;
      v22._0_16_ = v32._0_16_;
      v23 = v33;
      if v28 != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1) as *mut u64;
      if v8 != core::ptr::null_mut__ {
        *v8 = CONCAT35(dat_107eb10a7,dat_107eb10a2);
        *((v8 as i64 + 5) as *mut u64) = CONCAT53(dat_107eb10aa,dat_107eb10a7);
        v2 = 0xd;
        v24 = v8;
        v25 = 0xd;
        v26 = a1[4] as i64;
        v6._0_16_ = v12;
        v9 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsdNV5Aq88hmr_5agent(&mut v1,&mut v2);
        v5 = v2;
        v18 = v24;
        v19 = v25;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsdNV5Aq88hmr_5agent(v3,&mut v4,v9,&mut v5,v6);
        v19 = v29;
        v20 = v30;
        v21._0_16_ = v31._0_16_;
        v22._0_16_ = v32._0_16_;
        v23 = v33;
        if v28 != -1 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(&mut v5);
        }
        a0[4] = v15._8_8_;
        a0[5] = v16._0_8_;
        a0[6] = v16._8_8_;
        a0[7] = v1;
        a0[8] = v17;
        *a0 = v4;
        a0[1] = v13;
        a0[2] = v14;
        a0[3] = v15._0_8_;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xb);
// label_1035661b8:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
// label_1035661c4:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v7);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xe);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035661e8; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new
// Demangled: <agent::ModelError>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(mut a0: *mut u64, mut a1: *mut [u8; 16]) // return-dupe
{
  let mut v1: *mut u8; // x8
  let mut v2: u8; // b1 | b4 | ram 0x10774e810 | stack - 0x1f0 | w9
  let mut v3: u32; // w13
  let mut v4: [u8; 16]; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  let mut v5: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x118 | stack - 0x120 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x88 | stack - 0x90
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x15f | stack - 0x160 | stack - 0xd0
  let mut v7: [u8; 16]; // d1 | q1 | ram 0x1096ec298 | stack - 0x100 | stack - 0x1f0 | stack - 0x78 | stack - 0xd8 | stack - 0xe0 | stack - 0xf7 | stack - 0xf8 | x14 | x22 | x25 | x28 | x8
  let mut v8: [u8; 16]; // q6 | stack - 0x200 | stack - 0xd8
  let mut v9: [u8; 16]; // stack - 0xd8
  let mut v10: [u8; 16]; // q1 | q5 | stack - 0x1f0 | stack - 0xd8 | tmpq2
  let mut v11: u8; // h1 | h4 | ram 0x10774e811 | stack - 0x1ef
  let mut v12: u8; // ram 0x10774e812 | s1 | s4 | stack - 0x1ee
  let mut v13: u8; // ram 0x10774e813 | s1 | s4 | stack - 0x1ed
  let mut v14: u8; // d1 | d4 | ram 0x10774e814 | stack - 0x1ec
  let mut v15: u8; // d1 | d4 | ram 0x10774e815 | stack - 0x1eb
  let mut v16: u8; // d1 | d4 | ram 0x10774e816 | stack - 0x1ea
  let mut v17: u8; // d1 | d4 | ram 0x10774e817 | stack - 0x1e9
  let mut v18: u8; // q1 | q4 | ram 0x10774e818 | stack - 0x1e8
  let mut v19: u8; // q1 | q4 | ram 0x10774e819 | stack - 0x1e7
  let mut v20: u8; // q1 | q4 | ram 0x10774e81a | stack - 0x1e6
  let mut v21: u8; // q1 | q4 | ram 0x10774e81b | stack - 0x1e5
  let mut v22: u8; // q1 | q4 | ram 0x10774e81c | stack - 0x1e4
  let mut v23: u8; // q1 | q4 | ram 0x10774e81d | stack - 0x1e3
  let mut v24: u8; // q1 | q4 | ram 0x10774e81e | stack - 0x1e2
  let mut v25: u8; // q1 | q4 | ram 0x10774e81f | stack - 0x1e1
  let mut v26: [u8; 8]; // stack - 0xf0 | x20
  let mut v27: *mut u8; // stack - 0xe8 | stack - 0xf0 | x12 | x21
  let mut v28: [u8; 16]; // q0 | ram 0x107eb1718 | stack - 0x178 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x1 | x22 | x8
  let mut v29: [u8; 8]; // d0 | q0 | ram 0x1096ec288 | stack - 0x180 | stack - 0xf0 | w8 | x0 | x20 | x8
  let mut v30: [u8; 9]; // stack - 0x69
  let mut v31: [u8; 23]; // stack - 0x78 | stack - 0x80 | w8 | x28
  let mut v32: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  let mut v33: *mut u8; // d0 | d1 | stack - 0x170 | stack - 0xe0 | x0 | x1 | x8
  let mut v34: *mut i64; // q1 | stack - 0x158 | x1 | x8
  let mut v35: *mut i64; // q0 | q1 | stack - 0x128 | stack - 0x98 | x8
  let mut v36: *mut u8; // q0 | stack - 0x108 | stack - 0x200 | stack - 0xe8 | stack - 0xf0 | x0 | x10 | x12 | x21 | x22 | x26
  let mut v37: u64; // d0 | d1 | stack - 0x130 | stack - 0xa0 | w8
  let mut v38: i32; // w0
  let mut v39: *mut i64; // x0 | x23
  let mut v40: i64; // tmp_ldxn | x0 | x25 | x8 | x9
  let mut v41: *mut [u8; 16]; // x0 | x23
  let mut v42: u32; // w8
  let mut v43: u64; // x10 | x8 | x9
  let mut v44: u64; // x8
  let mut v45: *mut u8; // d1 | stack - 0x170 | stack - 0xe8 | stack - 0xf0 | x0 | x1 | x12 | x21 | x24 | x25 | x8 | x9
  let mut v46: *mut u8; // d1 | q1 | stack - 0x110 | stack - 0x168 | stack - 0x170 | x0 | x11 | x22 | x24 | x25 | x27 | x8 | x9
  let mut v47: *mut u8; // stack - 0xe8 | x0 | x22
  let mut v48: *mut u8; // x24 | x25
  let mut v49: *mut u8; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  let mut v50: *mut u8; // stack - 0x110 | x27
  let mut v51: u64; // stack - 0x100 | stack - 0x78 | x28
  let mut v52: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v53: u8; // b0 | tmps1
  let mut v54: [u8; 16]; // b0 | d0 | h0 | q0 | s0
  let mut v55: [u8; 16]; // b0 | d0 | h0 | q0 | q1 | s0 | tmpq2
  let mut v56: u8; // b0 | tmps1
  let mut v57: u8; // b0 | tmps1
  let mut v58: u8; // b0 | tmps1
  let mut v59: u8; // b0 | tmps1
  let mut v60: u8; // b0 | tmps1
  let mut v61: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v62: [u8; 16]; // h0 | q0
  let mut v63: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v64: [u8; 16]; // h0 | q0
  let mut v65: i16; // h0 | w2
  let mut v66: [u8; 16]; // d0 | h0 | q0 | q7 | s0 | stack - 0x220 | tmpd1 | tmpq1 | tmps1
  let mut v67: [u8; 16]; // h0 | q0
  let mut v68: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v69: [u8; 16]; // h0 | q0
  let mut v70: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v71: [u8; 16]; // h0 | q0
  let mut v72: [u8; 16]; // d0 | h0 | q0 | s0 | tmpd1 | tmpq1 | tmps1
  let mut v73: [u8; 16]; // h0 | q0
  let mut v74: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v75: [u8; 16]; // q0 | s0
  let mut v76: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v77: [u8; 16]; // q0 | s0
  let mut v78: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v79: [u8; 16]; // q0 | s0
  let mut v80: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v81: [u8; 16]; // q0 | s0
  let mut v82: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v83: [u8; 16]; // q0 | s0
  let mut v84: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v85: [u8; 16]; // q0 | s0
  let mut v86: [u8; 16]; // d0 | q0
  let mut v87: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v88: [u8; 16]; // d0 | q0
  let mut v89: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v90: [u8; 16]; // d0 | q0
  let mut v91: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v92: [u8; 16]; // d0 | q0
  let mut v93: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v94: [u8; 16]; // d0 | q0
  let mut v95: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v96: [u8; 16]; // d0 | q0
  let mut v97: [u8; 16]; // d0 | q0 | s0 | tmps1
  let mut v98: [u8; 16]; // d0 | q0
  let mut v99: [u8; 16]; // d0 | q0 | tmpd1
  let mut v100: [u8; 16]; // d0 | q0
  let mut v101: [u8; 16]; // d0 | q0 | tmpd1
  let mut v102: [u8; 16]; // d0 | q0
  let mut v103: [u8; 16]; // d0 | q0 | tmpd1
  let mut v104: [u8; 16]; // d0 | q0
  let mut v105: [u8; 16]; // d0 | q0 | tmpd1
  let mut v106: [u8; 16]; // d0 | q0
  let mut v107: [u8; 16]; // d0 | q0 | tmpd1
  let mut v108: [u8; 16]; // d0 | q0
  let mut v109: [u8; 16]; // d0 | q0 | tmpd1
  let mut v110: [u8; 16]; // q0 | tmpd2
  let mut v111: [u8; 16]; // q0 | tmpd2
  let mut v112: [u8; 16]; // q0 | tmpd2
  let mut v113: [u8; 16]; // q0 | tmpd2
  let mut v114: [u8; 16]; // q0 | tmpd2
  let mut v115: [u8; 16]; // q0 | tmpd2
  let mut v116: [u8; 16]; // d0 | q0 | tmpd1
  let mut v117: [u8; 16]; // d0 | q0 | tmpd1
  let mut v118: [u8; 16]; // d0 | q0 | tmpd1
  let mut v119: [u8; 16]; // d0 | q0 | tmpd1
  let mut v120: [u8; 16]; // d0 | q0 | tmpd1
  let mut v121: [u8; 16]; // d0 | q0 | tmpd1
  let mut v122: [u8; 16]; // q0 | tmpd2
  let mut v123: [u8; 16]; // q0 | tmpd2
  let mut v124: [u8; 16]; // q0 | tmpd2
  let mut v125: [u8; 16]; // q0 | tmpd2
  let mut v126: [u8; 16]; // q0 | tmpd2
  let mut v127: [u8; 16]; // q0 | tmpd2
  let mut v128: [u8; 16]; // d0 | q0 | tmpd1
  let mut v129: [u8; 16]; // d0 | q0 | tmpd1
  let mut v130: [u8; 16]; // d0 | q0 | tmpd1
  let mut v131: [u8; 16]; // d0 | q0 | tmpd1
  let mut v132: [u8; 16]; // d0 | q0 | tmpd1
  let mut v133: [u8; 16]; // d0 | q0 | tmpd1
  let mut v134: [u8; 16]; // q0 | tmpd2
  let mut v135: [u8; 16]; // q0 | tmpd2
  let mut v136: [u8; 16]; // q0 | tmpd2
  let mut v137: [u8; 16]; // q0 | tmpd2
  let mut v138: [u8; 16]; // q0 | tmpd2
  let mut v139: [u8; 16]; // q0 | tmpd2
  let mut v140: [u8; 16]; // d0 | q0 | tmpd1
  let mut v141: [u8; 16]; // d0 | q0 | tmpd1
  let mut v142: [u8; 16]; // d0 | q0 | tmpd1
  let mut v143: [u8; 16]; // d0 | q0 | tmpd1
  let mut v144: [u8; 16]; // d0 | q0 | tmpd1
  let mut v145: [u8; 16]; // d0 | q0 | tmpd1
  let mut v146: [u8; 16]; // q0 | tmpd2
  let mut v147: [u8; 16]; // q0 | tmpd2
  let mut v148: [u8; 16]; // q0 | tmpd2
  let mut v149: [u8; 16]; // q0 | tmpd2
  let mut v150: [u8; 16]; // q0 | tmpd2
  let mut v151: [u8; 16]; // q0 | tmpd2
  let mut v152: u64; // d0 | q0 | stack - 0xe0 | x25
  let mut v153: u64; // d1 | q0
  let mut v154: [u8; 16]; // b1 | q1
  let mut v155: [u8; 16]; // b1 | q1
  let mut v156: [u8; 16]; // b1 | q1
  let mut v157: u64; // q1
  let mut v158: u8; // b16 | stack - 0x230
  let mut v159: u8; // h16 | stack - 0x22f
  let mut v160: u8; // s16 | stack - 0x22e
  let mut v161: u8; // s16 | stack - 0x22d
  let mut v162: u8; // d16 | stack - 0x22c
  let mut v163: u8; // d16 | stack - 0x22b
  let mut v164: u8; // d16 | stack - 0x22a
  let mut v165: u8; // d16 | stack - 0x229
  let mut v166: u8; // q16 | stack - 0x228
  let mut v167: u8; // q16 | stack - 0x227
  let mut v168: u8; // q16 | stack - 0x226
  let mut v169: u8; // q16 | stack - 0x225
  let mut v170: u8; // q16 | stack - 0x224
  let mut v171: u8; // q16 | stack - 0x223
  let mut v172: u8; // q16 | stack - 0x222
  let mut v173: u8; // q16 | stack - 0x221
  let mut v174: u8; // b17 | stack - 0x240
  let mut v175: u8; // h17 | stack - 0x23f
  let mut v176: u8; // s17 | stack - 0x23e
  let mut v177: u8; // s17 | stack - 0x23d
  let mut v178: u8; // d17 | stack - 0x23c
  let mut v179: u8; // d17 | stack - 0x23b
  let mut v180: u8; // d17 | stack - 0x23a
  let mut v181: u8; // d17 | stack - 0x239
  let mut v182: u8; // q17 | stack - 0x238
  let mut v183: u8; // q17 | stack - 0x237
  let mut v184: u8; // q17 | stack - 0x236
  let mut v185: u8; // q17 | stack - 0x235
  let mut v186: u8; // q17 | stack - 0x234
  let mut v187: u8; // q17 | stack - 0x233
  let mut v188: u8; // q17 | stack - 0x232
  let mut v189: u8; // q17 | stack - 0x231
  let mut v190: u8; // b18 | stack - 0x250
  let mut v191: u8; // h18 | stack - 0x24f
  let mut v192: u8; // s18 | stack - 0x24e
  let mut v193: u8; // s18 | stack - 0x24d
  let mut v194: u8; // d18 | stack - 0x24c
  let mut v195: u8; // d18 | stack - 0x24b
  let mut v196: u8; // d18 | stack - 0x24a
  let mut v197: u8; // d18 | stack - 0x249
  let mut v198: u8; // q18 | stack - 0x248
  let mut v199: u8; // q18 | stack - 0x247
  let mut v200: u8; // q18 | stack - 0x246
  let mut v201: u8; // q18 | stack - 0x245
  let mut v202: u8; // q18 | stack - 0x244
  let mut v203: u8; // q18 | stack - 0x243
  let mut v204: u8; // q18 | stack - 0x242
  let mut v205: u8; // q18 | stack - 0x241
  let mut v206: [u8; 16]; // q6 | stack - 0x1f8 | stack - 0x200
  let mut v207: [u8; 16]; // b1 | b4 | d1 | d4 | h1 | h4 | q1 | q4 | q5 | ram 0x10774e810 | ram 0x10774e811 | ram 0x10774e812 | ram 0x10774e813 | ram 0x10774e814 | ram 0x10774e815 | ram 0x10774e816 | ram 0x10774e817 | ram 0x10774e818 | ram 0x10774e819 | ram 0x10774e81a | ram 0x10774e81b | ram 0x10774e81c | ram 0x10774e81d | ram 0x10774e81e | ram 0x10774e81f | s1 | s4 | stack - 0x1e1 | stack - 0x1e2 | stack - 0x1e3 | stack - 0x1e4 | stack - 0x1e5 | stack - 0x1e6 | stack - 0x1e7 | stack - 0x1e8 | stack - 0x1e9 | stack - 0x1ea | stack - 0x1eb | stack - 0x1ec | stack - 0x1ed | stack - 0x1ee | stack - 0x1ef | stack - 0x1f0 | stack - 0xe0 | x14 | x8
  let mut v208: u64; // d0 | stack - 0x150 | stack - 0x1e0
  let mut v209: u64; // q0 | stack - 0x148 | stack - 0x1d8
  let mut v210: u64; // d0 | d1 | stack - 0x140 | stack - 0x1d0 | stack - 0xb0
  let mut v211: u64; // q0 | q1 | stack - 0x138 | stack - 0x1c8 | stack - 0xa8
  let mut v212: u64; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0xa0
  let mut v213: *mut i64; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x98
  let mut v214: u64; // d0 | d1 | stack - 0x120 | stack - 0x1b0 | stack - 0x90
  let mut v215: u64; // q0 | q1 | stack - 0x118 | stack - 0x1a8 | stack - 0x88
  let mut v216: *mut u8; // d0 | d1 | stack - 0x170 | stack - 0x1a0 | stack - 0xe0
  let mut v217: *mut u8; // q0 | q1 | stack - 0x168 | stack - 0x198 | stack - 0xd8 | stack - 0xe8
  let mut v218: u64; // d1 | stack - 0x190 | stack - 0xe0
  let mut v219: *mut i64; // q1 | stack - 0x158 | stack - 0x188
  let mut v220: *mut u8; // q0 | q1 | stack - 0x168 | stack - 0xd8 | x0
  let mut v221: u8; // stack - 0x160 | w8
  let mut v222: [u8; 7]; // stack - 0x15f
  let mut v223: u64; // d0 | d1 | stack - 0x140 | stack - 0xb0
  let mut v224: u64; // q0 | q1 | stack - 0x138 | stack - 0xa8
  let mut v225: u64; // d0 | d1 | stack - 0x120 | stack - 0x90
  let mut v226: u64; // q0 | q1 | stack - 0x118 | stack - 0x88
  let mut v227: *mut u8; // stack - 0x110 | x27
  let mut v228: *mut u8; // stack - 0x108 | stack - 0x200 | stack - 0xe8 | x26
  let mut v229: u8; // stack - 0xf8
  let mut v230: [u8; 7]; // stack - 0xf7
  let mut v231: [u8; 16]; // d0 | q0 | stack - 0x150 | stack - 0xc0
  let mut v232: u64; // d0 | stack - 0x140 | stack - 0xb0
  let mut v233: u64; // q0 | stack - 0x138 | stack - 0xa8
  let mut v234: u64; // d1 | stack - 0x130 | stack - 0xa0
  let mut v235: *mut i64; // q1 | stack - 0x128 | stack - 0x98
  let mut v236: u64; // d0 | stack - 0x120 | stack - 0x90
  let mut v237: u64; // q0 | stack - 0x118 | stack - 0x88
  
  if *(*a1 as *mut i64) != 0x19 {
    /* kuna: unstructured goto to label_1035662a4 */ panic!("kuna: unstructured goto to label_1035662a4");
  }
  v39 = *(&mut (*a1)[8] as *mut *mut i64);
  v28._0_16_ = dat_107eb1718;
  v40 = (**((*v39 + 0x20) as *mut *mut *const ()))(v39,v28);
  if v40 != 0 { // branch-flip
    v29._0_16_ = ZEXT816(1) << 0x40;
    v8._8_8_ = 0;
    v8._0_8_ = v7._8_8_;
    v7._0_16_ = v8._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(v40 + 0x18,v28);
  }
  else {
    v29._0_16_ = ZEXT816(1) << 0x40;
    v10._8_8_ = 0;
    v10._0_8_ = v7._8_8_;
    v7._0_16_ = v10._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut (*a1)[8],v28);
  }
  while v38 != 0 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorOutputOther_,0x37,v30,0x1096ec2f0,0x1096ec3d0);
// label_1035662a4:
    v29._0_16_ = ZEXT816(1) << 0x40;
    v9._8_8_ = 0;
    v9._0_8_ = v7._8_8_;
    v7._0_16_ = v9._0_16_ << 0x40;
    v33 = 0x60000020 as *mut u8;
    v28._8_8_ = 0x1096ec3a0;
    v28._0_8_ = v29 as u64;
    v38 = __RNvXsy_Cs275vtTs9oZI_19language_model_coreNtB5_28LanguageModelCompletionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,v28);
  }
  v26 = v29._0_8_;
  v27 = v36;
  v47 = v7._0_8_ as *mut u8;
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v36,v7._0_8_,0x107eb0e0f,0xf);
  v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
  if v29._0_8_ == 1 {
    v40 = v47 as i64 - v7._0_8_;
    v48 = &mut v27[v7._0_8_];
    __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v48,v40,0x107eb0e1e,2);
    v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
    if (v29._0_4_ & 1 != 0 && (v36 != core::ptr::null_mut__)) {
      v46 = v48;
      if v36 != 0x1 as *mut u8 { // branch-flip
        if *v48 == 0x2b {
          v46 = &mut v48[1];
        }
        v43 = v36 as i64 - (*v48 == 0x2b) as u64;
      }
      else {
        v2 = *v48;
        v42 = 0xff;
        if (v2 == 0x2b || (v2 == 0x2d)) {
          /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
        }
        v43 = (v2 != 0x2b) as u64;
        if v2 == 0x2b {
          v46 = &mut v48[1];
        }
      }
      if 0x11 <= v43 {
        v50 = core::ptr::null_mut__;
        loop {
          if v43 == 0 {
            /* kuna: unstructured goto to label_1035663c4 */ panic!("kuna: unstructured goto to label_1035663c4");
          }
          if SUB168(ZEXT816(v50) * ZEXT816(10),8) != 0 {
            /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
          }
          v45 = &mut v46[1];
          v44 = v50 as i64 * 10;
          v3 = *v46 as u32 - 0x30;
          v50 = (v44 + v3) as *mut u8;
          v42 = 0xff;
          if v3 > 9 {
            /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
          }
          v43 -= 1;
          v46 = v45;
          if !(!CARRY8(v44,v3 as u64)) {
            break;
          }
        }
        /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
      }
      v50 = core::ptr::null_mut__;
      while v43 != 0 {
        v45 = &mut v46[1];
        if 9 < *v46 as u32 - 0x30 {
          /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
        }
        v50 = (v50 as i64 * 10 + (*v46 as u32 - 0x30) as u64) as *mut u8;
        v43 -= 1;
        v46 = v45;
      }
// label_1035663c4:
      v207._0_8_ = v7._0_8_;
      __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&mut v48[v7._0_8_],v40 - v7._0_8_,0x107eb0e20,0x13);
      v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
      if v29._0_8_ == 1 {
        v49 = v36;
        __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e33,0x26);
        v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
        if v29._0_8_ == 1 {
          v46 = &mut v27[v7._0_8_];
          __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v46,v47 as i64 - v7._0_8_,0x107eb0e59,0x1f);
          v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
          if (v29._0_4_ & 1 != 0 && (v36 != core::ptr::null_mut__)) {
            if v36 != 0x1 as *mut u8 { // branch-flip
              v2 = *v46;
            }
            else {
              v2 = *v46;
              v42 = 0xff;
              if v2 == 0x2b {
                /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
              }
              v206._0_8_ = v49 as u64;
              if v2 == 0x2d {
                /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
              }
            }
            v206._0_8_ = v49 as u64;
            if v2 == 0x2b {
              v46 = &mut v46[1];
            }
            v43 = v36 as i64 - (v2 == 0x2b) as u64;
            if 0x11 <= v43 {
              v49 = core::ptr::null_mut__;
              loop {
                if v43 == 0 {
                  /* kuna: unstructured goto to label_10356657c */ panic!("kuna: unstructured goto to label_10356657c");
                }
                if SUB168(ZEXT816(v49) * ZEXT816(10),8) != 0 {
                  /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
                }
                v45 = &mut v46[1];
                v44 = v49 as i64 * 10;
                v3 = *v46 as u32 - 0x30;
                v49 = (v44 + v3) as *mut u8;
                v42 = 0xff;
                if v3 > 9 {
                  /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
                }
                v43 -= 1;
                v46 = v45;
                if !(!CARRY8(v44,v3 as u64)) {
                  break;
                }
              }
              /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
            }
            v49 = core::ptr::null_mut__;
            while v43 != 0 {
              v45 = &mut v46[1];
              if 9 < *v46 as u32 - 0x30 {
                /* kuna: unstructured goto to label_1035665fc */ panic!("kuna: unstructured goto to label_1035665fc");
              }
              v49 = (v49 as i64 * 10 + (*v46 as u32 - 0x30) as u64) as *mut u8;
              v43 -= 1;
              v46 = v45;
            }
// label_10356657c:
            __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,v27,v47,0x107eb0e59,0x1f);
            v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
            if v29._0_8_ == 1 {
              v152 = v7._0_8_;
              __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v28,&mut v27[v7._0_8_],v47 as i64 - v7._0_8_,0x107eb0e78,9);
              v41 = __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher10next_match(v29,v28) as *mut [u8; 16];
              if v29._0_4_ & 1 != 0 {
                v41 = v31 as *mut [u8; 16];
                __RNvMsv_NtCs8Mbv00yxnRz_4core3numj16from_ascii_radix(v41,&mut v27[v152],v36);
                if v31[0] & 1 == 0 {
                  /* kuna: unstructured goto to label_103566f30 */ panic!("kuna: unstructured goto to label_103566f30");
                }
              }
            }
          }
        }
      }
    }
  }
// label_1035665fc:
  v42 = 0xff;
// label_103566600:
  v25 = dat_10774e81f;
  v24 = dat_10774e81e;
  v23 = dat_10774e81d;
  v22 = dat_10774e81c;
  v21 = dat_10774e81b;
  v20 = dat_10774e81a;
  v19 = dat_10774e819;
  v18 = dat_10774e818;
  v17 = dat_10774e817;
  v16 = dat_10774e816;
  v15 = dat_10774e815;
  v14 = dat_10774e814;
  v13 = dat_10774e813;
  v12 = dat_10774e812;
  v11 = dat_10774e811;
  v2 = dat_10774e810;
  v223 = *(a1[4] as *mut u64);
  v224 = *(&mut a1[4][8] as *mut u64);
  v37 = *(a1[5] as *mut u64);
  v35 = *(&mut a1[5][8] as *mut *mut i64);
  v225 = *(a1[6] as *mut u64);
  v226 = *(&mut a1[6][8] as *mut u64);
  v28._0_16_ = *a1;
  v33 = *(a1[1] as *mut *mut u8);
  v220 = *(&mut a1[1][8] as *mut *mut u8);
  v34 = *(&mut a1[2][8] as *mut *mut i64);
  v32._0_16_ = a1[3];
  v222 = ((*(a1[2] as *mut u64) as u64) >> 8) as [u8; 7];
  v221 = *(a1[2] as *mut u64) as u8;
  v229 = v42 as u8;
  v227 = v50;
  v228 = v49;
  if v42 != 0xff { // branch-flip
    v36 = v49;
    v29._0_8_ = v50 as [u8; 8];
    v7[8] = v229;
    v7._0_8_ = v51;
    v7._9_7_ = v230;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
    if v41 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103566f24 */ panic!("kuna: unstructured goto to label_103566f24");
    }
    v152 = *(&mut a1[4][8] as *mut u64);
    v153 = *(a1[5] as *mut u64);
    v157 = *(&mut a1[5][8] as *mut u64);
    *(v41[4] as *mut u64) = *(a1[4] as *mut u64);
    *(&mut v41[4][8] as *mut u64) = v152;
    *(v41[5] as *mut u64) = v153;
    *(&mut v41[5][8] as *mut u64) = v157;
    v152 = *(&mut a1[6][8] as *mut u64);
    *(v41[6] as *mut u64) = *(a1[6] as *mut u64);
    *(&mut v41[6][8] as *mut u64) = v152;
    v152 = *(&mut (*a1)[8] as *mut u64);
    v153 = *(a1[1] as *mut u64);
    v157 = *(&mut a1[1][8] as *mut u64);
    *(*v41 as *mut u64) = *(*a1 as *mut u64);
    *(&mut (*v41)[8] as *mut u64) = v152;
    *(v41[1] as *mut u64) = v153;
    *(&mut v41[1][8] as *mut u64) = v157;
    v157 = *(&mut a1[2][8] as *mut u64);
    v152 = *(a1[3] as *mut u64);
    v153 = *(&mut a1[3][8] as *mut u64);
    *(v41[2] as *mut u64) = *(a1[2] as *mut u64);
    *(&mut v41[2][8] as *mut u64) = v157;
    *(v41[3] as *mut u64) = v152;
    *(&mut v41[3][8] as *mut u64) = v153;
    v216 = v29._0_8_ as *mut u8;
    v217 = v36;
    v218 = v7._0_8_;
    v219 = v7._8_8_ as *mut i64;
    v47 = 0x1a as *mut u8;
  }
  else {
    if v47 < (0x19 as *mut u8) {
      if (v47 == 0x18 as *mut u8 && ((*(v27 as *mut i64) == 0x20747865746e6f43 && *(&mut v27[8] as *mut i64) == 0x6520776f646e6977) && *(&mut v27[0x10] as *mut i64) == 0x3a64656465656378)) {
        /* kuna: unstructured goto to label_1035668b0 */ panic!("kuna: unstructured goto to label_1035668b0");
      }
// label_103566748:
      if v28._0_8_ != 0x15 { // branch-flip
        v40 = v28._0_8_ - 0xf;
        if v28._0_8_ <= 0xe {
          v40 = 2;
        }
      }
      else {
        v41 = __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment(&mut v32[8]) as *mut [u8; 16];
        if v41 as u64 & 1 != 0 {
          v47 = 0x1e as *mut u8;
          /* kuna: unstructured goto to label_1035668b4 */ panic!("kuna: unstructured goto to label_1035668b4");
        }
        v40 = v28._0_8_ - 0xf;
        if v28._0_8_ <= 0xe {
          v40 = 2;
        }
      }
      if v40 != 2 { // branch-flip
        if v40 == 6 {
          __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v29,&mut v32[8]);
          v47 = __RINvYNtCs6SvTSpOxgPN_6anyhow5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvBw_3any5checkRDNtNtBE_5error5ErrorEL_NCNvCsdNV5Aq88hmr_5agent20sign_in_was_rejected0E0INtNtNtBE_3ops12control_flow11ControlFlowuEEB2n_(v29) as *mut u8;
          v46 = v47;
          if (v29._0_8_ != 0 && (v7._0_8_ != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29._0_8_,v7._0_8_ << 4,8);
          }
// label_1035667ac:
          if v46 as u64 & 1 != 0 {
            v7._8_8_ = v220 as u64;
            v7._0_8_ = v33 as u64;
            v6._1_7_ = v222;
            v6[0] = v221;
            v6._8_8_ = v34 as u64;
            v29._0_16_ = v28._0_16_;
            v231._0_16_ = v32._0_16_;
            v232 = v223;
            v233 = v224;
            v234 = v37;
            v235 = v35;
            v236 = v225;
            v237 = v226;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v41 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
            if v41 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103566f24 */ panic!("kuna: unstructured goto to label_103566f24");
            }
            *(v41[4] as *mut u64) = v232;
            *(&mut v41[4][8] as *mut u64) = v233;
            *(v41[5] as *mut u64) = v234;
            *(&mut v41[5][8] as *mut *mut i64) = v235;
            *(v41[6] as *mut u64) = v236;
            *(&mut v41[6][8] as *mut u64) = v237;
            *(*v41 as *mut [u8; 8]) = v29._0_8_;
            *(&mut (*v41)[8] as *mut *mut u8) = v36;
            *(v41[1] as *mut u64) = v7._0_8_;
            *(&mut v41[1][8] as *mut u64) = v7._8_8_;
            v47 = 0x1f as *mut u8;
            *(v41[2] as *mut u64) = v6._0_8_;
            *(&mut v41[2][8] as *mut u64) = v6._8_8_;
            *(v41[3] as *mut u64) = v231._0_8_;
            *(&mut v41[3][8] as *mut u64) = v231._8_8_;
            /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
          }
        }
      }
      else if v28._0_8_ == 3 {
        v7._0_8_ = dat_1096ec298;
        v29._0_16_ = dat_1096ec288;
        v46 = __RNvXs3_CskHCSF5ZmGcm_8smol_strNtB5_7SmolStrNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v37,v29) as *mut u8;
        /* kuna: unstructured goto to label_1035667ac */ panic!("kuna: unstructured goto to label_1035667ac");
      }
      v218 = CONCAT71(v222,v221);
      v216 = v33;
      v217 = v220;
      v219 = v34;
      v208 = v32._0_8_;
      v209 = v32._8_8_;
      v210 = v223;
      v211 = v224;
      v212 = v37;
      v213 = v35;
      v214 = v225;
      v215 = v226;
      v41 = v28._8_8_ as *mut [u8; 16];
      v47 = v28._0_8_ as *mut u8;
      /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
    }
    if v47 <= (0x26 as *mut u8) {
      v46 = &mut v47[1];
      v47 = 0x1b as *mut u8;
      v45 = v27;
      loop {
        if (*(v45 as *mut i64) == 0x20747865746e6f43 && *(&mut v45[8] as *mut i64) == 0x6520776f646e6977) && *(&mut v45[0x10] as *mut i64) == 0x3a64656465656378 {
          /* kuna: unstructured goto to label_1035668b4 */ panic!("kuna: unstructured goto to label_1035668b4");
        }
        v45 = &mut v45[1];
        v46 = &mut v46[-1];
        if !((0x19 as *mut u8) <= v46) {
          break;
        }
      }
      /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
    }
    v36 = v47;
    v29._0_8_ = v27 as [u8; 8];
    v7._8_8_ = 0x17;
    v7._0_8_ = 0x107eb10b0;
    if 0x58 <= v47 { // branch-flip
      v48 = core::ptr::null_mut__;
      v46 = &mut v27[0x27];
      loop {
        v45 = &mut v48[v46 as i64];
        v190 = *v45;
        v191 = v45[1];
        v192 = v45[2];
        v193 = v45[3];
        v194 = v45[4];
        v195 = v45[5];
        v196 = v45[6];
        v197 = v45[7];
        v198 = v45[8];
        v199 = v45[9];
        v200 = v45[10];
        v201 = v45[0xb];
        v202 = v45[0xc];
        v203 = v45[0xd];
        v204 = v45[0xe];
        v205 = v45[0xf];
        v55[0] = -(v45[-0x27] == 0x43) & -(v45[-0x10] == 0x3a);
        v55[1] = -(v45[-0x26] == 0x43) & -(v45[-0xf] == 0x3a);
        v55[2] = -(v45[-0x25] == 0x43) & -(v45[-0xe] == 0x3a);
        v55[3] = -(v45[-0x24] == 0x43) & -(v45[-0xd] == 0x3a);
        v55[4] = -(v45[-0x23] == 0x43) & -(v45[-0xc] == 0x3a);
        v55[5] = -(v45[-0x22] == 0x43) & -(v45[-0xb] == 0x3a);
        v55[6] = -(v45[-0x21] == 0x43) & -(v45[-10] == 0x3a);
        v55[7] = -(v45[-0x20] == 0x43) & -(v45[-9] == 0x3a);
        v55[8] = -(v45[-0x1f] == 0x43) & -(v45[-8] == 0x3a);
        v55[9] = -(v45[-0x1e] == 0x43) & -(v45[-7] == 0x3a);
        v55[10] = -(v45[-0x1d] == 0x43) & -(v45[-6] == 0x3a);
        v55[0xb] = -(v45[-0x1c] == 0x43) & -(v45[-5] == 0x3a);
        v55[0xc] = -(v45[-0x1b] == 0x43) & -(v45[-4] == 0x3a);
        v55[0xd] = -(v45[-0x1a] == 0x43) & -(v45[-3] == 0x3a);
        v55[0xe] = -(v45[-0x19] == 0x43) & -(v45[-2] == 0x3a);
        v55[0xf] = -(v45[-0x18] == 0x43) & -(v45[-1] == 0x3a);
        v174 = v45[-0x17];
        v175 = v45[-0x16];
        v176 = v45[-0x15];
        v177 = v45[-0x14];
        v178 = v45[-0x13];
        v179 = v45[-0x12];
        v180 = v45[-0x11];
        v181 = v45[-0x10];
        v182 = v45[-0xf];
        v183 = v45[-0xe];
        v184 = v45[-0xd];
        v185 = v45[-0xc];
        v186 = v45[-0xb];
        v187 = v45[-10];
        v188 = v45[-9];
        v189 = v45[-8];
        v66._0_16_ = *(&mut v45[-7] as *mut [u8; 16]);
        v10._0_16_ = *(&mut v45[9] as *mut [u8; 16]);
        v158 = v45[0x10];
        v159 = v45[0x11];
        v160 = v45[0x12];
        v161 = v45[0x13];
        v162 = v45[0x14];
        v163 = v45[0x15];
        v164 = v45[0x16];
        v165 = v45[0x17];
        v166 = v45[0x18];
        v167 = v45[0x19];
        v168 = v45[0x1a];
        v169 = v45[0x1b];
        v170 = v45[0x1c];
        v171 = v45[0x1d];
        v172 = v45[0x1e];
        v173 = v45[0x1f];
        v8._0_16_ = *(&mut v45[0x20] as *mut [u8; 16]);
        v156._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v45[-1] == 0x3a),CONCAT17(-(v45[-2] == 0x3a),CONCAT16(-(v45[-3] == 0x3a),CONCAT15(-(v45[-4] == 0x3a),CONCAT14(-(v45[-5] == 0x3a),CONCAT13(-(v45[-6] == 0x3a),CONCAT12(-(v45[-7] == 0x3a),CONCAT11(-(v45[-8] == 0x3a),-(v45[-9] == 0x3a)))))))))) << 0x38,1);
        v156[0] = NEON_umaxv(v55._0_16_,1);
        if SUB164(v156._0_16_,0) & 1 != 0 { // branch-flip
          v59 = v55[0] & v2;
          v70[1] = v55[1] & v11;
          v70[2] = v55[2] & v12;
          v70[3] = v55[3] & v13;
          v70[4] = v55[4] & v14;
          v70[5] = v55[5] & v15;
          v70[6] = v55[6] & v16;
          v70[7] = v55[7] & v17;
          v70[8] = v55[8] & v18;
          v70[9] = v55[9] & v19;
          v70[10] = v55[10] & v20;
          v70[0xb] = v55[0xb] & v21;
          v70[0xc] = v55[0xc] & v22;
          v70[0xd] = v55[0xd] & v23;
          v70[0xe] = v55[0xe] & v24;
          v70[0xf] = v55[0xf] & v25;
          v55._0_16_ = NEON_ext(v70._0_16_,v70._0_16_,8,1);
          v82._0_4_ = (v70[1] as u32) << 0x10;
          v82._5_11_ = SUB1611(v70._0_16_,5);
          v82[4] = v70[2];
          v95._7_9_ = SUB169(v70._0_16_,7);
          v95._0_6_ = SUB166(v82._0_16_,0);
          v95[6] = v70[3];
          v107._9_7_ = SUB167(v70._0_16_,9);
          v107._0_8_ = SUB168(v95._0_16_,0);
          v107[8] = v70[4];
          v120._11_5_ = SUB165(v70._0_16_,0xb);
          v120._0_10_ = SUB1610(v107._0_16_,0);
          v120[10] = v70[5];
          v132._13_3_ = SUB163(v70._0_16_,0xd);
          v132._0_12_ = SUB1612(v120._0_16_,0);
          v132[0xc] = v70[6];
          v144._0_14_ = SUB1614(v132._0_16_,0);
          v144[0xe] = v70[7];
          v144[0xf] = v70[0xf];
          v71._2_14_ = SUB1614(v144._0_16_,2);
          v71._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v59);
          v83._4_12_ = SUB1612(v144._0_16_,4);
          v83._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v71._0_16_,0));
          v94._6_10_ = SUB1610(v144._0_16_,6);
          v94._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v83._0_16_,0));
          v106._8_8_ = SUB168(v144._0_16_,8);
          v106._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v94._0_16_,0));
          v114._10_6_ = SUB166(v144._0_16_,10);
          v114._0_9_ = SUB169(v106._0_16_,0);
          v114[9] = SUB161(v55._0_16_,4);
          v126._12_4_ = SUB164(v144._0_16_,0xc);
          v126._0_11_ = SUB1611(v114._0_16_,0);
          v126[0xb] = SUB161(v55._0_16_,5);
          v138._14_2_ = SUB162(v144._0_16_,0xe);
          v138._0_13_ = SUB1613(v126._0_16_,0);
          v138[0xd] = SUB161(v55._0_16_,6);
          v150._0_15_ = SUB1615(v138._0_16_,0);
          v150[0xf] = SUB161(v55._0_16_,7);
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v48,v71._0_2_ + ((v83._0_4_ as u32) >> 0x10) as i16 + ((v94._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v106._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v70[4]) + CONCAT11(SUB161(v55._0_16_,5),v70[5]) + CONCAT11(SUB161(v55._0_16_,6),v70[6]) + SUB162(v150._0_16_,0xe),0) as *mut [u8; 16];
          a1 = v41;
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        else {
          a1 = core::ptr::null_mut__;
        }
        v56 = -(v174 == 0x43) & -(v190 == 0x3a) & v2;
        v63[1] = -(v175 == 0x43) & -(v191 == 0x3a) & v11;
        v63[2] = -(v176 == 0x43) & -(v192 == 0x3a) & v12;
        v63[3] = -(v177 == 0x43) & -(v193 == 0x3a) & v13;
        v63[4] = -(v178 == 0x43) & -(v194 == 0x3a) & v14;
        v63[5] = -(v179 == 0x43) & -(v195 == 0x3a) & v15;
        v63[6] = -(v180 == 0x43) & -(v196 == 0x3a) & v16;
        v63[7] = -(v181 == 0x43) & -(v197 == 0x3a) & v17;
        v63[8] = -(v182 == 0x43) & -(v198 == 0x3a) & v18;
        v63[9] = -(v183 == 0x43) & -(v199 == 0x3a) & v19;
        v63[10] = -(v184 == 0x43) & -(v200 == 0x3a) & v20;
        v63[0xb] = -(v185 == 0x43) & -(v201 == 0x3a) & v21;
        v63[0xc] = -(v186 == 0x43) & -(v202 == 0x3a) & v22;
        v63[0xd] = -(v187 == 0x43) & -(v203 == 0x3a) & v23;
        v63[0xe] = -(v188 == 0x43) & -(v204 == 0x3a) & v24;
        v63[0xf] = -(v189 == 0x43) & -(v205 == 0x3a) & v25;
        v55._0_16_ = NEON_ext(v63._0_16_,v63._0_16_,8,1);
        v76._0_4_ = (v63[1] as u32) << 0x10;
        v76._5_11_ = SUB1611(v63._0_16_,5);
        v76[4] = v63[2];
        v89._7_9_ = SUB169(v63._0_16_,7);
        v89._0_6_ = SUB166(v76._0_16_,0);
        v89[6] = v63[3];
        v101._9_7_ = SUB167(v63._0_16_,9);
        v101._0_8_ = SUB168(v89._0_16_,0);
        v101[8] = v63[4];
        v117._11_5_ = SUB165(v63._0_16_,0xb);
        v117._0_10_ = SUB1610(v101._0_16_,0);
        v117[10] = v63[5];
        v129._13_3_ = SUB163(v63._0_16_,0xd);
        v129._0_12_ = SUB1612(v117._0_16_,0);
        v129[0xc] = v63[6];
        v141._0_14_ = SUB1614(v129._0_16_,0);
        v141[0xe] = v63[7];
        v141[0xf] = v63[0xf];
        v64._2_14_ = SUB1614(v141._0_16_,2);
        v64._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v56);
        v77._4_12_ = SUB1612(v141._0_16_,4);
        v77._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v64._0_16_,0));
        v88._6_10_ = SUB1610(v141._0_16_,6);
        v88._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v77._0_16_,0));
        v100._8_8_ = SUB168(v141._0_16_,8);
        v100._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v88._0_16_,0));
        v111._10_6_ = SUB166(v141._0_16_,10);
        v111._0_9_ = SUB169(v100._0_16_,0);
        v111[9] = SUB161(v55._0_16_,4);
        v123._12_4_ = SUB164(v141._0_16_,0xc);
        v123._0_11_ = SUB1611(v111._0_16_,0);
        v123[0xb] = SUB161(v55._0_16_,5);
        v135._14_2_ = SUB162(v141._0_16_,0xe);
        v135._0_13_ = SUB1613(v123._0_16_,0);
        v135[0xd] = SUB161(v55._0_16_,6);
        v147._0_15_ = SUB1615(v135._0_16_,0);
        v147[0xf] = SUB161(v55._0_16_,7);
        v65 = v64._0_2_ + ((v77._0_4_ as u32) >> 0x10) as i16 + ((v88._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v100._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v63[4]) + CONCAT11(SUB161(v55._0_16_,5),v63[5]) + CONCAT11(SUB161(v55._0_16_,6),v63[6]) + SUB162(v147._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x10],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        v57 = -(SUB161(v66._0_16_,0) == b'C') & -(v158 == 0x3a) & v2;
        v66[1] = -(SUB161(v66._0_16_,1) == b'C') & -(v159 == 0x3a) & v11;
        v66[2] = -(SUB161(v66._0_16_,2) == b'C') & -(v160 == 0x3a) & v12;
        v66[3] = -(SUB161(v66._0_16_,3) == b'C') & -(v161 == 0x3a) & v13;
        v66[4] = -(SUB161(v66._0_16_,4) == b'C') & -(v162 == 0x3a) & v14;
        v66[5] = -(SUB161(v66._0_16_,5) == b'C') & -(v163 == 0x3a) & v15;
        v66[6] = -(SUB161(v66._0_16_,6) == b'C') & -(v164 == 0x3a) & v16;
        v66[7] = -(SUB161(v66._0_16_,7) == b'C') & -(v165 == 0x3a) & v17;
        v66[8] = -(SUB161(v66._0_16_,8) == b'C') & -(v166 == 0x3a) & v18;
        v66[9] = -(SUB161(v66._0_16_,9) == b'C') & -(v167 == 0x3a) & v19;
        v66[10] = -(SUB161(v66._0_16_,10) == b'C') & -(v168 == 0x3a) & v20;
        v66[0xb] = -(SUB161(v66._0_16_,0xb) == b'C') & -(v169 == 0x3a) & v21;
        v66[0xc] = -(SUB161(v66._0_16_,0xc) == b'C') & -(v170 == 0x3a) & v22;
        v66[0xd] = -(SUB161(v66._0_16_,0xd) == b'C') & -(v171 == 0x3a) & v23;
        v66[0xe] = -(SUB161(v66._0_16_,0xe) == b'C') & -(v172 == 0x3a) & v24;
        v66[0xf] = -(SUB161(v66._0_16_,0xf) == b'C') & -(v173 == 0x3a) & v25;
        v55._0_16_ = NEON_ext(v66._0_16_,v66._0_16_,8,1);
        v78._0_4_ = (v66[1] as u32) << 0x10;
        v78._5_11_ = SUB1611(v66._0_16_,5);
        v78[4] = v66[2];
        v91._7_9_ = SUB169(v66._0_16_,7);
        v91._0_6_ = SUB166(v78._0_16_,0);
        v91[6] = v66[3];
        v103._9_7_ = SUB167(v66._0_16_,9);
        v103._0_8_ = SUB168(v91._0_16_,0);
        v103[8] = v66[4];
        v118._11_5_ = SUB165(v66._0_16_,0xb);
        v118._0_10_ = SUB1610(v103._0_16_,0);
        v118[10] = v66[5];
        v130._13_3_ = SUB163(v66._0_16_,0xd);
        v130._0_12_ = SUB1612(v118._0_16_,0);
        v130[0xc] = v66[6];
        v142._0_14_ = SUB1614(v130._0_16_,0);
        v142[0xe] = v66[7];
        v142[0xf] = v66[0xf];
        v67._2_14_ = SUB1614(v142._0_16_,2);
        v67._0_2_ = CONCAT11(SUB161(v55._0_16_,0),v57);
        v79._4_12_ = SUB1612(v142._0_16_,4);
        v79._0_4_ = CONCAT13(SUB161(v55._0_16_,1),SUB163(v67._0_16_,0));
        v90._6_10_ = SUB1610(v142._0_16_,6);
        v90._0_6_ = CONCAT15(SUB161(v55._0_16_,2),SUB165(v79._0_16_,0));
        v102._8_8_ = SUB168(v142._0_16_,8);
        v102._0_8_ = CONCAT17(SUB161(v55._0_16_,3),SUB167(v90._0_16_,0));
        v112._10_6_ = SUB166(v142._0_16_,10);
        v112._0_9_ = SUB169(v102._0_16_,0);
        v112[9] = SUB161(v55._0_16_,4);
        v124._12_4_ = SUB164(v142._0_16_,0xc);
        v124._0_11_ = SUB1611(v112._0_16_,0);
        v124[0xb] = SUB161(v55._0_16_,5);
        v136._14_2_ = SUB162(v142._0_16_,0xe);
        v136._0_13_ = SUB1613(v124._0_16_,0);
        v136[0xd] = SUB161(v55._0_16_,6);
        v148._0_15_ = SUB1615(v136._0_16_,0);
        v148[0xf] = SUB161(v55._0_16_,7);
        v65 = v67._0_2_ + ((v79._0_4_ as u32) >> 0x10) as i16 + ((v90._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v102._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v55._0_16_,4),v66[4]) + CONCAT11(SUB161(v55._0_16_,5),v66[5]) + CONCAT11(SUB161(v55._0_16_,6),v66[6]) + SUB162(v148._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x20],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
          v206._0_16_ = v8._0_16_;
          v207._0_16_ = v10._0_16_;
        }
        v58 = -(SUB161(v10._0_16_,0) == b'C') & -(SUB161(v8._0_16_,0) == b':') & v2;
        v68[1] = -(SUB161(v10._0_16_,1) == b'C') & -(SUB161(v8._0_16_,1) == b':') & v11;
        v68[2] = -(SUB161(v10._0_16_,2) == b'C') & -(SUB161(v8._0_16_,2) == b':') & v12;
        v68[3] = -(SUB161(v10._0_16_,3) == b'C') & -(SUB161(v8._0_16_,3) == b':') & v13;
        v68[4] = -(SUB161(v10._0_16_,4) == b'C') & -(SUB161(v8._0_16_,4) == b':') & v14;
        v68[5] = -(SUB161(v10._0_16_,5) == b'C') & -(SUB161(v8._0_16_,5) == b':') & v15;
        v68[6] = -(SUB161(v10._0_16_,6) == b'C') & -(SUB161(v8._0_16_,6) == b':') & v16;
        v68[7] = -(SUB161(v10._0_16_,7) == b'C') & -(SUB161(v8._0_16_,7) == b':') & v17;
        v68[8] = -(SUB161(v10._0_16_,8) == b'C') & -(SUB161(v8._0_16_,8) == b':') & v18;
        v68[9] = -(SUB161(v10._0_16_,9) == b'C') & -(SUB161(v8._0_16_,9) == b':') & v19;
        v68[10] = -(SUB161(v10._0_16_,10) == b'C') & -(SUB161(v8._0_16_,10) == b':') & v20;
        v68[0xb] = -(SUB161(v10._0_16_,0xb) == b'C') & -(SUB161(v8._0_16_,0xb) == b':') & v21;
        v68[0xc] = -(SUB161(v10._0_16_,0xc) == b'C') & -(SUB161(v8._0_16_,0xc) == b':') & v22;
        v68[0xd] = -(SUB161(v10._0_16_,0xd) == b'C') & -(SUB161(v8._0_16_,0xd) == b':') & v23;
        v68[0xe] = -(SUB161(v10._0_16_,0xe) == b'C') & -(SUB161(v8._0_16_,0xe) == b':') & v24;
        v68[0xf] = -(SUB161(v10._0_16_,0xf) == b'C') & -(SUB161(v8._0_16_,0xf) == b':') & v25;
        v10._0_16_ = NEON_ext(v68._0_16_,v68._0_16_,8,1);
        v80._0_4_ = (v68[1] as u32) << 0x10;
        v80._5_11_ = SUB1611(v68._0_16_,5);
        v80[4] = v68[2];
        v93._7_9_ = SUB169(v68._0_16_,7);
        v93._0_6_ = SUB166(v80._0_16_,0);
        v93[6] = v68[3];
        v105._9_7_ = SUB167(v68._0_16_,9);
        v105._0_8_ = SUB168(v93._0_16_,0);
        v105[8] = v68[4];
        v119._11_5_ = SUB165(v68._0_16_,0xb);
        v119._0_10_ = SUB1610(v105._0_16_,0);
        v119[10] = v68[5];
        v131._13_3_ = SUB163(v68._0_16_,0xd);
        v131._0_12_ = SUB1612(v119._0_16_,0);
        v131[0xc] = v68[6];
        v143._0_14_ = SUB1614(v131._0_16_,0);
        v143[0xe] = v68[7];
        v143[0xf] = v68[0xf];
        v69._2_14_ = SUB1614(v143._0_16_,2);
        v69._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v58);
        v81._4_12_ = SUB1612(v143._0_16_,4);
        v81._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v69._0_16_,0));
        v92._6_10_ = SUB1610(v143._0_16_,6);
        v92._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v81._0_16_,0));
        v104._8_8_ = SUB168(v143._0_16_,8);
        v104._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v92._0_16_,0));
        v113._10_6_ = SUB166(v143._0_16_,10);
        v113._0_9_ = SUB169(v104._0_16_,0);
        v113[9] = SUB161(v10._0_16_,4);
        v125._12_4_ = SUB164(v143._0_16_,0xc);
        v125._0_11_ = SUB1611(v113._0_16_,0);
        v125[0xb] = SUB161(v10._0_16_,5);
        v137._14_2_ = SUB162(v143._0_16_,0xe);
        v137._0_13_ = SUB1613(v125._0_16_,0);
        v137[0xd] = SUB161(v10._0_16_,6);
        v149._0_15_ = SUB1615(v137._0_16_,0);
        v149[0xf] = SUB161(v10._0_16_,7);
        v65 = v69._0_2_ + ((v81._0_4_ as u32) >> 0x10) as i16 + ((v92._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v104._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v68[4]) + CONCAT11(SUB161(v10._0_16_,5),v68[5]) + CONCAT11(SUB161(v10._0_16_,6),v68[6]) + SUB162(v149._0_16_,0xe);
        if v65 != 0 {
          v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v48[0x30],v65,a1) as *mut [u8; 16];
          a1 = ((a1 as u32 | v41 as u32) as u64) as *mut [u8; 16];
        }
        v45 = &mut v48[0x40];
        if v47 <= &mut v48[0x97] {
          break;
        }
        v48 = &mut v48[0x40];
        v45 = v48;
        if !(a1 as u64 & 1 == 0) {
          break;
        }
      }
    }
    else {
      a1 = core::ptr::null_mut__;
      v45 = core::ptr::null_mut__;
      v46 = v50;
    }
    v25 = dat_10774e81f;
    v24 = dat_10774e81e;
    v23 = dat_10774e81d;
    v22 = dat_10774e81c;
    v21 = dat_10774e81b;
    v20 = dat_10774e81a;
    v19 = dat_10774e819;
    v18 = dat_10774e818;
    v17 = dat_10774e817;
    v16 = dat_10774e816;
    v15 = dat_10774e815;
    v14 = dat_10774e814;
    v13 = dat_10774e813;
    v12 = dat_10774e812;
    v11 = dat_10774e811;
    v2 = dat_10774e810;
    if (a1 as u64 & 1 == 0 && (&mut v45[0x27] < v47)) {
      v207[1] = dat_10774e811;
      v207[0] = dat_10774e810;
      v207[2] = dat_10774e812;
      v207[3] = dat_10774e813;
      v207[4] = dat_10774e814;
      v207[5] = dat_10774e815;
      v207[6] = dat_10774e816;
      v207[7] = dat_10774e817;
      v207[9] = dat_10774e819;
      v207[8] = dat_10774e818;
      v207[10] = dat_10774e81a;
      v207[0xb] = dat_10774e81b;
      v207[0xc] = dat_10774e81c;
      v207[0xd] = dat_10774e81d;
      v207[0xe] = dat_10774e81e;
      v207[0xf] = dat_10774e81f;
      loop {
        v1 = &mut v27[v45 as i64];
        v52[0] = -(*v1 == 0x43) & -(v1[0x17] == 0x3a);
        v52[1] = -(v1[1] == 0x43) & -(v1[0x18] == 0x3a);
        v52[2] = -(v1[2] == 0x43) & -(v1[0x19] == 0x3a);
        v52[3] = -(v1[3] == 0x43) & -(v1[0x1a] == 0x3a);
        v52[4] = -(v1[4] == 0x43) & -(v1[0x1b] == 0x3a);
        v52[5] = -(v1[5] == 0x43) & -(v1[0x1c] == 0x3a);
        v52[6] = -(v1[6] == 0x43) & -(v1[0x1d] == 0x3a);
        v52[7] = -(v1[7] == 0x43) & -(v1[0x1e] == 0x3a);
        v52[8] = -(v1[8] == 0x43) & -(v1[0x1f] == 0x3a);
        v52[9] = -(v1[9] == 0x43) & -(v1[0x20] == 0x3a);
        v52[10] = -(v1[10] == 0x43) & -(v1[0x21] == 0x3a);
        v52[0xb] = -(v1[0xb] == 0x43) & -(v1[0x22] == 0x3a);
        v52[0xc] = -(v1[0xc] == 0x43) & -(v1[0x23] == 0x3a);
        v52[0xd] = -(v1[0xd] == 0x43) & -(v1[0x24] == 0x3a);
        v52[0xe] = -(v1[0xe] == 0x43) & -(v1[0x25] == 0x3a);
        v52[0xf] = -(v1[0xf] == 0x43) & -(v1[0x26] == 0x3a);
        v154._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v1[0x26] == 0x3a),CONCAT17(-(v1[0x25] == 0x3a),CONCAT16(-(v1[0x24] == 0x3a),CONCAT15(-(v1[0x23] == 0x3a),CONCAT14(-(v1[0x22] == 0x3a),CONCAT13(-(v1[0x21] == 0x3a),CONCAT12(-(v1[0x20] == 0x3a),CONCAT11(-(v1[0x1f] == 0x3a),-(v1[0x1e] == 0x3a)))))))))) << 0x38,1);
        v154[0] = NEON_umaxv(v52._0_16_,1);
        if SUB164(v154._0_16_,0) & 1 != 0 { // branch-flip
          v53 = v52[0] & v2;
          v61[1] = v52[1] & v11;
          v61[2] = v52[2] & v12;
          v61[3] = v52[3] & v13;
          v61[4] = v52[4] & v14;
          v61[5] = v52[5] & v15;
          v61[6] = v52[6] & v16;
          v61[7] = v52[7] & v17;
          v61[8] = v52[8] & v18;
          v61[9] = v52[9] & v19;
          v61[10] = v52[10] & v20;
          v61[0xb] = v52[0xb] & v21;
          v61[0xc] = v52[0xc] & v22;
          v61[0xd] = v52[0xd] & v23;
          v61[0xe] = v52[0xe] & v24;
          v61[0xf] = v52[0xf] & v25;
          v10._0_16_ = NEON_ext(v61._0_16_,v61._0_16_,8,1);
          v74._0_4_ = (v61[1] as u32) << 0x10;
          v74._5_11_ = SUB1611(v61._0_16_,5);
          v74[4] = v61[2];
          v87._7_9_ = SUB169(v61._0_16_,7);
          v87._0_6_ = SUB166(v74._0_16_,0);
          v87[6] = v61[3];
          v99._9_7_ = SUB167(v61._0_16_,9);
          v99._0_8_ = SUB168(v87._0_16_,0);
          v99[8] = v61[4];
          v116._11_5_ = SUB165(v61._0_16_,0xb);
          v116._0_10_ = SUB1610(v99._0_16_,0);
          v116[10] = v61[5];
          v128._13_3_ = SUB163(v61._0_16_,0xd);
          v128._0_12_ = SUB1612(v116._0_16_,0);
          v128[0xc] = v61[6];
          v140._0_14_ = SUB1614(v128._0_16_,0);
          v140[0xe] = v61[7];
          v140[0xf] = v61[0xf];
          v62._2_14_ = SUB1614(v140._0_16_,2);
          v62._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v53);
          v75._4_12_ = SUB1612(v140._0_16_,4);
          v75._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v62._0_16_,0));
          v86._6_10_ = SUB1610(v140._0_16_,6);
          v86._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v75._0_16_,0));
          v98._8_8_ = SUB168(v140._0_16_,8);
          v98._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v86._0_16_,0));
          v110._10_6_ = SUB166(v140._0_16_,10);
          v110._0_9_ = SUB169(v98._0_16_,0);
          v110[9] = SUB161(v10._0_16_,4);
          v122._12_4_ = SUB164(v140._0_16_,0xc);
          v122._0_11_ = SUB1611(v110._0_16_,0);
          v122[0xb] = SUB161(v10._0_16_,5);
          v134._14_2_ = SUB162(v140._0_16_,0xe);
          v134._0_13_ = SUB1613(v122._0_16_,0);
          v134[0xd] = SUB161(v10._0_16_,6);
          v146._0_15_ = SUB1615(v134._0_16_,0);
          v146[0xf] = SUB161(v10._0_16_,7);
          a1 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,v45,v62._0_2_ + ((v75._0_4_ as u32) >> 0x10) as i16 + ((v86._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v98._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v61[4]) + CONCAT11(SUB161(v10._0_16_,5),v61[5]) + CONCAT11(SUB161(v10._0_16_,6),v61[6]) + SUB162(v146._0_16_,0xe),0) as *mut [u8; 16];
          v41 = a1;
        }
        else {
          a1 = core::ptr::null_mut__;
        }
        if v47 <= &mut v45[0x37] {
          break;
        }
        v45 = &mut v45[0x10];
        if !(a1 as u64 & 1 == 0) {
          break;
        }
      }
    }
    v45 = &mut v27[&mut v47[-0x27] as i64];
    v54[0] = -(*v45 == 0x43) & -(v45[0x17] == 0x3a);
    v54[1] = -(v45[1] == 0x43) & -(v45[0x18] == 0x3a);
    v54[2] = -(v45[2] == 0x43) & -(v45[0x19] == 0x3a);
    v54[3] = -(v45[3] == 0x43) & -(v45[0x1a] == 0x3a);
    v54[4] = -(v45[4] == 0x43) & -(v45[0x1b] == 0x3a);
    v54[5] = -(v45[5] == 0x43) & -(v45[0x1c] == 0x3a);
    v54[6] = -(v45[6] == 0x43) & -(v45[0x1d] == 0x3a);
    v54[7] = -(v45[7] == 0x43) & -(v45[0x1e] == 0x3a);
    v54[8] = -(v45[8] == 0x43) & -(v45[0x1f] == 0x3a);
    v54[9] = -(v45[9] == 0x43) & -(v45[0x20] == 0x3a);
    v54[10] = -(v45[10] == 0x43) & -(v45[0x21] == 0x3a);
    v54[0xb] = -(v45[0xb] == 0x43) & -(v45[0x22] == 0x3a);
    v54[0xc] = -(v45[0xc] == 0x43) & -(v45[0x23] == 0x3a);
    v54[0xd] = -(v45[0xd] == 0x43) & -(v45[0x24] == 0x3a);
    v54[0xe] = -(v45[0xe] == 0x43) & -(v45[0x25] == 0x3a);
    v54[0xf] = -(v45[0xf] == 0x43) & -(v45[0x26] == 0x3a);
    v155._1_15_ = SUB1615(ZEXT916(CONCAT18(-(v45[0x26] == 0x3a),CONCAT17(-(v45[0x25] == 0x3a),CONCAT16(-(v45[0x24] == 0x3a),CONCAT15(-(v45[0x23] == 0x3a),CONCAT14(-(v45[0x22] == 0x3a),CONCAT13(-(v45[0x21] == 0x3a),CONCAT12(-(v45[0x20] == 0x3a),CONCAT11(-(v45[0x1f] == 0x3a),-(v45[0x1e] == 0x3a)))))))))) << 0x38,1);
    v155[0] = NEON_umaxv(v54._0_16_,1);
    v49 = 0x10774e000 as *mut u8; // branch-flip
    v50 = v46;
    if SUB164(v155._0_16_,0) & 1 != 0 {
      v60 = v54[0] & dat_10774e810;
      v72[1] = v54[1] & dat_10774e811;
      v72[2] = v54[2] & dat_10774e812;
      v72[3] = v54[3] & dat_10774e813;
      v72[4] = v54[4] & dat_10774e814;
      v72[5] = v54[5] & dat_10774e815;
      v72[6] = v54[6] & dat_10774e816;
      v72[7] = v54[7] & dat_10774e817;
      v72[8] = v54[8] & dat_10774e818;
      v72[9] = v54[9] & dat_10774e819;
      v72[10] = v54[10] & dat_10774e81a;
      v72[0xb] = v54[0xb] & dat_10774e81b;
      v72[0xc] = v54[0xc] & dat_10774e81c;
      v72[0xd] = v54[0xd] & dat_10774e81d;
      v72[0xe] = v54[0xe] & dat_10774e81e;
      v72[0xf] = v54[0xf] & dat_10774e81f;
      v10._0_16_ = NEON_ext(v72._0_16_,v72._0_16_,8,1);
      v84._0_4_ = (v72[1] as u32) << 0x10;
      v84._5_11_ = SUB1611(v72._0_16_,5);
      v84[4] = v72[2];
      v97._7_9_ = SUB169(v72._0_16_,7);
      v97._0_6_ = SUB166(v84._0_16_,0);
      v97[6] = v72[3];
      v109._9_7_ = SUB167(v72._0_16_,9);
      v109._0_8_ = SUB168(v97._0_16_,0);
      v109[8] = v72[4];
      v121._11_5_ = SUB165(v72._0_16_,0xb);
      v121._0_10_ = SUB1610(v109._0_16_,0);
      v121[10] = v72[5];
      v133._13_3_ = SUB163(v72._0_16_,0xd);
      v133._0_12_ = SUB1612(v121._0_16_,0);
      v133[0xc] = v72[6];
      v145._0_14_ = SUB1614(v133._0_16_,0);
      v145[0xe] = v72[7];
      v145[0xf] = v72[0xf];
      v73._2_14_ = SUB1614(v145._0_16_,2);
      v73._0_2_ = CONCAT11(SUB161(v10._0_16_,0),v60);
      v85._4_12_ = SUB1612(v145._0_16_,4);
      v85._0_4_ = CONCAT13(SUB161(v10._0_16_,1),SUB163(v73._0_16_,0));
      v96._6_10_ = SUB1610(v145._0_16_,6);
      v96._0_6_ = CONCAT15(SUB161(v10._0_16_,2),SUB165(v85._0_16_,0));
      v108._8_8_ = SUB168(v145._0_16_,8);
      v108._0_8_ = CONCAT17(SUB161(v10._0_16_,3),SUB167(v96._0_16_,0));
      v115._10_6_ = SUB166(v145._0_16_,10);
      v115._0_9_ = SUB169(v108._0_16_,0);
      v115[9] = SUB161(v10._0_16_,4);
      v127._12_4_ = SUB164(v145._0_16_,0xc);
      v127._0_11_ = SUB1611(v115._0_16_,0);
      v127[0xb] = SUB161(v10._0_16_,5);
      v139._14_2_ = SUB162(v145._0_16_,0xe);
      v139._0_13_ = SUB1613(v127._0_16_,0);
      v139[0xd] = SUB161(v10._0_16_,6);
      v151._0_15_ = SUB1615(v139._0_16_,0);
      v151[0xf] = SUB161(v10._0_16_,7);
      v41 = __RNCNvNtNtCs8Mbv00yxnRz_4core3str7pattern13simd_containss0_0CsdNV5Aq88hmr_5agent(v29,&mut v47[-0x27],v73._0_2_ + ((v85._0_4_ as u32) >> 0x10) as i16 + ((v96._0_6_ as [u8; 6]) >> 0x20) as i16 + ((v108._0_8_ as u64) >> 0x30) as i16 + CONCAT11(SUB161(v10._0_16_,4),v72[4]) + CONCAT11(SUB161(v10._0_16_,5),v72[5]) + CONCAT11(SUB161(v10._0_16_,6),v72[6]) + SUB162(v151._0_16_,0xe),a1) as *mut [u8; 16];
      if (a1 as u32 | v41 as u32) & 1 == 0 {
        /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
      }
    }
    else if a1 as u64 & 1 == 0 {
      /* kuna: unstructured goto to label_103566748 */ panic!("kuna: unstructured goto to label_103566748");
    }
// label_1035668b0:
    v47 = 0x1b as *mut u8;
// label_1035668b4:
    v40 = v28._0_8_ - 0xf;
    if v28._0_8_ <= 0xe {
      v40 = 2;
    }
    match v40 {
      0 => {
        if v28._8_8_ as *mut u8 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
        }
        v46 = v33;
        v45 = v28._8_8_ as *mut u8;
      }
      1 | 5 | 8 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      2 => {
        if 0x19 <= (v37 as u8) {
          v40 = *v35;
          *v35 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v35) as *mut [u8; 16];
          }
        }
        if (v34 != 0xffffffffffffffff as *mut i64 && (v34 != core::ptr::null_mut__)) {
          v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32._0_8_,v34,1) as *mut [u8; 16];
        }
        if v33 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
        }
        v46 = v220;
        v45 = v33;
      }
      3 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        if 2 <= (v221 as u64 & 3) - 2 && v221 & 3 != 0 {
          v36 = (CONCAT71(v222,v221) + -1) as *mut u8;
          v29[0] = 3;
          v41 = __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36) as *mut [u8; 16];
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      4 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33);
          }
        }
        v39 = CONCAT71(v222,v221) as *mut i64;
        v40 = *v39;
        if v40 != 1 {
          /* kuna: unstructured goto to label_103566b3c */ panic!("kuna: unstructured goto to label_103566b3c");
        }
// label_103566cc8:
        v43 = v39[1] & 3;
        if 2 <= v43 - 2 && v43 != 0 {
          v36 = (v39[1] - 1) as *mut u8;
          v29[0] = 3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v36);
        }
        /* kuna: unstructured goto to label_103566d04 */ panic!("kuna: unstructured goto to label_103566d04");
      }
      6 => {
        if 0x19 <= v221 {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v34);
          }
        }
        if v28._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v28._8_8_,1);
        }
        v41 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v32[8]) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      7 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33);
          }
        }
        v39 = CONCAT71(v222,v221) as *mut i64;
        v40 = *v39;
        if v40 == 1 {
          /* kuna: unstructured goto to label_103566cc8 */ panic!("kuna: unstructured goto to label_103566cc8");
        }
// label_103566b3c:
        if (v40 == 0 && (v39[2] != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39[1],v39[2],1);
        }
// label_103566d04:
        v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,0x28,8) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      9 => {
        if 0x19 <= v28[8] {
          v40 = *(v33 as *mut i64);
          *(v33 as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v33) as *mut [u8; 16];
          }
        }
        if 0x19 <= v221 {
          v40 = *v34;
          *v34 = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            v41 = __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v34) as *mut [u8; 16];
          }
        }
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      _ => {
        v41 = __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v28 as u64 | 8) as *mut [u8; 16];
        /* kuna: unstructured goto to label_103566e5c */ panic!("kuna: unstructured goto to label_103566e5c");
      }
      
    }
    v41 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v46,v45,1) as *mut [u8; 16];
  }
// label_103566e5c:
  *a0 = v47 as u64;
  a0[1] = v41 as u64;
  a0[2] = v216 as u64;
  a0[3] = v217 as u64;
  a0[4] = v218;
  a0[5] = v219 as u64;
  a0[6] = v208;
  a0[7] = v209;
  a0[8] = v210;
  a0[9] = v211;
  v4._8_8_ = v213 as u64;
  v4._0_8_ = v212;
  v5._8_8_ = v215;
  v5._0_8_ = v214;
  *(&mut a0[10] as *mut [u8; 16]) = v4._0_16_;
  *(&mut a0[0xc] as *mut [u8; 16]) = v5._0_16_;
  if v26 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v26,1);
    return;
  }
  return;
// label_103566f24:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_103566f30:
  v51 = v31._8_8_;
  v41 = __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(&mut v48[v207._0_8_],v206._0_8_) as *mut [u8; 16];
  v42 = v41 as u32 & 0xff;
  /* kuna: unstructured goto to label_103566600 */ panic!("kuna: unstructured goto to label_103566600");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103566f4c; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5other
// Demangled: <agent::ModelError>::other
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5other(mut a0: u64)
{
  let mut v1: u64; // stack - 0x80
  let mut v2: u64; // stack - 0x78 | x0
  
  v1 = 0x19;
  v2 = a0;
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(&mut v1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103566f74; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5retry
// Demangled: <agent::ModelError>::retry
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError5retry(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: i64; // x9
  let mut v2: i64; // d0 | stack - 0x58 | x8
  let mut v3: *mut u64; // stack - 0x40 | x0
  let mut v4: u64; // x9
  let mut v5: u64; // x10
  let mut v6: i64; // q0 | stack - 0x50
  let mut v7: i64; // stack - 0x48 | x8
  let mut v8: [u8; 16]; // q0 | ram 0x1073974f0 | stack - 0x38
  let mut v9: u8; // stack - 0x28
  
  v5 = *a1;
  v1 = 0;
  if 0x19 <= v5 {
    v1 = v5 - 0x19;
  }
  if 3 <= v1 { // branch-flip
    if 4 < v1 {
      *a0 = -2;
      return;
    }
    if v1 == 3 {
// label_103567000:
      *a0 = -1;
      return;
    }
  }
  else {
    if v1 != 0 {
      *a0 = -2;
      return;
    }
    v4 = v5 - 0xf;
    if v5 <= 0xe {
      v4 = 2;
    }
    if 1 << (v4 & 0x3f) & 0x6b3 == 0 {
      if 1 << (v4 & 0x3f) & 0x148 == 0 {
        v8._0_16_ = dat_1073974f0;
        v9 = 0;
        v3 = a1;
        __RINvNtNtCs8Mbv00yxnRz_4core4iter8adapters11try_processINtNtB2_3map3MapINtNtNtB6_3ops5range14RangeInclusivejENCNvMsb_CsdNV5Aq88hmr_5agentNtB1Q_10ModelError5retry0ENtNtB6_4time8DurationINtNtB6_6option6OptionNtNtB6_7convert10InfallibleENCINvXsI_B2Y_IB2W_INtNtCshxvaOLs88l5_5alloc3vec3VecB2A_EEINtNtNtB4_6traits7collect12FromIteratorIB2W_B2A_EE9from_iterBQ_E0B41_EB1Q_(&mut v2,&mut v3);
        if v2 != -1 {
          *a0 = v2;
          a0[1] = v6;
          a0[2] = v7;
          return;
        }
        *a0 = -2;
        return;
      }
      /* kuna: unstructured goto to label_103567000 */ panic!("kuna: unstructured goto to label_103567000");
    }
  }
  *a0 = -2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103567084; symbol: __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError7message
// Demangled: <agent::ModelError>::message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError7message(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: u64; // x9
  let mut v2: i64; // x10
  
  v1 = *a1;
  v2 = 0;
  if 0x19 <= v1 {
    v2 = v1 - 0x19;
  }
  if v2 <= 2 {
    if v2 == 0 {
      v2 = v1 - 0xf;
      if v1 <= 0xe {
        v2 = 2;
      }
      (*(((_Xa2O_[v2] as u8) as u64 * 4 + 0x103567150) as *mut *const ()))(); // jump-as-call
      return;
    }
    if v2 == 1 {
      if *(&mut a1[5] as *mut u8) != b'\0' {
        a0[1] = 0x107eb115d;
        a0[2] = 0x2b;
        *a0 = 0xffffffffffffffff;
        return;
      }
      a0[1] = 0x107eb112c;
      a0[2] = 0x31;
      *a0 = 0xffffffffffffffff;
      return;
    }
    a0[1] = 0x107eb10c7;
    a0[2] = 0x18;
    *a0 = 0xffffffffffffffff;
    return;
  }
  if 4 < v2 {
    if v2 == 5 {
      a0[1] = 0x107eb11df as u64;
      a0[2] = 0x26;
      *a0 = 0xffffffffffffffff;
      return;
    }
    a0[1] = 0x107eb1205 as u64;
    a0[2] = 0x30;
    *a0 = 0xffffffffffffffff;
    return;
  }
  if v2 == 3 {
    a0[1] = 0x107eb1188;
    a0[2] = 0x13;
    *a0 = 0xffffffffffffffff;
    return;
  }
  a0[1] = 0x107eb119b;
  a0[2] = 0x44;
  *a0 = 0xffffffffffffffff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10356f13c; symbol: __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes
// Demangled: agent::input_accounting::hash_bytes
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x100 | stack - 0xf8
  let mut v2: [u8; 16]; // q1 | stack - 0xe8 | stack - 0xf0
  let mut v3: [u8; 16]; // d0 | q0 | ram 0x107eb1388 | stack - 0x170
  let mut v4: u64; // q0 | stack - 0x148
  let mut v5: u64; // q0 | stack - 0x148 | stack - 0xd8
  let mut v6: u64; // d0 | stack - 0x100 | stack - 0x170
  let mut v7: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v8: *mut u64; // x1 | x20
  let mut v9: u64; // stack - 0x58 | stack - 0xa0 | x21 | x8
  let mut v10: u64; // x1 | x21 | x22
  let mut v11: [u8; 16]; // d1 | q1 | ram 0x107eb1398 | stack - 0x160
  let mut v12: u64; // d0 | stack - 0x150 | stack - 0xe0 | x2 | x8
  let mut v13: u64; // d1 | stack - 0x140
  let mut v14: u64; // q1 | stack - 0x138
  let mut v15: u64; // d0 | stack - 0x130
  let mut v16: u64; // q0 | stack - 0x128
  let mut v17: u64; // d1 | stack - 0x120
  let mut v18: u64; // q1 | stack - 0x118
  let mut v19: u64; // d2 | stack - 0x110
  let mut v20: u8; // stack - 0x108 | stack - 0x98 | w22
  let mut v21: [u8; 7]; // stack - 0x107
  let mut v22: u64; // q0 | stack - 0x168 | stack - 0xf8
  let mut v23: u64; // d1 | stack - 0x160 | stack - 0xf0
  let mut v24: u64; // q1 | stack - 0x158 | stack - 0xe8
  let mut v25: u64; // d0 | stack - 0x150 | stack - 0xe0 | x8
  let mut v26: u64; // d1 | stack - 0x140 | stack - 0xd0
  let mut v27: u64; // q1 | stack - 0x138 | stack - 0xc8
  let mut v28: u64; // d0 | stack - 0x130 | stack - 0xc0
  let mut v29: u64; // q0 | stack - 0x128 | stack - 0xb8
  let mut v30: u64; // d1 | stack - 0x120 | stack - 0xb0
  let mut v31: u64; // q1 | stack - 0x118 | stack - 0xa8
  let mut v32: u64; // d2 | stack - 0x110 | stack - 0x58 | stack - 0xa0 | x21
  let mut v33: u64; // q2 | stack - 0x98
  let mut v34: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v35: [u8; 16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  let mut v36: u64; // stack - 0x60
  let mut v37: u64; // stack - 0x58 | stack - 0xa0 | x21
  
  v20 = 0;
  v18 = 0;
  v19 = 0;
  v16 = 0;
  v17 = 0;
  v14 = 0;
  v15 = 0;
  v4 = 0;
  v13 = 0;
  v3._0_16_ = dat_107eb1388;
  v11._0_16_ = dat_107eb1398;
  v12 = 0;
  if 0x40 <= a2 { // branch-flip
    v10 = a2 & 0x3f;
    v12 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v3,a1);
    memcpy(&mut v4,(a1 as i64 + (a2 & 0x7fffffffffffffc0)) as *mut (),v10);
  }
  else {
    memcpy(&mut v4,a1,a2);
    v10 = a2;
  }
  v20 = v10 as u8;
  v25 = v12;
  v5 = v4;
  v26 = v13;
  v27 = v14;
  v28 = v15;
  v29 = v16;
  v30 = v17;
  v31 = v18;
  v32 = v19;
  v6 = v3._0_8_;
  v22 = v3._8_8_;
  v23 = v11._0_8_;
  v24 = v11._8_8_;
  v8 = &mut v5;
  v10 &= 0xff;
  v9 = v12 << 9 | v10 << 3;
  v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
  v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
  v9 = v9 >> 0x20 | v9 << 0x20;
  *((v8 as i64 + v10) as *mut u8) = 0x80;
  v33 = CONCAT71(v21,v20);
  if v20 != b'?' {
    bzero((&mut v5 as i64 + v10 + 1) as *mut (),v10 ^ 0x3f);
    if 7 < v10 ^ 0x38 {
      v32 = v9;
      /* kuna: unstructured goto to label_10356f284 */ panic!("kuna: unstructured goto to label_10356f284");
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v6,v8,1);
  v7._0_16_ = ZEXT816(0);
  v36 = 0;
  v8 = v7 as *mut u64;
  v34._0_16_ = v7._0_16_;
  v35._0_16_ = v7._0_16_;
  v37 = v9;
// label_10356f284:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&mut v6,v8,1);
  v1._8_8_ = v22;
  v1._0_8_ = v6;
  v2._8_8_ = v24;
  v2._0_8_ = v23;
  v1._0_16_ = NEON_rev32(v1._0_16_,1);
  v2._0_16_ = NEON_rev32(v2._0_16_,1);
  *a0 = v1._0_16_;
  a0[1] = v2._0_16_;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10356f2b8; symbol: __RNvNtCsdNV5Aq88hmr_5agent16input_accounting19message_fingerprint
// Demangled: agent::input_accounting::message_fingerprint
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent16input_accounting19message_fingerprint(mut a0: *mut u8, mut a1: *mut ())
{
  let mut v1: i64; // stack - 0x60 | x21
  let mut v2: i64; // stack - 0x80 | x8
  let mut v3: i64; // stack - 0x60 | x1 | x21
  let mut v4: *mut i64; // stack - 0x48 | x8
  let mut v5: u16; // stack - 0x40 | w8
  let mut v6: u64; // stack - 0x78 | x9
  let mut v7: i64; // stack - 0x68 | x11
  let mut v8: *mut u8; // stack - 0x58 | x0 | x20
  let mut v9: u64; // stack - 0x70 | x10
  let mut v10: *mut u8; // stack - 0x58 | x0 | x20
  let mut v11: u64; // stack - 0x50
  let mut v12: *mut *mut i64; // stack - 0x38 | x8
  
  v2 = a1 as i64 + 0x21;
  v6 = *((a1 as i64 + 8) as *mut u64);
  v9 = *((a1 as i64 + 0x10) as *mut u64);
  v7 = a1 as i64 + 0x18;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut u8;
  if v10 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v3 = 0x80;
  v4 = &mut v3;
  *v10 = 0x7b;
  v11 = 1;
  v5 = 0x100;
  v12 = &mut v4;
  v8 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeRNtNtCs275vtTs9oZI_19language_model_core4role4RoleECsdNV5Aq88hmr_5agent(&mut v5,_roleZ_aihighBackName_,4,&mut v2) as *mut u8;
  if v8 == core::ptr::null_mut__ {
    if v5 & 1 != 0 { // branch-flip
// label_10356f34c:
      v8 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut u8;
    }
    else {
      v8 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeRSNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentECsdNV5Aq88hmr_5agent(&mut v5,_contentreasoning_details__,7,&mut v6) as *mut u8;
      if v8 == core::ptr::null_mut__ {
        if v5 & 1 != 0 {
          /* kuna: unstructured goto to label_10356f34c */ panic!("kuna: unstructured goto to label_10356f34c");
        }
        v8 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeRINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtBR_4sync3ArcNtNtB8_5value5ValueEEECsdNV5Aq88hmr_5agent(&mut v5,_reasoning_details__,0x11,&mut v7) as *mut u8;
        if v8 == core::ptr::null_mut__ {
          if (v5 & 1 == 0 && (v5._1_1_ != b'\0')) {
            __RNvMs1_NtCshxvaOLs88l5_5alloc3vecINtB5_3VechE17extend_from_sliceCsdNV5Aq88hmr_5agent(*v12,___,1);
          }
          v8 = v10;
          v1 = v3;
          if v3 != -1 {
            __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(&mut a0[1],v10,v11);
            *a0 = 0;
            if v1 == 0 {
              return;
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v1,1);
            return;
          }
          /* kuna: unstructured goto to label_10356f38c */ panic!("kuna: unstructured goto to label_10356f38c");
        }
      }
    }
  }
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v3,1);
  }
// label_10356f38c:
  *(&mut a0[8] as *mut *mut u8) = v8;
  *a0 = 1;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103572b78; symbol: __RNvNtCsdNV5Aq88hmr_5agent8response24model_error_for_provider
// Demangled: agent::response::model_error_for_provider
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent8response24model_error_for_provider(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64)
{
  let mut v1: u64; // stack - 0xc8 | x1
  let mut v2: i64; // stack - 0x48 | x1
  let mut v3: [u8; 16]; // q0 | ram 0x107eb1718 | stack - 0xb8 | stack - 0xc0 | x0
  let mut v4: *mut *const (); // pc | x8
  let mut v5: *mut i64; // stack - 0xa8 | x21
  let mut v6: u64; // d1 | stack - 0x38 | stack - 0xb0 | x8
  let mut v7: *mut i64; // q1 | stack - 0xa8 | x21
  let mut v8: [u8; 16]; // q1 | stack - 0xa0
  let mut v9: [u8; 16]; // q0 | stack - 0x90
  let mut v10: u64; // d0 | stack - 0x80
  let mut v11: u64; // q0 | stack - 0x78
  let mut v12: u64; // d1 | stack - 0x70
  let mut v13: u64; // q1 | stack - 0x68
  let mut v14: u64; // d0 | stack - 0x60
  let mut v15: u64; // q0 | stack - 0x58
  let mut v16: u64; // stack - 0x40
  let mut v17: u64; // stack - 0x38 | x8
  
  v3._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtCs275vtTs9oZI_19language_model_core25LanguageModelProviderNameNtB6_7Display3fmtCsdNV5Aq88hmr_5agent as u64;
  v3._0_8_ = &mut v1 as u64;
  v1 = a2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v2,0x1093ae6a3,v3);
  if *(*a1 as *mut i64) == 0x19 {
    v5 = *(&mut (*a1)[8] as *mut *mut i64);
    v4 = *((*v5 + 0x20) as *mut *mut *const ());
    v3._0_16_ = dat_107eb1718;
    if (*v4)(v5,v3) == 0 {
      v6 = v17;
      v7 = v5;
      v3._8_8_ = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsfyAVN4PnbRA_17delta_model_error15UserFacingErrorE4fromCsdNV5Aq88hmr_5agent(v3);
      v3._0_8_ = 0x19;
      __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3); // return-dupe
      return;
    }
  }
  v10 = *(a1[4] as *mut u64);
  v11 = *(&mut a1[4][8] as *mut u64);
  v12 = *(a1[5] as *mut u64);
  v13 = *(&mut a1[5][8] as *mut u64);
  v14 = *(a1[6] as *mut u64);
  v15 = *(&mut a1[6][8] as *mut u64);
  v3._0_16_ = *a1;
  v6 = *(a1[1] as *mut u64);
  v7 = *(&mut a1[1][8] as *mut *mut i64);
  v8._0_16_ = a1[2];
  v9._0_16_ = a1[3];
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
  }
  __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError3new(a0,v3);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103572c6c; symbol: __RNvNtCsdNV5Aq88hmr_5agent8response28split_request_for_compaction
// Demangled: agent::response::split_request_for_compaction
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsdNV5Aq88hmr_5agent8response28split_request_for_compaction(mut a0: *mut u64, mut a1: *mut i64) // return-dupe
{
  let mut v1: i64; // x0 | x24
  let mut v2: bool; // tmp
  let mut v3: u32; // stack - 0x2b0 | w22
  let mut v4: u8; // w10 | w26
  let mut v5: u8; // stack - 0x2a5 | w26
  let mut v6: u8; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  let mut v7: u8; // stack - 0x2a8 | w23
  let mut v8: [u8; 16]; // q0 | stack - 0x297 | stack - 0x298 | stack - 0x2a0 | stack - 0x3c0 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x297 | stack - 0x298 | stack - 0x2a0
  let mut v10: [u8; 16]; // d1 | q0 | q1 | stack - 0x290 | stack - 0x297 | stack - 0x298 | stack - 0xf0
  let mut v11: [u8; 16]; // d0 | q0 | stack - 0x290 | stack - 0x297 | stack - 0x298 | stack - 0xe0
  let mut v12: [u8; 16]; // d1 | q0 | q1 | stack - 0x290 | stack - 0x297 | stack - 0x298 | stack - 0xd0
  let mut v13: [u8; 16]; // q0 | stack - 0x288 | stack - 0x290 | stack - 0x297
  let mut v14: [u8; 16]; // q0 | stack - 0x288 | stack - 0x290 | stack - 0x297
  let mut v15: [u8; 16]; // q0 | stack - 0x288 | stack - 0x290 | stack - 0x297
  let mut v16: bool; // tmp
  let mut v17: *mut u64; // stack - 0x380 | x27 | x8
  let mut v18: i64; // stack - 0x3c0 | x8
  let mut v19: *mut u64; // stack - 0x390 | x19 | x8
  let mut v20: u64; // stack - 0x3a8 | x19 | x8
  let mut v21: i64; // d0 | stack - 0x2a0 | stack - 0x3c0 | x19 | x24 | x25 | x8
  let mut v22: i64; // d0 | stack - 0x358 | stack - 0xc0 | x8
  let mut v23: u64; // d0 | stack - 0xa8
  let mut v24: i64; // d0 | d4 | stack - 0x358 | stack - 0xc0 | x8
  let mut v25: *mut i64; // x0 | x13 | x21 | x8
  let mut v26: i64; // stack - 0x320 | x0 | x21
  let mut v27: *mut i64; // x13 | x8
  let mut v28: *mut u64; // stack - 0x390 | stack - 0x3d8 | x19 | x22 | x8 | x9
  let mut v29: i64; // q1 | stack - 0x2a0 | stack - 0x310 | stack - 0x3d0 | stack - 0x3e0 | x11 | x13 | x25 | x8 | x9
  let mut v30: *mut u8; // x10 | x9
  let mut v31: *mut (); // stack - 0x3a0 | x10 | x21
  let mut v32: *mut u8; // x10 | x9
  let mut v33: *mut (); // x12
  let mut v34: i64; // q0 | stack - 0x2a0 | stack - 0x2e0 | tmp_ldxn | x13 | x14 | x19 | x23 | x28 | x8
  let mut v35: i64; // stack - 0x2a0 | stack - 0x3b0 | x0 | x15 | x24 | x26 | x8
  let mut v36: *mut (); // stack - 0x388 | x21
  let mut v37: *mut u64; // stack - 0x380 | x22 | x9
  let mut v38: i64; // d1 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | tmp_ldxn | x0 | x23 | x24 | x8
  let mut v39: u64; // x23
  let mut v40: i64; // x23
  let mut v41: i64; // x22 | x25
  let mut v42: u64; // stack - 0x318 | stack - 0x328 | stack - 0x398 | x22 | x25 | x28
  let mut v43: u64; // stack - 0x318 | stack - 0x328 | stack - 0x398 | stack - 0x3a8 | x19 | x25 | x27 | x28 | x8
  let mut v44: u32; // s8 | stack - 0x2ac
  let mut v45: *mut u64; // stack - 0x3d8 | x19 | x8
  let mut v46: i64; // stack - 0x3b8 | x8
  let mut v47: i64; // stack - 0x3b0 | x26 | x8
  let mut v48: *mut (); // stack - 0x3a0 | x21 | x8
  let mut v49: u64; // stack - 0x398 | x22 | x27 | x8
  let mut v50: *mut (); // stack - 0x388 | x21 | x8
  let mut v51: *mut u64; // stack - 0x380 | x22 | x27 | x8
  let mut v52: i64; // d0 | stack - 0x378 | w9 | x10
  let mut v53: i64; // q0 | stack - 0x370 | x11
  let mut v54: i64; // d1 | stack - 0x368 | x12
  let mut v55: i64; // q1 | stack - 0x360 | x13
  let mut v56: i64; // q0 | q4 | stack - 0x350 | stack - 0xb8 | x8
  let mut v57: i64; // d3 | stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  let mut v58: u64; // d0 | q3 | stack - 0x340 | stack - 0xa8
  let mut v59: u64; // d0 | q0 | stack - 0x338 | stack - 0xa0
  let mut v60: u64; // q0 | stack - 0x330 | stack - 0x98 | x15
  let mut v61: u64; // d2 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v62: i64; // q2 | stack - 0x320 | x0 | x21
  let mut v63: u64; // d1 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v64: i64; // q1 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  let mut v65: u64; // d1 | d2 | stack - 0x308 | stack - 0xf0
  let mut v66: u64; // q1 | q2 | stack - 0x300 | stack - 0xe8
  let mut v67: i64; // d3 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  let mut v68: u64; // d0 | q3 | stack - 0x2f0 | stack - 0xe0
  let mut v69: u64; // d4 | q0 | stack - 0x2e8 | stack - 0xd8
  let mut v70: i64; // q4 | stack - 0x2a0 | stack - 0x2e0 | x19
  let mut v71: u64; // d0 | d1 | stack - 0x2d8 | stack - 0xd0
  let mut v72: u64; // q0 | q1 | stack - 0x2d0 | stack - 0xc8
  let mut v73: i64; // d1 | stack - 0x2a0 | stack - 0x2c8 | x8
  let mut v74: [u8; 16]; // d0 | d2 | q0 | q1 | stack - 0x290 | stack - 0x2c0 | stack - 0x88 | stack - 0x90
  let mut v75: u32; // stack - 0x2b0 | w22
  let mut v76: u32; // s8 | stack - 0x2ac
  let mut v77: u8; // stack - 0x2a8 | w23
  let mut v78: u8; // stack - 0x2a7 | w9
  let mut v79: u8; // stack - 0x2a6 | stack - 0x3c4 | w14 | w8
  let mut v80: u8; // stack - 0x2a5 | w26
  let mut v81: u32; // stack - 0x2a4
  let mut v82: u8; // stack - 0x298
  let mut v83: [u8; 7]; // stack - 0x297
  let mut v84: i64; // d1 | q0 | stack - 0x290 | stack - 0x3b0 | x26 | x8
  let mut v85: u8; // stack - 0x288
  let mut v86: [u8; 7]; // stack - 0x287
  let mut v87: i64; // d0 | stack - 0x280
  let mut v88: i64; // q0 | stack - 0x278
  let mut v89: i64; // d1 | stack - 0x270
  let mut v90: i64; // q1 | stack - 0x268
  let mut v91: i64; // d0 | stack - 0x260
  let mut v92: i64; // q0 | stack - 0x258
  let mut v93: i64; // d1 | stack - 0x250
  let mut v94: i64; // q1 | stack - 0x248
  let mut v95: i64; // d0 | stack - 0x240
  let mut v96: i64; // q0 | stack - 0x238
  let mut v97: i64; // d1 | stack - 0x230
  let mut v98: i64; // q1 | stack - 0x228
  let mut v99: i64; // d0 | stack - 0x220
  let mut v100: i64; // q0 | stack - 0x218
  let mut v101: i64; // d1 | stack - 0x210
  let mut v102: i64; // q1 | stack - 0x208
  let mut v103: i64; // d0 | stack - 0x200
  let mut v104: i64; // q0 | stack - 0x1f8
  let mut v105: i64; // d1 | stack - 0x1f0
  let mut v106: i64; // q1 | stack - 0x1e8
  let mut v107: i64; // d0 | stack - 0x1e0
  let mut v108: i64; // q0 | stack - 0x1d8
  let mut v109: i64; // stack - 0x1d0 | x8
  let mut v110: i64; // d0 | stack - 0x1c8 | stack - 0x378 | x10
  let mut v111: i64; // q0 | stack - 0x1c0 | stack - 0x370 | x11
  let mut v112: i64; // d1 | stack - 0x1b8 | stack - 0x368 | x12
  let mut v113: i64; // q1 | stack - 0x1b0 | stack - 0x360 | x13
  let mut v114: i64; // d0 | d4 | stack - 0x1a8 | stack - 0x358 | stack - 0xc0 | x8
  let mut v115: i64; // q0 | q4 | stack - 0x1a0 | stack - 0x350 | stack - 0xb8
  let mut v116: i64; // d3 | stack - 0x198 | stack - 0x348 | x8
  let mut v117: u64; // d0 | q3 | stack - 0x190 | stack - 0x340 | stack - 0xa8
  let mut v118: u64; // d0 | q0 | stack - 0x188 | stack - 0x338 | stack - 0xa0
  let mut v119: u64; // q0 | stack - 0x180 | stack - 0x330 | stack - 0x98 | x15
  let mut v120: u64; // d2 | stack - 0x178 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v121: i64; // q2 | stack - 0x170 | stack - 0x320 | x0 | x21
  let mut v122: u64; // d1 | stack - 0x168 | stack - 0x318 | stack - 0x328 | x25 | x28
  let mut v123: i64; // q1 | stack - 0x160 | stack - 0x2a0 | stack - 0x310 | stack - 0x3e0 | x25
  let mut v124: u64; // d1 | d2 | stack - 0x158 | stack - 0x308 | stack - 0xf0
  let mut v125: u64; // q1 | q2 | stack - 0x150 | stack - 0x300 | stack - 0xe8
  let mut v126: i64; // d3 | stack - 0x148 | stack - 0x2a0 | stack - 0x2f8 | stack - 0x3d0 | x0 | x24
  let mut v127: u64; // d0 | q3 | stack - 0x140 | stack - 0x2f0 | stack - 0xe0
  let mut v128: u64; // d4 | q0 | stack - 0x138 | stack - 0x2e8 | stack - 0xd8
  let mut v129: i64; // q4 | stack - 0x130 | stack - 0x2a0 | stack - 0x2e0 | x19
  let mut v130: u64; // d0 | d1 | stack - 0x128 | stack - 0x2d8 | stack - 0xd0
  let mut v131: u64; // q0 | q1 | stack - 0x120 | stack - 0x2d0 | stack - 0xc8
  let mut v132: i64; // d1 | stack - 0x118 | stack - 0x2a0 | stack - 0x2c8 | x8
  let mut v133: u64; // q1 | stack - 0x110 | stack - 0x2c0
  let mut v134: u64; // d2 | stack - 0x108 | stack - 0x2b8
  let mut v135: u64; // q2 | stack - 0x100
  let mut v136: u64; // stack - 0xf8 | x9
  let mut v137: i64; // q0 | stack - 0xb8
  let mut v138: i64; // stack - 0x348 | stack - 0xb0 | x14 | x23 | x8
  let mut v139: u64; // q0 | stack - 0xa0
  let mut v140: u64; // stack - 0x98 | x15
  let mut v141: u64; // d0 | stack - 0x90
  let mut v142: i64; // q0 | stack - 0x290 | stack - 0x88
  
  v36 = a1[5] as *mut ();
  v28 = a1[6] as *mut u64;
  v38 = v28 as i64 * 0x28;
  v31 = (v36 as i64 + v38) as *mut ();
  v33 = (v36 as i64 + v38) as *mut ();
  v34 = v28 as i64 * -0x28;
  v37 = v28;
  loop {
    v29 = v34;
    if v29 == 0 {
      if v28 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_103572d5c */ panic!("kuna: unstructured goto to label_103572d5c");
      }
      break;
    }
    v30 = (v33 as i64 + -7) as *mut u8;
    v33 = (v33 as i64 + -0x28) as *mut ();
    v37 = (v37 as i64 + -1) as *mut u64;
    v34 = v29 + 0x28;
    if !(*v30 != b'\0') {
      break;
    }
  }
  loop {
    v28 = (v28 as i64 + -1) as *mut u64;
    if (*((v31 as i64 + -7) as *mut u8) == b'\0' && (*((v31 as i64 + -0x18) as *mut i64) != 0)) {
      v34 = *((v31 as i64 + -0x18) as *mut i64) * 0xa0;
      v25 = *((v31 as i64 + -0x20) as *mut *mut i64);
      while v34 != 0 {
        v27 = &mut v25[0x14];
        v35 = *v25;
        v34 -= 0xa0;
        v25 = v27;
        if v35 != -0x7ffffffffffffffb {
          v37 = v28;
          /* kuna: unstructured goto to label_103572d38 */ panic!("kuna: unstructured goto to label_103572d38");
        }
      }
    }
    v31 = (v31 as i64 + -0x28) as *mut ();
    if !(v36 != v31) {
      break;
    }
  }
  if v29 != 0 { // branch-flip
// label_103572d38:
    v28 = core::ptr::null_mut__;
    v34 = v38;
    v30 = (v36 as i64 + 0x21) as *mut u8;
    loop {
      v32 = &mut v30[0x28];
      if *v30 != 0x2 && v28 < v37 {
        v16 = 1;
        /* kuna: unstructured goto to label_103572dc8 */ panic!("kuna: unstructured goto to label_103572dc8");
      }
      v28 = (v28 as i64 + 1) as *mut u64;
      v34 -= 0x28;
      v30 = v32;
      if !(v34 != 0) {
        break;
      }
    }
// label_103572d5c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v25 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd8,8) as *mut i64;
    if v25 != core::ptr::null_mut__ {
      v34 = a1[0x15];
      v38 = a1[0x16];
      v29 = a1[0x17];
      v25[0x14] = a1[0x14];
      v25[0x15] = v34;
      v25[0x16] = v38;
      v25[0x17] = v29;
      v34 = a1[0x19];
      v25[0x18] = a1[0x18];
      v25[0x19] = v34;
      v25[0x1a] = a1[0x1a];
      v34 = a1[0xd];
      v38 = a1[0xe];
      v29 = a1[0xf];
      v25[0xc] = a1[0xc];
      v25[0xd] = v34;
      v25[0xe] = v38;
      v25[0xf] = v29;
      v34 = a1[0x11];
      v38 = a1[0x12];
      v29 = a1[0x13];
      v25[0x10] = a1[0x10];
      v25[0x11] = v34;
      v25[0x12] = v38;
      v25[0x13] = v29;
      v34 = a1[5];
      v38 = a1[6];
      v29 = a1[7];
      v25[4] = a1[4];
      v25[5] = v34;
      v25[6] = v38;
      v25[7] = v29;
      v34 = a1[9];
      v38 = a1[10];
      v29 = a1[0xb];
      v25[8] = a1[8];
      v25[9] = v34;
      v25[10] = v38;
      v25[0xb] = v29;
      v34 = a1[1];
      v38 = a1[2];
      v29 = a1[3];
      *v25 = *a1;
      v25[1] = v34;
      v25[2] = v38;
      v25[3] = v29;
      *a0 = 2;
      a0[1] = v25 as u64;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xd8);
    v28 = a0;
    v138 = v38;
    v38 = v67;
    v34 = v70;
    v3 = v75;
    v44 = v76;
    v7 = v77;
    v6 = v79;
    v5 = v80;
// label_1035734c0:
    v80 = v5;
    v79 = v6;
    v77 = v7;
    v76 = v44;
    v75 = v3;
    v70 = v34;
    v67 = v38;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(&mut v24,v138,v37,8,0x28);
    v138 = v57;
// label_103573350:
    memcpy((v56 + v138 * 0x28) as *mut (),v36,v37 as i64 * 0x28);
    v3 = v75;
    v44 = v76;
    v7 = v77;
    v6 = v79;
    v5 = v80;
  }
  else {
    if *((v36 as i64 + 0x21) as *mut u8) == 0x2 {
      v30 = (v36 as i64 + 0x49) as *mut u8;
      v34 = v38;
      loop {
        v34 -= 0x28;
        if v34 == 0 {
          /* kuna: unstructured goto to label_103572d5c */ panic!("kuna: unstructured goto to label_103572d5c");
        }
        v32 = &mut v30[0x28];
        v4 = *v30;
        v30 = v32;
        if !(v4 == 0x2) {
          break;
        }
      }
    }
    v16 = 0;
// label_103572dc8:
    v34 = 0;
    v28 = core::ptr::null_mut__;
    v18 = 0;
    v46 = 8;
    v47 = 0;
    v20 = 0;
    v48 = 0x8 as *mut ();
    v49 = 0;
    v19 = core::ptr::null_mut__;
    v50 = 0x8 as *mut ();
    v51 = core::ptr::null_mut__;
    v29 = a1[4];
    a1[4] = 0;
    a1[5] = 8;
    a1[6] = 0;
    loop {
      loop {
        v17 = v51;
        v43 = v49;
        v35 = v47;
        v41 = *((v36 as i64 + v34) as *mut i64);
        if v41 == -1 {
          if v38 + -0x28 != v34 {
            v28 = (v36 as i64 + v34 + 0x40) as *mut u64;
            v43 = ((v38 - v34) - 0x28) as u64 / 0x28;
            loop {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(&mut v28[-3]);
              if v28[-3] != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[-2],v28[-3] * 0xa0,8);
              }
              v25 = *v28 as *mut i64;
              if v25 != core::ptr::null_mut__ {
                v34 = *v25;
                *v25 = v34 + -1;
                LORelease();
                if v34 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(v28);
                }
              }
              v28 = &mut v28[5];
              v43 -= 1;
              if !(v43 != 0) {
                break;
              }
            }
          }
          /* kuna: unstructured goto to label_103573018 */ panic!("kuna: unstructured goto to label_103573018");
        }
        v21 = *((v36 as i64 + v34 + 8) as *mut i64);
        v82 = *((v36 as i64 + v34 + 0x10) as *mut u64) as u8;
        v15._0_16_ = *((v36 as i64 + v34 + 0x11) as *mut [u8; 16]);
        v85 = SUB161(v15._0_16_,0xf);
        v84 = SUB168(v15._0_16_,7);
        v83 = SUB167(v15._0_16_,0);
        v4 = *((v36 as i64 + v34 + 0x21) as *mut u8);
        v52 = CONCAT26(v52._6_2_,*((v36 as i64 + v34 + 0x22) as *mut [u8; 6]));
        if v4 != 0x2 {
          break;
        }
        if v47 == v18 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v18);
        }
        v25 = (v46 + v35 * 0x28) as *mut i64;
        *v25 = v41;
        v25[1] = v21;
        v25[2] = CONCAT71(v83,v82);
        v13._7_8_ = v84;
        v13._0_7_ = v83;
        v13[0xf] = v85;
        *((v25 as i64 + 0x11) as *mut [u8; 16]) = v13._0_16_;
        *((v25 as i64 + 0x21) as *mut u8) = 2;
        *((v25 as i64 + 0x22) as *mut u32) = v52 as u32;
        *((v25 as i64 + 0x26) as *mut u16) = v52._4_2_;
        v47 = v35 + 1;
// label_103572f1c:
        v35 = v34 + 0x28;
        v28 = (v28 as i64 + 1) as *mut u64;
        v34 += 0x28;
        if v38 - v35 == 0 {
          /* kuna: unstructured goto to label_103573018 */ panic!("kuna: unstructured goto to label_103573018");
        }
      }
      v2 = 0;
      if v37 <= v28 {
        v2 = v16;
      }
      if v2 {
        if v51 == v19 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v19);
        }
        v25 = (v50 as i64 + v17 as i64 * 0x28) as *mut i64;
        *v25 = v41;
        v25[1] = v21;
        v25[2] = CONCAT71(v83,v82);
        v14._7_8_ = v84;
        v14._0_7_ = v83;
        v14[0xf] = v85;
        *((v25 as i64 + 0x11) as *mut [u8; 16]) = v14._0_16_;
        *((v25 as i64 + 0x21) as *mut u8) = v4;
        *((v25 as i64 + 0x22) as *mut u32) = v52 as u32;
        *((v25 as i64 + 0x26) as *mut u16) = v52._4_2_;
        v51 = (v17 as i64 + 1) as *mut u64;
        /* kuna: unstructured goto to label_103572f1c */ panic!("kuna: unstructured goto to label_103572f1c");
      }
      if v49 == v20 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageE8grow_oneCsdNV5Aq88hmr_5agent(&mut v20);
      }
      v25 = (v48 as i64 + v43 * 0x28) as *mut i64;
      *v25 = v41;
      v25[1] = v21;
      v25[2] = CONCAT71(v83,v82);
      v15._7_8_ = v84;
      v15._0_7_ = v83;
      v15[0xf] = v85;
      *((v25 as i64 + 0x11) as *mut [u8; 16]) = v15._0_16_;
      *((v25 as i64 + 0x21) as *mut u8) = v4;
      *((v25 as i64 + 0x22) as *mut u32) = v52 as u32;
      *((v25 as i64 + 0x26) as *mut u16) = v52._4_2_;
      v49 = v43 + 1;
      v34 += 0x28;
      v28 = (v28 as i64 + 1) as *mut u64;
      if !(v38 - v34 != 0) {
        break;
      }
    }
// label_103573018:
    if v29 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v29 * 0x28,8);
    }
    v83 = ((v46 as u64) >> 8) as [u8; 7];
    v82 = v46 as u8;
    v21 = v18;
    v84 = v47;
    v34 = a1[6];
    if v34 != 0 {
      v25 = a1[5] as *mut i64;
      loop {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request14MessageContentENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsdNV5Aq88hmr_5agent(v25);
        if *v25 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25[1],*v25 * 0xa0,8);
        }
        v27 = v25[3] as *mut i64;
        if v27 != core::ptr::null_mut__ {
          v38 = *v27;
          *v27 = v38 + -1;
          LORelease();
          if v38 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsiplOEWqr4uH_10serde_json5value5ValueE9drop_slowCs6bkl8SmslFi_7open_ai(&mut v25[3]);
          }
        }
        v25 = &mut v25[5];
        v34 -= 1;
        if !(v34 != 0) {
          break;
        }
      }
    }
    if a1[4] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[5],a1[4] * 0x28,8);
    }
    v8[8] = v82;
    v8._0_8_ = v21;
    v8._9_7_ = v83;
    *(&mut a1[4] as *mut [u8; 16]) = v8._0_16_;
    a1[6] = v84;
    if a1[0xd] != -1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut a1[0xd]);
      v10._1_7_ = v83;
      v10[0] = v82;
      v10._8_8_ = v84;
      v29 = v21;
      if a1[0x10] != -1 {
        /* kuna: unstructured goto to label_10357310c */ panic!("kuna: unstructured goto to label_10357310c");
      }
// label_10357315c:
      v35 = -1;
      if a1[0x13] == -1 {
        /* kuna: unstructured goto to label_103573170 */ panic!("kuna: unstructured goto to label_103573170");
      }
// label_103573130:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut a1[0x13]);
      v12._1_7_ = v83;
      v12[0] = v82;
      v12._8_8_ = v84;
      v34 = v21;
    }
    else {
      v29 = -1;
      if a1[0x10] == -1 {
        /* kuna: unstructured goto to label_10357315c */ panic!("kuna: unstructured goto to label_10357315c");
      }
// label_10357310c:
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut a1[0x10]);
      v11._1_7_ = v83;
      v11[0] = v82;
      v11._8_8_ = v84;
      v35 = v21;
      if a1[0x13] != -1 {
        /* kuna: unstructured goto to label_103573130 */ panic!("kuna: unstructured goto to label_103573130");
      }
// label_103573170:
      v34 = -1;
    }
    v5 = *((a1 as i64 + 0xd3) as *mut u8);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request27LanguageModelRequestMessageENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&mut v22,&mut a1[4]);
    __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs275vtTs9oZI_19language_model_core7request24LanguageModelRequestToolENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsdNV5Aq88hmr_5agent(&mut v23,&mut a1[7]);
    v43 = a1[0xc];
    v41 = v43 * 0x18;
    v38 = v35;
    if v43 <= 0x555555555555555 {
      /* kuna: unstructured goto to label_1035731bc */ panic!("kuna: unstructured goto to label_1035731bc");
    }
    v39 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v39,v41);
      v38 = v35;
// label_1035731bc:
      v6 = *((a1 as i64 + 0xd2) as *mut u8);
      if v41 == 0 {
        v26 = 8;
        /* kuna: unstructured goto to label_103573284 */ panic!("kuna: unstructured goto to label_103573284");
      }
      v35 = a1[0xb];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v39 = 8;
      v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v41,8);
      if !(v26 == 0) {
        break;
      }
    }
    if v43 != 0 {
      v40 = 0;
      v42 = v43;
      loop {
        if v41 - v40 == 0 {
          break;
        }
        v42 -= 1;
        v1 = v35 + 0x18;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v35);
        v9[8] = v82;
        v9._0_8_ = v21;
        v9._9_7_ = v83;
        *((v26 + v40) as *mut [u8; 16]) = v9._0_16_;
        *(((v26 + v40) as *mut [u8; 16])[1] as *mut i64) = v84;
        v40 += 0x18;
        v35 = v1;
        if !(v42 != 0) {
          break;
        }
      }
    }
// label_103573284:
    v3 = *(&mut a1[0x19] as *mut u32);
    v44 = *((a1 as i64 + 0xcc) as *mut u32);
    v7 = *(&mut a1[0x1a] as *mut u8);
    v73 = a1[0x16];
    if v73 != -1 {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut a1[0x16]);
      v141 = CONCAT71(v83,v82);
      v142 = v84;
      v73 = v21;
    }
    v78 = *((a1 as i64 + 0xd1) as *mut u8);
    v52 = *a1;
    v53 = a1[1];
    v54 = a1[2];
    v55 = a1[3];
    v65 = v10._0_8_;
    v66 = v10._8_8_;
    v68 = v11._0_8_;
    v69 = v11._8_8_;
    v71 = v12._0_8_;
    v72 = v12._8_8_;
    v24 = v22;
    v56 = v137;
    v58 = v23;
    v59 = v139;
    v57 = v138;
    v60 = v140;
    v74._8_8_ = v142;
    v74._0_8_ = v141;
    v28 = v19;
    v36 = v50;
    v37 = v51;
    v45 = a0;
    v61 = v43;
    v62 = v26;
    v63 = v43;
    v64 = v29;
    if ((v22 - v138) as *mut u64) < v51 {
      /* kuna: unstructured goto to label_1035734c0 */ panic!("kuna: unstructured goto to label_1035734c0");
    }
    v67 = v38;
    v70 = v34;
    v75 = v3;
    v76 = v44;
    v77 = v7;
    v79 = v6;
    v80 = v5;
    if v51 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103573350 */ panic!("kuna: unstructured goto to label_103573350");
    }
  }
  v80 = v5;
  v79 = v6;
  v77 = v7;
  v76 = v44;
  v75 = v3;
  v57 = v138 + v37 as i64;
  if v28 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v28 as i64 * 0x28,8);
  }
  v42 = v49;
  v31 = v48;
  v43 = v20;
  v34 = a1[6];
  if v49 <= ((a1[4] - v34) as u64) { // branch-flip
    if v49 == 0 {
      /* kuna: unstructured goto to label_1035733c8 */ panic!("kuna: unstructured goto to label_1035733c8");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsdNV5Aq88hmr_5agent(&mut a1[4],v34,v49,8,0x28);
    v34 = a1[6];
  }
  memcpy((a1[5] + v34 * 0x28) as *mut (),v31,v42 * 0x28);
// label_1035733c8:
  a1[6] = v34 + v42;
  if v43 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v31,v43 * 0x28,8);
  }
  v103 = a1[0x14];
  v104 = a1[0x15];
  v105 = a1[0x16];
  v106 = a1[0x17];
  v107 = a1[0x18];
  v108 = a1[0x19];
  v95 = a1[0xc];
  v96 = a1[0xd];
  v97 = a1[0xe];
  v98 = a1[0xf];
  v99 = a1[0x10];
  v100 = a1[0x11];
  v101 = a1[0x12];
  v102 = a1[0x13];
  v87 = a1[4];
  v88 = a1[5];
  v89 = a1[6];
  v90 = a1[7];
  v91 = a1[8];
  v92 = a1[9];
  v93 = a1[10];
  v94 = a1[0xb];
  v21 = *a1;
  v84 = a1[2];
  v83 = ((a1[1] as u64) >> 8) as [u8; 7];
  v82 = a1[1] as u8;
  v86 = ((a1[3] as u64) >> 8) as [u8; 7];
  v85 = a1[3] as u8;
  v135 = CONCAT44(v76,v75);
  v132 = v73;
  v133 = v74._0_8_;
  v134 = v74._8_8_;
  v124 = v65;
  v125 = v66;
  v126 = v67;
  v127 = v68;
  v128 = v69;
  v129 = v70;
  v130 = v71;
  v131 = v72;
  v116 = v57;
  v117 = v58;
  v118 = v59;
  v119 = v60;
  v120 = v61;
  v121 = v62;
  v122 = v63;
  v123 = v64;
  v114 = v24;
  v115 = v56;
  v110 = v52;
  v111 = v53;
  v109 = a1[0x1a];
  v136 = CONCAT44(v81,CONCAT13(v80,CONCAT12(v79,CONCAT11(v78,v77))));
  v112 = v54;
  v113 = v55;
  memcpy(v45,&mut v21,0x1b0);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x106e252b0; symbol: __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment
// Demangled: agent::llm_token_mint_was_denied_for_payment
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent37llm_token_mint_was_denied_for_payment() -> u64
{
  let mut v1: [i64; 2]; // stack - 0x60 | x0
  let mut v2: i64; // stack - 0x40 | x8
  let mut v3: *mut i64; // x0 | x19
  let mut v4: i64; // x1
  let mut v5: u64; // x19
  let mut v6: [u8; 16]; // x1:x0
  let mut v7: i64; // stack - 0x50 | x8
  let mut v8: i64; // stack - 0x38 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
  v4 = SUB168(v6,8);
  v3 = SUB168(v6,0);
  loop {
    v5 = 0;
    if v3 == core::ptr::null_mut__ {
// label_106e25348:
      if (v1[0] != 0 && (v7 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v7 << 4,8);
      }
      return v5;
    }
    (**((v4 + 0x38) as *mut *mut *const ()))(&mut v2,v3);
    if ((v8 == 0x6c0f70be9afddd70 && v2 == 0x586bd418a9e1f0b1 && (0 <= *v3)) && (*(&mut v3[6] as *mut i16) == 0x192)) {
      v5 = 1;
      /* kuna: unstructured goto to label_106e25348 */ panic!("kuna: unstructured goto to label_106e25348");
    }
    v6 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v4 = SUB168(v6,8);
    v3 = SUB168(v6,0);
  }
}

