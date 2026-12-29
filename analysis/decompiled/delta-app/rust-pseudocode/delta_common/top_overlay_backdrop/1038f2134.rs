// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::top_overlay_backdrop
// Address: 0x1038f2134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs5yj3heXl1W2_12delta_common20top_overlay_backdrop(mut a0: *mut ())
{
  let mut v1: u64; // d0 | stack - 0x570
  let mut v2: u64; // d0 | ram 0x107397700 | stack - 0x560
  let mut v3: [u8; 191]; // stack - 0x160
  let mut v4: u64; // q0 | stack - 0x568
  let mut v5: u64; // q0 | ram 0x107397708 | stack - 0x558
  let mut v6: i64; // stack - 0x168 | x21
  let mut v7: u8; // stack - 0xa1
  
  v1 = 0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(&mut v2,0x109751660);
  v7 = 1;
  *((v6 + 0x275) as *mut u8) = 1;
  *((v6 + 0x1c8) as *mut u64) = 0;
  *((v6 + 0x1d0) as *mut u64) = 0;
  *((v6 + 0x1d8) as *mut u64) = 0;
  *((v6 + 0x1e0) as *mut u64) = 0;
  *((v6 + 0x27c) as *mut u8) = 4;
  *((v6 + 0x279) as *mut u8) = 2;
  *((v6 + 0x198) as *mut u64) = 0x40f0000000000001;
  memcpy(a0,&mut v2,0x3f8);
  memcpy((a0 as i64 + 0x400) as *mut (),v3,0x130);
  v2 = dat_107397700;
  v5 = dat_107397708;
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(&mut v1,&mut v2);
  *((v6 + 0x150) as *mut u64) = 0;
  *((v6 + 0x158) as *mut u64) = v1;
  *((v6 + 0x160) as *mut u64) = v4;
  *((v6 + 0x168) as *mut u64) = 0;
  *((v6 + 0x170) as *mut u64) = 0;
  *((v6 + 0x178) as *mut u64) = 0;
  *((v6 + 0x180) as *mut u64) = 0;
  *((v6 + 0x188) as *mut u64) = 0;
  *((v6 + 400) as *mut u64) = 0;
  *((a0 as i64 + 0x3f8) as *mut i64) = v6;
  return;
}
