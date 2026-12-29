// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PreparedAgentRequest>::with_thread
// Address: 0x103563914; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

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
