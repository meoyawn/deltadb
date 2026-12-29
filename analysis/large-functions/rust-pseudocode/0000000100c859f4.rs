// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100c859f4
// Symbol: __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow24handle_thread_view_event
// Demangled: <delta_app::DeltaWindow>::handle_thread_view_event

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMse_Cs8hsSsqM5tuH_9delta_appNtB5_11DeltaWindow24handle_thread_view_event(mut a0: u64, mut a1: *mut u64)
{
  let mut v1: i64; // x8 | x9
  
  v1 = *a1 - 2;
  if *a1 <= 1 {
    v1 = 0xd;
  }
  (*((*((v1 * 2 + 0x1078063d2) as *mut u16) as u64 * 4 + 0x100c85a78) as *mut *const ()))(); // jump-as-call
  return;
}