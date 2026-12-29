// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::share_link::decode_subthread_selector
// Address: 0x1038c69dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common10share_link25decode_subthread_selector(mut a0: u64, mut a1: u64) -> u64
{
  let mut v1: u32; // stack - 0x30
  let mut v2: i64; // stack - 0x28 | x8
  let mut v3: u64; // x8
  let mut v4: u64; // x9
  let mut v5: u64; // x10
  let mut v6: u64; // x10
  let mut v7: u16; // stack - 0x2c
  let mut v8: u8; // stack - 0x20 | w8
  let mut v9: i64; // stack - 0x18 | x8
  
  v7 = 0;
  v1 = 0;
  __RNvXs_NtNtCsfbAOClE9wf8_6base646engine15general_purposeNtB4_14GeneralPurposeNtB6_6Engine15internal_decode(&mut v2,0x1082688b4 as *mut u8,a0,a1,&mut v1,6,a1 & 3,(a1 + 3 >> 2) * 3);
  if ((v2 != 2 || (v8 == 0xfe)) && (v9 == 6)) {
    v3 = 0;
    v4 = (v1 as u8) as u64;
    v6 = CONCAT23(v7,v1._1_3_) as u64;
  }
  else {
    v4 = 0;
    v3 = 1;
    v6 = v5;
  }
  return v6 << 0x10 | v4 << 8 | v3;
}
