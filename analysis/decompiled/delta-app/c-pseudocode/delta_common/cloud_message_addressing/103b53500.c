// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::cloud_message_addressing::complete_word_count
// Address: 0x103b53500; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvNtCs5yj3heXl1W2_12delta_common24cloud_message_addressing19complete_word_count(long a0,long a1)
{
  unsigned char v1; // w8 | w9
  unsigned long v2; // stack - 0x70
  long v3; // x19
  long v4; // stack - 0x58 | stack - 0x68 | x1 | x20
  long v5; // stack - 0x50 | stack - 0x60 | x0
  long v6; // stack - 0x58 | stack - 0x68 | x1 | x20
  long v7; // stack - 0x50 | stack - 0x60 | x0
  long v8; // stack - 0x48 | x21
  unsigned long v9; // stack - 0x40
  unsigned short v10; // stack - 0x38
  
  v2 = 0;
  v9 = 0;
  v3 = -1;
  v10 = 1;
  v4 = a1;
  v5 = a0;
  v6 = a1;
  v7 = a0;
  v8 = a0 + a1;
  do {
    v3 += 1;
  } while (__RINvYINtNtNtCs8Mbv00yxnRz_4core3str4iter5SplitNtB8_12IsWhitespaceENtNtNtNtBa_4iter6traits8iterator8Iterator8try_folduNCINvNvB12_4find5checkReQNtB8_10IsNotEmptyE0INtNtNtBa_3ops12control_flow11ControlFlowB2d_EECs5yj3heXl1W2_12delta_common(&v2));
  if ((a1) && ((((v1 = *(unsigned char *)(a0 + a1 + -1), (unsigned int)v1 - 9 <= 4 || (v1 == 0x20)) || ((0x85 <= v1 && ((unsigned char)WHITESPACE_MAP[v1] & 1)))) || ((v1 <= 0x3f && (1L << (v1 & 0x3fUL) & 0x8c00520200000000U))))))
    return v3;
  return v3 - (unsigned long)(v3 != 0);
}
