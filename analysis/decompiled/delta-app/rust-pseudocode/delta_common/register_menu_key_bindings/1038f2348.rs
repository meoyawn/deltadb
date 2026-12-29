// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::register_menu_key_bindings
// Address: 0x1038f2348; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs5yj3heXl1W2_12delta_common26register_menu_key_bindings(mut a0: *mut ())
{
  let mut v1: u64; // x8
  let mut v2: [u64; 22]; // stack - 0x660
  let mut v3: [u8; 176]; // stack - 0x5b0
  let mut v4: [u8; 176]; // stack - 0x500
  let mut v5: [u8; 176]; // stack - 0x450
  let mut v6: [u8; 176]; // stack - 0x3a0
  let mut v7: [u8; 176]; // stack - 0x2f0
  let mut v8: [u8; 176]; // stack - 0x240
  let mut v9: [u8; 176]; // stack - 0x190
  let mut v10: [u8; 176]; // stack - 0xe0
  let mut v11: u64; // x8
  let mut v12: u64; // x9
  let mut v13: i64; // x20
  
  v2[0] = 0;
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v2,0x1082910c3,2,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v3,0x1082910c5,6,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v4,0x1082910cb,6,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v5,_downhomecapacity_overflowcalled__Result::unwrap____on_an__Err__valueassertion_failed__new_cap____lenassertion_failed__index___lenlayoutassertion_failed__match_track_edge_idx___n____LeftOrRight::Left_idx_____idx____old_left_len__n____LeftOrRight::Right_idx_____idx____right_len__n_assertion_failed__new_left_len____CAPACITYassertion_failed__edge_height____self_node_height___1assertion_failed__self_height___0assertion_failed__src_len______dst_len__assertion_failed__old_right_len___count____CAPACITYassertion_failed__old_left_len____countinternal_error__entered_unreachable_codeassertion_failed__old_left_len___count____CAPACITYassertion_failed__old_right_len____countinternal_error__entered_unreachable_code__empty_internal_nodeassertion_failed__edge_height____self_height___1_,4,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v6,0x1082910d1,6,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v7,0x1082910d7,6,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu11SelectChildECs5yj3heXl1W2_12delta_common(v8,0x1082910dd,5,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu7ConfirmECs5yj3heXl1W2_12delta_common(v9,0x1082910e2,5,_menuhost_,4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu6CancelECs5yj3heXl1W2_12delta_common(v10,0x1082910e7,6,_menuhost_,4);
  v13 = *((a0 as i64 + 0x310) as *mut i64);
  if *((v13 + 0x10) as *mut i64) == 0 {
    *((v13 + 0x10) as *mut u64) = 0xffffffffffffffff;
    __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj9_ECs5yj3heXl1W2_12delta_common(v13 + 0x18,v2);
    *((v13 + 0x10) as *mut i64) = *((v13 + 0x10) as *mut i64) + 1;
    v11 = *((a0 as i64 + 0x98) as *mut u64);
    v12 = *((a0 as i64 + 0xb0) as *mut u64);
    if v12 == v11 {
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_((a0 as i64 + 0x98) as *mut u64);
      v12 = *((a0 as i64 + 0xb0) as *mut u64);
      v11 = *((a0 as i64 + 0x98) as *mut u64);
    }
    *((a0 as i64 + 0xb0) as *mut u64) = v12 + 1;
    v12 = *((a0 as i64 + 0xa8) as *mut i64) + v12;
    v1 = 0;
    if v11 <= v12 {
      v1 = v11;
    }
    *((*((a0 as i64 + 0xa0) as *mut i64) + (v12 - v1) * 0x40) as *mut u32) = 2;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10975cbf0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
