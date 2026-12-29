// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::commit_links::delta_thread_trailer
// Address: 0x1038f8944; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvNtCs5yj3heXl1W2_12delta_common12commit_links20delta_thread_trailer(void)
{
  unsigned char v1; // w24 | w9
  long v2; // stack - 0x110 | stack - 0xa0 | x10 | x21 | x8
  long v3; // stack - 0x120 | stack - 0x90 | stack - 0xa8 | x26 | x8 | x9
  unsigned short v4; // stack - 0xe0
  long v5; // stack - 0x120 | stack - 0x90 | x8 | x9
  long v6; // stack - 0xa0 | x21 | x8
  long v7; // stack - 0x110 | x10 | x21 | x8
  unsigned int v8 [2]; // stack - 0xb8 | w8
  unsigned char *v9; // x0
  char v10 [16]; // x19 | x1:x0 | x20
  long v11; // x0 | x19
  long v12; // x0 | x1 | x10 | x20 | x25 | x8
  long v13; // x0 | x1 | x20
  unsigned char v14; // w24 | w9
  long v15; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  long v16; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  long v17; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  unsigned long v18; // stack - 0x100
  long v19; // stack - 0x108 | stack - 0x118 | stack - 0xf8 | x9
  unsigned long v20; // stack - 0xf0
  char v21; // stack - 0xe8
  unsigned short v22; // stack - 0xe0 | w10
  unsigned long v23; // stack - 0xb0 | x1
  long v24; // stack - 0xa8 | x26
  long v25; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  long v26; // stack - 0x120 | stack - 0x90 | x8
  long v27; // stack - 0x88 | stack - 0x98 | x10 | x25 | x8
  unsigned long v28; // stack - 0x80
  char v29; // stack - 0x78
  
  *(unsigned __int128 *)v10 = __RINvMNtCs8Mbv00yxnRz_4core3stre16trim_end_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common();
  v13 = SUB168(*(unsigned __int128 *)v10,0);
  __RNvMsu_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcher3new(&v5,v13,SUB168(*(unsigned __int128 *)v10,8),0x1082912e2,2);
  __RNvXsw_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_11StrSearcherNtB5_15ReverseSearcher15next_match_back(&v6,&v5);
  if (v6 != 1) // branch-flip
    v11 = 0; // return-dupe
  else {
    v11 = 0;
    v16 = SUB168(*(unsigned __int128 *)v10,8) - v26;
    v7 = v13 + v26;
    v5 = 0;
    v18 = 0;
    v20 = 0xa0000000a;
    v21 = 1;
    v22 = 0;
    v17 = v16;
    v19 = v16;
    do {
      v2 = v7;
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&v6,&v7);
      v4 = v22;
      if (v6 != 1) { // branch-flip
        if (v22 & 0x100) break;
        v22 = CONCAT11(1,(char)v22);
        if ((!(v4 & 1)) && (v16 == v5)) break;
        v15 = v16 - v5;
        v3 = v5;
        v2 = v7;
      }
      else {
        v15 = v26 - v5;
        v3 = v26;
      }
      v2 += v5;
      if (v15) {
        if (*(char *)(v2 + v15 + -1) == '\n') {
          v12 = v15 + -1;
          if (v12) { // branch-flip
            if (*(char *)(v2 + v15 + -2) == '\r')
              v12 = v15 + -2;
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
      __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v8,&v6);
      if (!(v8[0] & 1)) {
        v11 = 0;
        *(unsigned long *)&v10[8] = v13;
        *(unsigned long *)v10 = v11;
        return *(unsigned __int128 *)v10;
      }
      v3 = v24;
      *(unsigned __int128 *)v10 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v2,v23);
      v9 = SUB168(*(unsigned __int128 *)v10,0);
      v12 = v13;
      if (SUB168(*(unsigned __int128 *)v10,8) == 0xc) {
        v14 = 0x20;
        v1 = v14;
        if (0x1a <= (unsigned int)*v9 - 0x41)
          v1 = 0;
        if ((v1 | *v9) == 100) {
          if (0x1a <= (unsigned int)v9[1] - 0x41)
            v14 = 0;
          if ((v14 | v9[1]) == 0x65) {
            v14 = 0x20;
            v1 = v14;
            if (0x1a <= (unsigned int)v9[2] - 0x41)
              v1 = 0;
            if ((v1 | v9[2]) == 0x6c) {
              v1 = v14;
              if (0x1a <= (unsigned int)v9[3] - 0x41)
                v1 = 0;
              if ((v1 | v9[3]) == 0x74) {
                v1 = v14;
                if (0x1a <= (unsigned int)v9[4] - 0x41)
                  v1 = 0;
                if ((v1 | v9[4]) == 0x61) {
                  if (0x1a <= (unsigned int)v9[5] - 0x41)
                    v14 = 0;
                  if ((v14 | v9[5]) == 0x2d) {
                    v14 = 0x20;
                    v1 = v14;
                    if (0x1a <= (unsigned int)v9[6] - 0x41)
                      v1 = 0;
                    if ((v1 | v9[6]) == 0x74) {
                      v1 = v14;
                      if (0x1a <= (unsigned int)v9[7] - 0x41)
                        v1 = 0;
                      if ((v1 | v9[7]) == 0x68) {
                        v1 = v14;
                        if (0x1a <= (unsigned int)v9[8] - 0x41)
                          v1 = 0;
                        if ((v1 | v9[8]) == 0x72) {
                          v1 = v14;
                          if (0x1a <= (unsigned int)v9[9] - 0x41)
                            v1 = 0;
                          if ((v1 | v9[9]) == 0x65) {
                            v1 = v14;
                            if (0x1a <= (unsigned int)v9[10] - 0x41)
                              v1 = 0;
                            if ((v1 | v9[10]) == 0x61) {
                              if (0x1a <= (unsigned int)v9[0xb] - 0x41)
                                v14 = 0;
                              if ((v14 | v9[0xb]) == 100) {
                                if (v11) {
                                  v11 = 0;
                                  *(unsigned long *)&v10[8] = v13;
                                  *(unsigned long *)v10 = v11;
                                  return *(unsigned __int128 *)v10;
                                }
                                *(unsigned __int128 *)v10 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v2 + v3,v15 - v3);
                                v12 = SUB168(*(unsigned __int128 *)v10,8);
                                v11 = SUB168(*(unsigned __int128 *)v10,0);
                                if (!v12) {
                                  v11 = 0;
                                  *(unsigned long *)&v10[8] = v13;
                                  *(unsigned long *)v10 = v11;
                                  return *(unsigned __int128 *)v10;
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
    } while (!(v22 & 0x100));
  }
  *(unsigned long *)&v10[8] = v13;
  *(unsigned long *)v10 = v11;
  return *(unsigned __int128 *)v10;
}
