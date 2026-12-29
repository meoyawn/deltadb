// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::commit_links::delta_thread_trailer
// Address: 0x1038f8944; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common12commit_links20delta_thread_trailer() -> [u8; 16]
{
  let mut v1: u8; // w24 | w9
  let mut v2: i64; // stack - 0x110 | stack - 0xa0 | x10 | x21 | x8
  let mut v3: i64; // stack - 0x120 | stack - 0x90 | stack - 0xa8 | x26 | x8 | x9
  let mut v4: u16; // stack - 0xe0
  let mut v5: i64; // stack - 0x120 | stack - 0x90 | x8 | x9
  let mut v6: i64; // stack - 0xa0 | x21 | x8
  let mut v7: i64; // stack - 0x110 | x10 | x21 | x8
  let mut v8: [u32; 2]; // stack - 0xb8 | w8
  let mut v9: *mut u8; // x0
  let mut v10: [u8; 16]; // x19 | x1:x0 | x20
  let mut v11: i64; // x0 | x19
  let mut v12: i64; // x0 | x1 | x10 | x20 | x25 | x8
  let mut v13: i64; // x0 | x1 | x20
  let mut v14: u8; // w24 | w9
  let mut v15: i64; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  let mut v16: i64; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  let mut v17: i64; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  let mut v18: u64; // stack - 0x100
  let mut v19: i64; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  let mut v20: u64; // stack - 0xf0
  let mut v21: u8; // stack - 0xe8
  let mut v22: u16; // stack - 0xe0 | w10
  let mut v23: u64; // stack - 0xb0 | x1
  let mut v24: i64; // stack - 0xa8 | x26
  let mut v25: i64; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  let mut v26: i64; // stack - 0x120 | stack - 0x90 | x8
  let mut v27: i64; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  let mut v28: u64; // stack - 0x80
  let mut v29: u8; // stack - 0x78
  
  v10._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common();
  v13 = SUB168(v10._0_16_,0);
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&mut v5,v13,SUB168(v10._0_16_,8),0x1082912e2,2);
  __RNvXsw_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_15ReverseSearcher15next_match_back(&mut v6,&mut v5);
  if v6 != 1 { // branch-flip
    v11 = 0; // return-dupe
  }
  else {
    v11 = 0;
    v16 = SUB168(v10._0_16_,8) - v26;
    v7 = v13 + v26;
    v5 = 0;
    v18 = 0;
    v20 = 0xa0000000a;
    v21 = 1;
    v22 = 0;
    v17 = v16;
    v19 = v16;
    loop {
      v2 = v7;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v6,&mut v7);
      v4 = v22;
      if v6 != 1 { // branch-flip
        if v22 & 0x100 != 0 {
          break;
        }
        v22 = CONCAT11(1,v22 as u8);
        if (v4 & 1 == 0 && (v16 == v5)) {
          break;
        }
        v15 = v16 - v5;
        v3 = v5;
        v2 = v7;
      }
      else {
        v15 = v26 - v5;
        v3 = v26;
      }
      v2 += v5;
      if v15 != 0 {
        if *((v2 + v15 + -1) as *mut u8) == b'\n' {
          v12 = v15 + -1;
          if v12 != 0 { // branch-flip
            if *((v2 + v15 + -2) as *mut u8) == b'\r' {
              v12 = v15 + -2;
            }
            v15 = v12;
          }
          else {
            v15 = v12;
          }
        }
      }
      v26 = 0;
      v29 = 1;
      v28 = 0x3a0000003a;
      v5 = v3;
      v6 = v2;
      v25 = v15;
      v27 = v15;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v8,&mut v6);
      if v8[0] & 1 == 0 {
        v11 = 0;
        v10._8_8_ = v13;
        v10._0_8_ = v11;
        return v10._0_16_;
      }
      v3 = v24;
      v10._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v2,v23);
      v9 = SUB168(v10._0_16_,0);
      v12 = v13;
      if SUB168(v10._0_16_,8) == 0xc {
        v14 = 0x20;
        v1 = v14;
        if 0x1a <= *v9 as u32 - 0x41 {
          v1 = 0;
        }
        if v1 | *v9 == 100 {
          if 0x1a <= v9[1] as u32 - 0x41 {
            v14 = 0;
          }
          if v14 | v9[1] == 0x65 {
            v14 = 0x20;
            v1 = v14;
            if 0x1a <= v9[2] as u32 - 0x41 {
              v1 = 0;
            }
            if v1 | v9[2] == 0x6c {
              v1 = v14;
              if 0x1a <= v9[3] as u32 - 0x41 {
                v1 = 0;
              }
              if v1 | v9[3] == 0x74 {
                v1 = v14;
                if 0x1a <= v9[4] as u32 - 0x41 {
                  v1 = 0;
                }
                if v1 | v9[4] == 0x61 {
                  if 0x1a <= v9[5] as u32 - 0x41 {
                    v14 = 0;
                  }
                  if v14 | v9[5] == 0x2d {
                    v14 = 0x20;
                    v1 = v14;
                    if 0x1a <= v9[6] as u32 - 0x41 {
                      v1 = 0;
                    }
                    if v1 | v9[6] == 0x74 {
                      v1 = v14;
                      if 0x1a <= v9[7] as u32 - 0x41 {
                        v1 = 0;
                      }
                      if v1 | v9[7] == 0x68 {
                        v1 = v14;
                        if 0x1a <= v9[8] as u32 - 0x41 {
                          v1 = 0;
                        }
                        if v1 | v9[8] == 0x72 {
                          v1 = v14;
                          if 0x1a <= v9[9] as u32 - 0x41 {
                            v1 = 0;
                          }
                          if v1 | v9[9] == 0x65 {
                            v1 = v14;
                            if 0x1a <= v9[10] as u32 - 0x41 {
                              v1 = 0;
                            }
                            if v1 | v9[10] == 0x61 {
                              if 0x1a <= v9[0xb] as u32 - 0x41 {
                                v14 = 0;
                              }
                              if v14 | v9[0xb] == 100 {
                                if v11 != 0 {
                                  v11 = 0;
                                  v10._8_8_ = v13;
                                  v10._0_8_ = v11;
                                  return v10._0_16_;
                                }
                                v10._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v2 + v3,v15 - v3);
                                v12 = SUB168(v10._0_16_,8);
                                v11 = SUB168(v10._0_16_,0);
                                if v12 == 0 {
                                  v11 = 0;
                                  v10._8_8_ = v13;
                                  v10._0_8_ = v11;
                                  return v10._0_16_;
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
      v13 = v12;
      if !(v22 & 0x100 == 0) {
        break;
      }
    }
  }
  v10._8_8_ = v13;
  v10._0_8_ = v11;
  return v10._0_16_;
}
