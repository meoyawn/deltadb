// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::cloud_runner_session::CloudRunnerSession>::new
// Address: 0x1039fd7a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCs5yj3heXl1W2_12delta_common20cloud_runner_sessionNtB5_18CloudRunnerSession3new(mut a0: *mut struct_51, mut a1: *mut (), mut a2: u64, mut a3: u64)
{
  let mut v1: u64; // stack - 0x110 | x23
  let mut v2: i64; // x8
  let mut v3: *mut i64; // stack - 0x108 | x24
  let mut v4: u64; // d0 | stack - 0x100 | stack - 0x130
  let mut v5: u64; // q0 | stack - 0x128 | stack - 0xf8
  let mut v6: u64; // stack - 0x120 | stack - 0xf0 | x8
  let mut v7: [u8; 16]; // q1 | stack - 0xa0 | stack - 0xe8
  let mut v8: [u8; 16]; // q0 | stack - 0x90 | stack - 0xd8
  let mut v9: u64; // d0 | d1 | stack - 0x80 | stack - 0xc8
  let mut v10: u64; // q0 | q1 | stack - 0x78 | stack - 0xc0
  let mut v11: [u8; 16]; // q2 | stack - 0x70 | stack - 0xb8
  let mut v12: u64; // stack - 0x60 | stack - 0xa8 | x8
  let mut v13: [u8; 16]; // d1 | q1 | stack - 0xa0 | stack - 0xe8
  let mut v14: [u8; 16]; // d0 | q0 | stack - 0x90 | stack - 0xd8
  let mut v15: u64; // d0 | d1 | stack - 0x80 | stack - 0xc8
  let mut v16: u64; // q0 | q1 | stack - 0x78 | stack - 0xc0
  let mut v17: [u8; 16]; // d1 | q1 | q2 | stack - 0x70 | stack - 0xb8
  let mut v18: u64; // stack - 0x60 | stack - 0xa8 | x8
  
  __RNvMs2_NtCselsIFnXOfRf_12delta_remote14runner_sessionNtB5_13RunnerSession3new(&mut v1);
  v15 = v9;
  v16 = v10;
  v17._0_16_ = v11._0_16_;
  v18 = v12;
  v13._0_16_ = v7._0_16_;
  v14._0_16_ = v8._0_16_;
  v2 = *v3;
  *v3 = v2 + 1;
  if v2 != -1 {
    v17._0_8_ = SUB168(v11._0_16_,0);
    v17._8_8_ = SUB168(v11._0_16_,8);
    (*a0).field_0x50 = v9;
    (*a0).field_0x58 = v10;
    (*a0).field_0x60 = v17._0_8_;
    (*a0).field_0x68 = v17._8_8_;
    (*a0).field_0x70 = v12;
    v13._0_8_ = SUB168(v7._0_16_,0);
    v13._8_8_ = SUB168(v7._0_16_,8);
    v14._0_8_ = SUB168(v8._0_16_,0);
    v14._8_8_ = SUB168(v8._0_16_,8);
    (*a0).field_0x30 = v13._0_8_;
    (*a0).field_0x38 = v13._8_8_;
    (*a0).field_0x40 = v14._0_8_;
    (*a0).field_0x48 = v14._8_8_;
    memcpy(&mut (*a0).field_0x1f8[8],a1,0x1420);
    (*a0).field_0x0 = 0;
    (*a0).field_0x8 = 0;
    (*a0).field_0x1620 = a2;
    (*a0).field_0x1628 = a3;
    (*a0).field_0x20 = 3;
    (*a0).field_0x28 = 0;
    (*a0).field_0x1f0 = v3;
    (*a0).field_0x1630 = v1;
    (*a0).field_0x1638 = v3;
    (*a0).field_0x1640 = v4;
    (*a0).field_0x1648 = v5;
    (*a0).field_0x1650 = v6;
    (*a0).field_0x1658 = 0;
    return;
  }
  (*(SoftwareBreakpoint(1,0x1039fd898) as *mut *const ()))(); // jump-as-call
  return;
}
