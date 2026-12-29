// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c951f8
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31handle_native_thread_view_event
// Demangled: <delta_app::DeltaWindow>::handle_native_thread_view_event

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow31handle_native_thread_view_event(mut a0: u64, mut a1: u64, mut a2: *mut u64)
{
  let mut v1: [u8; 1840]; // stack - 0x77a0
  let mut v2: i64; // x10 | x9
  let mut v3: u64; // stack - 0x7070
  
  v3 = 0;
  v2 = *a2 - 2;
  if *a2 <= 1 {
    v2 = 0x15;
  }
  (*((*((v2 * 2 + 0x10780641c) as *mut u16) as u64 * 4 + 0x100c95294) as *mut *const ()))(v1); // jump-as-call
  return;
}