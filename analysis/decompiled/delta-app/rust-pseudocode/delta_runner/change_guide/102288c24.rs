// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::change_guide::trailing_newline_count
// Address: 0x102288c24; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner12change_guide22trailing_newline_count(mut a0: i64, mut a1: *mut u8, mut a2: i64) -> i64
{
  let mut v1: u8; // w11 | w9
  let mut v2: u8; // w10
  let mut v3: *mut u8; // x10 | x11 | x12 | x8
  let mut v4: u32; // w9
  let mut v5: u32; // w11
  let mut v6: *mut u8; // x10 | x11 | x12 | x8
  
  if a2 != 0 {
    a0 = 0;
    v3 = &mut a1[a2];
    loop {
      v1 = v3[-1];
      v4 = (v1 as u8) as u32;
      v6 = &mut v3[-1];
      if v1 as u8 < 0 {
        v2 = v3[-2];
        if 0xc0 <= (v2 as u8) { // branch-flip
          v4 = (v1 as u8) as i32 & 0x3f | ((v2 as u8) as i32 & 0x1f) << 6;
          v6 = &mut v3[-2];
        }
        else {
          v6 = &mut v3[-3];
          v1 = *v6;
          if 0xc0 <= (v1 as u8) { // branch-flip
            v5 = (v1 as u8) as i32 & 0xf;
          }
          else {
            v6 = &mut v3[-4];
            v5 = v1 & 0x3f | (*v6 & 7) << 6;
          }
          v4 = v4 & 0x3f | (v2 & 0x3f | v5 << 6) << 6;
        }
      }
      v3 = v6;
      if !((v4 == 10 && (a0 = a0 + 1, a1 != v3))) {
        break;
      }
    }
  }
  return a0;
}
