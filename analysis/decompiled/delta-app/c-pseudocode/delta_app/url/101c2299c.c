// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::url::parse_join_fragment
// Address: 0x101c2299c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app3url19parse_join_fragment(struct_43 *a0)
{
  unsigned int v1 [4]; // stack - 0x78 | w8
  long v2; // stack - 0x60 | x0 | x20
  long v3; // stack - 0x48 | stack - 0x58 | x1 | x21
  unsigned __int128 v4; // x1:x0
  long v5; // stack - 0x68 | x8
  long v6; // stack - 0x48 | stack - 0x58 | x1 | x21
  unsigned long v7; // stack - 0x50
  long v8; // stack - 0x48 | stack - 0x58 | x1 | x21
  unsigned long v9; // stack - 0x40
  char v10; // stack - 0x38
  
  v4 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app();
  v3 = SUB168(v4,8);
  v7 = 0;
  v10 = 1;
  v9 = 0x2300000023;
  v2 = SUB168(v4,0);
  v6 = v3;
  v8 = v3;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v1,&v2);
  if (v1[0] & 1) {
    __RNvMs1_NtCs5yj3heXl1W2_12delta_common10share_linkNtB5_12JoinFragment5parse(a0,SUB168(v4,0) + v5,v3 - v5); // tail-call
    return;
  }
  a0->field_0x0 = 0xffffffffffffffff;
  a0->field_0x18 = 0xfe;
  return;
}
