// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::report_landed_skill
// Address: 0x10542df78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCswNYa5su7Pa_12agent_skills19report_landed_skill(mut a0: *mut i64)
{
  let mut v1: i64; // d1 | stack - 0x268 | stack - 0xf8 | x8
  let mut v2: [u64; 23]; // stack - 0x268
  let mut v3: i64; // d0 | q1 | stack - 0x1b0 | stack - 0x260 | stack - 0xf0
  let mut v4: i64; // d0 | q0 | stack - 0x1a8 | stack - 0x258 | stack - 0xe8
  let mut v5: i64; // d1 | d2 | q0 | stack - 0x1a0 | stack - 0x250 | stack - 0xe0
  let mut v6: i64; // d0 | q1 | q2 | stack - 0x198 | stack - 0x248 | stack - 0xd8
  let mut v7: i64; // d0 | d2 | q0 | stack - 0x190 | stack - 0x240 | stack - 0xd0
  let mut v8: *mut i64; // d1 | q0 | q2 | stack - 0x188 | stack - 0x238 | stack - 0xc8 | x8
  let mut v9: i64; // d0 | d1 | q1 | stack - 0x180 | stack - 0x230 | stack - 0xc0 | x8
  let mut v10: i64; // d0 | q0 | q1 | stack - 0x178 | stack - 0x228 | stack - 0xb8
  let mut v11: i64; // d2 | d3 | q0 | stack - 0x170 | stack - 0x220 | stack - 0xb0
  let mut v12: i64; // d1 | q2 | q3 | stack - 0x168 | stack - 0x218 | stack - 0xa8
  let mut v13: i64; // d1 | d3 | q1 | stack - 0x160 | stack - 0x210 | stack - 0xa0
  let mut v14: i64; // d0 | q1 | q3 | stack - 0x158 | stack - 0x208 | stack - 0x98
  let mut v15: i64; // d2 | d3 | q0 | stack - 0x150 | stack - 0x200 | stack - 0x90
  let mut v16: i64; // d1 | q2 | q3 | stack - 0x148 | stack - 0x1f8 | stack - 0x88
  let mut v17: i64; // d0 | q1 | stack - 0x140 | stack - 0x1f0 | stack - 0x80
  let mut v18: i64; // d0 | q0 | stack - 0x138 | stack - 0x1e8 | stack - 0x78
  let mut v19: i64; // d0 | d1 | q0 | stack - 0x130 | stack - 0x1e0 | stack - 0x70
  let mut v20: i64; // d1 | q0 | q1 | stack - 0x128 | stack - 0x1d8 | stack - 0x68
  let mut v21: i64; // d2 | d4 | q1 | stack - 0x120 | stack - 0x1d0 | stack - 0x60
  let mut v22: i64; // d0 | q2 | q4 | stack - 0x118 | stack - 0x1c8 | stack - 0x58
  let mut v23: i64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x1c0 | stack - 0x50
  let mut v24: i64; // q0 | q1 | stack - 0x108 | stack - 0x1b8 | stack - 0x48 | x8
  let mut v25: i64; // d0 | stack - 0x1b0 | stack - 0xf0
  let mut v26: i64; // q0 | stack - 0x1a8 | stack - 0xe8
  let mut v27: i64; // d2 | stack - 0x1a0 | stack - 0xe0
  let mut v28: i64; // q2 | stack - 0x198 | stack - 0xd8
  let mut v29: i64; // d0 | stack - 0xd0
  let mut v30: *mut i64; // q0 | stack - 0xc8 | x8
  let mut v31: i64; // d1 | stack - 0x180 | stack - 0xc0 | x8
  let mut v32: i64; // q1 | stack - 0x178 | stack - 0xb8
  let mut v33: i64; // d2 | stack - 0x170 | stack - 0xb0
  let mut v34: i64; // q2 | stack - 0x168 | stack - 0xa8
  let mut v35: i64; // d3 | stack - 0x160 | stack - 0xa0
  let mut v36: i64; // q3 | stack - 0x158 | stack - 0x98
  let mut v37: i64; // d2 | stack - 0x150 | stack - 0x90
  let mut v38: i64; // q2 | stack - 0x148 | stack - 0x88
  let mut v39: i64; // d0 | stack - 0x140 | stack - 0x80
  let mut v40: i64; // q0 | stack - 0x138 | stack - 0x78
  let mut v41: i64; // d1 | stack - 0x130 | stack - 0x70
  let mut v42: i64; // q1 | stack - 0x128 | stack - 0x68
  let mut v43: i64; // d2 | stack - 0x120 | stack - 0x60
  let mut v44: i64; // q2 | stack - 0x118 | stack - 0x58
  let mut v45: i64; // d1 | stack - 0x110 | stack - 0x50
  let mut v46: i64; // q1 | stack - 0x108 | stack - 0x48
  
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9c80);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9cb0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9ce0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d10);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d40);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9d70);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v17 = v39;
    v18 = v40;
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v9 = v31;
    v10 = v32;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    if v1 != 2 {
      /* kuna: unstructured goto to label_10542e1a8 */ panic!("kuna: unstructured goto to label_10542e1a8");
    }
  }
  __RNCNvCswNYa5su7Pa_12agent_skills15built_in_skills0B3_(&mut v1,0x1098b9da0);
  if (v31 != 0xd || (*v30 != 0x6c2d74726f706572 || *((v30 as i64 + 5) as *mut i64) != 0x6465646e616c2d74)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCswNYa5su7Pa_12agent_skills5SkillEBD_(&mut v1);
  }
  else {
    v19 = v41;
    v20 = v42;
    v21 = v43;
    v22 = v44;
    v23 = v45;
    v24 = v46;
    v11 = v33;
    v12 = v34;
    v13 = v35;
    v14 = v36;
    v15 = v37;
    v16 = v38;
    v17 = v39;
    v18 = v40;
    v3 = v25;
    v4 = v26;
    v5 = v27;
    v6 = v28;
    v7 = v29;
    v8 = v30;
    v9 = v31;
    v10 = v32;
    if v1 != 2 {
// label_10542e1a8:
      a0[0x10] = v18;
      a0[0x11] = v19;
      a0[0x12] = v20;
      a0[0x13] = v21;
      a0[0x14] = v22;
      a0[0x15] = v23;
      a0[0x16] = v24;
      a0[8] = v10;
      a0[9] = v11;
      a0[10] = v12;
      a0[0xb] = v13;
      a0[0xc] = v14;
      a0[0xd] = v15;
      a0[0xe] = v16;
      a0[0xf] = v17;
      a0[4] = v6;
      a0[5] = v7;
      a0[6] = v8 as i64;
      a0[7] = v9;
      *a0 = v1;
      a0[1] = v3;
      a0[2] = v4;
      a0[3] = v5;
      return;
    }
  }
  v2[0] = 2;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtB4_3ops12control_flow11ControlFlowNtCswNYa5su7Pa_12agent_skills5SkillEEB1i_(v2);
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x10910b052,0x28,0x1098b9e80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
