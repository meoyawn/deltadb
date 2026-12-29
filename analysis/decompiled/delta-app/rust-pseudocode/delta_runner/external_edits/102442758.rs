// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::external_edits::ExternalEditsReporter>::new
// Address: 0x102442758; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs9gzNNEMJy83_12delta_runner14external_editsNtB2_21ExternalEditsReporter3new(mut a0: *mut (), mut a1: *mut (), mut a2: u64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x58 | stack - 0x60 | stack - 0xb8
  let mut v2: [u8; 16]; // q1 | stack - 0x48 | stack - 0x50 | stack - 0xa8
  let mut v3: [u8; 1208]; // stack - 0x14f8
  let mut v4: u64; // stack - 0x1040
  let mut v5: u64; // d0 | stack - 0x80 | stack - 0xd8
  let mut v6: u64; // q0 | stack - 0x78 | stack - 0xd0
  let mut v7: u64; // d1 | stack - 0x70 | stack - 0xc8
  let mut v8: u64; // q1 | stack - 0x68 | stack - 0xc0
  let mut v9: u8; // stack - 0x98
  let mut v10: u64; // stack - 0x90 | x1 | x19
  let mut v11: u64; // stack - 0x88
  let mut v12: u64; // d0 | ram 0x109625290 | stack - 0x80
  let mut v13: u64; // q0 | ram 0x109625298 | stack - 0x78
  let mut v14: u64; // d1 | ram 0x1096252a0 | stack - 0x70
  let mut v15: u64; // q1 | ram 0x1096252a8 | stack - 0x68
  let mut v16: u64; // d0 | ram 0x109625290 | stack - 0x60
  let mut v17: u64; // q0 | ram 0x109625298 | stack - 0x58
  let mut v18: u64; // d1 | ram 0x1096252a0 | stack - 0x50
  let mut v19: u64; // q1 | ram 0x1096252a8 | stack - 0x48
  
  v4 = 0;
  v12 = dat_109625290;
  v13 = dat_109625298;
  v14 = dat_1096252a0;
  v15 = dat_1096252a8;
  v16 = dat_109625290;
  v17 = dat_109625298;
  v18 = dat_1096252a0;
  v19 = dat_1096252a8;
  memcpy(v3,a1,0x1420);
  v5 = v12;
  v6 = v13;
  v7 = v14;
  v8 = v15;
  v1._8_8_ = v17;
  v1._0_8_ = v16;
  v2._8_8_ = v19;
  v2._0_8_ = v18;
  v9 = 0;
  v11 = 0;
  v10 = a2;
  __RNvMNtCs9gzNNEMJy83_12delta_runner14external_editsNtB2_21ExternalEditsReporter28seed_external_edit_fallbacks(v3);
  memcpy(a0,v3,0x1478);
  return;
}
