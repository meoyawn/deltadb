// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::branch_picker_item::render_branch_picker_item::<(&str, usize)>
// Address: 0x1002f7d18; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs5yj3heXl1W2_12delta_common18branch_picker_item25render_branch_picker_itemTRejEECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: *mut u64, mut a2: u64, mut a3: u64, mut a4: i32, mut a5: u8, mut a6: u64)
{
  let mut v1: [u64; 4]; // stack - 0x11e0
  let mut v2: [u8; 16]; // stack - 0x1070
  let mut v3: [u8; 1016]; // stack - 0xb40
  let mut v4: [u8; 32]; // stack - 0x610
  let mut v5: [u8; 32]; // stack - 0x80
  let mut v6: [u8; 104]; // stack - 0x678
  let mut v7: [u8; 104]; // stack - 0xba8
  let mut v8: [u8; 1016]; // stack - 0x5b0
  let mut v9: [u8; 104]; // stack - 0xe8
  let mut v10: u64; // stack - 0x10c0
  let mut v11: u32; // stack - 0x11c0
  let mut v12: u8; // stack - 0x11b8
  let mut v13: u64; // stack - 0x11b0 | x10
  let mut v14: u8; // stack - 0x11a8
  let mut v15: u64; // stack - 0x11a0 | x8
  let mut v16: u64; // stack - 0x1198 | x9
  let mut v17: u8; // stack - 0x1190
  let mut v18: u8; // stack - 0x1178
  let mut v19: u8; // stack - 0x1160
  let mut v20: u64; // stack - 0x1148
  let mut v21: u64; // stack - 0x1140
  let mut v22: u64; // stack - 0x1128
  let mut v23: u64; // stack - 0x1110
  let mut v24: u64; // stack - 0x1100
  let mut v25: u64; // stack - 0x10f0
  let mut v26: u64; // stack - 0x10e0
  let mut v27: u64; // stack - 0x10d0
  let mut v28: u64; // stack - 0x10b8
  let mut v29: u64; // stack - 0x10b0
  let mut v30: u64; // stack - 0x10a8
  let mut v31: u64; // stack - 0x10a0
  let mut v32: u64; // stack - 0x1098
  let mut v33: u64; // stack - 0x1090
  let mut v34: u32; // stack - 0x1088
  let mut v35: u8; // stack - 0x1084
  let mut v36: u8; // stack - 0x1083 | w4
  let mut v37: u16; // stack - 0x1082
  let mut v38: u32; // stack - 0x1080
  let mut v39: u32; // s0 | stack - 0x107c
  let mut v40: u8; // stack - 0x1078
  let mut v41: u16; // stack - 0x1077
  let mut v42: u64; // stack - 0x1060
  let mut v43: i64; // stack - 0xc78 | x8
  let mut v44: i64; // stack - 0x748 | x8
  let mut v45: u32; // stack - 0x5f0 | w9
  let mut v46: u32; // stack - 0x5c8
  let mut v47: i64; // stack - 0x1b8 | x8
  
  v42 = 0;
  v15 = *a1;
  v16 = a1[1];
  v13 = a1[2];
  v12 = 5;
  v14 = 0x18;
  v17 = 0xff;
  v35 = 0;
  v20 = 0;
  v21 = 0;
  v34 = 0x41400000;
  v1[0] = 0;
  v22 = 0;
  v23 = 0;
  v24 = 0;
  v25 = 0;
  v26 = 0;
  v27 = 0;
  v33 = 0;
  v29 = 0;
  v30 = 0;
  v31 = 0;
  v32 = 0;
  v10 = 0;
  v28 = 0;
  v38 = 0;
  v40 = 2;
  v11 = 0xffffffff;
  v18 = 0xff;
  v19 = 0xff;
  v41 = 0xff02;
  v37 = 0x101;
  v39 = dat_107397bd0 as u32;
  v36 = a5;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v2,0x10950a428);
  *((v43 + 0x1f8) as *mut u64) = 0;
  *((v43 + 0x1e8) as *mut u64) = 0x3f80000000000002;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v3,0x10950a440);
  *((v44 + 0x1b8) as *mut u64) = 0x3ec0000000000001;
  *((v44 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
  __RNvMs4_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4Icon3new(v4,a3);
  v45 = 0xe;
  if a4 != 0 {
    v45 = 1;
  }
  v46 = 0x3f600000;
  __RNvXsj_NtNtCsEUXNfmgVVH_2ui10components4iconNtB5_4IconNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v5,v4,0x1095112a8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v6,v5);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v6,a2);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v5,v3);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v7,v5);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v8,0x10950a440);
  *((v47 + 0x1c0) as *mut u64) = 0x3ec0000000000001;
  *((v47 + 0x1b0) as *mut [u8; 16]) = dat_107397520;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v9,a6);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v5,v8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v7,v5);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(v5,v2);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecANtNtCsknDSj2gI8Pz_4gpui7element10AnyElementj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB1B_7sources4once4OnceBJ_EECs8hsSsqM5tuH_9delta_app(&mut v10,v5);
  memcpy(a0,v1,0x170);
  return;
}
