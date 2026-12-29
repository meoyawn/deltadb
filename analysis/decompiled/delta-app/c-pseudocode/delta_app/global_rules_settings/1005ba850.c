// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::global_rules_settings::GlobalRulesSettingsView>::reload_status
// Address: 0x1005ba850; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs8hsSsqM5tuH_9delta_app21global_rules_settingsNtB2_23GlobalRulesSettingsView13reload_status(void *a0,long *a1)
{
  char v1 [16]; // q1 | stack - 0xd8
  char v2 [16]; // stack - 0xe8
  long v3; // tmp_ldxn | x24 | x8
  void *v4; // x0 | x21
  struct_29 *v5; // x0 | x25
  struct_30 *v6; // x0
  unsigned long v7; // x19
  void *v8; // x22
  void *v9; // x24
  long *v10; // x26
  unsigned long v11; // x27
  unsigned long v12; // x28
  char v13 [16]; // q0
  unsigned long v14; // d8
  char v15 [16]; // q2 | stack - 0xc8
  char v16 [16]; // q4 | stack - 0xb8
  char v17 [16]; // q3 | stack - 0xa8
  unsigned long v18; // d1 | stack - 0x98
  unsigned long v19; // q1 | stack - 0x90
  unsigned long v20; // d2 | stack - 0x88
  unsigned long v21; // q2 | stack - 0x80
  unsigned long v22; // stack - 0x78 | x8
  
  v10 = ((long **)a0)[0xc];
  v3 = *v10;
  *v10 = v3 + 1;
  if (v3 < 0) {
    (*(void *)SoftwareBreakpoint(1,0x1005baa64))(); // jump-as-call, return-dupe
    return;
  }
  v11 = ((unsigned long *)a0)[0xd];
  v7 = ((unsigned long *)a0)[2];
  if (v7) { // branch-flip
    v8 = ((void **)a0)[1];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1);
    if (!v4) {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v7);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    memcpy(v4,v8,v7);
    if (((long *)a0)[3] == -1) goto label_1005ba920;
label_1005ba8cc:
    v8 = ((void **)a0)[5];
    if (v8) { // branch-flip
      v9 = ((void **)a0)[4];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      a0 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1);
      if (!a0)
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v8);
      memcpy(a0,v9,(unsigned long)v8);
      v14 = a1[1];
      v12 = a1[2];
    }
    else {
      a0 = (void *)0x1;
      v14 = a1[1];
      v12 = a1[2];
    }
  }
  else {
    v4 = (void *)0x1;
    if (((long *)a0)[3] != -1) goto label_1005ba8cc;
label_1005ba920:
    v8 = (void *)0xffffffffffffffff;
    v14 = a1[1];
    v12 = a1[2];
  }
  if ((v12 == 0xffffffffffffffff) || (v3 = *(long *)(v12 + 8), *(long *)(v12 + 8) = v3 + 1, 0 <= v3)) {
    v3 = *a1;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v1,v3,0x109523308);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = (struct_29 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x310,8);
    if (v5) { // branch-flip
      v5->field_0x40 = v14;
      v13 = *(char (*)[16])&a1[3];
      *(char (*)[16])&v5->field_0x50[0x40] = *(unsigned __int128 *)v17;
      v5->field_0xa0 = v18;
      v5->field_0xa8 = v19;
      v5->field_0xb0 = v20;
      v5->field_0xb8 = v21;
      *(char (*)[16])v5->field_0x50 = v13;
      *(char (*)[16])&v5->field_0x50[0x10] = *(unsigned __int128 *)v1;
      v5->field_0x0 = v7;
      v5->field_0x8 = v4;
      v5->field_0x10 = v7;
      v5->field_0x18 = v8;
      v5->field_0x20 = a0;
      v5->field_0x28 = v8;
      v5->field_0x30 = v10;
      v5->field_0x38 = v11;
      v5->field_0x48 = v12;
      v5->field_0xc0 = v22;
      *(char (*)[16])&v5->field_0x50[0x20] = *(unsigned __int128 *)v15;
      *(char (*)[16])&v5->field_0x50[0x30] = *(unsigned __int128 *)v16;
      v5->field_0x308 = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = (struct_30 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
      if (v6) {
        v6->field_0x0 = (unsigned long *)v5;
        v6->field_0x8 = 0x10951b588;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(v2,v3 + 0x298,v6,0x109519cd8,0x109523308);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(v2);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x310);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(void *)SoftwareBreakpoint(1,0x1005baa64))();
  return;
}
