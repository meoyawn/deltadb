// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x103adbf0c
// Symbol: __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot22format_transcript_item
// Demangled: <delta_common::thread_formatter::ThreadFormatterSnapshot>::format_transcript_item

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs5yj3heXl1W2_12delta_common16thread_formatterNtB5_23ThreadFormatterSnapshot22format_transcript_item(mut a0: i64, mut a1: *mut u64, mut a2: i64, mut a3: u64, mut a4: u64, mut a5: u8, mut a6: i64, mut a7: *mut ())
{
  let mut v1: u64; // x24 | x8
  let mut v2: i64; // x8
  let mut v3: u64; // x23
  
  v3 = *((a7 as i64 + 0x318) as *mut u64);
  v1 = 2;
  if 2 <= *a1 {
    v1 = *a1 - 2;
  }
  if ((3 <= v1 && (v2 = *((a0 + 0x2230) as *mut i64), ((*((v2 + 0x10) as *mut i64) != 2 && *((v2 + 200) as *mut u8) == 0x2) && *((v2 + 0xd0) as *mut i64) == a2) && a5 & (a6 == a2) == 0)) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v3,a2) == a2)) {
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v3,a2,__nSecretcomment_avatar_group_subagent___subagent__,1);
  }
  (*((*((v1 * 2 + 0x10829c098) as *mut u16) as u64 * 4 + 0x103adc06c) as *mut *const ()))(); // jump-as-call
  return;
}