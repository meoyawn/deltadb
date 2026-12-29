// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::settings_window::refresh_open_usage
// Address: 0x100f18f5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app15settings_window18refresh_open_usage(unsigned long a0) // return-dupe
{
  void *v1; // x19
  void *v2; // x8
  unsigned long *v3; // stack - 0x90 | stack - 0xb8 | x8
  void *v4; // stack - 0x88 | stack - 0xb0 | x10 | x9
  unsigned long *v5; // stack - 0x90 | stack - 0xb8 | x23 | x8
  unsigned long v6; // stack - 0x98 | stack - 0xa0 | x0
  void v7; // stack - 0xa1
  unsigned long v8; // stack - 0x98 | stack - 0xa0 | x0
  void *v9; // x19 | x27
  void *v10; // x26
  unsigned long v11; // stack - 0x98 | x0
  void *v12; // stack - 0x88 | stack - 0xb0 | x10 | x9
  long v13; // stack - 0x80 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&v5);
  v4 = v12;
  v3 = v5;
  if (v13) {
    v10 = &v12[v13 * 0x28];
    v9 = &v12[4];
    do {
      if (!*(int *)&v9[-4]) break;
      if (*(long *)&v9[0x1c] == -0x74d51b524cfa3e3b && *(long *)&v9[0x14] == -0xe33d7eb0607d5e0) {
        v7 = 1;
        v6 = 0;
        v5 = &v6;
        v12 = (void *)&v7;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a0,*(int *)&v9[-4],*(unsigned int *)v9,&v5,0x109556490);
        if (v6 & 1) { // branch-flip
          v8 = v11;
          if (!v11) goto label_100f19034;
        }
        else {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&v5);
          v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,&v5);
        }
        v12 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v6 = v8;
        v5 = &v6;
        __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568750,0x107767f3a,&v5,1);
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v6);
      }
label_100f19034:
      v1 = &v9[0x28];
      v2 = &v9[0x24];
      v9 = v1;
    } while (v2 != v10);
  }
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,(long)v3 * 0x28,8);
  return;
}
