// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sentry::native::set_crash_tenant_tag
// Address: 0x10099a6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtNtCs8hsSsqM5tuH_9delta_app6sentry6native20set_crash_tenant_tag(mut a0: u64) // return-dupe
{
  let mut v1: [u8; 16]; // q0 | stack - 0x50 | stack - 0x58 | stack - 0xc8
  let mut v2: [u8; 16]; // stack - 0xc0 | x1:x0
  let mut v3: [u8; 16]; // q0 | ram 0x106fe7050 | stack - 0x110
  let mut v4: u64; // stack - 0x48 | x8
  let mut v5: *mut u64; // stack - 0xd0 | x8
  let mut v6: *mut (); // x0 | x22
  let mut v7: i64; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v8: u64; // x23
  let mut v9: u64; // stack - 0x100
  let mut v10: u64; // stack - 0xf8
  let mut v11: u64; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v12: *mut (); // stack - 0xe8 | x0 | x21
  let mut v13: u64; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v14: u64; // stack - 0x48 | stack - 0xb8 | x8
  let mut v15: u64; // stack - 0x58
  let mut v16: u64; // stack - 0x50 | stack - 0xc0 | x0
  
  v2._0_16_ = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config15tenant_hostname();
  v7 = SUB168(v2._0_16_,8);
  v6 = SUB168(v2._0_16_,0);
  if v6 == core::ptr::null_mut__ {
    return;
  }
  if 0 <= v7 {
    /* kuna: unstructured goto to label_10099a6e0 */ panic!("kuna: unstructured goto to label_10099a6e0");
  }
  v8 = 0;
  loop {
    v6 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v7) as *mut ();
// label_10099a6e0:
    if v7 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1) as *mut ();
    if v12 != core::ptr::null_mut__ {
      memcpy(v12,v6,v7);
// label_10099a718:
      v3._0_16_ = dat_106fe7050;
      v9 = 0x10778fbe3;
      v10 = 0x18;
      v11 = v7;
      v13 = v7;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
      if v16 != 0 {
        v15 = 1;
        v5 = &mut v4;
        v4 = 0;
        v2._8_8_ = 0;
        v2._0_8_ = v16;
        v1._0_16_ = v2._0_16_ << 0x40;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5array4iter8IntoIterTReINtNtBc_6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEEKj1_ENCINvCshsjn5NEHUWB_7crashes8set_tagsB1s_AB1r_B2v_E0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3p_8for_each4callTB1Q_B1u_ENCINvMsj_NtB1U_3vecINtB4L_3VecB4s_E14extend_trustedBN_E0E0ECs8hsSsqM5tuH_9delta_app(v3,&mut v5);
        v1._8_8_ = v16;
        v1._0_8_ = v15;
        v14 = v4;
        v5 = 0x8000000000000002 as *mut u64;
        __RNvCshsjn5NEHUWB_7crashes25send_crash_server_message(a0,&mut v5);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v12 = 0x1 as *mut ();
  /* kuna: unstructured goto to label_10099a718 */ panic!("kuna: unstructured goto to label_10099a718");
}
