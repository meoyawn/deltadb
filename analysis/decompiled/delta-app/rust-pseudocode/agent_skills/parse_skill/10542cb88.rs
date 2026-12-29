// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::parse_skill
// Address: 0x10542cb88; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills11parse_skill(mut a0: *mut i64, mut a1: *mut u8, mut a2: *mut u8, mut a3: *mut u64) // return-dupe x4
{
  let mut v1: u8; // w11
  let mut v2: bool; // tmpzr | zr
  let mut v3: i64; // stack - 0x1e0 | x1 | x26 | x8 | x9
  let mut v4: bool; // tmpzr | zr
  let mut v5: [u8; 16]; // q1 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x98 | stack - 0xa0
  let mut v7: u8; // stack - 0x168 | w23
  let mut v8: u8; // stack - 0x167 | w21
  let mut v9: u32; // stack - 0x160 | w8
  let mut v10: u64; // q0 | stack - 0x130 | stack - 0x1b0
  let mut v11: i64; // d0 | stack - 0x1e0 | stack - 0x90 | x1 | x26
  let mut v12: bool; // tmpzr | w8 | zr
  let mut v13: i64; // q0 | x1
  let mut v14: i64; // stack - 0x208 | x10 | x8 | x9
  let mut v15: u64; // x1 | x27 | x8
  let mut v16: i64; // x8
  let mut v17: *mut u8; // q0 | stack - 0x150 | stack - 0x158 | stack - 0x1d0 | stack - 0xc8 | x19 | x25 | x27 | x9
  let mut v18: i64; // x1 | x9
  let mut v19: *mut u8; // stack - 0x150 | x10 | x11 | x19 | x23 | x25 | x27 | x9
  let mut v20: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | x0 | x10 | x11 | x19 | x22 | x23 | x26 | x8 | x9
  let mut v21: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0xd0 | stack - 0xd8 | stack - 0xe0 | x0 | x10 | x11 | x22 | x23 | x24 | x9
  let mut v22: bool; // w26
  let mut v23: *mut u8; // stack - 0xd8 | x11 | x22 | x23 | x25 | x27 | x28 | x9
  let mut v24: u64; // d1
  let mut v25: u64; // q1
  let mut v26: *mut u8; // stack - 0x1f0 | x2 | x25 | x27 | x8
  let mut v27: *mut u8; // stack - 0x1e8 | x25 | x27 | x28 | x3 | x9
  let mut v28: [u8; 16]; // q0 | stack - 0x1d8 | stack - 0x80 | stack - 0x88 | stack - 0xd0 | x8
  let mut v29: i64; // d0 | d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xc0 | stack - 0xd0 | x1
  let mut v30: i64; // q0 | q1 | stack - 0x140 | stack - 0x1c0 | stack - 0xb8 | stack - 0xc8 | x0
  let mut v31: u64; // d0 | stack - 0x138 | stack - 0x1b8 | stack - 0xc0 | x25 | x8
  let mut v32: u64; // d0 | stack - 0x128 | stack - 0x1a8
  let mut v33: u64; // q0 | stack - 0x120 | stack - 0x1a0
  let mut v34: u64; // d0 | stack - 0x118 | stack - 0x198
  let mut v35: u64; // q0 | stack - 0x110 | stack - 0x190
  let mut v36: u64; // d0 | stack - 0x108 | stack - 0x188
  let mut v37: u64; // q0 | stack - 0x100 | stack - 0x180
  let mut v38: u64; // d0 | stack - 0x178 | stack - 0xf8
  let mut v39: u64; // q0 | stack - 0x170 | stack - 0xf0
  let mut v40: u64; // stack - 0x168 | stack - 0xe8 | w21 | w23 | x8
  let mut v41: u32; // stack - 0x15c
  let mut v42: *mut u8; // d0 | stack - 0x158 | stack - 0x1d8 | stack - 0x200 | stack - 0xb0 | stack - 0xd0 | x0 | x1 | x10 | x11 | x19 | x23 | x25 | x27 | x28 | x8 | x9
  let mut v43: *mut u8; // q0 | stack - 0x150 | stack - 0x1d0 | stack - 0xa8 | stack - 0xc8 | x24 | x25 | x9
  let mut v44: i64; // d1 | stack - 0x148 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0
  let mut v45: i64; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  let mut v46: u64; // d0 | stack - 0x138 | stack - 0x1b8 | x25
  let mut v47: u64; // q0 | stack - 0x130 | stack - 0x1b0
  let mut v48: u64; // d0 | stack - 0x128 | stack - 0x1a8
  let mut v49: u64; // q0 | stack - 0x120 | stack - 0x1a0
  let mut v50: u64; // d0 | stack - 0x118 | stack - 0x198
  let mut v51: u64; // q0 | stack - 0x110 | stack - 0x190
  let mut v52: u64; // d0 | stack - 0x108 | stack - 0x188
  let mut v53: u64; // q0 | stack - 0x100 | stack - 0x180
  let mut v54: u64; // d0 | stack - 0x178 | stack - 0xf8
  let mut v55: u64; // q0 | stack - 0x170 | stack - 0xf0
  let mut v56: u64; // stack - 0x168 | stack - 0xe8 | x8
  let mut v57: *mut u8; // stack - 0xe0 | x24
  let mut v58: *mut u8; // stack - 0xd8 | x22 | x23 | x9
  let mut v59: [u8; 16]; // d0 | q0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0x1d8 | stack - 0xc8 | stack - 0xd0
  let mut v60: u64; // d1 | stack - 0x148 | stack - 0x1b8 | stack - 0x1c8 | stack - 0xa0 | stack - 0xc0 | x8
  let mut v61: i64; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98 | stack - 0xb8 | x0
  let mut v62: *mut u8; // d0 | stack - 0x158 | stack - 0xb0 | stack - 0xd0
  let mut v63: *mut u8; // q0 | stack - 0x150 | stack - 0xa8 | stack - 0xc8
  let mut v64: i64; // d1 | stack - 0x148 | stack - 0xa0 | stack - 0xc0
  let mut v65: i64; // q1 | stack - 0x140 | stack - 0x98 | stack - 0xb8
  let mut v66: i64; // d0 | stack - 0x1e0 | stack - 0x90
  let mut v67: i64; // q0 | stack - 0x1d8 | stack - 0x88
  let mut v68: i64; // stack - 0x1d0 | stack - 0x80 | x8
  
  __RNvCswNYa5su7Pa_12agent_skills17parse_frontmatter(&mut v9,a1,a2);
  v21 = v42;
  v3 = CONCAT44(v41,v9);
  v59._8_8_ = v43 as i64;
  v59._0_8_ = v42 as i64;
  v60 = v44;
  v61 = v45;
  if v3 != -1 { // branch-flip
    v34 = v50;
    v35 = v51;
    v36 = v52;
    v37 = v53;
    v38 = v54;
    v39 = v55;
    v40 = v56;
    v31 = v46;
    v10 = v47;
    v32 = v48;
    v33 = v49;
    v29 = v44;
    v30 = v45;
    v28._0_16_ = v59._0_16_;
    if v43 != core::ptr::null_mut__ { // branch-flip
      if 0x41 <= v43 { // branch-flip
        v17 = _namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_;
        v14 = 4;
        v19 = 0x40 as *mut u8;
      }
      else {
        v14 = 5;
        v17 = v43;
        v20 = v42;
        loop {
          if v17 == core::ptr::null_mut__ {
            v11 = v3;
            v5._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(v45,v46);
            if v46 != 0 && SUB168(v5._0_16_,8) != 0 { // branch-flip
              if v46 <= 0x400 {
                __RNvCswNYa5su7Pa_12agent_skills12skill_action(&mut v9,&mut v11);
                v14 = CONCAT44(v41,v9);
                v59._8_8_ = v43 as i64;
                v59._0_8_ = v42 as i64;
                if v14 == 2 {
                  *(&mut a0[1] as *mut [u8; 16]) = v59._0_16_;
                  a0[3] = v44;
                  a0[4] = v45;
                  *a0 = 2;
                  v60 = v44;
                  v61 = v45;
                  /* kuna: unstructured goto to label_10542ce08 */ panic!("kuna: unstructured goto to label_10542ce08");
                }
                v21 = core::ptr::null_mut__;
                v4 = 0;
                v27 = core::ptr::null_mut__;
                v60 = v31;
                v62 = v42;
                v63 = v43;
                v64 = v44;
                v65 = v45;
                v66 = v11;
                v67 = v28._0_8_;
                v68 = v28._8_8_;
                v59._0_8_ = v29;
                v59._8_8_ = v30;
                v17 = core::ptr::null_mut__;
                v19 = core::ptr::null_mut__;
                /* kuna: unstructured goto to label_10542cea0 */ panic!("kuna: unstructured goto to label_10542cea0");
              }
              v18 = 0x10910b021;
              v16 = 4;
              v14 = 0x400;
            }
            else {
              v14 = 0x10910b021;
              v18 = 0xb;
              v16 = 3;
            }
            a0[2] = v14;
            a0[3] = v18;
            a0[4] = 0xb;
            *a0 = 2;
            a0[1] = v16;
            /* kuna: unstructured goto to label_10542ce08 */ panic!("kuna: unstructured goto to label_10542ce08");
          }
          v19 = &mut v20[1];
          v1 = *v20;
          v17 = &mut v17[-1];
          v20 = v19;
          if !((v1 == b'-' || 0xffffffe5 < (v1 as u8) as u32 - 0x7b) || 0xfffffff5 < (v1 as u8) as u32 - 0x3a) {
            break;
          }
        }
      }
    }
    else {
      v19 = _namespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_;
      v14 = 3;
      v17 = 0x4 as *mut u8;
    }
    a0[2] = v19 as i64;
    a0[3] = v17 as i64;
    a0[4] = 4;
    *a0 = 2;
    a0[1] = v14;
// label_10542ce08:
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
    }
    if v29 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,v29,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v10);
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if 0 <= v13 {
      v15 = 2;
    }
    if v15 == 0 {
      return;
    }
  }
  else {
    *(&mut a0[1] as *mut [u8; 16]) = v59._0_16_;
    a0[3] = v44;
    a0[4] = v45;
    *a0 = 2;
    v13 = *a3;
    v15 = v13 ^ 0x8000000000000000;
    if 0 <= v13 {
      v15 = 2;
    }
    if v15 == 0 {
      return;
    }
  }
  if v15 == 1 {
    a3 = &mut a3[1];
    v13 = *a3;
  }
  if v13 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[1],v13,1);
    return;
  }
  return;
