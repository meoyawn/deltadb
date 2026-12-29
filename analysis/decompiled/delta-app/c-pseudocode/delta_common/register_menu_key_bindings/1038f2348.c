// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::register_menu_key_bindings
// Address: 0x1038f2348; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs5yj3heXl1W2_12delta_common26register_menu_key_bindings(void *a0)
{
  unsigned long v1; // x8
  unsigned long v2 [22]; // stack - 0x660
  char v3 [176]; // stack - 0x5b0
  char v4 [176]; // stack - 0x500
  char v5 [176]; // stack - 0x450
  char v6 [176]; // stack - 0x3a0
  char v7 [176]; // stack - 0x2f0
  char v8 [176]; // stack - 0x240
  char v9 [176]; // stack - 0x190
  char v10 [176]; // stack - 0xe0
  unsigned long v11; // x8
  unsigned long v12; // x9
  long v13; // x20
  
  v2[0] = 0;
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v2,0x1082910c3,2,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v3,0x1082910c5,6,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu14SelectPreviousECs5yj3heXl1W2_12delta_common(v4,0x1082910cb,6,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v5,"downhomecapacity overflowcalled `Result::unwrap()` on an `Err` valueassertion failed: new_cap >= lenassertion failed: index < lenlayoutassertion failed: match track_edge_idx {\n    LeftOrRight::Left(idx) => idx <= old_left_len,\n    LeftOrRight::Right(idx) => idx <= right_len,\n}assertion failed: new_left_len <= CAPACITYassertion failed: edge.height == self.node.height - 1assertion failed: self.height > 0assertion failed: src.len() == dst.len()assertion failed: old_right_len + count <= CAPACITYassertion failed: old_left_len >= countinternal error: entered unreachable codeassertion failed: old_left_len + count <= CAPACITYassertion failed: old_right_len >= countinternal error: entered unreachable code: empty internal nodeassertion failed: edge.height == self.height - 1",4,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v6,0x1082910d1,6,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu10SelectNextECs5yj3heXl1W2_12delta_common(v7,0x1082910d7,6,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu11SelectChildECs5yj3heXl1W2_12delta_common(v8,0x1082910dd,5,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu7ConfirmECs5yj3heXl1W2_12delta_common(v9,0x1082910e2,5,"menuhost",4);
  __RINvMs_NtNtCsknDSj2gI8Pz_4gpui6keymap7bindingNtB5_10KeyBinding3newNtCs5DURXkrLElS_4menu6CancelECs5yj3heXl1W2_12delta_common(v10,0x1082910e7,6,"menuhost",4);
  v13 = ((long *)a0)[0x62];
  if (!*(long *)(v13 + 0x10)) {
    *(unsigned long *)(v13 + 0x10) = 0xffffffffffffffff;
    __RINvMNtCsknDSj2gI8Pz_4gpui6keymapNtB3_6Keymap12add_bindingsANtNtB3_7binding10KeyBindingj9_ECs5yj3heXl1W2_12delta_common(v13 + 0x18,v2);
    *(long *)(v13 + 0x10) = *(long *)(v13 + 0x10) + 1;
    v11 = *(unsigned long *)((long)a0 + 0x98);
    v12 = ((unsigned long *)a0)[0x16];
    if (v12 == v11) {
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCsknDSj2gI8Pz_4gpui3app6EffectE4growB19_((unsigned long *)((long)a0 + 0x98));
      v12 = ((unsigned long *)a0)[0x16];
      v11 = ((unsigned long *)a0)[0x13];
    }
    ((long *)a0)[0x16] = v12 + 1;
    v12 = ((long *)a0)[0x15] + v12;
    v1 = 0;
    if (v11 <= v12)
      v1 = v11;
    *(unsigned int *)(((long *)a0)[0x14] + (v12 - v1) * 0x40) = 2;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10975cbf0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
