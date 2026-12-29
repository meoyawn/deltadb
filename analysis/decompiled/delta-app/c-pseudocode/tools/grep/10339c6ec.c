// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::grep::normalize_path_filter
// Address: 0x10339c6ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsjRfj4QlNGuc_5tools4grep21normalize_path_filter(void)
{
  unsigned char v1; // w10
  unsigned char v2; // w12 | w9
  char v3 [104]; // stack - 0xb0
  long v4; // stack - 0x48 | x8
  int v5; // w8
  long v6; // x1 | x20 | x21 | x9
  unsigned char *v7; // x11 | x9
  unsigned int v8; // w10 | w12
  long v9; // stack - 0x40 | x0 | x1 | x20 | x21
  unsigned __int128 v10; // x1:x0
  long v11; // stack - 0x40 | x21
  
  v10 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools();
  v6 = SUB168(v10,8);
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(v3,SUB168(v10,0),v6,"./",2);
  do {
    __RNvXsv_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_8Searcher4next(&v4,v3);
  } while (!v4);
  v9 = v6;
  if (v4 == 1)
    v9 = v11;
  v6 -= v9;
  v9 = SUB168(v10,0) + v9;
  do {
    if (!v6)
      return;
    v7 = (unsigned char *)(v9 + v6 + -1);
    v5 = (unsigned int)(char)*v7;
    if (v5 <= -1) {
      v7 = (unsigned char *)(v9 + v6 + -2);
      v1 = *v7;
      if (-0x40 <= (char)v1) // branch-flip
        v8 = (int)(char)v1 & 0x1f;
      else {
        v7 = (unsigned char *)(v9 + v6 + -3);
        v2 = *v7;
        if ('\xc0' <= (char)v2) // branch-flip
          v8 = (int)(char)v2 & 0xf;
        else {
          v7 = (unsigned char *)(v9 + v6 + -4);
          v8 = v2 & 0x3f | (*v7 & 7) << 6;
        }
        v8 = v1 & 0x3f | v8 << 6;
      }
      v5 = v5 & 0x3f | v8 << 6;
    }
    v6 = (long)v7 - v9;
  } while (v5 == 0x2f);
  return;
}
