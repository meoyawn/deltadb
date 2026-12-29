// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::role_avatar::SubthreadVisualKind>::badge_background
// Address: 0x103960f08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs5yj3heXl1W2_12delta_common11role_avatarNtB2_19SubthreadVisualKind16badge_background(mut a0: u64, mut a1: u32, mut a2: *mut ())
{
  let mut v1: [u8; 16]; // stack - 0x60
  let mut v2: [u8; 16]; // stack - 0x50
  let mut v3: u64; // d0 | ram 0x107397700 | stack - 0x40
  let mut v4: u32; // s1 | s2 | s8 | w9
  let mut v5: u32; // s0 | s1 | s2 | s8 | w9
  let mut v6: u64; // q0 | ram 0x107397708 | stack - 0x38
  
  v4 = 0x3f0ccccd;
  if a1 & 0xfe != 0xc {
    v4 = 0x3ecccccd;
  }
  v5 = 0x3e99999a;
  if *((a2 as i64 + 0xc48) as *mut u8) == 0x1 {
    v5 = v4;
  }
  __RNvMNtCs5yj3heXl1W2_12delta_common11role_avatarNtB2_19SubthreadVisualKind11badge_color(v1);
  v3 = dat_107397700;
  v6 = dat_107397708;
  __RNvMs_NtCsknDSj2gI8Pz_4gpui5colorNtB4_4Rgba7opacity(v2,v5,&mut v3);
  __RNvMsd_NtCsknDSj2gI8Pz_4gpui5colorNtB5_4Hsla5blend(a0,v1,v2);
  return;
}
