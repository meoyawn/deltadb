// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::thread_turns::ThreadTurns>::cancel_generation
// Address: 0x10216c790; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns17cancel_generation(long a0,unsigned long a1)
{
  unsigned long v1; // d0 | stack - 0x90
  unsigned long v2; // q0 | stack - 0x88
  unsigned long v3; // d1 | stack - 0x80
  unsigned long v4; // q1 | stack - 0x78
  char v5 [16]; // q0 | stack - 0x70
  char v6 [16]; // q1 | stack - 0x60
  unsigned long v7; // d0 | stack - 0x50
  unsigned long v8; // q0 | stack - 0x48
  unsigned long v9; // d1 | stack - 0x40
  unsigned long v10; // q1 | stack - 0x38
  unsigned long v11; // d0 | stack - 0x30
  unsigned long v12; // q0 | stack - 0x28
  unsigned long v13; // d1 | stack - 0x20
  unsigned long v14; // q1 | stack - 0x18
  
  if (*(long *)(a0 + 0x1468)) {
    v7 = *(unsigned long *)(a0 + 0x14c8);
    v8 = *(unsigned long *)(a0 + 0x14d0);
    v9 = *(unsigned long *)(a0 + 0x14d8);
    v10 = *(unsigned long *)(a0 + 0x14e0);
    v11 = *(unsigned long *)(a0 + 0x14e8);
    v12 = *(unsigned long *)(a0 + 0x14f0);
    v13 = *(unsigned long *)(a0 + 0x14f8);
    v14 = *(unsigned long *)(a0 + 0x1500);
    v1 = *(unsigned long *)(a0 + 0x1488);
    v2 = *(unsigned long *)(a0 + 0x1490);
    v3 = *(unsigned long *)(a0 + 0x1498);
    v4 = *(unsigned long *)(a0 + 0x14a0);
    *(unsigned __int128 *)v5 = *(char (*)[16])(a0 + 0x14a8);
    *(unsigned __int128 *)v6 = *(char (*)[16])(a0 + 0x14b8);
    __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&v1,a1);
    return;
  }
  v1 = CONCAT71(SUB87(v1,1),0xff);
  __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&v1,a1);
  return;
}
