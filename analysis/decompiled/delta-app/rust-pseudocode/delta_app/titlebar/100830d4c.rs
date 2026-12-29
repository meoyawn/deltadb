// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::titlebar::TitlebarSegment>::new::<&str>
// Address: 0x100830d4c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs4_NtCs8hsSsqM5tuH_9delta_app8titlebarNtB6_15TitlebarSegment3newReEB8_(mut a0: *mut (), mut a1: u64, mut a2: u64)
{
  let mut v1: u64; // d0 | stack - 0xae0
  let mut v2: u64; // d0 | stack - 0xab8
  let mut v3: [u8; 888]; // stack - 0x560
  let mut v4: u64; // d0 | stack - 0x1e8 | stack - 0xab8 | w8
  let mut v5: [u8; 1016]; // stack - 0xa90
  let mut v6: [u8; 304]; // stack - 0x690
  let mut v7: u8; // stack - 0xad8
  let mut v8: [u8; 7]; // stack - 0xad7
  let mut v9: u64; // d1 | stack - 0xad0 | x0
  let mut v10: u64; // q1 | stack - 0xac8 | x1
  let mut v11: u64; // stack - 0xac0 | x8
  let mut v12: u64; // q0 | stack - 0xab0
  let mut v13: u64; // d1 | stack - 0xaa8
  let mut v14: u64; // q1 | stack - 0xaa0
  let mut v15: u64; // stack - 0xa98 | x8
  let mut v16: i64; // stack - 0x698 | x21
  let mut v17: u64; // q0 | stack - 0x1e0 | stack - 0xab0
  let mut v18: u64; // d1 | stack - 0x1d8 | stack - 0xaa8
  let mut v19: u64; // q1 | stack - 0x1d0 | stack - 0xaa0
  let mut v20: u64; // stack - 0x1c8 | stack - 0xa98 | x8
  
  v7 = 0x18;
  v1 = 2;
  v9 = a1;
  v10 = a2;
  __RNvXs3p_NtCsknDSj2gI8Pz_4gpui6windowNtB6_9ElementIdNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,&mut v1);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v3,0x1095062a0);
  if v4 as u8 != 0xff {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8hsSsqM5tuH_9delta_app(&mut v4);
  }
  v4 = v2;
  v17 = v12;
  v18 = v13;
  v19 = v14;
  v20 = v15;
  memcpy(a0,v3,0x530);
  *((a0 as i64 + 0x530) as *mut u16) = 1;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v5,0x109536a38);
  *((v16 + 0xf0) as *mut u64) = 0x3f80000000000001;
  *((v16 + 0xf8) as *mut u64) = 0x3f80000000000001;
  *((v16 + 0x238) as *mut u64) = 2;
  memcpy((a0 as i64 + 0x538) as *mut (),v5,0x3f8);
  memcpy((a0 as i64 + 0x938) as *mut (),v6,0x130);
  *((v16 + 0x1f0) as *mut u64) = dat_1073976e0;
  *((v16 + 0x1f8) as *mut u64) = dat_1073976e8;
  *((v16 + 0x120) as *mut u64) = 0x3f80000000000000;
  *((a0 as i64 + 0xa68) as *mut u64) = v1;
  *((a0 as i64 + 0xa70) as *mut u64) = CONCAT71(v8,v7);
  *((a0 as i64 + 0xa78) as *mut u64) = v9;
  *((a0 as i64 + 0xa80) as *mut u64) = v10;
  *((a0 as i64 + 0xa88) as *mut u64) = v11;
  *((a0 as i64 + 0x930) as *mut i64) = v16;
  *((a0 as i64 + 0xa90) as *mut u32) = 1;
  return;
}
