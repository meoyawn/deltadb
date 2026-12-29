// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::sentry::native::set_crash_tenant_tag
// Address: 0x10099a6a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8hsSsqM5tuH_9delta_app6sentry6native20set_crash_tenant_tag(unsigned long a0) // return-dupe
{
  char v1 [16]; // q0 | stack - 0x50 | stack - 0x58 | stack - 0xc8
  char v2 [16]; // stack - 0xc0 | x1:x0
  char v3 [16]; // q0 | ram 0x106fe7050 | stack - 0x110
  unsigned long v4; // stack - 0x48 | x8
  unsigned long *v5; // stack - 0xd0 | x8
  void *v6; // x0 | x22
  long v7; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  unsigned long v8; // x23
  unsigned long v9; // stack - 0x100
  unsigned long v10; // stack - 0xf8
  unsigned long v11; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  void *v12; // stack - 0xe8 | x0 | x21
  unsigned long v13; // stack - 0xe0 | stack - 0xf0 | x1 | x20
  unsigned long v14; // stack - 0x48 | stack - 0xb8 | x8
  unsigned long v15; // stack - 0x58
  unsigned long v16; // stack - 0x50 | stack - 0xc0 | x0
  
  *(unsigned __int128 *)v2 = __RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config15tenant_hostname();
  v7 = SUB168(*(unsigned __int128 *)v2,8);
  v6 = SUB168(*(unsigned __int128 *)v2,0);
  if (!v6)
    return;
  if (0 <= v7) goto label_10099a6e0;
  v8 = 0;
  while( true ) {
    v6 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v8,v7);
label_10099a6e0:
    if (!v7) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = 1;
    v12 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1);
    if (v12) {
      memcpy(v12,v6,v7);
label_10099a718:
      memcpy(&v3,&dat_106fe7050,0x10);
      v9 = 0x10778fbe3;
      v10 = 0x18;
      v11 = v7;
      v13 = v7;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8);
      if (v16) {
        v15 = 1;
        v5 = &v4;
        v4 = 0;
        *(unsigned long *)&v2[8] = 0;
        *(unsigned long *)v2 = v16;
        *(unsigned __int128 *)v1 = *(unsigned __int128 *)v2 << 0x40;
        __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapINtNtNtBc_5array4iter8IntoIterTReINtNtBc_6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEEKj1_ENCINvCshsjn5NEHUWB_7crashes8set_tagsB1s_AB1r_B2v_E0ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB3p_8for_each4callTB1Q_B1u_ENCINvMsj_NtB1U_3vecINtB4L_3VecB4s_E14extend_trustedBN_E0E0ECs8hsSsqM5tuH_9delta_app(v3,&v5);
        *(unsigned long *)&v1[8] = v16;
        *(unsigned long *)v1 = v15;
        v14 = v4;
        v5 = (unsigned long *)0x8000000000000002;
        __RNvCshsjn5NEHUWB_7crashes25send_crash_server_message(a0,&v5);
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  v12 = (void *)0x1;
  goto label_10099a718;
}
