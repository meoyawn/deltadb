// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::app::recorded_threads::watch_host::ended
// Address: 0x106d5eab0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtNtCs8hsSsqM5tuH_9delta_app3app16recorded_threads10watch_host5ended(void)
{
  char v1 [16]; // q0 | ram 0x10780c520 | stack - 0x40
  char *v2; // stack - 0x30 | x0
  unsigned long v3; // stack - 0x28
  char v4; // stack - 0x20
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3e,1);
  if (v2) {
    *(unsigned long *)v2 = *(unsigned long *)&s_10781158e[0x176];
    *(unsigned long *)&v2[8] = *(unsigned long *)&s_10781158e[0x17e];
    *(char (*)[16])&v2[0x10] = *(unsigned __int128 *)&s_10781158e[0x186];
    *(unsigned long *)&v2[0x20] = *(unsigned long *)&s_10781158e[0x196];
    *(unsigned long *)&v2[0x28] = CONCAT26(*(unsigned short *)&s_10781158e[0x1a4],s_10781158e._414_6_);
    *(unsigned long *)&v2[0x2e] = CONCAT62(s_10781158e._422_6_,*(unsigned short *)&s_10781158e[0x1a4]);
    *(unsigned long *)&v2[0x36] = *(unsigned long *)&s_10781158e[0x1ac];
    v4 = 0xd;
    v3 = 0x3e;
    memcpy(&v1,&dat_10780c520,0x10);
    __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs8hsSsqM5tuH_9delta_app(v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3e); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
