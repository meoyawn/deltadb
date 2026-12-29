// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_model_providers::anthropic::AnthropicModelProvider>::new
// Address: 0x102d71680; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB2_22AnthropicModelProvider3new(mut a0: *mut (), mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: i64; // stack - 0x158 | x24
  let mut v2: i64; // stack - 0x150 | x25
  let mut v3: [u8; 16]; // q1 | stack - 0x70 | stack - 0x77 | stack - 0xb7
  let mut v4: [u8; 15]; // stack - 0x60 | stack - 0x67 | stack - 0xa7
  let mut v5: u64; // stack - 0x1a8
  let mut v6: *mut struct_3; // x0
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: u64; // stack - 0x1a0 | x0
  let mut v9: u64; // stack - 0x190
  let mut v10: u64; // stack - 0x188
  let mut v11: u64; // stack - 0x180
  let mut v12: u64; // d0 | ram 0x10966b5b8 | stack - 0x178
  let mut v13: u64; // q0 | ram 0x10966b5c0 | stack - 0x170
  let mut v14: u64; // d1 | ram 0x10966b5c8 | stack - 0x168
  let mut v15: u64; // q1 | ram 0x10966b5d0 | stack - 0x160
  let mut v16: i64; // stack - 0x158 | x24
  let mut v17: i64; // stack - 0x150 | x25
  let mut v18: *mut u8; // stack - 0x148
  let mut v19: u64; // stack - 0x140
  let mut v20: *mut u8; // stack - 0x138
  let mut v21: u64; // stack - 0x130
  let mut v22: *mut *const (); // stack - 0x128
  let mut v23: *mut *const (); // stack - 0x120
  let mut v24: *mut *const (); // stack - 0x118
  let mut v25: *mut *const (); // stack - 0x110
  let mut v26: u32; // stack - 0x108
  let mut v27: u64; // stack - 0xe8
  let mut v28: u64; // stack - 0xd8
  let mut v29: u64; // stack - 0xd0 | x0 | x22
  let mut v30: u64; // stack - 0xc8 | x1 | x21
  let mut v31: u64; // stack - 0xc0
  let mut v32: u8; // stack - 0xb8
  let mut v33: u8; // stack - 0x58 | stack - 0x98
  let mut v34: [u8; 7]; // stack - 0x57 | stack - 0x97
  let mut v35: u64; // stack - 0x90
  let mut v36: u64; // stack - 0x88 | x0
  let mut v37: u64; // stack - 0x80 | x1
  let mut v38: [u8; 7]; // stack - 0x77
  let mut v39: [u8; 9]; // stack - 0x70
  let mut v40: [u8; 7]; // stack - 0x67
  let mut v41: u64; // stack - 0x60
  let mut v42: u8; // stack - 0x58
  let mut v43: [u8; 7]; // stack - 0x57
  
  v6 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCshdRJxU4jLHg_21delta_model_providers(0) as *mut struct_3;
  if v6 != core::ptr::null_mut__ {
    v1 = (*v6).field_0x0;
    v2 = (*v6).field_0x8;
    (*v6).field_0x0 = v1 + 1;
    v8 = __RNvCshdRJxU4jLHg_21delta_model_providers16empty_model_list();
    v12 = dat_10966b5b8;
    v13 = dat_10966b5c0;
    v14 = dat_10966b5c8;
    v15 = dat_10966b5d0;
    v40 = SUB167(dat_10966cdc0,9);
    v39 = SUB169(dat_10966cdc0,0);
    v18 = _Anthropic_model_cataloganthropicinternal_error__entered_unreachable_code__a_rendezvous_task_was_polled_after_its_receiver_was_consumedinternal_error__entered_unreachable_code__a_rendezvous_task_was_detached_after_its_receiver_was_consumedArc_counter_overflow_;
    v19 = 0x17;
    v20 = _anthropicinternal_error__entered_unreachable_code__a_rendezvous_task_was_polled_after_its_receiver_was_consumedinternal_error__entered_unreachable_code__a_rendezvous_task_was_detached_after_its_receiver_was_consumedArc_counter_overflow_;
    v21 = 9;
    v22 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB7_22AnthropicModelProvider31new_with_catalog_fetch_executor0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTQBU_EE9call_onceB9_;
    v23 = __RNvMs_NtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB4_22AnthropicModelProvider19fetch_model_catalog;
    v24 = __RNvYNCNvMNtCshdRJxU4jLHg_21delta_model_providers9anthropicNtB7_22AnthropicModelProvider31new_with_catalog_fetch_executors_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRNtCs7j3tK6xlNDT_9anthropic5ModelEE9call_onceB9_;
    v25 = __RNvNtCshdRJxU4jLHg_21delta_model_providers9anthropic20anthropic_model_list;
    v26 = 0;
    v9 = 0;
    v10 = 8;
    v11 = 0;
    v5 = 0;
    v27 = 0;
    v28 = 0;
    v43 = SUB167(dat_10966cdd0,9);
    v42 = SUB161(dat_10966cdd0,8);
    v41 = SUB168(dat_10966cdd0,0);
    v16 = v1;
    v17 = v2;
    v7 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtNtCshdRJxU4jLHg_21delta_model_providers9anthropic22AnthropicModelProviderE14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvMBV_BT_31new_with_catalog_fetch_executors0_0EBX_(a3);
    v37 = SUB168(v7,8);
    v36 = SUB168(v7,0);
    v3._7_9_ = v39;
    v3._0_7_ = v38;
    v4._7_8_ = v41;
    v4._0_7_ = v40;
    v31 = 0;
    v32 = 0;
    v34 = v43;
    v33 = v42;
    v35 = 0x10;
    v29 = a1;
    v30 = a2;
    __RNvMNtCshdRJxU4jLHg_21delta_model_providers13model_catalogINtB2_12ModelCatalogNtNtB4_9anthropic22AnthropicModelProviderNtCs7j3tK6xlNDT_9anthropic5ModelE20refresh_settings_keyB4_(&mut v5,a3);
    memcpy(a0,&mut v5,0x130);
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10966d758); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
