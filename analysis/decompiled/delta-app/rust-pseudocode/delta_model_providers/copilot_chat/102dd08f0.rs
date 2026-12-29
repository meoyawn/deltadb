// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::copilot_chat::CopilotChatModelProvider>::new
// Address: 0x102dd08f0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCshdRJxU4jLHg_21delta_model_providers12copilot_chatNtB5_24CopilotChatModelProvider3new(mut a0: *mut struct_66, mut a1: *mut i64, mut a2: u64, mut a3: *mut i64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0x1c0
  let mut v2: [u8; 32]; // stack - 0x1e0
  let mut v3: u64; // d1 | stack - 0xa0
  let mut v4: [u8; 16]; // d1 | q0 | q1 | ram 0x107e5c7b0 | stack - 0xd8 | x0
  let mut v5: [u64; 4]; // stack - 0x80
  let mut v6: i64; // d0 | stack - 0xe0 | x25
  let mut v7: *mut [u8; 16]; // x0 | x22
  let mut v8: i64; // tmp_ldxn | x0 | x8
  let mut v9: *mut (); // x0
  let mut v10: i64; // x23
  let mut v11: i64; // stack - 0xe0 | x25
  let mut v12: *mut (); // x27
  let mut v13: u64; // q1 | ram 0x109673bb8 | stack - 0x1e8 | x28 | x8
  let mut v14: [u8; 16]; // d0 | q0 | x1:x0
  let mut v15: [u8; 16]; // x1:x0
  let mut v16: *mut (); // stack - 0x210 | x0 | x8
  let mut v17: [u8; 7]; // stack - 0x207
  let mut v18: u8; // stack - 0x200
  let mut v19: [u8; 7]; // stack - 0x1ff
  let mut v20: u8; // stack - 0x1f8
  let mut v21: [u8; 7]; // stack - 0x1f7
  let mut v22: u8; // stack - 0x1f0
  let mut v23: [u8; 7]; // stack - 0x1ef
  let mut v24: u8; // stack - 0x1e8
  let mut v25: [u8; 16]; // q2 | stack - 0x1b0
  let mut v26: u64; // d0 | q1 | stack - 0xc8
  let mut v27: u64; // d1 | stack - 0xa0 | stack - 0xc0
  let mut v28: u64; // q1 | stack - 0x98 | stack - 0xb8
  let mut v29: [u8; 16]; // q2 | stack - 0x90 | stack - 0xb0
  let mut v30: u64; // q1 | stack - 0x98
  let mut v31: [u8; 16]; // q2 | stack - 0x90
  
  v11 = *a3;
  __RNvNtCse8sEpx4w0MC_14delta_settings17settings_document13weak_settings(v1,v11);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut [u8; 16];
  if v7 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    (*(SoftwareBreakpoint(1,0x102dd0bb4) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v14._8_8_ = 1;
  v14._0_8_ = 1;
  *v7 = v14._0_16_;
  v7[1] = v1._0_16_;
  v7[2] = v25._0_16_;
  v8 = __RNvMss_Cse8sEpx4w0MC_14delta_settingsNtB5_14NativeSettings22model_provider_api_key(__RNvCse8sEpx4w0MC_14delta_settings7current(v11) + 0x1e0,_copilot_chatgpt_5_6_soloffBasetenOpenAI_returned_an_invalid_response_The_custom_provider_returned_an_invalid_response_chatgpt_comOpenAICustom_provider_is_not_configuredSettings_account_was_detachedCustom_provider_is_no_longer_configuredhttps___generativelanguage_googleapis_comGoogle_AIopenaigpt_6_astra_,0xc);
  if v8 != 0 { // branch-flip
    v10 = *((v8 + 0x10) as *mut u64);
    if v10 <= -1 {
      v13 = 0;
// label_102dd0988:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v13,v10);
      /* kuna: unstructured goto to label_102dd0994 */ panic!("kuna: unstructured goto to label_102dd0994");
    }
    if v10 != 0 { // branch-flip
      v12 = *((v8 + 8) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut ();
      if v9 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_102dd0988 */ panic!("kuna: unstructured goto to label_102dd0988");
      }
      v16 = v9;
      memcpy(v9,v12,v10);
    }
    else {
      v16 = 0x1 as *mut ();
    }
  }
  else {
// label_102dd0994:
    v10 = 0xffffffffffffffff;
  }
  *((v11 + 0x568) as *mut i64) = *((v11 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(v2,v11 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v2);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v4,v2);
  v8 = *a1;
  *a1 = v8 + 1;
  v6 = v11;
  if (0 <= v8 && (v8 = *(*v7 as *mut i64), *(*v7 as *mut i64) = v8 + 1, 0 <= v8)) {
    v5[0] = 0xffffffffffffffff;
    __RNvMs5_Cs93yGRFB9diq_12copilot_chatNtB5_11CopilotChat3new(v1,a1,a2,v7,0x109674038,v5,&mut v6);
    if v4._8_8_ != -1 {
      v8 = *((v4._8_8_ + 8) as *mut i64);
      *((v4._8_8_ + 8) as *mut i64) = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._8_8_,0x50,8);
      }
    }
    if *((v11 + 0x148) as *mut i64) != 0 { // branch-flip
      v26 = *((*((v11 + 0x140) as *mut i64) + *((v11 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v26 = 0;
    }
    v27 = v3;
    v28 = v30;
    v29._0_16_ = v31._0_16_;
    v4._0_16_ = dat_107e5c7b0;
    v6 = CONCAT44(v6._4_4_,5);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v11,&mut v6);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtCs93yGRFB9diq_12copilot_chat11CopilotChatECshdRJxU4jLHg_21delta_model_providers(&mut v6,v11 + 0x28,v2,v1);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v11);
    v14._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE7observeNtCs93yGRFB9diq_12copilot_chat11CopilotChatNCNvMs0_BV_BT_13observe_state0EBX_(a3,&mut v6);
    v15 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers12copilot_chat24CopilotChatModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMs0_BV_BT_3news0_0EBX_(a3);
    v13 = dat_109673bb8;
    v19 = ((dat_109673ba0 as u64) >> 8) as [u8; 7];
    v18 = dat_109673ba0 as u8;
    v21 = ((dat_109673ba8 as u64) >> 8) as [u8; 7];
    v20 = dat_109673ba8 as u8;
    v23 = ((dat_109673bb0 as u64) >> 8) as [u8; 7];
    v22 = dat_109673bb0 as u8;
    v24 = dat_109673bb8 as u8;
    (*a0).field_0xa0 = v6;
    (*a0).field_0xa8 = v4._0_8_;
    (*a0).field_0xb0 = v4._8_8_;
    (*a0).field_0xb8 = v26;
    (*a0).field_0x108 = v13;
    (*a0).field_0x110 = 0x10;
    *(&mut (*a0).field_0xe9[0x10] as *mut u64) = CONCAT17(v22,v21);
    *(&mut (*a0).field_0xe9[0x18] as *mut u64) = CONCAT17(v24,v23);
    (*a0).field_0x138 = 0;
    (*a0).field_0xc0 = a1;
    (*a0).field_0xc8 = a2;
    (*a0).field_0xd0 = v7;
    (*a0).field_0xd8 = 0x109674038;
    (*a0).field_0x0 = 0xffffffffffffffff;
    (*a0).field_0x58 = 0xfe;
    (*a0).field_0x40 = 0xff;
    (*a0).field_0x30 = 0xff;
    (*a0).field_0xe0 = 0;
    (*a0).field_0xe8 = 0;
    *((*a0).field_0xe9 as *mut u64) = CONCAT17(v18,v17);
    *(&mut (*a0).field_0xe9[8] as *mut u64) = CONCAT17(v20,v19);
    (*a0).field_0x118 = SUB168(v14._0_16_,0);
    (*a0).field_0x120 = SUB168(v14._0_16_,8);
    (*a0).field_0x128 = SUB168(v15,0);
    (*a0).field_0x130 = SUB168(v15,8);
    (*a0).field_0x18 = v10;
    (*a0).field_0x20 = v16;
    (*a0).field_0x28 = v10;
    return;
  }
  (*(SoftwareBreakpoint(1,0x102dd0bb4) as *mut *const ()))();
  return;
}
