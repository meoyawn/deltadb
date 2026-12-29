// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::url::parse_join_fragment
// Address: 0x101c2299c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app3url19parse_join_fragment(mut a0: *mut struct_43)
{
  let mut v1: [u32; 4]; // stack - 0x78 | w8
  let mut v2: i64; // stack - 0x60 | x0 | x20
  let mut v3: i64; // stack - 0x48 | stack - 0x58 | x1 | x21
  let mut v4: [u8; 16]; // x1:x0
  let mut v5: i64; // stack - 0x68 | x8
  let mut v6: i64; // stack - 0x48 | stack - 0x58 | x1 | x21
  let mut v7: u64; // stack - 0x50
  let mut v8: i64; // stack - 0x48 | stack - 0x58 | x1 | x21
  let mut v9: u64; // stack - 0x40
  let mut v10: u8; // stack - 0x38
  
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app();
  v3 = SUB168(v4,8);
  v7 = 0;
  v10 = 1;
  v9 = 0x2300000023;
  v2 = SUB168(v4,0);
  v6 = v3;
  v8 = v3;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v1,&mut v2);
  if v1[0] & 1 != 0 {
    __RNvMs1_NtCs5yj3heXl1W2_12delta_common10share_linkNtB5_12JoinFragment5parse(a0,SUB168(v4,0) + v5,v3 - v5); // tail-call
    return;
  }
  (*a0).field_0x0 = 0xffffffffffffffff;
  (*a0).field_0x18 = 0xfe;
  return;
}
