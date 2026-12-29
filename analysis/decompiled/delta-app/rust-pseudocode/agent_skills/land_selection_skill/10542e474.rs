// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::land_selection_skill
// Address: 0x10542e474; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills20land_selection_skill(mut a0: *mut i64, mut a1: *mut u64)
{
  let mut v1: *mut i64; // stack - 0x200 | stack - 0x208 | x23 | x27 | x8
  let mut v2: *mut (); // stack - 0x100 | x24
  let mut v3: u64; // stack - 0xd0 | x23
  let mut v4: [u8; 16]; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  let mut v5: i64; // d0 | stack - 0x1e8 | stack - 0x2c0 | x8
  let mut v6: *mut *mut *mut *mut u64; // stack - 0xc0 | x1 | x8
  let mut v7: *mut *mut *mut u64; // stack - 0xd8 | x1
  let mut v8: *mut *mut *mut *mut u64; // stack - 0xf0 | x1 | x8
  let mut v9: [u8; 8]; // q1 | q2 | stack - 0x150 | x0 | x1
  let mut v10: *mut *mut *mut u64; // stack - 0x110 | x8
  let mut v11: i64; // stack - 0x108 | x23
  let mut v12: [u8; 16]; // q0 | stack - 0x108 | stack - 0x130 | stack - 0xd0 | x1
  let mut v13: [u8; 16]; // q0 | q3 | stack - 0x140 | x8
  let mut v14: i64; // q1 | stack - 0x190 | stack - 0x268 | x8
  let mut v15: *mut i64; // stack - 0x200 | stack - 0x208 | x8
  let mut v16: *mut [u8; 16]; // stack - 0x128 | x0
  let mut v17: i64; // stack - 0x108 | stack - 0x1e8 | x23 | x8
  let mut v18: u64; // stack - 0xf8 | x25 | x8 | x9
  let mut v19: *mut i64; // stack - 0x1f0 | stack - 0x200 | x23 | x27 | x28 | x8
  let mut v20: i64; // stack - 0x258 | x26
  let mut v21: *mut i64; // stack - 0x1f0 | x23 | x28
  let mut v22: i64; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  let mut v23: i64; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  let mut v24: i64; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  let mut v25: i64; // d0 | q1 | stack - 0x1c8 | stack - 0x2a0
  let mut v26: i64; // q0 | stack - 0x1c0 | stack - 0x298
  let mut v27: i64; // d1 | stack - 0x1b8 | stack - 0x290
  let mut v28: i64; // q1 | stack - 0x1b0 | stack - 0x288
  let mut v29: i64; // d0 | stack - 0x1a8 | stack - 0x280
  let mut v30: i64; // q0 | stack - 0x1a0 | stack - 0x278
  let mut v31: i64; // d1 | stack - 0x198 | stack - 0x270
  let mut v32: i64; // d0 | stack - 0x188 | stack - 0x260 | x8
  let mut v33: i64; // q0 | stack - 0x180 | stack - 0x258 | x26 | x8
  let mut v34: i64; // d1 | stack - 0x178 | stack - 0x250
  let mut v35: i64; // q1 | stack - 0x170 | stack - 0x248
  let mut v36: i64; // d0 | stack - 0x168 | stack - 0x240
  let mut v37: i64; // q0 | stack - 0x160 | stack - 0x238
  let mut v38: i64; // d1 | stack - 0x158 | stack - 0x230
  let mut v39: i64; // q1 | stack - 0x228
  let mut v40: i64; // d0 | stack - 0x220
  let mut v41: i64; // q0 | stack - 0x140 | stack - 0x218
  let mut v42: i64; // stack - 0x138 | stack - 0x210 | x8
  let mut v43: *mut i64; // stack - 0x1f0 | stack - 0x200 | stack - 0x208 | x23 | x27 | x28 | x8
  let mut v44: u64; // stack - 0x1f8 | x9
  let mut v45: *mut i64; // stack - 0x1f0 | x23 | x28
  let mut v46: i64; // d0 | q0 | stack - 0x1e0 | stack - 0x2b8
  let mut v47: i64; // d1 | q0 | stack - 0x1d8 | stack - 0x2b0
  let mut v48: i64; // d1 | q1 | stack - 0x1d0 | stack - 0x2a8
  let mut v49: i64; // q1 | stack - 0x1c8
  let mut v50: i64; // d2 | stack - 0x1c0
  let mut v51: i64; // d1 | q2 | stack - 0x1b8 | x0
  let mut v52: i64; // d0 | q1 | stack - 0x1b0 | x1
  let mut v53: i64; // d0 | q0 | stack - 0x1a8
  let mut v54: i64; // d1 | q0 | stack - 0x1a0 | x0
  let mut v55: i64; // d1 | q1 | stack - 0x198 | x1
  let mut v56: i64; // d2 | q1 | stack - 0x190
  let mut v57: i64; // d0 | q2 | stack - 0x188
  let mut v58: i64; // d3 | q0 | stack - 0x180
  let mut v59: i64; // d1 | q3 | stack - 0x178
  let mut v60: [u8; 16]; // d0 | q0 | q1 | stack - 0x170
  let mut v61: [u8; 16]; // d1 | q0 | q1 | stack - 0x160 | x0 | x8
  let mut v62: *mut *mut u64; // d0 | stack - 0x148 | x1
  let mut v63: u64; // stack - 0x120 | stack - 0xc8 | stack - 0xf8 | x8
  let mut v64: *mut (); // stack - 0x100 | x24
  let mut v65: u64; // stack - 0xf8 | x25 | x8
  let mut v66: *mut *const (); // stack - 0xe8
  let mut v67: u64; // stack - 0xd0 | x23
  let mut v68: u64; // stack - 0xc8 | x1 | x8
  let mut v69: *mut *const (); // stack - 0xb8
  let mut v70: *mut *mut *mut *mut u64; // stack - 0xb0 | x8
  let mut v71: *mut *const (); // stack - 0xa8
  let mut v72: *mut u8; // stack - 0xa0 | x8
  let mut v73: *mut *const (); // stack - 0x98
  let mut v74: *mut u8; // stack - 0x90 | x8
  let mut v75: *mut *const (); // stack - 0x88
  let mut v76: *mut u8; // stack - 0x80 | x8
  let mut v77: *mut *const (); // stack - 0x78
  
  v4 = -0x8000000000000000;
  __RNvCswNYa5su7Pa_12agent_skills11parse_skill(&mut v5,0x10910b07a,0x8d0,&mut v4);
  if v5 == 2 {
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b94a,0x31,&mut v4,0x1098b9ee0,0x1098b9e98);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v36 = v60._8_8_;
  v37 = v61._0_8_;
  v38 = v61._8_8_;
  v39 = v9._0_8_ as i64;
  v40 = v62 as i64;
  v41 = v13._0_8_;
  v42 = v13._8_8_;
  v29 = v53;
  v30 = v54;
  v31 = v55;
  v14 = v56;
  v32 = v57;
  v33 = v58;
  v34 = v59;
  v35 = v60._0_8_;
  v4 = v5;
  v22 = v46;
  v23 = v47;
  v24 = v48;
  v25 = v49;
  v26 = v50;
  v27 = v51;
  v28 = v52;
  v44 = *a1;
  v1 = a1[1] as *mut i64;
  v21 = &mut v1[a1[2] * 0x17];
  v15 = v1;
  v43 = v1;
  v45 = v21;
  if a1[2] != 0 {
    loop {
      v19 = &mut v1[0x17];
      v17 = *v1;
      if v17 == 2 {
        /* kuna: unstructured goto to label_10542e80c */ panic!("kuna: unstructured goto to label_10542e80c");
      }
      v46 = v1[1];
      v47 = v1[2];
      v48 = v1[3];
      v49 = v1[4];
      v50 = v1[5];
      v51 = v1[6];
      v52 = v1[7];
      v53 = v1[8];
      v54 = v1[9];
      v55 = v1[10];
      v56 = v1[0xb];
      v57 = v1[0xc];
      v58 = v1[0xd];
      v59 = v1[0xe];
      v60._0_16_ = *(&mut v1[0xf] as *mut [u8; 16]);
      v61._0_16_ = *(&mut v1[0x11] as *mut [u8; 16]);
      v9._0_16_ = *(&mut v1[0x13] as *mut [u8; 16]);
      v13._0_16_ = *(&mut v1[0x15] as *mut [u8; 16]);
      v18 = v61._0_8_ ^ 0x8000000000000000;
      if 0 <= (v61._0_8_ as i64) {
        v18 = 2;
      }
      v5 = v17; // branch-flip
      if v18 != 0 {
        if v18 != 1 { // branch-flip
          v10 = &mut v9[8] as *mut *mut *mut u64;
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&mut v7,v61._8_8_,v9._0_8_,0);
          v3 = v67;
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v8,v67,v68);
          v6 = &mut v10;
          v70 = &mut v8 as *mut *mut *mut *mut u64;
          v69 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtB6_7Display3fmtCswNYa5su7Pa_12agent_skills;
          v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x10940ecb7,&mut v6);
          if v8 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
          }
          if 1 <= (v7 as i64) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v7,1);
          }
          v12._8_8_ = v64 as u64;
          v12._0_8_ = v11;
          v63 = v65;
        }
        else {
          __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v6,v9._0_8_,v62);
          v8 = &mut v6 as *mut *mut *mut *mut u64;
          v66 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x10940ec80,&mut v8);
          if v6 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v6,1);
          }
          v12._8_8_ = v67;
          v12._0_8_ = v7 as u64;
          v63 = v68;
        }
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,1) as *mut [u8; 16];
        if v16 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x18);
        }
        *v16 = dat_10910b97b;
        *(v16[1] as *mut u64) = dat_10910b98b;
        v63 = 0x18;
        v12._8_8_ = v16 as u64;
        v12._0_8_ = 0x18;
      }
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v8,v51,v52);
      __RNvCswNYa5su7Pa_12agent_skills10escape_xml(&mut v7,v54,v55);
      v6 = &mut v8 as *mut *mut *mut *mut u64;
      v69 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v70 = &mut v7;
      v71 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v72 = v12;
      v73 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v74 = &mut v13[8];
      v75 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      v76 = &mut v13[9];
      v77 = __RNvXsg_NtCs8Mbv00yxnRz_4core3fmtbNtB5_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v11,0x10940ed07,&mut v6);
      if v7 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v7,1);
      }
      if v8 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v66,v8,1);
      }
      v18 = v65;
      v2 = v64;
      v17 = v11;
      if v65 <= ((v14 - v33) as u64) { // branch-flip
        v20 = v33;
        if v65 != 0 {
          /* kuna: unstructured goto to label_10542e79c */ panic!("kuna: unstructured goto to label_10542e79c");
        }
      }
      else {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&mut v14,v33,v65,1,1);
// label_10542e79c:
        v20 = v33;
        memcpy((v32 + v33) as *mut (),v2,v18);
      }
      v33 = v20 + v18;
      if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v17,1);
      }
      if v12._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12._8_8_,v12._0_8_,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v5);
      v1 = v19;
      if !(v19 != v21) {
        break;
      }
    }
    v19 = v21;
// label_10542e80c:
    v43 = v19;
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterNtCswNYa5su7Pa_12agent_skills5SkillENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBY_(&mut v15);
  a0[0x10] = v36;
  a0[0x11] = v37;
  a0[0x12] = v38;
  a0[0x13] = v39;
  a0[0x14] = v40;
  a0[0x15] = v41;
  a0[0x16] = v42;
  a0[8] = v29;
  a0[9] = v30;
  a0[10] = v31;
  a0[0xb] = v14;
  a0[0xc] = v32;
  a0[0xd] = v33;
  a0[0xe] = v34;
  a0[0xf] = v35;
  *a0 = v4;
  a0[1] = v22;
  a0[2] = v23;
  a0[3] = v24;
  a0[4] = v25;
  a0[5] = v26;
  a0[6] = v27;
  a0[7] = v28;
  return;
}