// label_10542cea0:
  loop {
    v20 = v21;
    if v21 <= v58 { // branch-flip
      v23 = &mut v57[v21 as i64];
      v20 = v58;
      if ((v58 as i64 - v21 as i64) as u64) <= 0xf {
        v15 = 0;
        if v58 != v21 {
          loop {
            if v23[v15] == b'\n' {
              /* kuna: unstructured goto to label_10542cf78 */ panic!("kuna: unstructured goto to label_10542cf78");
            }
            v15 += 1;
            if !(v58 as i64 - v21 as i64 != v15) {
              break;
            }
          }
        }
        /* kuna: unstructured goto to label_10542d014 */ panic!("kuna: unstructured goto to label_10542d014");
      }
      v5._0_16_ = __RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(10,&mut v57[v21 as i64],v58 as i64 - v21 as i64);
      v15 = SUB168(v5._0_16_,8);
      if SUB168(v5._0_16_,0) != 1 {
        /* kuna: unstructured goto to label_10542d014 */ panic!("kuna: unstructured goto to label_10542d014");
      }
// label_10542cf78:
      v20 = &mut v21[v15];
      v21 = &mut v20[1];
      if (v58 <= v20 || (v23[v15] != b'\n')) {
        /* kuna: unstructured goto to label_10542cea0 */ panic!("kuna: unstructured goto to label_10542cea0");
      }
      v22 = 0;
      v3 = v21 as i64 - v19 as i64;
      v20 = v21;
      v23 = v21;
    }
    else {
// label_10542d014:
      v21 = v20;
      if v58 == v19 {
        break;
      }
      v22 = 1;
      v3 = v58 as i64 - v19 as i64;
      v20 = v19;
      v23 = v58;
    }
    if (v3 != 0 && (v18 = v3 - ((&mut v57[v23 as i64])[-1] == b'\n') as u64, v18 != 0)) {
      v23 = &mut v17[v18 - ((&mut v57[v19 as i64])[v18 + -1] == b'\r') as u64];
      v18 = v23 as i64 - v17 as i64;
      if v17 <= v23 {
        /* kuna: unstructured goto to label_10542cfd4 */ panic!("kuna: unstructured goto to label_10542cfd4");
      }
// label_10542d1b0:
      a2 = v23;
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58,v17,a2,0x1098b9eb0);
      v42 = v19;
      v21 = v57;
      /* kuna: unstructured goto to label_10542d1cc */ panic!("kuna: unstructured goto to label_10542d1cc");
    }
    v18 = 0;
    v23 = v17;
