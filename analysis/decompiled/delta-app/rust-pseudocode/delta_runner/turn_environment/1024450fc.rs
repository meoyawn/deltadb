// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::turn_environment::prepare_turn
// Address: 0x1024450fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner16turn_environment12prepare_turn(mut a0: *mut (), mut a1: u64, mut a2: *mut (), mut a3: *mut (), mut a4: u64) // return-dupe x2
{
  let mut v1: u32; // w24 | w9
  let mut v2: u8; // w8 | w9
  let mut v3: u8; // w22
  let mut v4: [u8; 5]; // tmp
  let mut v5: u8; // stack - 0x2938 | stack - 0x401c | w8
  let mut v6: [u8; 3912]; // stack - 0x3fa8
  let mut v7: [u8; 312]; // stack - 0x2b88
  let mut v8: u64; // d0 | stack - 0x297d
  let mut v9: *mut i64; // stack - 0x2938 | stack - 0x2a30 | stack - 0x401c | w8 | x10
  let mut v10: u64; // d0 | stack - 0x2a10
  let mut v11: u64; // d0 | stack - 0x2968
  let mut v12: [*mut i64; 2]; // stack - 0x2a50 | x8
  let mut v13: [u8; 1072]; // stack - 0x1490
  let mut v14: *mut i64; // stack - 0x2a20 | x12 | x8
  let mut v15: [*mut i64; 2]; // stack - 0x2a40 | x8
  let mut v16: *mut i64; // stack - 0x2a30 | x10 | x8
  let mut v17: i64; // tmp_ldxn | x11 | x13 | x8
  let mut v18: u8; // w0
  let mut v19: u64; // stack - 0x1510 | stack - 0x3fe8 | x14 | x20
  let mut v20: u64; // d0 | q0 | stack - 0x3ff8 | x10 | x15
  let mut v21: u64; // d1 | q0 | stack - 0x4000 | x16 | x8
  let mut v22: i64; // stack - 0x4018 | x20 | x8
  let mut v23: *mut i64; // stack - 0x1518 | x26
  let mut v24: [u8; 16]; // q0 | stack - 0x3fd0
  let mut v25: u64; // q1
  let mut v26: [u8; 16]; // q3
  let mut v27: [u8; 16]; // q1 | q4 | stack - 0x3fc0
  let mut v28: [u8; 16]; // q2 | q5 | stack - 0x3fe0
  let mut v29: u64; // d0 | stack - 0x3fe0
  let mut v30: u64; // q0 | stack - 0x3fd8
  let mut v31: u64; // d0 | stack - 0x3fd0
  let mut v32: u64; // q0 | stack - 0x3fc8
  let mut v33: u64; // d0 | stack - 0x3fc0
  let mut v34: u64; // q0 | stack - 0x3fb8
  let mut v35: u64; // stack - 0x3060
  let mut v36: u64; // stack - 0x2a28 | x11
  let mut v37: u64; // stack - 0x2a18 | x13
  let mut v38: u64; // q0 | stack - 0x2a08
  let mut v39: [u8; 16]; // q1 | stack - 0x2a00
  let mut v40: u64; // d2 | stack - 0x29f0
  let mut v41: u64; // q2 | stack - 0x29e8
  let mut v42: [u8; 16]; // q3 | stack - 0x29e0
  let mut v43: [u8; 16]; // q2 | stack - 0x29d0
  let mut v44: u64; // d0 | stack - 0x29c0
  let mut v45: u64; // q0 | stack - 0x29b8
  let mut v46: u64; // d1 | stack - 0x29b0
  let mut v47: u64; // q1 | stack - 0x29a8
  let mut v48: u64; // d2 | stack - 0x29a0
  let mut v49: u64; // q2 | stack - 0x2998
  let mut v50: u64; // stack - 0x2990 | x10
  let mut v51: [u8; 5]; // stack - 0x2975
  let mut v52: [u8; 3]; // stack - 0x2970
  let mut v53: [u8; 5]; // stack - 0x296d
  let mut v54: u64; // q0 | stack - 0x2960
  let mut v55: u64; // stack - 0x2958 | x8
  let mut v56: [u8; 16]; // d0 | q0 | stack - 0x2930 | stack - 0x2950
  let mut v57: u64; // stack - 0x2920 | stack - 0x2940 | x8
  let mut v58: u64; // stack - 0x2930 | stack - 0x2a28 | x11
  let mut v59: *mut i64; // stack - 0x2928 | stack - 0x2a20 | x12
  let mut v60: u64; // stack - 0x2920 | stack - 0x2a18 | x13 | x8
  let mut v61: u64; // stack - 0x2060
  let mut v62: *mut i64; // stack - 0x1518 | x26
  let mut v63: u64; // stack - 0x1510 | stack - 0x3fe8 | x14 | x20
  let mut v64: u8; // stack - 0x1508 | w9
  let mut v65: u64; // d0 | stack - 0x1500
  let mut v66: u64; // q0 | stack - 0x14f8
  let mut v67: u64; // stack - 0x14f0 | x8
  let mut v68: u64; // d0 | stack - 0x14e8 | stack - 0x3fe0
  let mut v69: u64; // q0 | stack - 0x14e0 | stack - 0x3fd8
  let mut v70: u64; // d0 | stack - 0x14d8
  let mut v71: u64; // q0 | stack - 0x14d0
  let mut v72: [u8; 16]; // q1 | stack - 0x14c8
  let mut v73: [u8; 16]; // q0 | stack - 0x14b8
  let mut v74: u64; // d0 | stack - 0x14a8 | stack - 0x297d
  let mut v75: [u8; 5]; // stack - 0x14a0 | stack - 0x2975
  let mut v76: [u8; 3]; // stack - 0x149b | stack - 0x2970
  let mut v77: [u8; 5]; // stack - 0x1498 | stack - 0x296d
  let mut v78: u64; // stack - 0x1060
  
  v78 = 0;
  v61 = 0;
  v35 = 0;
  memcpy(v6,a3,0x1420);
  memcpy(v7,(a3 as i64 + 0x1420) as *mut (),0x178);
  v27 = *((a3 as i64 + 0x1648) as *mut [u8; 16]);
  v22 = *((a3 as i64 + 0x1658) as *mut i64);
  v2 = *((a3 as i64 + 0x16cc) as *mut u8);
  v1 = *(((a3 as i64 + 0x16c8) as *mut [u8; 5]) as *mut u32);
  v4 = *((a3 as i64 + 0x16c8) as *mut [u8; 5]);
  v28 = *((a3 as i64 + 0x1678) as *mut [u8; 16]);
  v20 = *((a3 as i64 + 0x1598) as *mut u64);
  v21 = *((a3 as i64 + 0x15a0) as *mut u64);
  v44 = *((a3 as i64 + 0x1610) as *mut u64);
  v45 = *((a3 as i64 + 0x1618) as *mut u64);
  v46 = *((a3 as i64 + 0x1620) as *mut u64);
  v47 = *((a3 as i64 + 0x1628) as *mut u64);
  v48 = *((a3 as i64 + 0x1630) as *mut u64);
  v49 = *((a3 as i64 + 0x1638) as *mut u64);
  v50 = *((a3 as i64 + 0x1640) as *mut u64);
  v39._0_16_ = *((a3 as i64 + 0x15d0) as *mut [u8; 16]);
  v40 = *((a3 as i64 + 0x15e0) as *mut u64);
  v41 = *((a3 as i64 + 0x15e8) as *mut u64);
  v42._0_16_ = *((a3 as i64 + 0x15f0) as *mut [u8; 16]);
  v43._0_16_ = *((a3 as i64 + 0x1600) as *mut [u8; 16]);
  v10 = *((a3 as i64 + 0x15c0) as *mut u64);
  v38 = *((a3 as i64 + 0x15c8) as *mut u64);
  v23 = *((a3 as i64 + 0x15a8) as *mut *mut i64);
  v19 = *((a3 as i64 + 0x15b0) as *mut u64);
  v3 = *((a3 as i64 + 0x15b8) as *mut u8);
  v24 = *((a3 as i64 + 0x1688) as *mut [u8; 16]);
  v17 = *v16;
  *v16 = v17 + 1;
  if (0 <= v17 && (v17 = *v14, *v14 = v17 + 1, 0 <= v17)) {
    v9 = v16;
    v58 = v36;
    v59 = v14;
    v60 = v37;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread28ensure_agent_actor_for_model(&mut v8,v6,&mut v9);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread30set_assistant_turn_agent_actor(v6,&mut v10,&mut v8);
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions(&mut v11,v22 + 0x10,v7,v6,v4 as u64);
    v18 = __RNvMNtCsjRfj4QlNGuc_5tools11apply_patchNtB2_14ApplyPatchTool10is_offered(v54,v55);
    __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector35thinking_request_settings_for_model(&mut v9,v6,v12,v7);
    v5 = v9._0_1_;
    v56._8_8_ = v59 as u64;
    v56._0_8_ = v58;
    v57 = v60;
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v13,v6);
    v17 = *v23;
    *v23 = v17 + 1;
    if 0 <= v17 {
      memcpy(&mut v9,v13,0x1420);
      v77 = v53;
      v74 = v8;
      v76 = v52;
      v75 = v51;
      v65 = *((a3 as i64 + 0x1660) as *mut u64);
      v66 = *((a3 as i64 + 0x1668) as *mut u64);
      v67 = *((a3 as i64 + 0x1670) as *mut u64);
      v29 = SUB168(v28,0);
      v30 = SUB168(v28,8);
      v68 = v29;
      v69 = v30;
      v70 = *((a3 as i64 + 0x1698) as *mut u64);
      v71 = *((a3 as i64 + 0x16a0) as *mut u64);
      v72._0_16_ = *((a3 as i64 + 0x16a8) as *mut [u8; 16]);
      v73._0_16_ = *((a3 as i64 + 0x16b8) as *mut [u8; 16]);
      v64 = v3 & 1;
      v62 = v23;
      v63 = v19;
      (**((a2 as i64 + 0x40) as *mut *mut *const ()))(a0 as i64 + 0x1568,a1,&mut v9,a4);
      *((a0 as i64 + 0x1693) as *mut u8) = v2;
      *((a0 as i64 + 0x168f) as *mut u32) = v1;
      *((a0 as i64 + 0x1580) as *mut u64) = v11;
      *((a0 as i64 + 0x1588) as *mut u64) = v54;
      *((a0 as i64 + 0x1590) as *mut u64) = v55;
      v31 = SUB168(v24,0);
      v32 = SUB168(v24,8);
      *((a0 as i64 + 0x1650) as *mut u64) = v31;
      *((a0 as i64 + 0x1658) as *mut u64) = v32;
      memcpy(a0,v6,0x1420);
      *((a0 as i64 + 0x1678) as *mut u8) = v18;
      memcpy((a0 as i64 + 0x1420) as *mut (),v7,0x138);
      v33 = SUB168(v27,0);
      v34 = SUB168(v27,8);
      *((a0 as i64 + 0x1660) as *mut u64) = v33;
      *((a0 as i64 + 0x1668) as *mut u64) = v34;
      *((a0 as i64 + 0x1679) as *mut u8) = v5;
      *((a0 as i64 + 0x1598) as *mut u64) = v56._0_8_;
      *((a0 as i64 + 0x15a0) as *mut u64) = v56._8_8_;
      *((a0 as i64 + 0x15a8) as *mut u64) = v57;
      *((a0 as i64 + 0x1558) as *mut u64) = v20;
      *((a0 as i64 + 0x1560) as *mut u64) = v21;
      *((a0 as i64 + 0x167a) as *mut u64) = v8;
      *((a0 as i64 + 0x1682) as *mut u64) = CONCAT35(v52,v51);
      *((a0 as i64 + 0x1687) as *mut u64) = CONCAT53(v53,v52);
      v20 = *((a3 as i64 + 0x15e8) as *mut u64);
      v21 = *((a3 as i64 + 0x15f0) as *mut u64);
      v25 = *((a3 as i64 + 0x15f8) as *mut u64);
      *((a0 as i64 + 0x15e8) as *mut u64) = *((a3 as i64 + 0x15e0) as *mut u64);
      *((a0 as i64 + 0x15f0) as *mut u64) = v20;
      *((a0 as i64 + 0x15f8) as *mut u64) = v21;
      *((a0 as i64 + 0x1600) as *mut u64) = v25;
      v25 = *((a3 as i64 + 0x15c8) as *mut u64);
      v20 = *((a3 as i64 + 0x15d0) as *mut u64);
      v21 = *((a3 as i64 + 0x15d8) as *mut u64);
      *((a0 as i64 + 0x15c8) as *mut u64) = *((a3 as i64 + 0x15c0) as *mut u64);
      *((a0 as i64 + 0x15d0) as *mut u64) = v25;
      *((a0 as i64 + 0x15d8) as *mut u64) = v20;
      *((a0 as i64 + 0x15e0) as *mut u64) = v21;
      v24 = *((a3 as i64 + 0x1600) as *mut [u8; 16]);
      v27 = *((a3 as i64 + 0x1610) as *mut [u8; 16]);
      v28 = *((a3 as i64 + 0x1620) as *mut [u8; 16]);
      v26 = *((a3 as i64 + 0x1630) as *mut [u8; 16]);
      *((a0 as i64 + 0x1648) as *mut u64) = *((a3 as i64 + 0x1640) as *mut u64);
      *((a0 as i64 + 0x1628) as *mut [u8; 16]) = v28;
      *((a0 as i64 + 0x1638) as *mut [u8; 16]) = v26;
      *((a0 as i64 + 0x1608) as *mut [u8; 16]) = v24;
      *((a0 as i64 + 0x1618) as *mut [u8; 16]) = v27;
      *((a0 as i64 + 0x15b0) as *mut *mut i64) = v23;
      *((a0 as i64 + 0x15b8) as *mut u64) = v19;
      *((a0 as i64 + 0x15c0) as *mut u8) = v3;
      *((a0 as i64 + 0x15c1) as *mut u32) = *((a3 as i64 + 0x15b9) as *mut u32);
      *((a0 as i64 + 0x15c4) as *mut u32) = *((a3 as i64 + 0x15bc) as *mut u32);
      *((a0 as i64 + 0x1670) as *mut i64) = v22;
      v17 = *v12[0];
      *v12[0] = v17 + -1;
      LORelease();
      if v17 != 1 { // branch-flip
        v17 = *v15[0];
        *v15[0] = v17 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v12);
        v17 = *v15[0];
        *v15[0] = v17 + -1;
        LORelease();
      }
      if v17 != 1 { // branch-flip
        v17 = *v16;
        *v16 = v17 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
        v17 = *v16;
        *v16 = v17 + -1;
        LORelease();
      }
      if v17 != 1 { // branch-flip
        v17 = *v14;
        *v14 = v17 + -1;
        LORelease();
        if v17 != 1 {
          return;
        }
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v16);
        v17 = *v14;
        *v14 = v17 + -1;
        LORelease();
        if v17 != 1 {
          return;
        }
      }
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v14);
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x1024455e0) as *mut *const ()))(); // jump-as-call
  return;
}
