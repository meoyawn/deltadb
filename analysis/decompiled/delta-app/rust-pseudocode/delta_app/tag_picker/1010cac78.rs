// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::tag_picker::render_thread_tags_tooltip
// Address: 0x1010cac78; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app10tag_picker26render_thread_tags_tooltip(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x1ad0 | x9
  let mut v2: i64; // stack - 0x1ac8 | stack - 0x1ad0 | x8 | x9
  let mut v3: [u8; 32]; // stack - 0x1070
  let mut v4: [u8; 1344]; // stack - 0xb40
  let mut v5: [u8; 24]; // stack - 0x5a0
  let mut v6: [u8; 1224]; // stack - 0x15a0
  let mut v7: [u8; 104]; // stack - 0xba8
  let mut v8: [u8; 1016]; // stack - 0x580
  let mut v9: [u8; 104]; // stack - 0xb8
  let mut v10: [u8; 104]; // stack - 0x10d8
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: i64; // stack - 0x1ac8 | x8
  let mut v13: i64; // stack - 0x1ac0 | stack - 0x1ad0 | x10 | x9
  let mut v14: i64; // stack - 0x1ab8 | x10
  let mut v15: u64; // stack - 0x1ab0 | x0 | x21
  let mut v16: u64; // stack - 0x1aa8 | x1 | x22
  let mut v17: u64; // stack - 0x1aa0 | x2 | x20
  let mut v18: u64; // stack - 0x1050
  let mut v19: i64; // stack - 0xc78 | x8
  let mut v20: u32; // stack - 0x600
  let mut v21: u32; // stack - 0x5c0
  let mut v22: u8; // stack - 0x588
  let mut v23: i64; // stack - 0x188 | x8
  
  v18 = 0;
  v2 = 0;
  v11 = __RNvMs1_NtCsf6Ugp14WWaS_9delta_app11thread_tagsNtB5_16StoredThreadTags18tag_ids_for_thread();
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v3,0x10957cfe0);
  *((v19 + 0x1b8) as *mut u64) = 0x3e80000000000001;
  *((v19 + 0x1c0) as *mut u64) = 0x3e80000000000001;
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v4);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,_Thread_TagsSkillsagentsagent_skillscapabilitiescustom_instructionsglobalinstructionsslash_commands_,0xb);
  v22 = 0;
  v20 = 2;
  v21 = 0xe;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v6,v4,0x1095112a8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v7,v6);
  memcpy(v6,v3,0x530);
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v8,0x10957cff8);
  *((v23 + 0x1b8) as *mut u64) = 0x3e00000000000001;
  *((v23 + 0x1c0) as *mut u64) = 0x3e00000000000001;
  __RNvMs1_NtCsf6Ugp14WWaS_9delta_app11thread_tagsNtB5_16StoredThreadTags4tags(&mut v2,a1);
  v1 = v2;
  v14 = v12 + v13 * 0x18;
  v2 = v12;
  v13 = v1;
  v15 = SUB168(v11,0);
  v16 = SUB168(v11,8);
  v17 = a3;
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_IB3b_INtNtB3f_6filter6FilterINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterTNtNtCsf6Ugp14WWaS_9delta_app11thread_tags5TagIdRNtB50_9StoredTagEENCNvNtCs8hsSsqM5tuH_9delta_app10tag_picker26render_thread_tags_tooltip0ENCB64_s_0ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB7s_B3H_E0ENvMBM_BJ_3newEEB68_(v9,&mut v2);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(&mut v2,v8);
  __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecAINtCsdagJSNPDADy_9stacksafe9StackSafeNtNtCsknDSj2gI8Pz_4gpui7element10AnyElementEj2_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2d_8adapters3map3MapIB3b_INtNtB2f_6option8IntoIterB1k_ENCINvYNtNtNtB1o_8elements3div3DivNtB1m_13ParentElement8childrenB1k_INtB3K_6OptionB1k_EE0ENvMBM_BJ_3newEECs8hsSsqM5tuH_9delta_app(v10,&mut v2);
  memcpy(&mut v2,v6,0x530);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8hsSsqM5tuH_9delta_app(a0,&mut v2);
  return;
}
