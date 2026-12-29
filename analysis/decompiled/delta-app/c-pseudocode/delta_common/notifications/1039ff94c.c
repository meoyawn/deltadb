// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::notifications::Notifications>::mark_thread_mentions_read
// Address: 0x1039ff94c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications25mark_thread_mentions_read(struct_16 *a0,void *a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1 [2]; // stack - 0x30
  unsigned long v2; // stack - 0x20 | x1
  unsigned long v3; // stack - 0x18 | x2
  
  if (((long *)a1)[0x11]) {
    v1[0] = 2;
    v2 = a2;
    v3 = a3;
    __RNvMs2_NtCs5yj3heXl1W2_12delta_common13notificationsNtB5_13Notifications23mark_notifications_read(a0,a1,v1);
    return;
  }
  a0->field_0x0 = 1;
  a0->field_0x8 = 0;
  return;
}
