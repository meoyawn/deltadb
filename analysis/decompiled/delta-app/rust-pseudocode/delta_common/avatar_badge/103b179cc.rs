// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::avatar_badge::render_avatar_badge
// Address: 0x103b179cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common12avatar_badge19render_avatar_badge(mut a0: *mut (), mut a1: f32, mut a2: f32, mut a3: *mut (), mut a4: *mut struct_16, mut a5: *mut [u8; 16], mut a6: *mut [u8; 16])
{
  let mut v1: f32; // tmp
  let mut v2: [u64; 152]; // stack - 0x1530
  let mut v3: [u8; 1016]; // stack - 0xad0
  let mut v4: [u8; 1016]; // stack - 0x1000
  let mut v5: [u8; 200]; // stack - 0xc00
  let mut v6: [u8; 200]; // stack - 0x6d0
  let mut v7: [u8; 104]; // stack - 0xb38
  let mut v8: [u8; 1016]; // stack - 0x5a0
  let mut v9: [u8; 304]; // stack - 0x1a0
  let mut v10: [u8; 104]; // stack - 0x608
  let mut v11: i64; // x26 | x8
  let mut v12: u64; // q0
  let mut v13: i32; // s9 | w8
  let mut v14: u64; // stack - 0x1070
  let mut v15: i64; // stack - 0x6d8 | stack - 0xc08 | x26
  let mut v16: i64; // stack - 0x1a8 | stack - 0x6d8 | x23 | x26
  let mut v17: i64; // stack - 0x1a8 | x23
  
  v14 = 0;
  v2[0] = 0;
  v13 = (a1 * 0.6666667) as i32;
  v1 = f32::from_bits(v13 as u32);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v3,0x109765e88);
  v11 = ((v1 * 0.875).to_bits() as u64) << 0x20;
  *((v16 + 0x1e8) as *mut i64) = v11;
  *((v16 + 0x1f0) as *mut i64) = v11;
  memcpy(v4,v3,0x3f8);
  memcpy(v5,v6,0x130);
  *((v16 + 0x27c) as *mut u8) = 4;
  *((v16 + 0x130) as *mut u64) = 0x461c3c0000000000;
  *((v16 + 0x138) as *mut u64) = 0x461c3c0000000000;
  *((v16 + 0x140) as *mut u64) = 0x461c3c0000000000;
  *((v16 + 0x148) as *mut u64) = 0x461c3c0000000000;
  *((v16 + 0x270) as *mut u16) = 0x202;
  *((v16 + 0x150) as *mut u64) = 0;
  v12 = (*a4).field_0x8;
  *((v16 + 0x158) as *mut u64) = (*a4).field_0x0;
  *((v16 + 0x160) as *mut u64) = v12;
  *((v16 + 0x168) as *mut u64) = 0;
  *((v16 + 0x170) as *mut u64) = 0;
  *((v16 + 0x178) as *mut u64) = 0;
  *((v16 + 0x180) as *mut u64) = 0;
  *((v16 + 0x188) as *mut u64) = 0;
  *((v16 + 400) as *mut u64) = 0;
  v15 = v16;
  *((a3 as i64 + 0x48) as *mut f32) = (v1 / a2) * 0.5;
  *((a3 as i64 + 0x20) as *mut u32) = 4;
  *((a3 as i64 + 0x24) as *mut [u8; 16]) = *a5;
  __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v3,a3,0x10975f0c8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v7,v3);
  memcpy(v2,v4,0x530);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v8,0x109765ea0);
  *((v17 + 0x275) as *mut u8) = 1;
  v11 = ((v1 * -0.1875).to_bits() as u64) << 0x20;
  *((v17 + 0x1d8) as *mut i64) = v11;
  memcpy(v3,v8,0x3f8);
  memcpy(v6,v9,0x130);
  *((v17 + 0x1d0) as *mut i64) = v11;
  v11 = ((v13 as u32) as u64) << 0x20;
  *((v17 + 0x1e8) as *mut i64) = v11;
  *((v17 + 0x1f0) as *mut i64) = v11;
  *((v17 + 0x27c) as *mut u8) = 4;
  *((v17 + 0x130) as *mut u64) = 0x461c3c0000000000;
  *((v17 + 0x138) as *mut u64) = 0x461c3c0000000000;
  *((v17 + 0x140) as *mut u64) = 0x461c3c0000000000;
  *((v17 + 0x148) as *mut u64) = 0x461c3c0000000000;
  *((v17 + 0x150) as *mut u64) = 0;
  *((v17 + 0x158) as *mut [u8; 16]) = *a6;
  *((v17 + 0x168) as *mut u64) = 0;
  *((v17 + 0x170) as *mut u64) = 0;
  *((v17 + 0x178) as *mut u64) = 0;
  *((v17 + 0x180) as *mut u64) = 0;
  *((v17 + 0x188) as *mut u64) = 0;
  *((v17 + 400) as *mut u64) = 0;
  v16 = v17;
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs5yj3heXl1W2_12delta_common(v4,v2);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs5yj3heXl1W2_12delta_common(v10,v4);
  memcpy(a0,v3,0x530);
  return;
}
