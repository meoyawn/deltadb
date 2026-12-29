// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::local_settings::stop
// Address: 0x101e55f40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app14local_settings4stop(mut a0: u64) // return-dupe x2
{
  let mut v1: [u8; 8]; // stack - 0x2e0
  let mut v2: [u8; 480]; // stack - 0x2c0
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: i64; // stack - 0x2d8 | x0
  let mut v5: u64; // stack - 0xe0
  let mut v6: u64; // stack - 0xd8
  let mut v7: u64; // d0 | ram 0x106fe71c0 | stack - 0xd0
  let mut v8: u64; // q0 | ram 0x106fe71c8 | stack - 0xc8
  let mut v9: u64; // stack - 0xb0
  let mut v10: u64; // stack - 0x98
  let mut v11: u64; // stack - 0x80
  let mut v12: u64; // stack - 0x70
  let mut v13: u64; // stack - 0x68
  let mut v14: u64; // stack - 0x58
  let mut v15: u32; // s0 | stack - 0x50
  let mut v16: u16; // stack - 0x4c
  let mut v17: u8; // stack - 0x4a
  let mut v18: u8; // stack - 0x48
  
  __RNvXsj_Cse8sEpx4w0MC_14delta_settingsNtB5_16PortableSettingsNtNtCs8Mbv00yxnRz_4core7default7Default7default(v2);
  v5 = 0;
  v6 = 8;
  v7 = dat_106fe71c0;
  v8 = dat_106fe71c8;
  v9 = 0xffffffffffffffff;
  v10 = 0xffffffffffffffff;
  v11 = 0;
  v14 = 0;
  v12 = 0;
  v13 = 0;
  v15 = dat_107397d18 as u32;
  v16 = 0x101;
  v17 = 0;
  v18 = 0xff;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document14begin_settings(v1,v2,a0);
  if v4 == -1 {
    return;
  }
  v3 = *((v4 + 8) as *mut i64);
  *((v4 + 8) as *mut i64) = v3 + -1;
  LORelease();
  if v3 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,0x50,8);
  return;
}
