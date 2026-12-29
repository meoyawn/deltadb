// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::thread_turns::ThreadTurns>::cancel_generation
// Address: 0x10216c790; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns17cancel_generation(mut a0: i64, mut a1: u64)
{
  let mut v1: u64; // d0 | stack - 0x90
  let mut v2: u64; // q0 | stack - 0x88
  let mut v3: u64; // d1 | stack - 0x80
  let mut v4: u64; // q1 | stack - 0x78
  let mut v5: [u8; 16]; // q0 | stack - 0x70
  let mut v6: [u8; 16]; // q1 | stack - 0x60
  let mut v7: u64; // d0 | stack - 0x50
  let mut v8: u64; // q0 | stack - 0x48
  let mut v9: u64; // d1 | stack - 0x40
  let mut v10: u64; // q1 | stack - 0x38
  let mut v11: u64; // d0 | stack - 0x30
  let mut v12: u64; // q0 | stack - 0x28
  let mut v13: u64; // d1 | stack - 0x20
  let mut v14: u64; // q1 | stack - 0x18
  
  if *((a0 + 0x1468) as *mut i64) != 0 {
    v7 = *((a0 + 0x14c8) as *mut u64);
    v8 = *((a0 + 0x14d0) as *mut u64);
    v9 = *((a0 + 0x14d8) as *mut u64);
    v10 = *((a0 + 0x14e0) as *mut u64);
    v11 = *((a0 + 0x14e8) as *mut u64);
    v12 = *((a0 + 0x14f0) as *mut u64);
    v13 = *((a0 + 0x14f8) as *mut u64);
    v14 = *((a0 + 0x1500) as *mut u64);
    v1 = *((a0 + 0x1488) as *mut u64);
    v2 = *((a0 + 0x1490) as *mut u64);
    v3 = *((a0 + 0x1498) as *mut u64);
    v4 = *((a0 + 0x14a0) as *mut u64);
    v5._0_16_ = *((a0 + 0x14a8) as *mut [u8; 16]);
    v6._0_16_ = *((a0 + 0x14b8) as *mut [u8; 16]);
    __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v1,a1);
    return;
  }
  v1 = CONCAT71(v1._1_7_,0xff);
  __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns11cancel_turn(a0,&mut v1,a1);
  return;
}
