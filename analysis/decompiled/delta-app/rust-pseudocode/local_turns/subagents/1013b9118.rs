// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <local_turns::subagents::SubagentRuntime>::retry_completion_merge
// Address: 0x1013b9118; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(mut a0: *mut (), mut a1: *mut (), mut a2: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x11cc8 | x10
  let mut v2: [u8; 3104]; // stack - 0x11c80
  let mut v3: [u8; 16]; // q0 | stack - 0xf3f8
  let mut v4: [u64; 6]; // d0 | stack - 0x11cc8 | stack - 0xf390
  let mut v5: [u8; 16]; // stack - 0x11c90
  let mut v6: i64; // tmp_ldxn | x21 | x8
  let mut v7: *mut (); // x0 | x22
  let mut v8: *mut struct_86; // x0
  let mut v9: u64; // x9
  let mut v10: i64; // q0 | x24
  let mut v11: i64; // d8
  let mut v12: u8; // stack - 0x11cc0 | w10
  let mut v13: [u8; 7]; // stack - 0x11cbf
  let mut v14: u8; // stack - 0x11cb8
  let mut v15: u64; // stack - 0x11cb7 | x10
  let mut v16: u32; // stack - 0x11caf
  let mut v17: i64; // stack - 0x11ca8 | x9
  let mut v18: u64; // stack - 0x11ca0 | x10
  let mut v19: u64; // stack - 0x11c98 | x10 | x8
  let mut v20: u64; // stack - 0x11060
  let mut v21: u64; // d0 | stack - 0x11cc8 | stack - 0xf438
  let mut v22: u64; // stack - 0x11c98 | stack - 0xf408 | x8
  let mut v23: [u8; 16]; // q2 | stack - 0xf3e8
  let mut v24: [u8; 16]; // q1 | stack - 0xf3d8
  let mut v25: u64; // d0 | stack - 0xf3c8
  let mut v26: u64; // q0 | stack - 0xf3c0
  let mut v27: u64; // d0 | stack - 0xf3b8
  let mut v28: u64; // q0 | stack - 0xf3b0
  let mut v29: u64; // d2 | stack - 0xf3a8
  let mut v30: u64; // q2 | stack - 0xf3a0
  let mut v31: u64; // stack - 0xf398 | x9
  let mut v32: u64; // stack - 0x11c98 | stack - 0xf360 | x8
  let mut v33: [u8; 16]; // q0 | stack - 0xd0 | stack - 0xf3f8
  let mut v34: [u8; 16]; // q2 | stack - 0xc0 | stack - 0xf3e8
  let mut v35: [u8; 16]; // q1 | stack - 0xb0 | stack - 0xf3d8
  let mut v36: u64; // d0 | stack - 0xa0 | stack - 0xf3c8
  let mut v37: u64; // q0 | stack - 0x98 | stack - 0xf3c0
  let mut v38: u64; // d0 | stack - 0x90 | stack - 0xf3b8
  let mut v39: u64; // q0 | stack - 0x88 | stack - 0xf3b0
  let mut v40: u64; // d2 | stack - 0x80 | stack - 0xf3a8
  let mut v41: u64; // q2 | stack - 0x78 | stack - 0xf3a0
  let mut v42: u64; // stack - 0x70 | stack - 0xf398 | x9
  
  v20 = 0;
  __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v1,a1);
  if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
    v9 = v18 ^ (((v17 * 0x517cc1b727220a95) as u64) >> 0x3b | v17 * 0x2f9836e4e44152a0);
    v9 = v1 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = v12 as u64 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if v12 != 1 { // branch-flip
      v9 = (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0) ^ 0x14;
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v15 = v16 as u64;
    }
    else {
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    }
    v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = v19 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x1a8,v9 * 0x517cc1b727220a95,&mut v1) != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1 as i64 + 0x1420); // tail-call
      return;
    }
  }
  memcpy(v2,a1,0x2848);
  v21 = v1;
  v22 = v19;
  v11 = a2[1];
  v10 = a2[2];
  if (v10 == -1 || (v6 = *((v10 + 8) as *mut i64), *((v10 + 8) as *mut i64) = v6 + 1, 0 <= v6)) {
    v6 = *a2;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x109597570);
    v36 = v25;
    v37 = v26;
    v38 = v27;
    v39 = v28;
    v40 = v29;
    v41 = v30;
    v33._0_16_ = v3._0_16_;
    v34._0_16_ = v23._0_16_;
    v42 = v31;
    v35._0_16_ = v24._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11bd0,0x10) as *mut ();
    if v7 != core::ptr::null_mut__ { // branch-flip
      memcpy(v7,v2,0x2880);
      *((v7 as i64 + 0x2880) as *mut i64) = v11;
      *((v7 as i64 + 0x2888) as *mut i64) = v10;
      v10 = a2[4];
      *((v7 as i64 + 0x2890) as *mut i64) = a2[3];
      *((v7 as i64 + 0x2898) as *mut i64) = v10;
      memcpy((v7 as i64 + 0x28a0) as *mut (),v4,0xf328);
      *((v7 as i64 + 0x11bc8) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut struct_86;
      if v8 != core::ptr::null_mut__ {
        (*v8).field_0x0 = v7;
        (*v8).field_0x8 = 0x1095937b8;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v5,v6 + 0x298,v8,0x109593798,0x109597570);
        v4[0] = v1;
        v32 = v19;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v3,a0 as i64 + 0x1a8,v4,v5);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v3);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x11bd0);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x1013b945c) as *mut *const ()))(); // jump-as-call
  return;
}
