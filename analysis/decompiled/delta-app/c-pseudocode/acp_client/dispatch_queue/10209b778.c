// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::dispatch_queue::DispatchSender<acp_client::agent_connections::ForegroundWork>>::send
// Address: 0x10209b778; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(long *a0,void *a1)
{
  unsigned long v1; // x10
  unsigned long v2; // x12 | x9
  bool v3; // tmp
  long v4; // stack - 0x4b8 | x8
  unsigned long v5 [2]; // stack - 0x58
  char v6; // stack - 0x41
  long v7; // tmp_ldxn | x8
  void *v8; // tmp_stxn | x0 | x20
  long v9; // x12 | x9
  long v10; // x21
  char *v11; // stack - 0x4b0
  unsigned long v12; // d0 | ram 0x107801810 | stack - 0x4a8
  unsigned long v13; // q0 | ram 0x107801818 | stack - 0x4a0
  char *v14; // stack - 0x498
  unsigned long v15; // d0 | ram 0x107deb190 | stack - 0x490
  unsigned long v16; // q0 | ram 0x107deb198 | stack - 0x488
  char *v17; // stack - 0x480
  unsigned long v18; // stack - 0x478
  unsigned long v19; // d0 | ram 0x107dc9ce8 | stack - 0x470
  char *v20; // stack - 0x468
  unsigned long v21; // stack - 0x460
  unsigned long *v22; // stack - 0x458 | x8
  unsigned long v23; // stack - 0x450
  char v24; // stack - 0x60
  
  v10 = *a0;
  if (v10) { // branch-flip
    v9 = *(unsigned long *)(v10 + 0x20);
    do {
      if (0 <= v9) goto label_10209b824;
      if (!((v9 ^ 0xffffffffffffffff) & 0x7fffffffffffffff)) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("buffer space exhausted; sending this messages would overflow the stateCLAUDE.mdCLAUDE.local.mdAGENTS.md.claude/CLAUDE.mdsessionUpdateadditional directoriesMCP transport",0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v1 = v9 + 1;
      v2 = *(unsigned long *)(v10 + 0x20);
      v3 = v2 != v9;
      v9 = v2;
    } while (v3);
    *(unsigned long *)(v10 + 0x20) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x460,8);
    if (!v8)
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460);
    memcpy(v8,a1,0x458);
    ((unsigned long *)v8)[0x8b] = 0;
    LOAcquire();
    v7 = *(long *)(v10 + 0x10);
    *(long *)(v10 + 0x10) = (long)v8;
    LORelease();
    *(void **)(v7 + 0x458) = v8;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v10 + 0x30);
    v4 = -4;
  }
  else {
label_10209b824:
    memcpy(&v4,a1,0x458);
    v24 = 1;
    if (v4 != -4) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&v4);
      if (dat_109a3e0f8 <= 3)
        return;
      v5[0] = 0;
      v17 = "acp_client::dispatch_queueinvalid keyUntitled threadclaudeCode";
      v18 = 0x1a;
      v20 = "Dropped an ACP event because its dispatch queue closedacp_client::dispatch_queueinvalid keyUntitled threadclaudeCode";
      v21 = 0x6d;
      v4 = 0;
      v11 = "acp_client::dispatch_queueinvalid keyUntitled threadclaudeCode";
      v12 = dat_107801810;
      v13 = dat_107801818;
      v14 = "crates/acp_client/src/dispatch_queue.rs";
      v15 = dat_107deb190;
      v16 = dat_107deb198;
      v19 = dat_107dc9ce8;
      v22 = v5;
      v23 = 0x109609f68;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v6,&v4);
      return;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&v4);
  return;
}
