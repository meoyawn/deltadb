// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::model_selector::default_model_key
// Address: 0x10293a49c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector17default_model_key(mut a0: *mut i64, mut a1: u64, mut a2: *mut (), mut a3: *mut u32, mut a4: i64)
{
  let mut v1: i64; // d0 | stack - 0x60 | x8
  let mut v2: i64; // stack - 0x40 | x8
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: i64; // q0 | stack - 0x58
  let mut v5: i64; // d1 | stack - 0x50
  let mut v6: i64; // q1 | stack - 0x48
  let mut v7: i64; // stack - 0x38 | x9
  
  (**((a2 as i64 + 0x80) as *mut *mut *const ()))(&mut v1,a1,a4);
  if v1 != 0 {
    *a0 = v1;
    a0[1] = v4;
    a0[2] = v5;
    a0[3] = v6;
    return;
  }
  v3 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a4 + 0x28,*a3,a3[1]);
  if (SUB168(v3,0) != 0 && ((**((SUB168(v3,8) + 0x18) as *mut *mut *const ()))(&mut v2), v7 == -0x4bf75b26fbd50ca1 && v2 == 0x7e7e69e1564a67fc)) {
    __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13default_model(a0,SUB168(v3,0),a4);
    return;
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readtext_input::TextInputthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,4,_delta_common::model_registry::LanguageModelRegistrythread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenu_,0x33,0x10964ae60); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
