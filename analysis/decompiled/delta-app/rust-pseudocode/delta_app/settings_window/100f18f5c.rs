// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::settings_window::refresh_open_usage
// Address: 0x100f18f5c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app15settings_window18refresh_open_usage(mut a0: u64) // return-dupe
{
  let mut v1: *mut *const (); // x19
  let mut v2: *mut *const (); // x8
  let mut v3: *mut u64; // stack - 0x90 | stack - 0xb8 | x8
  let mut v4: *mut *const (); // stack - 0x88 | stack - 0xb0 | x10 | x9
  let mut v5: *mut u64; // stack - 0x90 | stack - 0xb8 | x23 | x8
  let mut v6: u64; // stack - 0x98 | stack - 0xa0 | x0
  let mut v7: *const (); // stack - 0xa1
  let mut v8: u64; // stack - 0x98 | stack - 0xa0 | x0
  let mut v9: *mut *const (); // x19 | x27
  let mut v10: *mut *const (); // x26
  let mut v11: u64; // stack - 0x98 | x0
  let mut v12: *mut *const (); // stack - 0x88 | stack - 0xb0 | x10 | x9
  let mut v13: i64; // stack - 0x80 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&mut v5);
  v4 = v12;
  v3 = v5;
  if v13 != 0 {
    v10 = &mut v12[v13 * 0x28];
    v9 = &mut v12[4];
    loop {
      if *(&mut v9[-4] as *mut i32) == 0 {
        break;
      }
      if *(&mut v9[0x1c] as *mut i64) == -0x74d51b524cfa3e3b && *(&mut v9[0x14] as *mut i64) == -0xe33d7eb0607d5e0 {
        v7 = 1;
        v6 = 0;
        v5 = &mut v6;
        v12 = &mut v7 as *mut *const ();
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_window_erased(a0,*(&mut v9[-4] as *mut i32),*(v9 as *mut u32),&mut v5,0x109556490);
        if v6 & 1 != 0 { // branch-flip
          v8 = v11;
          if v11 == 0 {
            /* kuna: unstructured goto to label_100f19034 */ panic!("kuna: unstructured goto to label_100f19034");
          }
        }
        else {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v5);
          v8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs8hsSsqM5tuH_9delta_app(0x10780db60,0x10,&mut v5);
        }
        v12 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v6 = v8;
        v5 = &mut v6;
        __RNvCs2RRrqaQkyMN_9gpui_util21log_error_with_caller(0x109568750,0x107767f3a,&mut v5,1);
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
      }
// label_100f19034:
      v1 = &mut v9[0x28];
      v2 = &mut v9[0x24];
      v9 = v1;
      if !(v2 != v10) {
        break;
      }
    }
  }
  if v3 == core::ptr::null_mut__ {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3 as i64 * 0x28,8);
  return;
}
