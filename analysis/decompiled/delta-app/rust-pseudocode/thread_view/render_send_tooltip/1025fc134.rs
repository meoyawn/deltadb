// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::render_send_tooltip
// Address: 0x1025fc134; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view19render_send_tooltip(mut a0: *mut (), mut a1: u64, mut a2: i32, mut a3: *mut ()) // return-dupe
{
  let mut v1: u64; // x16 | x23
  let mut v2: u64; // tmp
  let mut v3: *mut (); // x22
  let mut v4: u32; // stack - 0x1b00
  let mut v5: u32; // stack - 0x1afc
  let mut v6: u32; // stack - 0x650 | w1
  let mut v7: u32; // stack - 0x1b10 | stack - 0x650 | w1
  let mut v8: [u8; 1016]; // stack - 0x2aa0
  let mut v9: [u8; 1016]; // stack - 0x2570
  let mut v10: [u8; 24]; // stack - 0xb0
  let mut v11: [u8; 1328]; // stack - 0x2040
  let mut v12: [u8; 80]; // stack - 0x10b0
  let mut v13: [u8; 40]; // stack - 0x88
  let mut v14: [u8; 1328]; // stack - 0x15e0
  let mut v15: [u8; 1016]; // stack - 0xb80
  let mut v16: bool; // stack - 0x2ab0 | tmpzr | w8 | zr
  let mut v17: bool; // tmpzr | zr
  let mut v18: i64; // stack - 0x650 | x0 | x12 | x21 | x22 | x23 | x28
  let mut v19: *mut u64; // stack - 0x648 | x0 | x24
  let mut v20: u64; // stack - 0x650 | x0 | x25
  let mut v21: u32; // w1 | w22
  let mut v22: i64; // tmp_ldxn | x14 | x8
  let mut v23: *mut u8; // x8
  let mut v24: i64; // x17 | x9
  let mut v25: u64; // x9
  let mut v26: u64; // x10
  let mut v27: *mut u8; // stack - 0x640 | x11 | x8
  let mut v28: u64; // x13
  let mut v29: u64; // x15
  let mut v30: u32; // w19
  let mut v31: i64; // x21
  let mut v32: u64; // x1 | x26
  let mut v33: u64; // d2
  let mut v34: [u8; 16]; // q0 | x1:x0
  let mut v35: i64; // stack - 0x26a8 | x8
  let mut v36: i64; // stack - 0x2178 | x8
  let mut v37: u64; // stack - 0x2060
  let mut v38: u32; // stack - 0x1b0c | stack - 0x64c
  let mut v39: u32; // stack - 0x1b08 | stack - 0x648
  let mut v40: u32; // stack - 0x1b04 | stack - 0x644
  let mut v41: u32; // stack - 0x1b00 | stack - 0x640
  let mut v42: u32; // stack - 0x1afc | stack - 0x63c
  let mut v43: u64; // stack - 0x1af8 | stack - 0x638
  let mut v44: u64; // stack - 0x1060
  let mut v45: i64; // stack - 0xcb8 | x8
  let mut v46: i64; // stack - 0x788 | x8
  let mut v47: u32; // stack - 0x1b0c | stack - 0x64c
  let mut v48: u32; // stack - 0x648
  let mut v49: u32; // stack - 0x644
  let mut v50: u32; // stack - 0x1b00 | stack - 0x640
  let mut v51: u32; // stack - 0x1afc | stack - 0x63c
  let mut v52: u64; // stack - 0x628 | stack - 0x638 | stack - 0x648 | x1 | x10 | x9
  let mut v53: u64; // stack - 0x630
  let mut v54: u64; // stack - 0x628 | stack - 0x638 | stack - 0x648 | x1 | x10 | x9
  let mut v55: u64; // stack - 0x620
  let mut v56: u32; // stack - 0x618
  let mut v57: u16; // stack - 0x610
  let mut v58: u32; // stack - 0x604
  let mut v59: u32; // stack - 0x110
  let mut v60: u32; // stack - 0xd0
  let mut v61: u8; // stack - 0x98
  
  v44 = 0;
  v37 = 0;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v6);
  if v6 != 0 { // branch-flip
    v39 = v48;
    v38 = v47;
    v40 = v49;
    v43 = v52;
    v42 = v51;
    v41 = v50;
    v7 = v6;
    v34 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 as i64 + 0x28,v6,v47);
    v18 = SUB168(v34,0);
    if (v18 == 0 || ((**((SUB168(v34,8) + 0x18) as *mut *mut *const ()))(&mut v6), CONCAT44(v49,v48) != -0x2344e38188eb87cd || CONCAT44(v47,v6) != 0x478b2f588ca61d1f)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v6,v18 + 0x290);
    v30 = v6 & 0xff;
    if v30 == 7 {
      (**((CONCAT44(v49,v48) + 0x20) as *mut *mut *const ()))(v53,CONCAT44(v51,v50),v52);
    }
    if *((v18 + 0x290) as *mut i64) != 0 { // branch-flip
      v20 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8IpwkmZUuEM_11thread_view(0x107e44fb7,0x2f);
      v47 = ((v20 as u64) >> 0x20) as u32;
      v6 = v20 as u32;
// label_1025fc28c:
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
      v17 = 0;
    }
    else {
      v22 = *((v18 + 0x2130) as *mut i64);
      v31 = *((v18 + 0x2138) as *mut i64);
      v24 = *((v31 + 0x10) as *mut i64);
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v6,(v18 + 0x290) as *mut i64);
      v18 = (**((v31 + 0x28) as *mut *mut *const ()))(v22 + (v24 - 1 & 0xfffffffffffffff0) + 0x10,&mut v6,a3);
      v47 = ((v18 as u64) >> 0x20) as u32;
      v6 = v18 as u32;
      if v18 != 0 {
        /* kuna: unstructured goto to label_1025fc28c */ panic!("kuna: unstructured goto to label_1025fc28c");
      }
      v17 = 1;
    }
    v16 = v30 != 0;
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
    v18 = CONCAT44(v40,v39);
    if v18 != -1 {
      v22 = *((v18 + 8) as *mut i64);
      *((v18 + 8) as *mut i64) = v22 + -1;
      LORelease();
      if v22 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,0x50,8);
      }
    }
  }
  else {
    v17 = 0;
    v16 = 0;
  }
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6v_flex(v8,0x1096365c8);
  *((v35 + 0x1b8) as *mut u64) = 0x3e80000000000001;
  *((v35 + 0x1c0) as *mut u64) = 0x3e80000000000001;
  __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v9,0x1096365e0);
  *((v36 + 0x1b8) as *mut u64) = 0x3f80000000000001;
  *((v36 + 0x1c0) as *mut u64) = 0x3f80000000000001;
  *((v36 + 0x27c) as *mut u8) = 6;
  __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v6);
  __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,_Send_MessagemessageresponsescommentfilesLocal_changes_to_this_threadLocal_edits__marked_above___invalid_encrypted_contentauthenticationpermissioncontent_policyendpoint_not_foundrate_limitoverloadedinvalid_requesttimeoutinternal_serverotherrequest_item_too_largetransportmissing_api_keyrefusalunknowncustomSelect_Code_BlockSelect_AllSelect_User_MessageSelect_All_ThreadSystem_PromptUser_MessagesAssistant_ProseTool_InputsTool_OutputsThinking_BlocksCompactionCopy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0xc);
  v61 = 0;
  __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
  __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v9,&mut v7);
  v34 = __RNvNtCs8IpwkmZUuEM_11thread_view6action22send_message_keystroke(a3);
  v52 = SUB168(v34,8);
  v47 = 0;
  v6 = 0;
  v49 = SUB164(v34,0xc);
  v48 = SUB164(v34,8);
  v51 = SUB164(v34,4);
  v50 = SUB164(v34,0);
  v53 = 0;
  v55 = 0x2000000020;
  v56 = CONCAT31(v56._1_3_,1);
  v57 = 1;
  v54 = v52;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2E_10filter_map9FilterMapINtNtNtB2I_3str4iter5SplitcENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB4s_10ThreadView14keystroke_hint0ENvMs1_B13_B11_14from_keystrokeEE9from_iterB4s_(&mut v7,&mut v6);
  v5 = v42;
  v4 = v41;
  v18 = CONCAT44(v38,v7);
  v3 = CONCAT44(v40,v39) as *mut ();
  v1 = CONCAT44(v42,v41) * 0x38;
  v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
  v32 = SUB168(v34,8);
  v20 = SUB168(v34,0);
  v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
  v19 = SUB168(v34,0);
  if SUB168(v34,8) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v34,8),v19) as *mut u64;
  }
  if v19 != core::ptr::null_mut__ {
    *v19 = 1;
    v19[1] = 1;
    memcpy(&mut v19[2],v3,v1);
    if v18 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18 * 0x38,8);
    }
    v49 = ((v19 as u64) >> 0x20) as u32;
    v48 = SUB84(v19,0);
    v51 = v5;
    v50 = v4;
    v55 = CONCAT71(v55._1_7_,0xff);
    v6 = 2;
    v56 = 0xffffffff;
    v58 = 0;
    __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v9,&mut v7);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v6,v9);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v8,&mut v6);
    memcpy(a0,v8,0x530);
    if !v17 {
// label_1025fc85c:
      if a2 != 0 {
        memcpy(&mut v7,a0,0x530);
        __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v6);
        __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,_Right_click_to_choose_the_send_shortcutStop_GenerationSend_to_Subthreadcmd_entercmd_shift_enterctrl_enteryour_unsent_prompt_,0x27);
        v61 = 0;
        v59 = 2;
        v60 = 0xe;
        __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(v13,&mut v6,0x10963d438);
        __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(&mut v7,v13);
        memcpy(a0,&mut v7,0x530);
      }
      if !v16 {
        return;
      }
      memcpy(v14,a0,0x530);
      __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider10horizontal(&mut v6);
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v14,&mut v7);
      __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v15,0x109634bf0);
      *((v46 + 0x1b8) as *mut u64) = 0x3f80000000000001;
      *((v46 + 0x1c0) as *mut u64) = 0x3f80000000000001;
      *((v46 + 0x27c) as *mut u8) = 6;
      __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v6);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,_Stop_GenerationSend_to_Subthreadcmd_entercmd_shift_enterctrl_enteryour_unsent_prompt_,0xf);
      v61 = 0;
      __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v15,&mut v7);
      __RNvMs2_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBinding10for_action(&mut v6,1,0x109634c08,a3);
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v15,&mut v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v6,v15);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v14,&mut v6);
      memcpy(a0,v14,0x530);
      return;
    }
    memcpy(v11,v8,0x530);
    __RNvMs_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB4_7Divider10horizontal(&mut v6);
    __RNvXse_NtNtCsEUXNfmgVVH_2ui10components7dividerNtB5_7DividerNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v11,&mut v7);
    __RNvNtNtCsEUXNfmgVVH_2ui10components5stack6h_flex(v12,0x109634c40);
    *((v45 + 0x1b8) as *mut u64) = 0x3f80000000000001;
    *((v45 + 0x1c0) as *mut u64) = 0x3f80000000000001;
    *((v45 + 0x27c) as *mut u8) = 6;
    __RNvMs_NtNtNtCsEUXNfmgVVH_2ui10components5label10label_likeNtB4_9LabelLike3new(&mut v6);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(v10,_Send_to_Subthreadcmd_entercmd_shift_enterctrl_enteryour_unsent_prompt_,0x11);
    v61 = 0;
    __RNvXs3_NtNtNtCsEUXNfmgVVH_2ui10components5label5labelNtB5_5LabelNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
    __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v12,&mut v7);
    __RNvMs0_CsgLJ1ox8scT6_11platform_osNtB5_8Platform7current(a3);
    if *((a3 as i64 + 0x408) as *mut i64) != 0 { // branch-flip
      v18 = 0;
      v28 = *((a3 as i64 + 0x3f8) as *mut u64);
      v22 = *((a3 as i64 + 0x3f0) as *mut i64);
      v34 = ZEXT816(0x6363636363636363);
      v23 = _ctrl_enteryour_unsent_prompt_;
      v25 = 9;
      v26 = 10;
      v27 = _cmd_entercmd_shift_enterctrl_enteryour_unsent_prompt_;
      v29 = v28 & 0xc71ac4e68ddd59f2;
      v33 = *((v22 + v29) as *mut u64);
      v1 = CONCAT17(-(((v33 as u64) >> 0x38) as u8 == SUB161(v34,7)),CONCAT16(-(((v33 as u64) >> 0x30) as u8 == SUB161(v34,6)),CONCAT15(-(((v33 as u64) >> 0x28) as u8 == SUB161(v34,5)),CONCAT14(-(((v33 as u64) >> 0x20) as u8 == SUB161(v34,4)),CONCAT13(-(((v33 as u64) >> 0x18) as u8 == SUB161(v34,3)),CONCAT12(-(((v33 as u64) >> 0x10) as u8 == SUB161(v34,2)),CONCAT11(-(((v33 as u64) >> 8) as u8 == SUB161(v34,1)),-(v33 as u8 == SUB161(v34,0))))))))) & 0x8080808080808080;
// label_1025fc628:
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(((v33 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v33 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v33 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v33 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v33 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v33 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v33 as u64) >> 8) as u8 == 0xff),-(v33 as u8 == 0xff)))))))),1) & 1 == 0 {
          v18 += 8;
          v29 = v29 + v18 & v28;
          v33 = *((v22 + v29) as *mut u64);
          v1 = CONCAT17(-(((v33 as u64) >> 0x38) as u8 == SUB161(v34,7)),CONCAT16(-(((v33 as u64) >> 0x30) as u8 == SUB161(v34,6)),CONCAT15(-(((v33 as u64) >> 0x28) as u8 == SUB161(v34,5)),CONCAT14(-(((v33 as u64) >> 0x20) as u8 == SUB161(v34,4)),CONCAT13(-(((v33 as u64) >> 0x18) as u8 == SUB161(v34,3)),CONCAT12(-(((v33 as u64) >> 0x10) as u8 == SUB161(v34,2)),CONCAT11(-(((v33 as u64) >> 8) as u8 == SUB161(v34,1)),-(v33 as u8 == SUB161(v34,0))))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_1025fc628 */ panic!("kuna: unstructured goto to label_1025fc628");
        }
        /* kuna: unstructured goto to label_1025fc6f8 */ panic!("kuna: unstructured goto to label_1025fc6f8");
      }
      v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v24 = v22 + (v29 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v28) * -0x20;
      if *((v24 + -0x18) as *mut i64) != -0x38e53b197222a60e || *((v24 + -0x20) as *mut i64) != -0x2d620ed814110a65 {
        v1 = v1 - 1 & v1;
        /* kuna: unstructured goto to label_1025fc628 */ panic!("kuna: unstructured goto to label_1025fc628");
      }
      v18 = *((v24 + -0x10) as *mut i64);
      (**((*((v24 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v6,v18);
      if CONCAT44(v49,v48) != -0x38e53b197222a60e || CONCAT44(v47,v6) != -0x2d620ed814110a65 {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096571f0);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v20,v32); // return-dupe
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0);
      }
      if *((v18 + 0x1cb) as *mut u8) & 1 == 0 {
        /* kuna: unstructured goto to label_1025fc6e0 */ panic!("kuna: unstructured goto to label_1025fc6e0");
      }
      v23 = 0x106fed6e0 as *mut u8;
      v25 = 0xf;
      v26 = 0x10;
      v27 = _cmd_shift_enterctrl_enteryour_unsent_prompt_;
    }
    else {
// label_1025fc6e0:
      v23 = _ctrl_enteryour_unsent_prompt_;
      v25 = 9;
      v26 = 10;
      v27 = _cmd_entercmd_shift_enterctrl_enteryour_unsent_prompt_;
    }
// label_1025fc6f8:
    v17 = v21 & 0xff != 2;
    v52 = v25;
    if v17 {
      v52 = v26;
    }
    v47 = 0;
    v6 = 0;
    v49 = 0;
    v48 = v52 as u32;
    if v17 {
      v27 = v23;
    }
    v51 = ((v27 as u64) >> 0x20) as u32;
    v50 = SUB84(v27,0);
    v53 = 0;
    v55 = 0x2000000020;
    v56 = CONCAT31(v56._1_3_,1);
    v57 = 1;
    v54 = v52;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtNtCsknDSj2gI8Pz_4gpui8platform9keystroke19KeybindingKeystrokeEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2E_10filter_map9FilterMapINtNtNtB2I_3str4iter5SplitcENCNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB4s_10ThreadView14keystroke_hint0ENvMs1_B13_B11_14from_keystrokeEE9from_iterB4s_(&mut v7,&mut v6);
    v5 = v42;
    v4 = v41;
    v18 = CONCAT44(v38,v7);
    v3 = CONCAT44(v40,v39) as *mut ();
    v1 = CONCAT44(v42,v41) * 0x38;
    v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
    v32 = SUB168(v34,8);
    v20 = SUB168(v34,0);
    v34 = __RNvNtCshxvaOLs88l5_5alloc2rc32rc_inner_layout_for_value_layout(8,v1);
    v19 = SUB168(v34,0);
    if SUB168(v34,8) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(SUB168(v34,8),v19) as *mut u64;
    }
    if v19 != core::ptr::null_mut__ {
      *v19 = 1;
      v19[1] = 1;
      memcpy(&mut v19[2],v3,v1);
      if v18 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v18 * 0x38,8);
      }
      v49 = ((v19 as u64) >> 0x20) as u32;
      v48 = SUB84(v19,0);
      v51 = v5;
      v50 = v4;
      v55 = CONCAT71(v55._1_7_,0xff);
      v6 = 2;
      v56 = 0xffffffff;
      v58 = 0;
      __RNvXse_NtNtCsEUXNfmgVVH_2ui10components10keybindingNtB5_10KeyBindingNtNtCsknDSj2gI8Pz_4gpui7element11IntoElement16into_any_element(&mut v7,&mut v6,0x10963d438);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v12,&mut v7);
      __RINvMs9_NtCsknDSj2gI8Pz_4gpui7elementNtB6_10AnyElement3newNtNtNtB8_8elements3div3DivECs8IpwkmZUuEM_11thread_view(&mut v6,v12);
      __RINvXs4_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB6_3DivNtNtBa_7element13ParentElement6extendINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources4once4OnceNtBR_10AnyElementEECs8IpwkmZUuEM_11thread_view(v11,&mut v6);
      memcpy(a0,v11,0x530);
      /* kuna: unstructured goto to label_1025fc85c */ panic!("kuna: unstructured goto to label_1025fc85c");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v20,v32);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107e3277b,4,0x107e327ba,0x17,0x10962ffc0);
}
