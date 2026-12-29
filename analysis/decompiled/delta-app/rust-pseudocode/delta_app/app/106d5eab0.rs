// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::app::recorded_threads::watch_host::ended
// Address: 0x106d5eab0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtNtCs8hsSsqM5tuH_9delta_app3app16recorded_threads10watch_host5ended()
{
  let mut v1: [u8; 16]; // q0 | ram 0x10780c520 | stack - 0x40
  let mut v2: *mut u8; // stack - 0x30 | x0
  let mut v3: u64; // stack - 0x28
  let mut v4: u8; // stack - 0x20
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x3e,1) as *mut u8;
  if v2 != core::ptr::null_mut__ {
    *(v2 as *mut u64) = s_10781158e._374_8_;
    *(&mut v2[8] as *mut u64) = s_10781158e._382_8_;
    *(&mut v2[0x10] as *mut [u8; 16]) = s_10781158e._390_16_;
    *(&mut v2[0x20] as *mut u64) = s_10781158e._406_8_;
    *(&mut v2[0x28] as *mut u64) = CONCAT26(s_10781158e._420_2_,s_10781158e._414_6_);
    *(&mut v2[0x2e] as *mut u64) = CONCAT62(s_10781158e._422_6_,s_10781158e._420_2_);
    *(&mut v2[0x36] as *mut u64) = s_10781158e._428_8_;
    v4 = 0xd;
    v3 = 0x3e;
    v1._0_16_ = dat_10780c520;
    __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs8hsSsqM5tuH_9delta_app(v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x3e); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
