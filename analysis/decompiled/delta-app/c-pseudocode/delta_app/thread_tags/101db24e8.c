// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_tags::tag_names_match
// Address: 0x101db24e8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app11thread_tags15tag_names_match(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1 [5]; // stack - 0xe0
  unsigned long v2 [5]; // stack - 0x80
  unsigned __int128 v3; // x1:x0
  unsigned long v4; // stack - 0xb8
  long v5; // stack - 0x90 | x0
  long v6; // stack - 0x88 | x8
  unsigned long v7; // stack - 0x58
  long v8; // stack - 0x30 | x0
  long v9; // stack - 0x28 | x8
  
  v3 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(a0,a1);
  v5 = SUB168(v3,0);
  v6 = v5 + SUB168(v3,8);
  v1[0] = 0;
  v4 = 0;
  v3 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(a2,a3);
  v8 = SUB168(v3,0);
  v9 = v8 + SUB168(v3,8);
  v2[0] = 0;
  v7 = 0;
  __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters7flatten7FlatMapNtNtNtBc_3str4iter5CharsNtNtBc_4char11ToLowercaseNvMNtB1p_7methodsc12to_lowercaseENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B2j_2eqB3_E0ECsf6Ugp14WWaS_9delta_app(v1,v2);
  return;
}
