// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_message_addressing::complete_word_count
// Address: 0x103b53500; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common24cloud_message_addressing19complete_word_count(mut a0: i64, mut a1: i64) -> i64
{
  let mut v1: u8; // w8 | w9
  let mut v2: u64; // stack - 0x70
  let mut v3: i64; // x19
  let mut v4: i64; // stack - 0x58 | stack - 0x68 | x1 | x20
  let mut v5: i64; // stack - 0x50 | stack - 0x60 | x0
  let mut v6: i64; // stack - 0x58 | stack - 0x68 | x1 | x20
  let mut v7: i64; // stack - 0x50 | stack - 0x60 | x0
  let mut v8: i64; // stack - 0x48 | x21
  let mut v9: u64; // stack - 0x40
  let mut v10: u16; // stack - 0x38
  
  v2 = 0;
  v9 = 0;
  v3 = -1;
  v10 = 1;
  v4 = a1;
  v5 = a0;
  v6 = a1;
  v7 = a0;
  v8 = a0 + a1;
  loop {
    v3 += 1;
    if !(__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&mut v2) != 0) {
      break;
    }
  }
  if (a1 != 0 && ((((v1 = *((a0 + a1 + -1) as *mut u8), v1 as u32 - 9 <= 4 || (v1 == 0x20)) || ((0x85 <= v1 && (WHITESPACE_MAP[v1] as u8 & 1 != 0)))) || ((v1 <= 0x3f && (1 << (v1 as u64 & 0x3f) & 0x8c00520200000000 != 0)))))) {
    return v3;
  }
  return v3 - (v3 != 0) as u64;
}
