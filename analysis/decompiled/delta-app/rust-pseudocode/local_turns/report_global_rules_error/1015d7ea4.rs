// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: local_turns::report_global_rules_error
// Address: 0x1015d7ea4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns25report_global_rules_error(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x410 | x1 | x8
  let mut v2: [u8; 16]; // q1 | stack - 0x400 | x8 | x9
  let mut v3: *mut *mut *mut u64; // stack - 0x68
  let mut v4: *mut u64; // stack - 0x50 | x8
  let mut v5: *mut *mut *mut *mut u64; // stack - 0x2f0 | x8
  let mut v6: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x1c0
  let mut v7: u8; // stack - 0x41
  let mut v8: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x1c0 | w8 | x22 | x9
  let mut v9: *mut *const (); // stack - 0x198 | stack - 0x2e8 | x21 | x8
  let mut v10: u64; // d0 | ram 0x106fed580 | stack - 0x190
  let mut v11: *mut *mut u64; // stack - 0x2e0 | x8
  let mut v12: i64; // tmp_ldxn | x8
  let mut v13: *mut *mut u64; // x0 | x19
  let mut v14: *mut *const (); // stack - 0x198 | stack - 0x2e8 | x21
  let mut v15: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x2f0 | x22
  let mut v16: *mut *const (); // stack - 0x2d8
  let mut v17: *mut *const (); // stack - 0x198 | stack - 0x1b8 | x0 | x10
  let mut v18: u64; // d0 | stack - 0x190 | stack - 0x1b0
  let mut v19: u64; // q0 | stack - 0x188 | stack - 0x1a8
  let mut v20: *mut *const (); // stack - 0x198 | x10 | x21 | x8
  let mut v21: u64; // q0 | ram 0x106fed588 | stack - 0x188
  let mut v22: *mut u8; // stack - 0x180
  let mut v23: u64; // d0 | ram 0x107790180 | stack - 0x178
  let mut v24: u64; // q0 | ram 0x107790188 | stack - 0x170
  let mut v25: u64; // stack - 0x168
  let mut v26: u64; // stack - 0x160
  let mut v27: u64; // d0 | ram 0x107d9c4c0 | stack - 0x158
  let mut v28: u64; // stack - 0x150
  let mut v29: *mut *mut *mut *mut u64; // stack - 0x148 | x10
  let mut v30: *mut *mut *mut u64; // stack - 0x140 | x8
  let mut v31: u64; // stack - 0x138
  let mut v32: *mut *mut *mut u64; // stack - 0x60 | x8
  let mut v33: *mut *mut u64; // stack - 0x58 | x8
  
  if *(*a1 as *mut i64) != -1 { // branch-flip
    v1._0_16_ = *a1;
    v2._0_16_ = a1[1];
    if dat_109a3e0f8 != 0 {
      v3 = v1._8_8_ as *mut *mut *mut u64;
      v32 = v2._0_8_ as *mut *mut *mut u64;
      v4 = &mut v2[8] as *mut u64;
      v5 = &mut v3;
      v9 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v11 = &mut v4;
      v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtB8_2io5error5ErrorNtB6_7Display3fmtCsaMBZRxWanwt_11local_turns;
      v6 = core::ptr::null_mut__;
      v25 = 0x107d9c55a;
      v26 = 0xb;
      v29 = &mut v5 as *mut *mut *mut *mut u64;
      v28 = 0x109374573;
      v8 = core::ptr::null_mut__;
      v20 = 0x107d9c55a as *mut *const ();
      v10 = dat_106fed580;
      v21 = dat_106fed588;
      v22 = _crates_local_turns_src_local_turns_rs_;
      v23 = dat_107790180;
      v24 = dat_107790188;
      v27 = dat_107d9c4c0;
      v30 = &mut v6 as *mut *mut *mut u64;
      v31 = 0x1095aa088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v7,&mut v8);
    }
    __RNvMNtCs9gzNNEMJy83_12delta_runner14read_utf8_fileNtB2_17ReadUtf8FileError12user_message(&mut v5,v1);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut v8,&mut v5,0x1095a60e0);
    if v1._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1._8_8_,v1._0_8_,1);
    }
    if 2 <= (v2._8_8_ & 3) - 2 && v2._8_8_ & 3 != 0 {
      v9 = (v2._8_8_ - 1) as *mut *const ();
      v5 = CONCAT71(v5._1_7_,3) as *mut *mut *mut *mut u64;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v9);
    }
    v14 = v20;
    v15 = v8;
    memcpy(v1,&mut v10,0x120);
  }
  else {
    v14 = core::ptr::null_mut__;
    v15 = 0x2 as *mut *mut *mut u64;
  }
  v5 = v15 as *mut *mut *mut *mut u64;
  v9 = v14;
  memcpy(&mut v11,v1,0x120);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v8,a0);
  if v8 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v8);
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v8) as *mut *mut u64;
    if v15 != 0x2 as *mut *mut *mut u64 || v14 != core::ptr::null_mut__ {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v5);
    }
    v8 = v13 as *mut *mut *mut u64;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
    return;
  }
  v18 = v10;
  v19 = v21;
  v6 = v8;
  v17 = v20;
  memcpy(&mut v8,&mut v5,0x130);
  v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
  v32 = &mut v6 as *mut *mut *mut u64;
  v33 = &mut v4;
  v3 = &mut v8 as *mut *mut *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v6,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a4fc0);
  if v4 as u64 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (v8 as u64 & v20 as u64 != 0xffffffffffffffff && (v8 != 0x2 as *mut *mut *mut u64 || v20 != core::ptr::null_mut__)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v8);
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
  if v17 == 0xffffffffffffffff as *mut *const () {
    return;
  }
  v12 = *(&mut v17[8] as *mut i64);
  *(&mut v17[8] as *mut i64) = v12 + -1;
  LORelease();
  if v12 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
  return;
}
