// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::proxy_switching_http_client::ProxySwitchingHttpClient>::set_proxy
// Address: 0x100de7e18; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs8hsSsqM5tuH_9delta_app27proxy_switching_http_clientNtB2_24ProxySwitchingHttpClient9set_proxy(mut a0: *mut (), mut a1: *mut [u8; 16]) // return-dupe x5
{
  let mut v1: i64; // stack - 0x180 | x8
  let mut v2: i64; // d2 | stack - 0x168 | x8
  let mut v3: u64; // stack - 0x160 | stack - 0xd0 | x8
  let mut v4: *mut u64; // stack - 0xc8 | x9
  let mut v5: [u64; 2]; // stack - 0xb8
  let mut v6: u8; // stack - 0x31
  let mut v7: u64; // stack - 0xa8
  let mut v8: [*mut i64; 2]; // stack - 0x178 | x8
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: *mut [u8; 16]; // x0 | x20
  let mut v11: u64; // x1
  let mut v12: u64; // x1
  let mut v13: i64; // xzr
  let mut v14: [u8; 16]; // d0 | q0 | x1:x0
  let mut v15: u64; // q2 | stack - 0x160 | x8
  let mut v16: u64; // d3 | stack - 0x158
  let mut v17: u64; // q3 | stack - 0x150
  let mut v18: u64; // d1 | stack - 0x148
  let mut v19: u64; // q1 | stack - 0x140
  let mut v20: u64; // d2 | stack - 0x138
  let mut v21: u64; // q2 | stack - 0x130
  let mut v22: u64; // d3 | stack - 0x128
  let mut v23: u64; // q3 | stack - 0x120
  let mut v24: u64; // d4 | stack - 0x118
  let mut v25: u64; // q4 | stack - 0x110
  let mut v26: u64; // d2 | stack - 0x108
  let mut v27: u64; // q2 | stack - 0x100
  let mut v28: u64; // d1 | stack - 0xf8
  let mut v29: u64; // q1 | stack - 0xf0
  let mut v30: u64; // d2 | stack - 0xe8
  let mut v31: u64; // q2 | stack - 0xe0
  let mut v32: u64; // stack - 0xd8 | x9
  let mut v33: *mut *const (); // stack - 0xc0
  let mut v34: u64; // stack - 0xa0
  let mut v35: u64; // d0 | ram 0x1078017e0 | stack - 0x98
  let mut v36: u64; // q0 | ram 0x1078017e8 | stack - 0x90
  let mut v37: *mut u8; // stack - 0x88
  let mut v38: u64; // d0 | ram 0x107801800 | stack - 0x80
  let mut v39: u64; // q0 | ram 0x107801808 | stack - 0x78
  let mut v40: u64; // stack - 0x70
  let mut v41: u64; // stack - 0x68
  let mut v42: u64; // d0 | ram 0x107811cb8 | stack - 0x60
  let mut v43: u64; // stack - 0x58
  let mut v44: *mut *mut u64; // stack - 0x50 | x9
  let mut v45: *mut u64; // stack - 0x48 | x8
  let mut v46: u64; // stack - 0x40
  
  __RNvMNtNtCs7ec5LqtXY90_5tokio7runtime6handleNtB2_6Handle5enter(&mut v1);
  __RNvMCs77qQwMNtMHK_14reqwest_clientNtB2_13ReqwestClient20proxy_and_user_agent(&mut v2,a1,*((a0 as i64 + 0x18) as *mut u64),*((a0 as i64 + 0x20) as *mut u64));
  if v2 == 2 {
    v3 = v15;
    if dat_109a3e0f8 != 0 {
      v4 = &mut v3;
      v33 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v5[0] = 0;
      v40 = 0x1078110fe;
      v41 = 0x26;
      v44 = &mut v4;
      v43 = 0x1078110c0;
      v7 = 0;
      v34 = 0x1078110fe;
      v35 = dat_1078017e0;
      v36 = dat_1078017e8;
      v37 = _crates_delta_src_proxy_switching_http_client_rs_;
      v38 = dat_107801800;
      v39 = dat_107801808;
      v42 = dat_107811cb8;
      v45 = v5;
      v46 = 0x10953c088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v6,&mut v7);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
    __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
    if v1 == 2 {
      return;
    }
    /* kuna: unstructured goto to label_100de7fd8 */ panic!("kuna: unstructured goto to label_100de7fd8");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v14._0_16_ = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8);
  v12 = SUB168(v14._0_16_,8);
  v10 = SUB168(v14._0_16_,0);
  if v10 != core::ptr::null_mut__ { // branch-flip
    v14._8_8_ = 1;
    v14._0_8_ = 1;
    *(v10[8] as *mut u64) = v28;
    *(&mut v10[8][8] as *mut u64) = v29;
    *(v10[9] as *mut u64) = v30;
    *(&mut v10[9][8] as *mut u64) = v31;
    *(v10[4] as *mut u64) = v20;
    *(&mut v10[4][8] as *mut u64) = v21;
    *(v10[5] as *mut u64) = v22;
    *(&mut v10[5][8] as *mut u64) = v23;
    *(v10[6] as *mut u64) = v24;
    *(&mut v10[6][8] as *mut u64) = v25;
    *(v10[7] as *mut u64) = v26;
    *(&mut v10[7][8] as *mut u64) = v27;
    *v10 = v14._0_16_;
    *(v10[1] as *mut i64) = v2;
    *(&mut v10[1][8] as *mut u64) = v15;
    *(v10[10] as *mut u64) = v32;
    *(v10[2] as *mut u64) = v16;
    *(&mut v10[2][8] as *mut u64) = v17;
    *(v10[3] as *mut u64) = v18;
    *(&mut v10[3][8] as *mut u64) = v19;
    a1 = v10;
    if *((a0 as i64 + 0x50) as *mut i64) != 0 {
      /* kuna: unstructured goto to label_100de8050 */ panic!("kuna: unstructured goto to label_100de8050");
    }
    *((a0 as i64 + 0x50) as *mut i64) = 8;
    v9 = **((a0 as i64 + 0x58) as *mut *mut i64);
    **((a0 as i64 + 0x58) as *mut *mut i64) = v9 + -1;
    LORelease();
    if v9 != 1 {
      /* kuna: unstructured goto to label_100de7fa8 */ panic!("kuna: unstructured goto to label_100de7fa8");
    }
// label_100de8074:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs77qQwMNtMHK_14reqwest_client13ReqwestClientE9drop_slowCs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x58);
    *((a0 as i64 + 0x58) as *mut *mut [u8; 16]) = a1;
    if *((a0 as i64 + 0x50) as *mut i64) == 8 {
      *((a0 as i64 + 0x50) as *mut i64) = v13;
// label_100de7fc0:
      __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
      if v1 == 2 {
        return;
      }
      /* kuna: unstructured goto to label_100de7fd8 */ panic!("kuna: unstructured goto to label_100de7fd8");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
    v12 = v11;
// label_100de8050:
    __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock19lock_exclusive_slow(a0 as i64 + 0x50,v12,0xffffffff);
    v9 = **((a0 as i64 + 0x58) as *mut *mut i64);
    **((a0 as i64 + 0x58) as *mut *mut i64) = v9 + -1;
    LORelease();
    if v9 == 1 {
      /* kuna: unstructured goto to label_100de8074 */ panic!("kuna: unstructured goto to label_100de8074");
    }
// label_100de7fa8:
    *((a0 as i64 + 0x58) as *mut *mut [u8; 16]) = a1;
    if *((a0 as i64 + 0x50) as *mut i64) == 8 {
      *((a0 as i64 + 0x50) as *mut i64) = v13;
      /* kuna: unstructured goto to label_100de7fc0 */ panic!("kuna: unstructured goto to label_100de7fc0");
    }
  }
  __RNvMs8_NtCs4pkbhdAeDpO_11parking_lot10raw_rwlockNtB5_9RawRwLock21unlock_exclusive_slow(a0 as i64 + 0x50,0);
  __RNvXs0_NtNtNtCs7ec5LqtXY90_5tokio7runtime7context7currentNtB5_15SetCurrentGuardNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
  if v1 == 2 {
    return;
  }
// label_100de7fd8:
  if v1 == 0 {
    v9 = *v8[0];
    *v8[0] = v9 + -1;
    LORelease();
    if v9 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs7ec5LqtXY90_5tokio7runtime9scheduler14current_thread6HandleE9drop_slowBO_(v8);
    return;
  }
  v9 = *v8[0];
  *v8[0] = v9 + -1;
  LORelease();
  if v9 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtNtCs7ec5LqtXY90_5tokio7runtime9scheduler12multi_thread6handle6HandleE9drop_slowBQ_(v8);
  return;
}
