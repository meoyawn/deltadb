// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::notifications::Notifications>::mark_thread_mentions_read
// Address: 0x1039ff94c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications25mark_thread_mentions_read(mut a0: *mut struct_16, mut a1: *mut (), mut a2: u64, mut a3: u64)
{
  let mut v1: [u64; 2]; // stack - 0x30
  let mut v2: u64; // stack - 0x20 | x1
  let mut v3: u64; // stack - 0x18 | x2
  
  if *((a1 as i64 + 0x88) as *mut i64) != 0 {
    v1[0] = 2;
    v2 = a2;
    v3 = a3;
    __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications23mark_notifications_read(a0,a1,v1);
    return;
  }
  (*a0).field_0x0 = 1;
  (*a0).field_0x8 = 0;
  return;
}
