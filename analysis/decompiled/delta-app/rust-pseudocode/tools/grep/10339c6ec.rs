// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::grep::normalize_path_filter
// Address: 0x10339c6ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools4grep21normalize_path_filter()
{
  let mut v1: u8; // w10
  let mut v2: u8; // w12 | w9
  let mut v3: [u8; 104]; // stack - 0xb0
  let mut v4: i64; // stack - 0x48 | x8
  let mut v5: i32; // w8
  let mut v6: i64; // x1 | x20 | x21 | x9
  let mut v7: *mut u8; // x11 | x9
  let mut v8: u32; // w10 | w12
  let mut v9: i64; // stack - 0x40 | x0 | x1 | x20 | x21
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: i64; // stack - 0x40 | x21
  
  v10 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools();
  v6 = SUB168(v10,8);
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v3,SUB168(v10,0),v6,____,2);
  loop {
    __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher4next(&mut v4,v3);
    if !(v4 == 0) {
      break;
    }
  }
  v9 = v6;
  if v4 == 1 {
    v9 = v11;
  }
  v6 -= v9;
  v9 = SUB168(v10,0) + v9;
  loop {
    if v6 == 0 {
      return;
    }
    v7 = (v9 + v6 + -1) as *mut u8;
    v5 = (*v7 as u8) as u32;
    if v5 <= -1 {
      v7 = (v9 + v6 + -2) as *mut u8;
      v1 = *v7;
      if -0x40 <= v1 as u8 { // branch-flip
        v8 = (v1 as u8) as i32 & 0x1f;
      }
      else {
        v7 = (v9 + v6 + -3) as *mut u8;
        v2 = *v7;
        if 0xc0 <= (v2 as u8) { // branch-flip
          v8 = (v2 as u8) as i32 & 0xf;
        }
        else {
          v7 = (v9 + v6 + -4) as *mut u8;
          v8 = v2 & 0x3f | (*v7 & 7) << 6;
        }
        v8 = v1 & 0x3f | v8 << 6;
      }
      v5 = v5 & 0x3f | v8 << 6;
    }
    v6 = v7 as i64 - v9;
    if !(v5 == 0x2f) {
      break;
    }
  }
  return;
}
