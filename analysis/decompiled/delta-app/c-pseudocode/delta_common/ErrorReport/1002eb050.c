// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::ErrorReport>::new::<gpui_shared_string::SharedString>
// Address: 0x1002eb050; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtCsamPR2zE3gqe_18gpui_shared_string12SharedStringECs8hsSsqM5tuH_9delta_app(struct_160 *a0,unsigned long *a1,unsigned long a2)
{
  bool v1; // tmp
  long v2; // ram 0x1099fcbc0 | tmp_stxn
  char (*v3)[16]; // x0 | x21
  char (*v4)[16]; // x0 | x23
  struct_161 *v5; // x0
  char v6 [16]; // d0 | q0
  char v7 [16]; // d0 | q0
  unsigned long v8; // q0
  
  v2 = dat_1099fcbc0 + 1;
  v1 = dat_1099fcbc0 < 0;
  dat_1099fcbc0 = v2;
  if (v1) {
    (*(void *)SoftwareBreakpoint(1,0x1002eb184))(); // jump-as-call, return-dupe
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
  if (v3) { // branch-flip
    *(unsigned long *)&v6[8] = 1;
    *(unsigned long *)v6 = 1;
    *v3 = *(unsigned __int128 *)v6;
    *(unsigned long *)v3[1] = 0;
    *(unsigned long *)v3[2] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
    if (!v4) goto label_1002eb168;
    *(unsigned long *)&v7[8] = 1;
    *(unsigned long *)v7 = 1;
    *v4 = *(unsigned __int128 *)v7;
    *(unsigned long *)v4[1] = 0;
    *(unsigned long *)v4[2] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = (struct_161 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8);
    if (v5) {
      v5->field_0x0 = 1;
      v5->field_0x8 = 1;
      v5->field_0x10 = 0;
      v8 = a1[1];
      a0->field_0xc8 = *a1;
      a0->field_0xd0 = v8;
      a0->field_0xd8 = a1[2];
      a0->field_0xe0 = 0xff;
      a0->field_0xb0 = 0;
      a0->field_0xb8 = 8;
      a0->field_0xc0 = 0;
      a0->field_0x58 = 0xffffffff;
      a0->field_0x98 = 0;
      a0->field_0xa0 = 0;
      a0->field_0x90 = STATIC_INNER_SLICE;
      a0->field_0x68 = 2;
      a0->field_0x0 = 0;
      a0->field_0x8 = 0;
      a0->field_0x20 = 0;
      a0->field_0x108 = v3;
      a0->field_0x110 = v4;
      a0->field_0x128 = 1;
      a0->field_0x118 = a2;
      a0->field_0x120 = (unsigned long *)v5;
      return;
    }
  }
  else {
label_1002eb168:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  (*(void *)SoftwareBreakpoint(1,0x1002eb184))();
  return;
}
