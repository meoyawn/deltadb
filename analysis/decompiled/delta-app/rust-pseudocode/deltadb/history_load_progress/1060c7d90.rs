// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_load_progress::HistoryLoadProgressReporter>::recording_channel
// Address: 0x1060c7d90; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs3D23YHuNlAj_7deltadb21history_load_progressNtB5_27HistoryLoadProgressReporter17recording_channel(mut a0: *mut u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut i64; // x0 | x23
  let mut v3: *mut u64; // x0
  let mut v4: *mut i64; // x1 | x22
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: [u8; 16]; // x1:x0
  
  v5 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEB1u_();
  v6 = __RNvXNtCs3D23YHuNlAj_7deltadb21history_load_progressNtB2_27HistoryLoadProgressRecorderNtNtCs8Mbv00yxnRz_4core7default7Default7default();
  v4 = SUB168(v6,8);
  v2 = SUB168(v6,0);
  v1 = *v2;
  *v2 = v1 + 1;
  if 0 <= v1 {
    v1 = *v4;
    *v4 = v1 + 1;
    if 0 <= v1 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8) as *mut u64;
      if v3 != core::ptr::null_mut__ {
        *v3 = 1;
        v3[1] = 1;
        v3[2] = v2 as u64;
        v3[3] = v4 as u64;
        v3[4] = SUB168(v5,0);
        *a0 = v3 as u64;
        a0[1] = 0x1099460c8;
        a0[2] = SUB168(v5,8);
        a0[3] = v2 as u64;
        a0[4] = v4 as u64;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28);
    }
  }
  (*(SoftwareBreakpoint(1,0x1060c7e38) as *mut *const ()))(); // jump-as-call
  return;
}
