// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_load_progress::HistoryLoadProgressReporter>::channel
// Address: 0x1060c7e38; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs3D23YHuNlAj_7deltadb21history_load_progressNtB5_27HistoryLoadProgressReporter7channel(mut a0: *mut u64)
{
  let mut v1: *mut u64; // x0
  let mut v2: [u8; 16]; // x1:x0
  
  v2 = __RINvNtCs5IxHEF41lnq_15futures_channel4mpsc9unboundedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb21history_load_progress19HistoryLoadProgressEEB1u_();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
  if v1 != core::ptr::null_mut__ {
    *v1 = 1;
    v1[1] = 1;
    v1[2] = SUB168(v2,0);
    *a0 = v1 as u64;
    a0[1] = 0x1099460f8;
    a0[2] = SUB168(v2,8);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
