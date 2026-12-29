// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_runner_session::cloud_runner_connection_error_report
// Address: 0x103a0763c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common20cloud_runner_session36cloud_runner_connection_error_report(mut a0: u64, mut a1: *mut i64, mut a2: u64, mut a3: u64)
{
  let mut v1: [u8; 16]; // q0 | ram 0x10829b5d0 | stack - 0xb0
  let mut v2: *mut i64; // stack - 0xd8 | x0
  let mut v3: *mut *mut i64; // stack - 0xd0 | x9
  let mut v4: [u64; 2]; // stack - 0xc0
  let mut v5: u8; // stack - 0x31
  let mut v6: i64; // x0
  let mut v7: *mut *const (); // stack - 0xc8
  let mut v8: u64; // d0 | ram 0x10780c330 | stack - 0xa0
  let mut v9: u64; // q0 | ram 0x10780c338 | stack - 0x98
  let mut v10: *mut u8; // stack - 0x90
  let mut v11: u64; // d0 | ram 0x107801800 | stack - 0x88
  let mut v12: u64; // q0 | ram 0x107801808 | stack - 0x80
  let mut v13: *mut u8; // stack - 0x78
  let mut v14: u64; // stack - 0x70
  let mut v15: u64; // d0 | ram 0x107d96e10 | stack - 0x68
  let mut v16: u64; // stack - 0x60
  let mut v17: *mut *mut *mut i64; // stack - 0x58 | x10
  let mut v18: *mut u64; // stack - 0x50 | x8
  let mut v19: u64; // stack - 0x48
  
  v1._0_16_ = dat_10829b5d0;
  v2 = a1;
  v6 = (**((*a1 + 0x20) as *mut *mut *const ()))(a1,v1);
  if v6 != 0 { // branch-flip
    __RNvXsO_CshvfOvuTnwyl_21delta_remote_protocolNtB5_23CloudRunnerStartupErrorNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,v6);
    __RNvNtCs5yj3heXl1W2_12delta_common20cloud_runner_session33cloud_runner_startup_error_report(a0,v1);
  }
  else {
    if dat_109a3e0f8 != 0 {
      v3 = &mut v2;
      v7 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v4[0] = 0;
      v13 = _delta_common::cloud_runner_sessioncloud_Runner_message_was_not_binaryfailed_to_decode_cloud_Runner_message_;
      v14 = 0x22;
      v17 = &mut v3;
      v16 = 0x10829961f;
      v1._0_16_ = ZEXT816(0x10829883d) << 0x40;
      v8 = dat_10780c330;
      v9 = dat_10780c338;
      v10 = _crates_delta_common_src_cloud_runner_session_rs_;
      v11 = dat_107801800;
      v12 = dat_107801808;
      v15 = dat_107d96e10;
      v18 = v4;
      v19 = 0x109766d00;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v5,v1);
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(a0,a2,a3,0x10975a9b0);
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
  return;
}
