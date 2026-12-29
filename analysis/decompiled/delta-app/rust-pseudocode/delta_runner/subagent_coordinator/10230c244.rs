// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::subagent_coordinator::SubagentExecutionCoordinator>::new
// Address: 0x10230c244; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator3new(mut a0: u64, mut a1: u64)
{
  let mut v1: u64; // d0 | ram 0x10961dd38
  let mut v2: u64; // q0 | ram 0x10961dd40
  let mut v3: u64; // d1 | ram 0x10961dd48
  let mut v4: u64; // q1 | ram 0x10961dd50
  let mut v5: *mut struct_12; // x0 | x21
  let mut v6: i64; // x0
  let mut v7: i64; // x1
  let mut v8: *mut u64; // x22 | x8
  let mut v9: [u8; 16]; // x1:x0
  
  v5 = (*dat_1099fcff8)() as *mut struct_12;
  if (*v5).field_0x10 != 0x1 { // branch-flip
    v9 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v7 = SUB168(v9,8);
    v6 = SUB168(v9,0);
    (*v5).field_0x8 = v7;
    (*v5).field_0x10 = 1;
  }
  else {
    v6 = (*v5).field_0x0;
    v7 = (*v5).field_0x8;
  }
  (*v5).field_0x0 = v6 + 4;
  v8[0x22] = a0;
  v8[0x23] = a1;
  v4 = dat_10961dd50;
  v3 = dat_10961dd48;
  v2 = dat_10961dd40;
  v1 = dat_10961dd38;
  v8[10] = dat_10961dd38;
  v8[0xb] = v2;
  v8[0xc] = v3;
  v8[0xd] = v4;
  v8[0xe] = v6;
  v8[0xf] = v7;
  *v8 = 0;
  v8[1] = 8;
  v8[2] = 0;
  v8[3] = 0;
  v8[0x10] = v1;
  v8[0x11] = v2;
  v8[0x12] = v3;
  v8[0x13] = v4;
  v8[0x14] = v6 + 1;
  v8[0x15] = v7;
  v8[0x16] = v1;
  v8[0x17] = v2;
  v8[0x18] = v3;
  v8[0x19] = v4;
  v8[0x1a] = v6 + 2;
  v8[0x1b] = v7;
  v8[0x1c] = v1;
  v8[0x1d] = v2;
  v8[0x1e] = v3;
  v8[0x1f] = v4;
  v8[0x20] = v6 + 3;
  v8[0x21] = v7;
  *(&mut v8[5] as *mut u8) = 2;
  v8[0x24] = 1;
  return;
}
