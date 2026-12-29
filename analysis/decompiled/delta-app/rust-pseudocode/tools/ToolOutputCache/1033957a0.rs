// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <tools::ToolOutputCache>::artifact
// Address: 0x1033957a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCache8artifact(mut a0: *mut u64, mut a1: u64, mut a2: *mut struct_124)
{
  let mut v1: *mut i64; // d0 | stack - 0x320 | stack - 0xf0 | x8
  let mut v2: i64; // q0 | stack - 0x318 | stack - 0xe8
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x300 | stack - 0xd0
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x2f0 | stack - 0xc0
  let mut v5: u64; // d0 | d2 | stack - 0x2e0 | stack - 0xb0
  let mut v6: u64; // q0 | q2 | stack - 0x2d8 | stack - 0xa8
  let mut v7: u64; // d1 | d2 | stack - 0x2c0 | stack - 0x90
  let mut v8: u64; // q1 | q2 | stack - 0x2b8 | stack - 0x88
  let mut v9: u64; // d0 | stack - 0x2b0 | stack - 0x80
  let mut v10: u64; // q0 | stack - 0x2a8 | stack - 0x78
  let mut v11: u64; // d0 | d1 | stack - 0x2a0 | stack - 0x70
  let mut v12: u64; // q0 | q1 | stack - 0x298 | stack - 0x68
  let mut v13: u64; // d1 | d2 | stack - 0x290 | stack - 0x60
  let mut v14: u64; // q1 | q2 | stack - 0x288 | stack - 0x58
  let mut v15: u64; // stack - 0x280 | stack - 0x50 | x8 | x9
  let mut v16: *mut i64; // stack - 0xf8 | x22
  let mut v17: u8; // stack - 0x1c0 | w9
  let mut v18: *mut i64; // stack - 0x1a8 | stack - 0xf8 | x22
  let mut v19: *mut i64; // d0 | stack - 0x270 | stack - 0xf0 | x8
  let mut v20: i64; // tmp_ldxn | x8 | x9
  let mut v21: *mut i64; // stack - 0x1b8 | x10
  let mut v22: [u8; 16]; // q0 | stack - 0x1bf
  let mut v23: u64; // d1 | stack - 0x310
  let mut v24: u64; // q1 | stack - 0x308
  let mut v25: u64; // d2 | stack - 0x300
  let mut v26: u64; // q2 | stack - 0x2f8
  let mut v27: u64; // d0 | stack - 0x2f0
  let mut v28: u64; // q0 | stack - 0x2e8
  let mut v29: u64; // d1 | d3 | stack - 0x2d0
  let mut v30: u64; // q1 | q3 | stack - 0x2c8
  let mut v31: i64; // q0 | stack - 0x268 | stack - 0xe8 | x8
  let mut v32: [u8; 16]; // q2 | stack - 0x260 | stack - 0xe0
  let mut v33: [u8; 16]; // q0 | stack - 0x250 | stack - 0xd0
  let mut v34: [u8; 16]; // q1 | stack - 0x240 | stack - 0xc0
  let mut v35: u64; // d2 | stack - 0x230 | stack - 0xb0
  let mut v36: u64; // q2 | stack - 0x228 | stack - 0xa8
  let mut v37: [u8; 16]; // q3 | stack - 0x220 | stack - 0xa0
  let mut v38: u64; // d2 | stack - 0x210 | stack - 0x90
  let mut v39: u64; // q2 | stack - 0x208 | stack - 0x88
  let mut v40: u64; // d0 | stack - 0x200 | stack - 0x80
  let mut v41: u64; // q0 | stack - 0x1f8 | stack - 0x78
  let mut v42: u64; // d1 | stack - 0x1f0 | stack - 0x70
  let mut v43: u64; // q1 | stack - 0x1e8 | stack - 0x68
  let mut v44: u64; // d2 | stack - 0x1e0 | stack - 0x60
  let mut v45: u64; // q2 | stack - 0x1d8 | stack - 0x58
  let mut v46: u64; // d1 | stack - 0x1d0 | stack - 0x50
  let mut v47: u64; // q1 | stack - 0x1c8 | stack - 0x48
  let mut v48: [u8; 7]; // stack - 0x1bf
  let mut v49: *mut i64; // stack - 0x1b8 | x10
  let mut v50: u8; // stack - 0x1b0
  let mut v51: [u8; 7]; // stack - 0x1af
  let mut v52: *mut i64; // d0 | stack - 0x1a0 | stack - 0x320 | stack - 0xf0 | x8
  let mut v53: i64; // q0 | stack - 0x198 | stack - 0x318 | stack - 0xe8
  let mut v54: u64; // d1 | stack - 0x190 | stack - 0x310
  let mut v55: u64; // q1 | stack - 0x188 | stack - 0x308
  let mut v56: [u8; 16]; // q0 | q1 | stack - 0x180 | stack - 0x300 | stack - 0xd0
  let mut v57: [u8; 16]; // q0 | q1 | stack - 0x170 | stack - 0x2f0 | stack - 0xc0
  let mut v58: u64; // d0 | d2 | stack - 0x160 | stack - 0x2e0 | stack - 0xb0
  let mut v59: u64; // q0 | q2 | stack - 0x158 | stack - 0x2d8 | stack - 0xa8
  let mut v60: u64; // d1 | d3 | stack - 0x150 | stack - 0x2d0
  let mut v61: u64; // q1 | q3 | stack - 0x148 | stack - 0x2c8
  let mut v62: u64; // d1 | d2 | stack - 0x140 | stack - 0x2c0 | stack - 0x90
  let mut v63: u64; // q1 | q2 | stack - 0x138 | stack - 0x2b8 | stack - 0x88
  let mut v64: u64; // d0 | stack - 0x130 | stack - 0x2b0 | stack - 0x80
  let mut v65: u64; // q0 | stack - 0x128 | stack - 0x2a8 | stack - 0x78
  let mut v66: u64; // d0 | d1 | stack - 0x120 | stack - 0x2a0 | stack - 0x70
  let mut v67: u64; // q0 | q1 | stack - 0x118 | stack - 0x298 | stack - 0x68
  let mut v68: u64; // d1 | d2 | stack - 0x110 | stack - 0x290 | stack - 0x60
  let mut v69: u64; // q1 | q2 | stack - 0x108 | stack - 0x288 | stack - 0x58
  let mut v70: u64; // stack - 0x100 | stack - 0x280 | stack - 0x50 | x8 | x9
  let mut v71: *mut i64; // d0 | stack - 0x270 | stack - 0x320 | stack - 0xf0 | x8
  let mut v72: i64; // q0 | stack - 0x268 | stack - 0x318 | stack - 0xe8 | x8
  let mut v73: [u8; 16]; // q2 | stack - 0x310 | stack - 0xe0
  let mut v74: [u8; 16]; // q0 | q1 | stack - 0x300 | stack - 0xd0
  let mut v75: [u8; 16]; // q0 | q1 | stack - 0x2f0 | stack - 0xc0
  let mut v76: u64; // d0 | d2 | stack - 0x2e0 | stack - 0xb0
  let mut v77: u64; // q0 | q2 | stack - 0x2d8 | stack - 0xa8
  let mut v78: [u8; 16]; // q3 | stack - 0x2d0 | stack - 0xa0
  let mut v79: u64; // d1 | d2 | stack - 0x2c0 | stack - 0x90
  let mut v80: u64; // q1 | q2 | stack - 0x2b8 | stack - 0x88
  let mut v81: u64; // d0 | stack - 0x2b0 | stack - 0x80
  let mut v82: u64; // q0 | stack - 0x2a8 | stack - 0x78
  let mut v83: u64; // d0 | d1 | stack - 0x2a0 | stack - 0x70
  let mut v84: u64; // q0 | q1 | stack - 0x298 | stack - 0x68
  let mut v85: u64; // d1 | d2 | stack - 0x290 | stack - 0x60
  let mut v86: u64; // q1 | q2 | stack - 0x288 | stack - 0x58
  let mut v87: u64; // d1 | stack - 0x280 | stack - 0x50 | x8 | x9
  let mut v88: u64; // q1 | stack - 0x48
  
  __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB25_16ToolOutputOriginEE12shift_removeBO_EBQ_(&mut v16);
  v1 = v71;
  if v71 == 0xffffffffffffffff as *mut i64 {
    a0[1] = 0xffffffffffffffff;
    return;
  }
  v15 = v87;
  v14 = v86;
  v13 = v85;
  v12 = v84;
  v11 = v83;
  v10 = v82;
  v9 = v81;
  v8 = v80;
  v7 = v79;
  v6 = v77;
  v5 = v76;
  v4 = v75._0_16_;
  v3 = v74._0_16_;
  v2 = v72;
  if (*a2).field_0x0 & 1 != 0 { // branch-flip
    v22 = *((*a2).field_0x1 as *mut [u8; 16]);
    v50 = SUB161(v22,0xf);
    v49 = SUB168(v22,7);
    v48 = SUB167(v22,0);
    v17 = 1;
  }
  else {
    v21 = (*a2).field_0x8;
    v20 = *v21;
    *v21 = v20 + 1;
    if v20 < 0 {
      (*(SoftwareBreakpoint(1,0x1033959a4) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v17 = 0;
    v51 = (((*a2).field_0x10 as u64) >> 8) as [u8; 7];
    v50 = (*a2).field_0x10 as u8;
    v49 = v21;
  }
  v20 = *v16;
  *v16 = v20 + 1;
  if 0 <= v20 {
    v66 = v83;
    v67 = v84;
    v68 = v85;
    v69 = v86;
    v18 = v16;
    v70 = v87;
    v29 = SUB168(v78._0_16_,0);
    v30 = SUB168(v78._0_16_,8);
    v58 = v76;
    v59 = v77;
    v60 = v29;
    v61 = v30;
    v62 = v79;
    v63 = v80;
    v64 = v81;
    v65 = v82;
    v23 = SUB168(v73._0_16_,0);
    v24 = SUB168(v73._0_16_,8);
    v52 = v71;
    v53 = v72;
    v54 = v23;
    v55 = v24;
    v56._0_16_ = v74._0_16_;
    v57._0_16_ = v75._0_16_;
    __RNvMs2_NtCsdUSM20XaA0S_8indexmap3mapINtB5_8IndexMapNtCsjRfj4QlNGuc_5tools18ToolOutputCacheKeyTINtNtCshxvaOLs88l5_5alloc4sync3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactENtB24_16ToolOutputOriginEE11insert_fullBP_(&mut v16,a1,&mut v17,&mut v18);
    v42 = v83;
    v43 = v84;
    v44 = v85;
    v45 = v86;
    v46 = v87;
    v47 = v88;
    v35 = v76;
    v36 = v77;
    v37._0_16_ = v78._0_16_;
    v38 = v79;
    v39 = v80;
    v40 = v81;
    v41 = v82;
    v19 = v71;
    v31 = v72;
    v32._0_16_ = v73._0_16_;
    v33._0_16_ = v74._0_16_;
    v34._0_16_ = v75._0_16_;
    if v72 != -1 {
      v20 = *v71;
      *v71 = v20 + -1;
      LORelease();
      if v20 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread11tool_output18ToolOutputArtifactE9drop_slowCsjRfj4QlNGuc_5tools(&mut v19);
      }
    }
    a0[0xf] = v9;
    a0[0x10] = v10;
    a0[0x11] = v11;
    a0[0x12] = v12;
    a0[0x13] = v13;
    a0[0x14] = v14;
    v25 = SUB168(v3,0);
    v26 = SUB168(v3,8);
    v27 = SUB168(v4,0);
    v28 = SUB168(v4,8);
    a0[7] = v27;
    a0[8] = v28;
    a0[9] = v5;
    a0[10] = v6;
    a0[0xb] = v29;
    a0[0xc] = v30;
    a0[0xd] = v7;
    a0[0xe] = v8;
    a0[1] = v1 as u64;
    a0[2] = v2;
    a0[3] = v23;
    a0[4] = v24;
    *a0 = v16 as u64;
    a0[0x15] = v15;
    a0[5] = v25;
    a0[6] = v26;
    return;
  }
  (*(SoftwareBreakpoint(1,0x1033959a4) as *mut *const ()))();
  return;
}
