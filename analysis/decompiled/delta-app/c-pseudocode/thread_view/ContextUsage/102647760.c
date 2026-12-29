// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::ContextUsage>::tooltip_description
// Address: 0x102647760; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsm_Cs8IpwkmZUuEM_11thread_viewNtB5_12ContextUsage19tooltip_description(unsigned long *a0,struct_106 *a1)
{
  char v1; // stack - 0x31
  char *v2; // stack - 0x30 | x10
  struct_16 *v3; // x0
  unsigned int v4; // w9
  float v5; // s0
  float v6; // s0
  void *v7; // stack - 0x28
  
  if (!a1->field_0x8) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = (struct_16 *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x19,1);
    if (v3) {
      v3->field_0x0 = dat_107e3362f;
      v3->field_0x8 = CONCAT71(dat_107e33638,dat_107e33637);
      *(unsigned long *)((long)&v3->field_0x8 + 1) = CONCAT17(dat_107e3363f,dat_107e33638);
      *(unsigned long *)((long)&v3[1].field_0x0 + 1) = dat_107e33640;
      *a0 = 0x19;
      a0[1] = (unsigned long)v3;
      a0[2] = 0x19;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x19); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v5 = (float)a1->field_0x0 / (float)a1->field_0x8;
  v6 = 1.0;
  if (v5 <= 1.0)
    v6 = v5;
  v4 = (unsigned int)(int)(v6 * 100.0);
  if (0xff <= v4)
    v4 = 0xff;
  v1 = (char)v4;
  if (a1->field_0x10 & 1) {
    v2 = &v1;
    v7 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x109397b4f,&v2);
    return;
  }
  v2 = &v1;
  v7 = __RNvXNtNtNtCs8Mbv00yxnRz_4core3fmt3num3imphNtB6_7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x109397b1a,&v2);
  return;
}
