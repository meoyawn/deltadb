// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::diff_stat::unavailable_diff_stat::<&str>
// Address: 0x10273b9fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RINvNtCs5yj3heXl1W2_12delta_common9diff_stat21unavailable_diff_statReECs8IpwkmZUuEM_11thread_view(void *a0,unsigned long a1,unsigned long a2)
{
  char v1 [16]; // q1 | stack - 0x1060
  char v2 [832]; // stack - 0xb30
  char v3 [8]; // stack - 0x7b8 | w8
  char v4 [1344]; // stack - 0x600
  char v5 [24]; // stack - 0x60
  long *v6; // stack - 0x7f0 | x0 | x21 | x8
  long *v7; // x0 | x21
  long v8; // x9
  long v9; // stack - 0x1050 | x8
  unsigned long v10; // stack - 0x1040
  unsigned long v11; // stack - 0x7e8
  char v12; // stack - 0x7e0 | w8
  char v13; // stack - 0x7b0
  unsigned long v14; // stack - 0x7a8 | x0 | x21
  unsigned long v15; // stack - 0x7a0 | x1 | x20
  unsigned int v16; // stack - 0xc0
  unsigned int v17; // stack - 0x80
  char v18; // stack - 0x48
  
  v10 = 0;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v2,0x10963cfc0);
  if (v3[0] != '\xff')
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsknDSj2gI8Pz_4gpui6window9ElementIdECs8IpwkmZUuEM_11thread_view(v3);
  v3[0] = '\x02';
  v13 = 0x18;
  v14 = a1;
  v15 = a2;
  memcpy(v1,v2,0x530);
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(v4);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v5,"Stats unavailableLine counts are unavailable because at least one changed file exceeds the diff size limits.TerminalFocusedenterescapeshift-escapecmd-ccmd-vcmd-kctrl-shift-cctrl-shift-vshared-selection-focus-barFocused on content shared with this linkexit-shared-selection-focusExit Focusescthread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenuui::components::tooltip::Tooltipthread_view::pane_layout::DraggedProseWidthGuideLast sync failed: connection lostLast sync failed: reload requiredbottom-bar-subagent",0x11);
  v18 = 0;
  v17 = 0xe;
  v16 = 2;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v2,v4,0x10963d438);
  __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v1,v2);
  memcpy(v2,v1,0x530);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v1,"Line counts are unavailable because at least one changed file exceeds the diff size limits.TerminalFocusedenterescapeshift-escapecmd-ccmd-vcmd-kctrl-shift-cctrl-shift-vshared-selection-focus-barFocused on content shared with this linkexit-shared-selection-focusExit Focusescthread_view::user_message_rail::UserMessageRailui::components::context_menu::ContextMenuui::components::tooltip::Tooltipthread_view::pane_layout::DraggedProseWidthGuideLast sync failed: connection lostLast sync failed: reload requiredbottom-bar-subagent",0x5b);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v7 = (long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,8);
  if (v7) {
    *v7 = 1;
    v7[1] = 1;
    *(char (*)[16])&v7[2] = *(unsigned __int128 *)v1;
    v7[4] = v9;
    if (v12 != '\x02') {
      v8 = *v6;
      *v6 = v8 + -1;
      if (!(v8 + -1))
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG0_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTINtNtCsknDSj2gI8Pz_4gpui8geometry6BoundsNtB1r_6PixelsEQL1_NtNtB1t_6window6WindowQL0_NtNtB1t_3app3AppEEp6OutputbEL_E9drop_slowB1t_(&v6);
    }
    v6 = v7;
    v11 = 0x10963cd98;
    v12 = 0;
    memcpy(a0,v2,0x530);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
