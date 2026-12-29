// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::top_overlay_max_height
// Address: 0x1038f22fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs5yj3heXl1W2_12delta_common22top_overlay_max_height(mut a0: i64) -> f32
{
  let mut v1: f32; // s0 | s1 | s8 | w8
  
  v1 = *((a0 + 0x1b3c) as *mut f32);
  v1 = v1 + __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size() as f32 * -7.5 + -24.0;
  if (((v1).to_bits() ^ ((((v1).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) <= 0 {
    v1 = 0.0;
  }
  return v1;
}
