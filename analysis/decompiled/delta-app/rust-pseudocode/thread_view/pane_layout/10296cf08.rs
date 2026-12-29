// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::pane_layout::clamp_dragged_prose_width
// Address: 0x10296cf08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view11pane_layout25clamp_dragged_prose_width(mut a0: i32, mut a1: [u8; 16], mut a2: f32) -> i32
{
  let mut v1: u32; // d3 | s1 | s3 | w8
  let mut v2: u32; // s0 | s1
  let mut v3: u32; // d1 | s0
  let mut v4: i32; // s0
  let mut v5: u64; // d0
  let mut v6: u32; // d0
  let mut v7: u8; // d1
  let mut v8: u8; // d1
  let mut v9: u8; // d1
  
  v9 = ((a0 as u32) >> 0x18) as u8;
  v8 = ((a0 as u32) >> 0x10) as u8;
  v7 = ((a0 as u32) >> 8) as u8;
  a2 = a2 * 28.0;
  v1 = (a2).to_bits() ^ ((((a2).to_bits() as i32) >> 0x1f) as u32) >> 1;
  v2 = -(((SUB161(a1._0_16_,3) as u8) < b'\0') as u32);
  v6 = -((a0 < 0) as u32);
  v3 = v2 >> 1;
  v4 = CONCAT13((v2 >> 0x19) as u8 ^ SUB161(a1._0_16_,3),CONCAT12((v3 >> 0x10) as u8 ^ SUB161(a1._0_16_,2),CONCAT11((v3 >> 8) as u8 ^ SUB161(a1._0_16_,1),v3 as u8 ^ SUB161(a1._0_16_,0))));
  v5 = CONCAT44(a2,a2) ^ (CONCAT44(a2,a2) ^ CONCAT17(v9,CONCAT16(v8,CONCAT15(v7,CONCAT14(a0 as u8,SUB164(a1._0_16_,0)))))) & CONCAT44(-(((v1 as i32) < ((CONCAT17((v6 >> 0x19) as u8 ^ v9,CONCAT16((((v6 >> 9) as [u8; 3]) >> 8) as u8 ^ v8,CONCAT15(((v6 >> 1) >> 8) as u8 ^ v7,CONCAT14((v6 >> 1) as u8 ^ a0 as u8,v4)))) >> 0x20) as i32)) as u32),-(((v1 as i32) < v4) as u32));
  v1 = -(((v5 as i32) < 0) as u32);
  v2 = v1 >> 1;
  v3 = -(((v5 as i64) < 0) as u32) >> 1;
  v4 = v5 as i32;
  if CONCAT13((-(((v5 as i64) < 0) as u32) >> 0x19) as u8 ^ (v5 >> 0x38) as u8,CONCAT12((v3 >> 0x10) as u8 ^ (v5 >> 0x30) as u8,CONCAT11((v3 >> 8) as u8 ^ (v5 >> 0x28) as u8,v3 as u8 ^ (v5 >> 0x20) as u8))) <= CONCAT13((v1 >> 0x19) as u8 ^ (v5 >> 0x18) as u8,CONCAT12((v2 >> 0x10) as u8 ^ (v5 >> 0x10) as u8,CONCAT11((v2 >> 8) as u8 ^ (v5 >> 8) as u8,v2 as u8 ^ v5 as u8))) {
    v4 = (v5 >> 0x20) as i32;
  }
  return v4;
}
