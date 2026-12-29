// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::legacy_font_sizes
// Address: 0x104a5c860; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCse8sEpx4w0MC_14delta_settings17legacy_font_sizes(mut a0: *mut struct_76, mut a1: u8, mut a2: u8)
{
  let mut v1: f32; // s0
  let mut v2: i32; // s0
  let mut v3: i32; // d0
  let mut v4: f32; // s1
  
  v1 = *((a1 as u64 * 4 + 0x1086b4c90) as *mut f32);
  v4 = *(&mut _fff_33s__[a2 as u64 * 4] as *mut f32);
  v2 = (dat_1086b32a0 as f32 * v1) as i32;
  v3 = (((dat_1086b32a0 as u64) >> 0x20) as f32 * v1) as i32;
  (*a0).field_0x0 = CONCAT44(f32::from_bits(v3 as u32) as i32,f32::from_bits(v2 as u32) as i32);
  (*a0).field_0x8 = (v1 * 15.0 * v4) as i32;
  return;
}
