// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::app::recorded_threads::session_ended_failure
// Address: 0x106d678fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8hsSsqM5tuH_9delta_app3app16recorded_threads21session_ended_failure(void)
{
  char v1 [16]; // q0 | ram 0x106fe71d0 | stack - 0x40
  unsigned long *v2; // stack - 0x30 | x0
  unsigned long v3; // stack - 0x28
  char v4; // stack - 0x20
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3a,1);
  if (v2) {
    *v2 = dat_107bbf3b1;
    v2[1] = dat_107bbf3b9;
    *(char (*)[16])&v2[2] = dat_107bbf3c1;
    v2[4] = dat_107bbf3d1;
    v2[5] = CONCAT62(dat_107bbf3db,dat_107bbf3d9);
    *(unsigned long *)((long)v2 + 0x2a) = CONCAT26(dat_107bbf3e1,dat_107bbf3db);
    *(unsigned long *)((long)v2 + 0x32) = dat_107bbf3e3;
    v4 = 0xf;
    v3 = 0x3a;
    memcpy(&v1,&dat_106fe71d0,0x10);
    __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs8hsSsqM5tuH_9delta_app(v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
