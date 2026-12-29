// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::dispatch_queue::DispatchSender<acp_client::agent_connections::ForegroundWork>>::send
// Address: 0x10209b778; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x10
  let mut v2: u64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: i64; // stack - 0x4b8 | x8
  let mut v5: [u64; 2]; // stack - 0x58
  let mut v6: u8; // stack - 0x41
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut (); // tmp_stxn | x0 | x20
  let mut v9: i64; // x12 | x9
  let mut v10: i64; // x21
  let mut v11: *mut u8; // stack - 0x4b0
  let mut v12: u64; // d0 | ram 0x107801810 | stack - 0x4a8
  let mut v13: u64; // q0 | ram 0x107801818 | stack - 0x4a0
  let mut v14: *mut u8; // stack - 0x498
  let mut v15: u64; // d0 | ram 0x107deb190 | stack - 0x490
  let mut v16: u64; // q0 | ram 0x107deb198 | stack - 0x488
  let mut v17: *mut u8; // stack - 0x480
  let mut v18: u64; // stack - 0x478
  let mut v19: u64; // d0 | ram 0x107dc9ce8 | stack - 0x470
  let mut v20: *mut u8; // stack - 0x468
  let mut v21: u64; // stack - 0x460
  let mut v22: *mut u64; // stack - 0x458 | x8
  let mut v23: u64; // stack - 0x450
  let mut v24: u8; // stack - 0x60
  
  v10 = *a0;
  if v10 != 0 { // branch-flip
    v9 = *((v10 + 0x20) as *mut u64);
    loop {
      if 0 <= v9 {
        /* kuna: unstructured goto to label_10209b824 */ panic!("kuna: unstructured goto to label_10209b824");
      }
      if (v9 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCLAUDE_mdCLAUDE_local_mdAGENTS_md_claude_CLAUDE_mdsessionUpdateadditional_directoriesMCP_transport_,0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v1 = v9 + 1;
      v2 = *((v10 + 0x20) as *mut u64);
      v3 = v2 != v9;
      v9 = v2;
      if !(v3) {
        break;
      }
    }
    *((v10 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x460,8) as *mut ();
    if v8 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460);
    }
    memcpy(v8,a1,0x458);
    *((v8 as i64 + 0x458) as *mut u64) = 0;
    LOAcquire();
    v7 = *((v10 + 0x10) as *mut i64);
    *((v10 + 0x10) as *mut i64) = v8 as i64;
    LORelease();
    *((v7 + 0x458) as *mut *mut ()) = v8;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v10 + 0x30);
    v4 = -4;
  }
  else {
// label_10209b824:
    memcpy(&mut v4,a1,0x458);
    v24 = 1;
    if v4 != -4 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&mut v4);
      if dat_109a3e0f8 <= 3 {
        return;
      }
      v5[0] = 0;
      v17 = _acp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v18 = 0x1a;
      v20 = _Dropped_an_ACP_event_because_its_dispatch_queue_closedacp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v21 = 0x6d;
      v4 = 0;
      v11 = _acp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v12 = dat_107801810;
      v13 = dat_107801818;
      v14 = _crates_acp_client_src_dispatch_queue_rs_;
      v15 = dat_107deb190;
      v16 = dat_107deb198;
      v19 = dat_107dc9ce8;
      v22 = v5;
      v23 = 0x109609f68;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v6,&mut v4);
      return;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&mut v4);
  return;
}
