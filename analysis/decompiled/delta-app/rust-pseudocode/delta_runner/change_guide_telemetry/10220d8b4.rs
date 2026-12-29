// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::change_guide_telemetry::ChangeGuideAttempt>::new
// Address: 0x10220d8b4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs9gzNNEMJy83_12delta_runner22change_guide_telemetryNtB2_18ChangeGuideAttempt3new(mut a0: *mut struct_71, mut a1: *mut u64, mut a2: *mut u64, mut a3: *mut u64, mut a4: *mut u64, mut a5: u8, mut a6: u8)
{
  let mut v1: u64; // q0 | x8
  let mut v2: u64; // q0
  let mut v3: [u8; 12]; // w1:x0
  
  v3 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v1 = a1[1];
  (*a0).field_0x0 = *a1;
  (*a0).field_0x8 = v1;
  (*a0).field_0x10 = a1[2];
  v1 = a2[1];
  (*a0).field_0x58 = *a2;
  (*a0).field_0x60 = v1;
  (*a0).field_0x68 = a2[2];
  v1 = a3[1];
  (*a0).field_0x18 = *a3;
  (*a0).field_0x20 = v1;
  (*a0).field_0x28 = a3[2];
  v1 = a4[2];
  v2 = a4[1];
  (*a0).field_0x30 = *a4;
  (*a0).field_0x38 = v2;
  (*a0).field_0xa0 = a5;
  (*a0).field_0xa1 = a6;
  (*a0).field_0x40 = v1;
  (*a0).field_0x48 = SUB128(v3,0);
  (*a0).field_0x50 = SUB124(v3,8);
  (*a0).field_0xa2 = 0;
  (*a0).field_0x70 = 0;
  (*a0).field_0x78 = 0;
  (*a0).field_0x80 = 0;
  (*a0).field_0x88 = 0;
  (*a0).field_0x90 = 0;
  (*a0).field_0x98 = 0;
  return;
}
