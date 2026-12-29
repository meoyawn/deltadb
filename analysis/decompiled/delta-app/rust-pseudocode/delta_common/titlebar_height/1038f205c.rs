// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::titlebar_height
// Address: 0x1038f205c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs5yj3heXl1W2_12delta_common15titlebar_height() -> f32
{
  let mut v1: f32; // s0 | w8
  
  v1 = __RNvMsv_NtCsknDSj2gI8Pz_4gpui6windowNtB5_6Window8rem_size() as f32 * 1.75;
  if (((v1).to_bits() ^ ((((v1).to_bits() as i32) >> 0x1f) as u32) >> 1) as i32) <= 0x42080000 {
    v1 = 34.0;
  }
  return v1;
}
