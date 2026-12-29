// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_message_addressing::first_words
// Address: 0x103b53410; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvNtCs5yj3heXl1W2_12delta_common24cloud_message_addressing11first_words(long a0,unsigned long a1,long a2)
{
  unsigned long v1; // x1 | x3
  long v2; // x0 | x20
  long v3; // x1 | x21
  long v4; // x0 | x20
  long v5; // x1 | x21
  unsigned long v6; // stack - 0x80
  char v7 [16]; // stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x1:x0 | x22 | x3
  unsigned long v8; // stack - 0x68 | stack - 0x78 | x1 | x22
  long v9; // stack - 0x60 | stack - 0x70 | x0 | x19
  unsigned long v10; // stack - 0x68 | stack - 0x78 | x1 | x22
  long v11; // stack - 0x60 | stack - 0x70 | x0 | x19
  long v12; // stack - 0x58 | x8
  unsigned long v13; // stack - 0x50
  unsigned short v14; // stack - 0x48
  
  v6 = 0;
  v12 = a0 + a1;
  v13 = 0;
  v14 = 1;
  if (a2) {
    v8 = a1;
    v9 = a0;
    v10 = a1;
    v11 = a0;
    *(unsigned __int128 *)v7 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&v6);
    v4 = SUB168(*(unsigned __int128 *)v7,0);
    v5 = SUB168(*(unsigned __int128 *)v7,8);
    if (SUB168(*(unsigned __int128 *)v7,0)) {
      do {
        v3 = v5;
        v2 = v4;
        a2 -= 1;
        if (!a2) break;
        *(unsigned __int128 *)v7 = __RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&v6);
        v4 = SUB168(*(unsigned __int128 *)v7,0);
        v5 = SUB168(*(unsigned __int128 *)v7,8);
      } while (SUB168(*(unsigned __int128 *)v7,0));
      v1 = (v3 - a0) + v2;
      if (v1) {
        if (a1 <= v1) { // branch-flip
          if (v1 != a1) {
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,0,v1,0x109767540); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
          }
        }
        else {
          if (*(char *)(a0 + v1) <= '\xbf')
            __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a0,a1,0,v1,0x109767540);
          a1 = v1;
        }
        *(unsigned long *)&v7[8] = a1; // return-dupe
        *(unsigned long *)v7 = a0;
        return *(unsigned __int128 *)v7;
      }
    }
  }
  a1 = 0;
  *(unsigned long *)&v7[8] = a1;
  *(unsigned long *)v7 = a0;
  return *(unsigned __int128 *)v7;
}
