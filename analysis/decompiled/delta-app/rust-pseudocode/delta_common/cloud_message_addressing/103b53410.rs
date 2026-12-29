// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_message_addressing::first_words
// Address: 0x103b53410; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common24cloud_message_addressing11first_words(mut a0: i64, mut a1: u64, mut a2: i64) -> [u8; 16]
{
  let mut v1: u64; // x1 | x3
  let mut v2: i64; // x0 | x20
  let mut v3: i64; // x1 | x21
  let mut v4: i64; // x0 | x20
  let mut v5: i64; // x1 | x21
  let mut v6: u64; // stack - 0x80
  let mut v7: [u8; 16]; // stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x1:x0 | x22 | x3
  let mut v8: u64; // stack - 0x68 | stack - 0x78 | x1 | x22
  let mut v9: i64; // stack - 0x60 | stack - 0x70 | x0 | x19
  let mut v10: u64; // stack - 0x68 | stack - 0x78 | x1 | x22
  let mut v11: i64; // stack - 0x60 | stack - 0x70 | x0 | x19
  let mut v12: i64; // stack - 0x58 | x8
  let mut v13: u64; // stack - 0x50
  let mut v14: u16; // stack - 0x48
  
  v6 = 0;
  v12 = a0 + a1;
  v13 = 0;
  v14 = 1;
  if a2 != 0 {
    v8 = a1;
    v9 = a0;
    v10 = a1;
    v11 = a0;
    v7._0_16_ = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&mut v6);
    v4 = SUB168(v7._0_16_,0);
    v5 = SUB168(v7._0_16_,8);
    if SUB168(v7._0_16_,0) != 0 {
      loop {
        v3 = v5;
        v2 = v4;
        a2 -= 1;
        if a2 == 0 {
          break;
        }
        v7._0_16_ = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&mut v6);
        v4 = SUB168(v7._0_16_,0);
        v5 = SUB168(v7._0_16_,8);
        if !(SUB168(v7._0_16_,0) != 0) {
          break;
        }
      }
      v1 = (v3 - a0) + v2;
      if v1 != 0 {
        if a1 <= v1 { // branch-flip
          if v1 != a1 {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,0,v1,0x109767540); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
          }
        }
        else {
          if *((a0 + v1) as *mut u8) <= 0xbf {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,0,v1,0x109767540);
          }
          a1 = v1;
        }
        v7._8_8_ = a1; // return-dupe
        v7._0_8_ = a0;
        return v7._0_16_;
      }
    }
  }
  a1 = 0;
  v7._8_8_ = a1;
  v7._0_8_ = a0;
  return v7._0_16_;
}
