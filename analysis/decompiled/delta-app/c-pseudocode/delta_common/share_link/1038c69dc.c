// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::share_link::decode_subthread_selector
// Address: 0x1038c69dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCs5yj3heXl1W2_12delta_common10share_link25decode_subthread_selector(unsigned long a0,unsigned long a1)
{
  unsigned int v1; // stack - 0x30
  long v2; // stack - 0x28 | x8
  unsigned long v3; // x8
  unsigned long v4; // x9
  unsigned long v5; // x10
  unsigned long v6; // x10
  unsigned short v7; // stack - 0x2c
  char v8; // stack - 0x20 | w8
  long v9; // stack - 0x18 | x8
  
  v7 = 0;
  v1 = 0;
  __RNvXs_NtNtCsfbAOClE9wf8_6base646engine15general_purposeNtB4_14GeneralPurposeNtB6_6Engine15internal_decode(&v2,(char *)0x1082688b4,a0,a1,&v1,6,a1 & 3,(a1 + 3 >> 2) * 3);
  if (((v2 != 2) || (v8 == '\xfe')) && (v9 == 6)) {
    v3 = 0;
    v4 = (unsigned long)(unsigned char)v1;
    v6 = CONCAT23(v7,SUB43(v1,1));
  }
  else {
    v4 = 0;
    v3 = 1;
    v6 = v5;
  }
  return v6 << 0x10 | v4 << 8 | v3;
}
