// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::eval_run::absolute_path
// Address: 0x1005c60c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run13absolute_path(char (*a0)[16],void *a1,unsigned long a2) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x50 | stack - 0x58 | x8
  long v2; // stack - 0x58 | x8
  void *v3; // x0
  unsigned long v4; // x0 | x23
  long v5; // x22
  unsigned long v6; // stack - 0x50
  unsigned long v7; // stack - 0x48 | x8
  
  if (!(__RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(a1,a2) & 1)) {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&v2);
    if (v2 == -1) {
      v4 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs8hsSsqM5tuH_9delta_app(v6,0x107764a6f,0x25);
      *(unsigned long *)*a0 = 0xffffffffffffffff;
      *(unsigned long *)&(*a0)[8] = v4;
      return;
    }
    *(unsigned long *)&v1[8] = v6;
    *(unsigned long *)v1 = v2;
    *a0 = *(unsigned __int128 *)v1;
    *(unsigned long *)a0[1] = v7;
    v5 = *(long *)*a0;
    if (v5 == -1)
      return;
    v4 = *(unsigned long *)&(*a0)[8];
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(a0,v4,*(unsigned long *)a0[1],a1,a2);
    if (!v5)
      return;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v5,1);
    return;
  }
  if (!a2) {
    *(unsigned long *)*a0 = 0;
    *(unsigned long *)&(*a0)[8] = 1;
    *(unsigned long *)a0[1] = 0;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
  if (v3) {
    *(unsigned long *)*a0 = a2;
    *(void **)&(*a0)[8] = v3;
    memcpy(v3,a1,a2);
    *(unsigned long *)a0[1] = a2;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a2); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