// label_10542cfd4:
    if (v58 < v23 || ((v17 != v58 && (((v17 != core::ptr::null_mut__ && (v57[v17 as i64] <= 0xbf)) || ((v23 != v58 && (v57[v23 as i64] <= 0xbf)))))))) {
      /* kuna: unstructured goto to label_10542d1b0 */ panic!("kuna: unstructured goto to label_10542d1b0");
    }
    v19 = &mut v17[v3];
    v12 = SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECswNYa5su7Pa_12agent_skills(&mut v57[v17 as i64],v18),8) == 0;
    if !v12 {
      v27 = v23;
    }
    v2 = (v12 | v4) as bool;
    if !v12 {
      v4 = 1;
    }
    if !v2 {
      v26 = v17;
    }
    v17 = v19;
    v19 = v20;
    if !(!v22) {
      break;
    }
  }
  if v4 {
    if ((v58 < v27 || (v15 = v27 as i64 - v26 as i64, v27 < v26)) || ((v26 != v58 && (((v26 != core::ptr::null_mut__ && (v57[v26 as i64] <= 0xbf)) || ((v27 != v58 && (v57[v27 as i64] <= 0xbf)))))))) {
      __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v21 = &mut v57[v26 as i64];
  }
  else {
    v15 = 0;
    v21 = 0x1 as *mut u8;
  }
  __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&mut v9,v15,0,1,1);
  v17 = v42;
  if CONCAT44(v41,v9) != 1 { // branch-flip
    v19 = v43;
    if v15 != 0 {
      memcpy(v43,v21,v15);
    }
    v7 = v40 as u8;
    v8 = v40._1_1_;
    v20 = &mut a2[-(v58 as i64)];
    if v20 != core::ptr::null_mut__ {
      if a2 <= v20 {
        /* kuna: unstructured goto to label_10542d0f8 */ panic!("kuna: unstructured goto to label_10542d0f8");
      }
      if a1[v20 as i64] <= 0xbf {
        loop {
          __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,0,v20,0x1098b9c50);
// label_10542d0f8:
          if !(v58 != core::ptr::null_mut__) {
            break;
          }
        }
      }
    }
    __RNvMs5_NtCshxvaOLs88l5_5alloc7raw_vecNtB5_11RawVecInner15try_allocate_inCswNYa5su7Pa_12agent_skills(&mut v9,v20,0,1,1);
    if v9 & 1 == 0 {
      if a2 != v58 {
        memcpy(v43,a1,v20 as u64);
      }
      a0[5] = v66;
      a0[6] = v67;
      a0[8] = v59._0_8_;
      a0[9] = v59._8_8_;
      v13 = a3[1];
      v24 = a3[2];
      v25 = a3[3];
      a0[0x11] = *a3;
      a0[0x12] = v13;
      a0[0x13] = v24;
      a0[0x14] = v25;
      v5._8_8_ = v63 as u64;
      v5._0_8_ = v62 as u64;
      v6._8_8_ = v65;
      v6._0_8_ = v64;
      *(&mut a0[3] as *mut [u8; 16]) = v6._0_16_;
      a0[7] = v68;
      a0[0x15] = a3[4];
      *(&mut a0[1] as *mut [u8; 16]) = v5._0_16_;
      *a0 = v14;
      a0[10] = v60;
      a0[0xb] = v17 as i64;
      a0[0xc] = v19 as i64;
      a0[0xd] = v15;
      a0[0xe] = v42 as i64;
      a0[0xf] = v43 as i64;
      a0[0x10] = v20 as i64;
      *(&mut a0[0x16] as *mut u8) = v7;
      *((a0 as i64 + 0xb1) as *mut u8) = v8;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs1zTTHmHUWdm_13serde_yaml_ng5value5ValueECswNYa5su7Pa_12agent_skills(&mut v10);
      return;
    }
  }
  else {
// label_10542d1cc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
    v42 = a2;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v42,v43);
  v57 = v21;
  __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(v57,v58);
}
